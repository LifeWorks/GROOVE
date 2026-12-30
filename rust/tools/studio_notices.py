"""Collect the license text, authors and source identity from the locked desktop build."""
import csv
import hashlib
import json
from pathlib import Path
import shutil
import sys


def repository_notices(crate, root, output):
    """Match omitted notices by exact package and upstream source revision."""
    source = Path(__file__).with_suffix("")
    if crate["license"] != "MIT" or not source.is_dir():
        return []
    package = f"{crate['name']}-{crate['version']}"
    with (source / "sources.tsv").open(encoding="utf-8") as records:
        row = next((r for r in csv.DictReader(records, delimiter="\t") if r["package"] == package), None)
    if row is None:
        return []
    dispatch = package == "dispatch-0.2.0"
    repo = "http://github.com/SSheldon/rust-dispatch" if dispatch else "https://github.com/madsmtm/objc2"
    commit = json.loads((root / ".cargo_vcs_info.json").read_bytes())["git"]["sha1"]
    if crate["repository"] != repo or commit != row["revision"]:
        raise ValueError(f"Unexpected source of {package}")
    dest = output / "repository"
    if not dest.exists():
        for entry in (source / "SHA256SUMS").read_text().splitlines():
            sha, name = entry.split("  ", 1)
            if hashlib.sha256((source / name).read_bytes()).hexdigest() != sha:
                raise ValueError(f"Changed repository notice {name}")
        shutil.copytree(source, dest)
    files = [row["document"]]
    if dispatch:
        if (root / "Cargo.toml.orig").read_bytes() != (dest / "dispatch-cargo.txt").read_bytes():
            raise ValueError("Expected the declared dispatch manifest")
        text = (dest / "spdx-MIT.txt").read_text()
        (dest / "dispatch-MIT.txt").write_text(
            text.replace("<year> <copyright holders>", "Steven Sheldon"), encoding="utf-8")
        files.append("dispatch-MIT.txt")
    elif row["document"] == "objc2-LICENSE.md":
        files.extend(["objc2-LICENSE.txt", "objc2-MIT.txt"])
    return ["repository/" + f for f in ["README.md", "sources.tsv", *files]]


def collect(metadata, output):
    output.mkdir()
    crates = [p for p in json.loads(metadata.read_bytes())["packages"] if p["source"]]
    apache = next(Path(p["manifest_path"]).parent / "LICENSE-APACHE"
                  for p in crates if p["name"] == "cfg-if")
    assert "Apache License" in apache.read_text()
    shutil.copyfile(apache, output / "Apache-2.0.txt")
    with (output / "index.tsv").open("x", encoding="utf-8") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(["crate", "version", "license", "authors", "upstream", "notices"])
        for crate in sorted(crates, key=lambda c: (c["name"], c["version"])):
            name, version = crate["name"], crate["version"]
            root = Path(crate["manifest_path"]).parent
            notices = []
            for path in sorted(root.rglob("*")):
                if not path.is_file():
                    continue
                key = path.name.lower()
                if (key.startswith(("copyright", "license", "licence", "notice", "copying", "unlicense"))
                        or name == "epaint_default_fonts" and path.suffix == ".txt"):
                    target = output / f"{name}-{version}" / path.relative_to(root)
                    target.parent.mkdir(exist_ok=True, parents=True)
                    shutil.copyfile(path, target)
                    notices.append(target.relative_to(output).as_posix())
            if "Apache-2.0" in crate["license"]:
                notices.append("Apache-2.0.txt")
            if not notices:
                notices.extend(repository_notices(crate, root, output))
            if not notices:
                raise ValueError(f"Missing notices for {name} {version}")
            writer.writerow([name, version, crate["license"], ", ".join(crate["authors"]),
                             crate["repository"] or f"https://crates.io/crates/{name}/{version}",
                             ", ".join(notices)])
    fonts, = output.glob("epaint_default_fonts-*/fonts")
    for file in ("OFL.txt", "UFL.txt", "egui-icons.txt", "emoji-icon-font-mit-license.txt",
                 "Hack-Regular.txt"):
        assert (fonts / file).stat().st_size > 0
    print(f"PASS {len(crates)} dependency records including bundled font notices")


if __name__ == "__main__":
    collect(*map(Path, sys.argv[1:]))
