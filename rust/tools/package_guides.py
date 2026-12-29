"""Prepare the user-facing Markdown pages and check them after extraction."""

from argparse import ArgumentParser
from functools import lru_cache
from pathlib import Path
import re
import subprocess
from urllib.parse import unquote, urlsplit


PAGES = ("README.md", "docs/README.md", "docs/getting-started.md",
         "docs/kodiak.md", "docs/studies.md")
TEMPLATES = ("docs/examples/kodiak.pbs", "docs/examples/study.pbs")
WORKFLOW_PAGES = (
    "docs/analysis.md", "docs/cli-reference.md", "docs/cli-migration.md", "docs/modeling.md",
    "docs/reproducibility.md", "docs/visualization.md", "docs/python-api.md",
    "docs/python-installation.md", "docs/migrating-from-ionerdss.md",
    "rust/PYTHON_BINDINGS.md", "rust/IONERDSS.md", "rust/DEPENDENCY_STRATEGY.md",
    "rust/releases/v0.5.0.md",
)
WORKFLOW_FILES = (
    "docs/examples/workflow.sh", "docs/examples/batch.pbs", "docs/examples/replay.py",
    "docs/examples/analysis.ipynb", "rust/python/install.py", "rust/python/build-wheel.sh",
    "rust/tests/fixtures/sites/replay/model.inp", "rust/tests/fixtures/sites/replay/A.mol",
    "rust/tests/fixtures/sites/replay/coords.txt", "rust/reports/io05/visuals/xyz-last.png",
    "rust/reports/io05/environment/SHA256SUMS", "rust/reports/io05/visuals/codec.sha256",
)
WORKFLOW_INPUTS = ("rust/tests/fixtures/io05",)


def pages_and_files(root):
    if (root / "docs/cli-reference.md").is_file():
        return PAGES + WORKFLOW_PAGES, TEMPLATES + WORKFLOW_FILES
    return PAGES, TEMPLATES


# These guides use inline Markdown links with plain paths, no optional titles.
LINK = re.compile(r"\]\(([^)\s]+)\)")


def prepare(root, rev):
    """Keep the guides usable offline. Point omitted material to the exact source tree."""
    tree = subprocess.check_output(["git", "ls-tree", "-r", "-t", "--name-only", rev],
                                   text=True).splitlines()
    tracked = set(tree)
    remote = "https://github.com/LifeWorks/GROOVE"
    if "rust/python/install.py" in tracked:
        # Keep the original package layout. All package builders call this helper.
        files = WORKFLOW_PAGES + WORKFLOW_FILES + WORKFLOW_INPUTS
        payload = subprocess.check_output(["git", "archive", "--format=tar", rev, *files])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=payload, check=True)
    pages, _ = pages_and_files(root)
    for filename in pages:
        page = root / filename

        def route(match):
            url = urlsplit(match[1])
            if url.scheme or not url.path:
                return match[0]
            target = (page.parent / unquote(url.path)).resolve()
            path = target.relative_to(root).as_posix()
            if path not in tracked:
                raise SystemExit(f"Missing source link in {filename} to {match[1]}")
            if target.is_file():
                return match[0]
            # The sample_inputs directory is only partially present in binary packages.
            kind = "tree" if url.path.endswith("/") else "blob"
            address = url._replace(path=f"{remote}/{kind}/{rev}/{path}").geturl()
            return f"]({address})"

        rendered = LINK.sub(route, page.read_text(encoding="utf-8"))
        page.write_text(rendered, encoding="utf-8")


@lru_cache(maxsize=None)
def headings(path):
    # The linked sections use plain ATX headings with unique ASCII slugs.
    text = path.read_text(encoding="utf-8")
    titles = re.findall(r"^#{1,6} +(.+)$", text, re.MULTILINE)
    return {re.sub(r"[^a-z0-9_ -]", "", title.lower()).replace(" ", "-") for title in titles}


def check(root):
    pages, resources = pages_and_files(root)
    for name in pages + resources:
        if not (root / name).is_file():
            raise SystemExit(f"Missing packaged guide or template {name}")
    links = sections = 0
    if pages != PAGES:
        fixture = root / WORKFLOW_INPUTS[0]
        for run in ("one", "two"):
            for prefix in ("copy_numbers", "histogram_complexes", "transition_matrix"):
                path = fixture / run / "DATA" / (prefix + "_time.dat.gz")
                if not path.is_file():
                    raise SystemExit(f"Missing notebook input {path}")
    for name in pages:
        page = root / name
        for link in LINK.findall(page.read_text(encoding="utf-8")):
            url = urlsplit(link)
            if url.scheme:
                continue
            target = page.parent / unquote(url.path) if url.path else page
            if not target.is_file():
                raise SystemExit(f"Missing local link in {name} to {link}")
            if url.fragment:
                if unquote(url.fragment) not in headings(target):
                    raise SystemExit(f"Missing local heading in {name} for {link}")
                sections += 1
            links += 1
    print(f"PASS {len(pages)} guides, {len(resources)} example and support files and {links} local links ({sections} section links)")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, help="extracted src directory")
    parser.add_argument("--prepare", metavar="COMMIT", help="route omitted references during packaging")
    args = parser.parse_args()
    source = args.root.resolve()
    if args.prepare:
        prepare(source, args.prepare)
    check(source)
