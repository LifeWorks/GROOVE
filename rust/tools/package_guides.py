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
DESKTOP_PAGES = ("docs/studio.md", "docs/studio-tutorial.md", "docs/studio-projects.md",
                 "docs/studio-model-editor.md", "docs/studio-simulation.md",
                 "docs/studio-restart.md", "docs/studio-installation.md",
                 "docs/studio-analysis.md", "docs/studio-results.md", "docs/studio-plotting.md",
                 "docs/studio-export.md", "docs/studio-keyboard-shortcuts.md")
WORKFLOW_PAGES = DESKTOP_PAGES + (
    "docs/analysis.md", "docs/cli-reference.md", "docs/cli-migration.md", "docs/modeling.md",
    "docs/reproducibility.md", "docs/visualization.md", "docs/python-api.md",
    "docs/python-installation.md", "docs/migrating-from-ionerdss.md",
    "rust/PYTHON_BINDINGS.md", "rust/IONERDSS.md", "rust/DEPENDENCY_STRATEGY.md",
    "rust/releases/v0.7.0.md", "docs/platform-support.md", "docs/migration-tool.md",
    "docs/troubleshooting.md", "docs/migration-examples/README.md",
)
WORKFLOW_FILES = (
    "docs/examples/workflow.sh", "docs/examples/batch.pbs", "docs/examples/replay.py",
    "docs/examples/analysis.ipynb", "rust/python/install.py", "rust/python/build-wheel.sh",
    "rust/tests/fixtures/sites/replay/model.inp", "rust/tests/fixtures/sites/replay/A.mol",
    "rust/tests/fixtures/sites/replay/coords.txt", "rust/reports/io05/visuals/xyz-last.png",
    "docs/migration-examples/read_counts.py", "docs/migration-examples/counts.ipynb",
    "docs/migration-examples/requirements.txt", "rust/IONERDSS_API_MAPPING.tsv",
    "rust/reports/studio06/native/view.png", "rust/reports/studio06/native/counts.csv",
    "rust/reports/studio06/native/counts.svg",
    "rust/reports/io05/environment/SHA256SUMS", "rust/reports/io05/visuals/codec.sha256",
)
WORKFLOW_INPUTS = ("rust/tests/fixtures/io05",)


def pages_and_files(root):
    if (root / "docs/cli-reference.md").is_file():
        return PAGES + WORKFLOW_PAGES, TEMPLATES + WORKFLOW_FILES
    return PAGES, TEMPLATES


# These guides use inline Markdown links with plain paths, no optional titles.
LINK = re.compile(r"\]\(([^)\s]+)\)")


def prepare(root, rev, desktop=False):
    """Keep the guides usable offline. Point omitted material to the exact source tree."""
    tree = subprocess.check_output(["git", "ls-tree", "-r", "-t", "--name-only", rev],
                                   text=True).splitlines()
    tracked = set(tree)
    remote = "https://github.com/LifeWorks/GROOVE"
    if desktop:
        pages = DESKTOP_PAGES + ("rust/releases/v0.7.0.md",)
        # Include the exact referenced evidence locally, without adding images
        # or a dependency on an interpreter to the lightweight solver archive.
        def extract(files):
            payload = subprocess.check_output(["git", "archive", "--format=tar", rev, *sorted(files)])
            subprocess.run(["tar", "-xf", "-", "-C", root], input=payload, check=True)
        extract(pages)
        media = set()
        for filename in pages:
            for link in LINK.findall((root / filename).read_text(encoding="utf-8")):
                if link.startswith("../rust/reports/studio07/"):
                    media.add(link[3:])
        extract(media)
    elif "rust/python/install.py" in tracked:
        # Keep the original package layout. All package builders call this helper.
        files = WORKFLOW_PAGES + WORKFLOW_FILES + WORKFLOW_INPUTS
        payload = subprocess.check_output(["git", "archive", "--format=tar", rev, *files])
        subprocess.run(["tar", "-xf", "-", "-C", root], input=payload, check=True)
    if not desktop:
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
            kind = "tree" if target.is_dir() or url.path.endswith("/") else "blob"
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


def check_versions(root, pages, desktop=False):
    """Reject stale installation targets even if the GitHub URL still works."""
    if desktop:
        description = (root / "BUILD.txt").read_text(encoding="utf-8")
        version = re.search(r'^GROOVE Studio ([0-9.]+)
    tag = "v" + version
    targets = (
        (r"github\.com/LifeWorks/GROOVE/releases/(?:tag|download)/([^/\s)#?]+)", tag),
        (r"Apps/GROOVE/(v\d+\.\d+\.\d+)", tag),
        (r"groove_nerdss-(\d+\.\d+\.\d+)-", version),
    )
    for name in pages:
        page = root / name
        if not page.is_file():
            continue  # The inventory check below reports missing files.
        body = page.read_text(encoding="utf-8")
        for pattern, desired in targets:
            for found in re.findall(pattern, body, flags=re.I):
                if found != desired:
                    raise SystemExit(f"Stale release target in {name}, got {found}, expected {desired}")
        if re.search(r"github\.com/LifeWorks/GROOVE/releases/latest\b", body, re.I):
            raise SystemExit(f"Floating release target in {name}, expected {tag}")
        if re.search(r"\bgroove-(?:python-|parallel-)?[0-9a-f]{12}-?(?:x86_64|\.)", body):
            raise SystemExit(f"Hardcoded archive revision in {name}, select it from SHA256SUMS")
        if name == "README.md" and f"rust/releases/{tag}.md" not in body:
            raise SystemExit(f"Missing current release notes in {name}, expected {tag}")
    print(f"PASS {tag} release targets and installation prefixes")


def check(root, desktop=False):
    if desktop:
        pages = DESKTOP_PAGES + ("rust/releases/v0.7.0.md",)
        resources = ("examples/replay/model.inp", "examples/replay/A.mol", "examples/replay/coords.txt")
    else:
        pages, resources = pages_and_files(root)
    check_versions(root, pages, desktop)
    for name in pages + resources:
        if not (root / name).is_file():
            raise SystemExit(f"Missing packaged guide or template {name}")
    links = sections = 0
    if not desktop and pages != PAGES:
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
    parser.add_argument("--desktop", action="store_true", help="package the illustrated offline native guides")
    args = parser.parse_args()
    source = args.root.resolve()
    if args.prepare:
        prepare(source, args.prepare, args.desktop)
    check(source, args.desktop)
, description, re.MULTILINE)
    else:
        manifest = (root / "rust/Cargo.toml").read_text(encoding="utf-8")
        version = re.search(r'^version\s*=\s*"([^"]+)"', manifest, re.MULTILINE)
    if version is None:
        raise SystemExit("Missing declared GROOVE package version")
    version = version[1]
    tag = "v" + version
    targets = (
        (r"github\.com/LifeWorks/GROOVE/releases/(?:tag|download)/([^/\s)#?]+)", tag),
        (r"Apps/GROOVE/(v\d+\.\d+\.\d+)", tag),
        (r"groove_nerdss-(\d+\.\d+\.\d+)-", version),
    )
    for name in pages:
        page = root / name
        if not page.is_file():
            continue  # The inventory check below reports missing files.
        body = page.read_text(encoding="utf-8")
        for pattern, desired in targets:
            for found in re.findall(pattern, body, flags=re.I):
                if found != desired:
                    raise SystemExit(f"Stale release target in {name}, got {found}, expected {desired}")
        if re.search(r"github\.com/LifeWorks/GROOVE/releases/latest\b", body, re.I):
            raise SystemExit(f"Floating release target in {name}, expected {tag}")
        if re.search(r"\bgroove-(?:python-|parallel-)?[0-9a-f]{12}-?(?:x86_64|\.)", body):
            raise SystemExit(f"Hardcoded archive revision in {name}, select it from SHA256SUMS")
        if name == "README.md" and f"rust/releases/{tag}.md" not in body:
            raise SystemExit(f"Missing current release notes in {name}, expected {tag}")
    print(f"PASS {tag} release targets and installation prefixes")


def check(root):
    pages, resources = pages_and_files(root)
    check_versions(root, pages)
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
