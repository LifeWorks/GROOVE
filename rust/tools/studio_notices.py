"""Collect the license text, authors and source identity from the locked desktop build."""
import csv
import json
from pathlib import Path
import shutil
import sys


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
