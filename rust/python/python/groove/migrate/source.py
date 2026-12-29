"""Inspect code and patch only import tokens identified by the Python parser."""
from __future__ import annotations

import ast
from collections import defaultdict
from dataclasses import dataclass, field
import io
import json
import re
import tokenize

from .routes import ROOT, ROUTES, cautions


@dataclass
class Review:
    path: str
    events: list[dict] = field(default_factory=list)
    profiles: set[str] = field(default_factory=set)
    warnings: list[str] = field(default_factory=list)
    code_cells: int = 0

    def note(self, kind, message, cell=None, line=None):
        self.events.append(dict(kind=kind, message=message, cell=cell, line=line))

    def record(self, changed):
        return dict(path=self.path, changed=changed, code_cells=self.code_cells,
                    profiles=sorted(self.profiles), warnings=self.warnings, events=self.events)


def provider(name):
    return name == ROOT or name.startswith(ROOT + ".")


class Usage:
    """Account for aliases shared by multiple notebook cells conservatively."""

    def __init__(self):
        self.attributes = defaultdict(set)
        self.indirect = set()
        self.names = set()
        self.deep = set()

    def collect(self, tree, review, cell):
        consumers = {child: node for node in ast.walk(tree) for child in ast.iter_child_nodes(node)}
        for node in ast.walk(tree):
            if isinstance(node, ast.Attribute):
                self.names.add(node.attr)
                if isinstance(node.value, ast.Name):
                    self.attributes[node.value.id].add(node.attr)
            elif isinstance(node, ast.Name):
                self.names.add(node.id)
                parent = consumers.get(node)
                if not isinstance(parent, ast.Attribute) or parent.value is not node:
                    self.indirect.add(node.id)
            elif isinstance(node, ast.keyword):
                if node.arg:
                    self.names.add(node.arg)
            elif isinstance(node, ast.Import):
                for item in node.names:
                    if item.name.startswith(ROOT + ".") and not item.asname:
                        self.deep.add(ROOT)
            elif isinstance(node, ast.Call):
                method = getattr(node.func, "id", getattr(node.func, "attr", None))
                if method in ("import_module", "__import__") and node.args:
                    arg = node.args[0]
                    if not isinstance(arg, ast.Constant) or (
                            isinstance(arg.value, str) and provider(arg.value)):
                        review.note("manual", "Inspect dynamic import. Kept unchanged.", cell,
                                    node.lineno)
                        review.profiles.add("compat")


def _patch(text, tree, usage, review, cell):
    # CPython AST columns count UTF-8 bytes, even when the file encoding differs.
    raw = text.encode("utf-8")
    starts = [0] + [m.end() for m in re.finditer(rb"\r\n?|\n", raw)]
    edits = []
    for statement in ast.walk(tree):
        if isinstance(statement, ast.Import):
            clauses = [(part, part.name, None) for part in statement.names if provider(part.name)]
        elif isinstance(statement, ast.ImportFrom) and not statement.level and provider(
                statement.module or ""):
            clauses = [(statement, statement.module, {part.name for part in statement.names})]
        else:
            continue
        for node, module, names in clauses:
            def keep(reason, kind="manual"):
                review.profiles.add("compat")
                review.note(kind, f"{module} unchanged. {reason}", cell, node.lineno)

            suffix = module[len(ROOT):]
            mapping = ROUTES.get(suffix, {})
            replacement = "groove"
            if names is None:
                alias = node.asname or module
                if suffix:
                    keep("Review the deep module and binding manually.", "unsupported")
                    continue
                if alias in usage.indirect or alias in usage.deep:
                    keep("The binding is passed on, reassigned or shared with a deep import.")
                    continue
                names = usage.attributes[alias]
                if not node.asname:
                    replacement += " as " + ROOT
            if "*" in names:
                keep("Resolve wildcard imports explicitly.")
                continue
            if not mapping or names - mapping.keys():
                missing = ", ".join(sorted(names - mapping.keys()))
                keep("No complete mapping for " + missing + ".", "unsupported")
                continue
            profiles = {mapping[n] for n in names} or {"base"}
            if not names:
                review.note("manual", "Check later module uses outside this file.", cell, node.lineno)
            start = starts[node.lineno - 1] + node.col_offset
            end = starts[node.end_lineno - 1] + node.end_col_offset
            pos = raw.find(ROOT.encode(), start, end)
            if pos < 0:
                keep("The import uses alternate identifier spelling.")
                continue
            edits.append((pos, pos + len(ROOT), replacement.encode("ascii")))
            usage.names.update(names)
            review.profiles.update(profiles)
            kind = "compat" if profiles & {"compat", "ovito"} else "auto"
            detail = ", ".join(sorted(names)) or "module"
            review.note(kind, f"{module} -> {replacement}{suffix} ({detail})", cell, node.lineno)
    for start, end, inserted in sorted(edits, reverse=True):
        raw = raw[:start] + inserted + raw[end:]
    updated = raw.decode("utf-8")
    if edits:
        ast.parse(updated)
    return updated


def scripts(cells, review):
    parsed = []
    usage = Usage()
    for cell, text in cells:
        try:
            tree = ast.parse(text)
        except (SyntaxError, ValueError) as error:
            review.note("manual", "Kept code with unsupported syntax or notebook commands.",
                        cell, getattr(error, "lineno", None))
            if ROOT in text.lower():
                review.profiles.add("compat")
            continue
        usage.collect(tree, review, cell)
        parsed.append((cell, text, tree))
    changed = {}
    for cell, text, tree in parsed:
        new = _patch(text, tree, usage, review, cell)
        if new != text:
            changed[cell] = new
    if review.events:
        if any("plot" in name.lower() for name in usage.names):
            review.profiles.add("plots")
        review.warnings = cautions(usage.names, review.profiles)
    return changed


def python_file(raw, review):
    encoding, _ = tokenize.detect_encoding(io.BytesIO(raw).readline)
    text = raw.decode(encoding)
    result = scripts([(None, text)], review)
    return result[None].encode(encoding) if result else raw


def notebook(raw, review):
    """Keep every non-code cell, output, ID, execution count and metadata object."""
    data = json.loads(raw.decode("utf-8-sig"))
    if not isinstance(data, dict) or not isinstance(data.get("cells"), list):
        raise ValueError("Expected a notebook with cells")
    meta = data.get("metadata", {})
    if not isinstance(meta, dict):
        raise ValueError("Invalid notebook metadata")
    for key, name in (("language_info", "name"), ("kernelspec", "language")):
        info = meta.get(key, {})
        if not isinstance(info, dict) or not str(info.get(name, "python")).lower().startswith("python"):
            review.note("unsupported", "Review the non-Python notebook in its own kernel.")
            return raw
    cells = []
    for index, cell in enumerate(data["cells"], 1):
        if not isinstance(cell, dict):
            raise ValueError(f"Invalid cell {index}")
        if cell.get("cell_type") == "code":
            source = cell.get("source")
            if isinstance(source, list) and all(isinstance(s, str) for s in source):
                source = "".join(source)
            if not isinstance(source, str):
                raise ValueError(f"Invalid code source in cell {index}")
            cells.append((index, source))
    review.code_cells = len(cells)
    changed = scripts(cells, review)
    if not changed:
        return raw
    review.profiles.add("notebook")
    for number, text in changed.items():
        cell = data["cells"][number - 1]
        cell["source"] = text.splitlines(keepends=True) if isinstance(cell["source"], list) else text
    bom = b"\xef\xbb\xbf" if raw.startswith(b"\xef\xbb\xbf") else b""
    return bom + (json.dumps(data, ensure_ascii=False, indent=1) + "\n").encode("utf-8")
