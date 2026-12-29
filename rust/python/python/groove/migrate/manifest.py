"""Conservative edits to requirement fields. Leave source URLs and unknown pins alone."""
from __future__ import annotations

import copy
import re
try:
    import tomllib
except ImportError:  # CPython 3.10
    tomllib = None

from .. import __version__

PACKAGE = re.compile(r"(?i)^\s*ionerdss(?![\w.-])")
SUPPORTED = re.compile(r"(?i)^(\s*)ionerdss(?:\s*==\s*2\.2\.5)?(\s*(?:;.*)?)$")
QUOTED = re.compile(r"""(?i)(["'])(\s*ionerdss(?:\s*==\s*2\.2\.5)?(?:\s*;[^"'\n]*)?\s*)\1""")


def requirement(profiles):
    selected = set(profiles) - {"base"}
    if "notebook" in selected:
        selected.discard("plots")
    if selected & {"notebook", "plots"}:
        selected.discard("analysis")
    extras = "[" + ",".join(sorted(selected)) + "]" if selected else ""
    return f"groove-nerdss{extras}=={__version__}"


def _change(spec, new):
    m = SUPPORTED.fullmatch(spec)
    return m[1] + new + m[2] if m else spec


def _pinned(text, review):
    review.note("manual", text + " Preserve the declaration and review the local wheel and extras.")


def requirements(text, new, review):
    rows = text.splitlines(keepends=True)
    for idx, line in enumerate(rows):
        spec, hash_mark, note = line.rstrip("\r\n").partition("#")
        if not PACKAGE.match(spec):
            if "ionerdss" in spec.lower():
                review.note("manual", "Inspect indirect dependency.", line=idx + 1)
            continue
        changed = _change(spec, new)
        if changed == spec or "\\" in spec or "--" in spec:
            review.note("manual", "Kept nonstandard pin, extra, URL or option.", line=idx + 1)
            continue
        rows[idx] = changed + hash_mark + note + line[len(line.rstrip("\r\n")):]
        review.note("auto", f"Dependency -> {new}", line=idx + 1)
    return "".join(rows)


def project(text, new, review):
    """Prove that the candidate TOML edit changes only the intended PEP 621 fields."""
    if "ionerdss" not in text.lower():
        return text
    if tomllib is None:
        _pinned("Use Python 3.11 or newer to parse TOML.", review)
        return text
    original = tomllib.loads(text)
    desired = copy.deepcopy(original)
    table = desired.get("project")
    if not isinstance(table, dict) or not isinstance(table.get("optional-dependencies", {}), dict):
        _pinned("No standard project dependency table.", review)
        return text
    edits = 0
    for entries in [table.get("dependencies", []), *table.get("optional-dependencies", {}).values()]:
        if not isinstance(entries, list):
            _pinned("Invalid dependency array.", review)
            return text
        for index, value in enumerate(entries):
            if not isinstance(value, str) or not PACKAGE.match(value):
                continue
            candidate = _change(value, new)
            if candidate == value:
                _pinned(f"Unsupported requirement {value!r}.", review)
                continue
            entries[index] = candidate
            edits += 1
    if not edits:
        _pinned("No eligible PEP 621 dependency.", review)
        return text

    def replace(m):
        return m[1] + _change(m[2], new) + m[1]

    updated, count = QUOTED.subn(replace, text)
    if count != edits or tomllib.loads(updated) != desired:
        _pinned("Ambiguous TOML spelling or repeated text outside a dependency array.", review)
        return text
    review.note("auto", f"{edits} PEP 621 requirement(s) -> {new}")
    return updated


def convert(raw, path, review, profiles, unresolved):
    text = raw.decode("utf-8-sig")
    if "ionerdss" not in text.lower():
        return raw
    if unresolved or not profiles:
        _pinned("Resolve source imports and select a profile first.", review)
        return raw
    if "groove-nerdss" in text.lower():
        _pinned("A GROOVE dependency already exists.", review)
        return raw
    new = requirement(profiles)
    update = project if path.name == "pyproject.toml" else requirements
    result = update(text, new, review)
    return (raw[:3] if raw.startswith(b"\xef\xbb\xbf") else b"") + result.encode("utf-8")
