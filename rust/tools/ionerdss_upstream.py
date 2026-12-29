#!/usr/bin/env python3
"""Read-only reference check and AST inventory. No package import or model run."""
import argparse
import ast
import csv
import hashlib
from io import BytesIO
import json
from pathlib import Path
import re
import subprocess
import sys
import urllib.request
import warnings

REPOSITORY = "JohnsonBiophysicsLab/ionerdss"
ORIGIN = f"https://github.com/{REPOSITORY}.git"
TAG = "v2.2.5"
COMMIT = "763dfe8c96d405b0694953342607260b551f97aa"
MAIN = "d2149a42093280a070d43b4957767eba168030fa"
TREE = "8e43ce737c4ed866e5ae378302b5ba90deeff3da"
WHEEL = "67f12e36b9c4b1157262b81cbc558c68093b853710739d1000808e803f73d0c7"


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args])


def get_json(url):
    request = urllib.request.Request(url, headers={"User-Agent": "GROOVE-release-review"})
    with urllib.request.urlopen(request, timeout=45) as response:
        return json.load(response)


def online():
    refs = dict(reversed(line.split()) for line in subprocess.check_output(
        ["git", "ls-remote", ORIGIN, "HEAD", "refs/heads/main", f"refs/tags/{TAG}", f"refs/tags/{TAG}^{{}}"],
        text=True, timeout=60).splitlines())
    release = get_json(f"https://api.github.com/repos/{REPOSITORY}/releases/latest")
    pypi = get_json("https://pypi.org/pypi/ioNERDSS/json")
    wheels = [row["digests"]["sha256"] for row in pypi["urls"] if row["packagetype"] == "bdist_wheel"]
    return {
        "head": (refs["HEAD"], MAIN),
        "main": (refs["refs/heads/main"], MAIN),
        "tag": (refs.get(f"refs/tags/{TAG}^{{}}", refs.get(f"refs/tags/{TAG}")), COMMIT),
        "release": (release["tag_name"], TAG),
        "pypi": (pypi["info"]["version"], TAG[1:]),
        "wheel_sha256": (",".join(sorted(wheels)), WHEEL),
    }


def write_tsv(path, columns, rows):
    with path.open("x", encoding="utf8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(columns)
        writer.writerows(tuple("-" if x == "" else x for x in row) for row in rows)


def names(node):
    for item in node.body:
        if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            yield item


def target(item):
    if isinstance(item, ast.Name):
        return item.id
    if isinstance(item, ast.Attribute):
        return ".".join(filter(None, (target(item.value), item.attr)))
    return ""


def inspect_module(path, data):
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", SyntaxWarning)
        tree = ast.parse(data, filename=path)
    imports, exports, actions, top = set(), [], [], {}
    for item in ast.walk(tree):
        if isinstance(item, ast.ImportFrom):
            imports.add("." * item.level + (item.module or ""))
        if isinstance(item, ast.Import):
            imports.update(alias.name for alias in item.names)
    definitions = []
    for item in names(tree):
        definitions.append((item.name, item))
        if isinstance(item, ast.ClassDef):
            definitions.extend((item.name + "." + fn.name, fn) for fn in names(item))
    for symbol, item in definitions:
        isclass = isinstance(item, ast.ClassDef)
        public = not any(part.startswith("_") for part in symbol.split("."))
        if public:
            exports.append(symbol)
        calls = {target(child.func) for child in ast.walk(item) if isinstance(child, ast.Call)} if not isclass else set()
        arguments = "" if isclass else ",".join(
            arg.arg for arg in [*item.args.posonlyargs, *item.args.args, *item.args.kwonlyargs]
            if arg.arg not in ("self", "cls"))
        actions.append((path, symbol, "class" if isclass else "method" if "." in symbol else "function",
                        int(public), item.lineno, item.end_lineno, arguments, ",".join(sorted(calls - {""}))))
    if path == "ionerdss/__init__.py":
        for assign in tree.body:
            if isinstance(assign, ast.Assign) and target(assign.targets[0]) == "submodules":
                top = ast.literal_eval(assign.value)
    return (path, hashlib.sha256(data).hexdigest(), len(data.splitlines()), ",".join(exports),
            ",".join(filter(None, sorted(imports)))), actions, top


def inventory(repo, output):
    if git(repo, "rev-parse", TAG + "^{commit}", TAG + ":ionerdss").decode().splitlines() != [COMMIT, TREE]:
        raise ValueError("Reference differs from the frozen release")
    paths = sorted(git(repo, "ls-tree", "-r", "--name-only", COMMIT, "ionerdss", "developer_tests",
                       "benchmark", "tutorials", "website/docs", "deprecated", "pyproject.toml",
                       "LICENSE", "README.md", "setup.py").decode().splitlines())
    pyfiles = [p for p in paths if p.endswith(".py") and not p.startswith("tutorials/")]
    notebooks = [p for p in paths if p.startswith("tutorials/") and p.endswith(".ipynb")]
    pages = [p for p in paths if (p.startswith("website/docs/") or p in
             ("deprecated/README.md", "README.md", "pyproject.toml", "LICENSE")) and
             (p.endswith((".md", ".toml")) or p == "LICENSE")]
    selected = pyfiles + notebooks + pages
    # A single batch also works with a sparse reference once the listed blobs are local.
    raw = subprocess.check_output(["git", "-C", str(repo), "cat-file", "--batch"],
                                  input="".join(f"{COMMIT}:{p}\n" for p in selected).encode())
    stream = BytesIO(raw)
    files, actions, exports, tutorials, docs = [], [], {}, [], []
    for p in selected:
        header = stream.readline().split()
        if len(header) != 3 or header[1] != b"blob":
            raise ValueError(f"Missing reference file {p}")
        data = stream.read(int(header[2]))
        if stream.read(1) != b"\n":
            raise ValueError(f"Unexpected Git output at {p}")
        if p in pyfiles:
            row, definitions, public = inspect_module(p, data)
            files.append(row)
            actions.extend(definitions)
            exports.update(public)
        elif p in notebooks:
            cells = [c for c in json.loads(data)["cells"] if c["cell_type"] == "code"]
            src = "\n".join("".join(c["source"]) for c in cells)
            calls = set(re.findall(r"\b([a-zA-Z]\w*(?:\.\w+)*)\s*\(", src))
            used = {n for n in calls if n.split(".")[-1] in exports or
                    any(n.split(".")[-1] == a[1].split(".")[-1] for a in actions
                        if a[3] and a[0].startswith("ionerdss/"))}
            tutorials.append((p, len(cells), ",".join(sorted(used)), hashlib.sha256(data).hexdigest()))
        else:
            headings = re.findall(r"^#{1,2}\s+(.+)", data.decode(), flags=re.M)
            docs.append((p, hashlib.sha256(data).hexdigest(), " | ".join(headings)))
    if len(exports) != 16 or len([p for p in pyfiles if p.startswith("ionerdss/")]) != 126:
        raise ValueError("Unexpected frozen inventory")
    output.mkdir(parents=True, exist_ok=True)
    write_tsv(output / "modules.tsv", ["path", "sha256", "lines", "declared_names", "imports"], files)
    write_tsv(output / "definitions.tsv", ["path", "name", "kind", "non_private", "first", "last",
                                          "parameters", "call_targets"], actions)
    write_tsv(output / "exports.tsv", ["public_name", "module", "target"],
              [(k, *v) for k, v in sorted(exports.items())])
    write_tsv(output / "tutorials.tsv", ["path", "code_cells", "candidate_calls", "sha256"], tutorials)
    write_tsv(output / "pages.tsv", ["path", "sha256", "headings"], docs)
    print(f"{len(files)} Python files, {len(actions)} definitions, {len(exports)} lazy exports, "
          f"{len(tutorials)} notebooks, {len(docs)} reference pages")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--online", action="store_true", help="query GitHub, Git and PyPI")
    parser.add_argument("--local", type=Path, help="independent ioNERDSS Git repository")
    parser.add_argument("--inventory", type=Path, help="write the frozen release inventory to an empty directory")
    args = parser.parse_args()
    if not args.online and not args.local:
        parser.error("use --local REPO or --online")
    if args.inventory and not args.local:
        parser.error("--inventory requires --local")
    checks = online() if args.online else {}
    if args.local:
        for label, ref, expected in (("local_tag", TAG + "^{commit}", COMMIT),
                                     ("local_source", TAG + ":ionerdss", TREE),
                                     ("checkout", "HEAD", MAIN), ("checkout_source", "HEAD:ionerdss", TREE)):
            checks[label] = (git(args.local, "rev-parse", ref).decode().strip(), expected)
        if args.inventory:
            inventory(args.local, args.inventory)
    changed = False
    for key, (value, expected) in checks.items():
        changed |= value != expected
        print(key, value, "review" if value != expected else "matched", sep="\t")
    return 1 if changed else 0


if __name__ == "__main__":
    sys.exit(main())
