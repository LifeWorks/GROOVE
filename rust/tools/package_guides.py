"""Prepare the five user-facing Markdown pages and check them after extraction."""

from argparse import ArgumentParser
from functools import lru_cache
from pathlib import Path
import re
import subprocess
from urllib.parse import unquote, urlsplit


PAGES = ("README.md", "docs/README.md", "docs/getting-started.md",
         "docs/kodiak.md", "docs/studies.md")
TEMPLATES = ("docs/examples/kodiak.pbs", "docs/examples/study.pbs")
# These guides use inline Markdown links with plain paths, no optional titles.
LINK = re.compile(r"\]\(([^)\s]+)\)")


def prepare(root, rev):
    """Keep the guides usable offline. Point omitted material to the exact source tree."""
    tree = subprocess.check_output(["git", "ls-tree", "-r", "-t", "--name-only", rev],
                                   text=True).splitlines()
    tracked = set(tree)
    remote = "https://github.com/LifeWorks/GROOVE"
    for filename in PAGES:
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
    for name in PAGES + TEMPLATES:
        if not (root / name).is_file():
            raise SystemExit(f"Missing packaged guide or template {name}")
    links = sections = 0
    for name in PAGES:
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
    print(f"PASS {len(PAGES)} guides, {len(TEMPLATES)} PBS templates and {links} local links ({sections} section links)")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, help="extracted src directory")
    parser.add_argument("--prepare", metavar="COMMIT", help="route omitted references during packaging")
    args = parser.parse_args()
    source = args.root.resolve()
    if args.prepare:
        prepare(source, args.prepare)
    check(source)
