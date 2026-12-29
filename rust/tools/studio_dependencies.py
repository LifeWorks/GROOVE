"""Read local wheel metadata and trace Studio's explicit upstream entry points."""
import argparse
import ast
import csv
import json
from pathlib import Path
import subprocess
import sys
import zipfile
from urllib.parse import unquote, urlsplit
from email.parser import BytesParser


def routes(package):
    for module in sorted(package.rglob("*.py")):
        tree = ast.parse(module.read_bytes(), filename=str(module))
        for node in ast.walk(tree):
            name = None
            if isinstance(node, ast.ImportFrom) and (node.module or "").split(".")[0] == "ionerdss":
                name = node.module + " -> " + ", ".join(item.name for item in node.names)
                kind = "provider import"
            elif isinstance(node, ast.Call):
                target = ast.unparse(node.func)
                if target == "import_module" and node.args and ast.unparse(node.args[0]) == "'ionerdss'":
                    name, kind = "ionerdss", "root loader"
                elif target in ("reference", "compat.reference") or target.startswith("compat."):
                    name, kind = target, "adapter call"
            if name:
                yield str(module.relative_to(package)), node.lineno, kind, name


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wheel", type=Path)
    parser.add_argument("wheelhouse", type=Path)
    parser.add_argument("source", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    dest = args.out
    dest.mkdir()
    with (dest / "edges.tsv").open("x") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(("file", "line", "edge", "name"))
        writer.writerows(routes(args.source / "rust/python/python/groove"))
    with zipfile.ZipFile(args.wheel) as archive:
        metadata, = [p for p in archive.namelist() if p.endswith(".dist-info/METADATA")]
        meta = BytesParser().parsebytes(archive.read(metadata))
    requirements = meta.get_all("Requires-Dist", [])
    (dest / "direct.txt").write_text("\n".join(requirements) + "\n")
    print(meta["Name"], meta["Version"], "runtime declarations", len(requirements))
    with (dest / "profiles.tsv").open("x") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(("profile", "python_dependencies", "ioNERDSS", "dependency_wheels_bytes",
                         "groove_bytes", "distributions"))
        for key in ("base", "analysis", "plots", "notebook", "compat", "movie", "simularium",
                    "desktop", "full"):
            extra = "" if key == "base" else key
            if key == "full" and key not in meta.get_all("Provides-Extra", []):
                extra = "notebook,compat,movie,simularium,desktop"
            report = dest / (key + ".json")
            spec = str(args.wheel.absolute()) + (f"[{extra}]" if extra else "")
            subprocess.run([sys.executable, "-Im", "pip", "--isolated", "--disable-pip-version-check",
                            "install", "--quiet", "--dry-run", "--ignore-installed", "--no-index",
                            "--no-cache-dir", "--only-binary=:all:", "--find-links", str(args.wheelhouse),
                            "--report", str(report), spec], check=True)
            deps = {}
            size = 0
            for entry in json.loads(report.read_text())["install"]:
                name = entry["metadata"]["name"].lower()
                if name == "groove-nerdss":
                    continue
                deps[name] = entry["metadata"]["version"]
                size += Path(unquote(urlsplit(entry["download_info"]["url"]).path)).stat().st_size
            print(key, len(deps), "ionerdss" in deps, size, flush=True)
            writer.writerow((key, len(deps), "yes" if "ionerdss" in deps else "no", size,
                             args.wheel.stat().st_size, " ".join(f"{k}=={v}" for k, v in sorted(deps.items())) or "-"))


if __name__ == "__main__":
    main()
