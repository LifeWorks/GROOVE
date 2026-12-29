"""Plan an import migration without running any code in the source tree."""
from __future__ import annotations

import argparse
from collections import Counter
import json
import os
from pathlib import Path

from . import manifest
from .routes import WARNINGS
from .source import Review, notebook, python_file

SKIP = {".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "node_modules",
        "__pycache__", ".ipynb_checkpoints", "site-packages", "target"}


def arguments(actions):
    p = actions.add_parser("migrate", help="Review ioNERDSS scripts or make new copies",
                           description=__doc__,
                           epilog="Example: groove migrate convert old.ipynb --out new.ipynb")
    p.add_argument("action", nargs="?", default="inspect",
                   help="inspect (default), report, check or convert")
    p.add_argument("input", nargs="?", type=Path,
                   help="Python file, notebook, requirements, pyproject.toml or project")
    p.add_argument("--out", type=Path, help="New file or project directory for convert")
    p.add_argument("--profile", choices=["base", "analysis", "plots", "notebook", "movie",
                                         "simularium", "desktop", "compat", "full"],
                   help="Explicit dependency profile, including for a standalone manifest")
    p.add_argument("--json", action="store_true", help="Print a machine-readable report")
    p.set_defaults(show_migration_help=p.print_help)


def _kind(path):
    if path.name == "pyproject.toml" or path.match("requirements*.txt"):
        return "manifest"
    if path.suffix.lower() in {".py", ".ipynb"}:
        return path.suffix.lower()
    return None


def files(root):
    if root.is_symlink():
        raise ValueError("Select the original input instead of a symbolic link")
    if root.is_file():
        if _kind(root) is None:
            raise ValueError(f"Unrecognized input {root}")
        return [root]
    if not root.is_dir():
        raise ValueError(f"Missing file or project {root}")
    found = []

    def fail(error):
        raise error

    for base, dirs, entries in os.walk(root, onerror=fail, followlinks=False):
        dirs[:] = sorted(n for n in dirs if n not in SKIP and not (Path(base) / n).is_symlink())
        for name in sorted(entries):
            path = Path(base) / name
            if not path.is_symlink() and path.is_file() and _kind(path):
                found.append(path)
    if not found:
        raise ValueError(f"No scripts, notebooks or dependency files in {root}")
    return found


def _write(root, out, results):
    if out.exists() or out.is_symlink():
        raise ValueError(f"Destination exists. Choose a new path instead of {out}")
    if root.is_dir():
        if out.resolve().is_relative_to(root.resolve()):
            raise ValueError("Choose a separate output tree outside the original project")
        out.mkdir(parents=True)
    else:
        out.parent.mkdir(parents=True, exist_ok=True)
    for item, data in results:
        target = out / item["path"] if root.is_dir() else out
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as stream:
            stream.write(data)


def plan(root: Path, out: Path | None = None, profile: str | None = None) -> dict:
    """Inspect all sources before changing any destination or dependency declaration."""
    paths = files(root)
    results = []
    profiles = {profile} if profile else set()
    unresolved = False
    for path in sorted(paths, key=lambda f: _kind(f) == "manifest"):
        name = path.relative_to(root).as_posix() if root.is_dir() else path.name
        review = Review(name)
        raw = path.read_bytes()
        kind = _kind(path)
        try:
            if kind == "manifest":
                result = manifest.convert(raw, path, review, profiles, unresolved)
            else:
                handler = notebook if kind == ".ipynb" else python_file
                result = handler(raw, review)
                profiles.update(review.profiles)
                unresolved |= any(e["kind"] in {"manual", "unsupported"} for e in review.events)
        except (ValueError, SyntaxError, LookupError) as error:
            raise ValueError(f"Cannot inspect {name}. {error}") from error
        results.append((review.record(raw != result), result))
    summaries = [item for item, _ in results]
    counts = Counter(e["kind"] for item in summaries for e in item["events"])
    if out is not None:
        _write(root, out, results)
    notes = {k: WARNINGS[k] for k in sorted({k for item in summaries for k in item["warnings"]})}
    return dict(schema=1, written=out is not None, files=summaries,
                changed=sum(item["changed"] for item in summaries),
                counts={key: counts[key] for key in ("auto", "compat", "manual", "unsupported")},
                profiles=sorted(profiles),
                requirement=manifest.requirement(profiles) if profiles else None,
                warnings=notes)


def describe(report):
    verb = "Changed" if report["written"] else "Would change"
    print(f"{verb} {report['changed']} of {len(report['files'])} files")
    for item in report["files"]:
        for event in item["events"]:
            point = item["path"]
            if event["cell"]:
                point += f" cell {event['cell']}"
            if event["line"]:
                point += f" line {event['line']}"
            print(f"  {point} [{event['kind']}] {event['message']}")
    if report["requirement"]:
        print("Suggested local wheel requirement", report["requirement"])
    for code, text in report["warnings"].items():
        print(f"Review [{code}] {text}")
    print("No project code was run. Verify results on known data before using the copy.")


def run(options):
    action, root = options.action, options.input
    if action not in {"inspect", "report", "check", "convert"}:
        if root is not None:
            raise ValueError("Expected inspect, report, check or convert")
        action, root = "inspect", Path(action)
    if root is None:
        if action == "inspect" and not options.out:
            return options.show_migration_help()
        raise ValueError("Choose a file or project directory")
    if (action == "convert") != (options.out is not None):
        raise ValueError("Only convert accepts and requires --out NEW_PATH")
    report = plan(root, options.out, options.profile)
    if options.json:
        print(json.dumps(report, sort_keys=True))
    else:
        describe(report)
    if action == "check" and any(report["counts"].values()):
        raise SystemExit(1)
