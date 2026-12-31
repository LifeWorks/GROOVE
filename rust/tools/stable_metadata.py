"""Compare package identities and all locked dependencies with the previous release."""
import json
from pathlib import Path
import subprocess
import sys
import tomllib

import jsonschema

BASE = "73507500166696e304679645d0d423659c08984e"
VERSION = "1.0.0"


def toml(repo, rev, path):
    return tomllib.loads(subprocess.check_output(
        ["git", "-C", repo, "show", f"{rev}:{path}"], encoding="utf8"))


def main(repo, head, cff, schema):
    assert __debug__
    names = set()
    crates = ["rust", *(f"rust/{d}" for d in ("rayon", "mpi", "hybrid", "rsmpi", "studio", "python"))]
    for crate in crates:
        pkg = toml(repo, head, crate + "/Cargo.toml")["package"]
        assert pkg["version"] == VERSION, (crate, pkg)
        names.add(pkg["name"])
    assert len(names) == 7
    python = toml(repo, head, "rust/python/pyproject.toml")["project"]
    assert python["name"] == "groove-nerdss" and "version" in python["dynamic"]
    seen = set()
    for sub in ("", "rust/cuda/", *(c + "/" for c in crates[1:])):
        path = sub + "Cargo.lock"
        original = toml(repo, BASE, path)
        for pkg in original["package"]:
            if pkg["name"] in names:
                assert "source" not in pkg and pkg["version"] == "0.9.0"
                seen.add(pkg["name"])
                pkg["version"] = VERSION
        assert toml(repo, head, path) == original, path
    assert names == seen
    print("PASS seven release crates and eight lockfiles, identical third-party dependencies")
    citation = json.loads(Path(cff).read_bytes())
    spec = json.loads(Path(schema).read_bytes())
    assert spec["$id"] == "https://citation-file-format.github.io/1.2.0/schema.json"
    jsonschema.validate(citation, spec, format_checker=jsonschema.Draft7Validator.FORMAT_CHECKER)
    assert citation["license"] == python["license"] and citation["version"] == VERSION
    assert citation["repository-code"] == "https://github.com/LifeWorks/GROOVE"
    print("PASS CFF 1.2.0 metadata and matching version, license and repository")


if __name__ == "__main__":
    main(*sys.argv[1:])
