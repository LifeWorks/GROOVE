"""Read back an exact v1.2.0 file set and the pinned release links, offline."""
from pathlib import Path
from urllib.parse import urlsplit
from hashlib import sha256
import csv
import re
import sys

assert __debug__
here = Path(__file__).resolve().parent
root = here.parents[2]
records = here.parent / "review12"
dest = Path(sys.argv[1]).resolve()
build = "4109a8ec2c2420a5204c9c2671dd09a466578719"
manifest = (records / "SHA256SUMS").read_bytes()
digest = sha256(manifest).hexdigest()
assert digest == "9082fe18716a2c079c93efc88af17a8aaeab875383a25ebbd02fceac04b5c7c0"
assert (dest / "SHA256SUMS").read_bytes() == manifest
wanted = {item: h for h, item in (s.split("  ") for s in manifest.decode().splitlines())}
rows = list(csv.DictReader((records / "artifacts.tsv").read_text().splitlines(), delimiter="\t"))
assert len(rows) == len(wanted) == 8
assert {r["file"] for r in rows} == set(wanted)
assert {r["revision"] for r in rows} == {build}
assert {r["version"] for r in rows} == {"1.2.0"}
assert {r["collection"] for r in rows} == {"384544.bcm11"}
assert {r["file"]: r["sha256"] for r in rows} == wanted
assets = set(wanted) | {"SHA256SUMS"}
assert {p.name for p in dest.iterdir()} == assets
for row in rows:
    p = dest / row["file"]
    assert p.is_file() and not p.is_symlink() and p.stat().st_size == int(row["bytes"]), p
    h = sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1048576), b""):
            h.update(chunk)
    assert h.hexdigest() == wanted[p.name], p
    print(h.hexdigest(), p.name)
body = (here / "github.md").read_text()
base = "https://github.com/LifeWorks/GROOVE"
prefix = base + "/releases/download/v1.2.0/"
urls = re.findall(r"\]\(([^)]+)\)", body)
assert {u[len(prefix):] for u in urls if u.startswith(prefix)} == assets
assert body.count(prefix) == 9 and digest in body and build in body
for url in urls:
    if url.startswith(prefix) or url in (base + "/commit/" + build, base + "/issues/744"):
        continue
    match = re.fullmatch(re.escape(base) + r"/(blob|tree)/v1\.2\.0/(.+)", url)
    assert match, url
    p = root / match[2]
    assert p.exists() and p.is_dir() == (match[1] == "tree"), p
pages = [root / name for name in ("README.md", "docs/README.md", "docs/citing.md",
         "docs/getting-started.md", "docs/studio-installation.md", "docs/python-installation.md",
         "docs/platform-support.md", "rust/releases/v1.2.0.md")]
for p in pages:
    text = p.read_text()
    assert not re.search(r"unpublished 1\.2\.0|1\.2\.0 candidate|1\.2 candidate notes", text)
    assert base + "/releases/tag/v1.2.0" in text or prefix in text, p
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        u = urlsplit(link)
        if not u.scheme and u.path:
            assert (p.parent / u.path).exists(), (p, link)
        if link.startswith(base + "/releases/download/"):
            assert link.startswith(prefix) and link[len(prefix):] in assets, link
assert "## Apple Silicon Preview" in (root / "docs/platform-support.md").read_text()
assert 'version: "1.2.0"' in (root / "CITATION.cff").read_text()
print("PASS eight qualified files and SHA256SUMS", digest)
print("PASS nine asset links, citation and eight user guides")
