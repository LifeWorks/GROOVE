"""Read-only cross-check of a committed report and the local candidate inventory."""
import argparse
from collections import Counter
import csv
from decimal import Decimal
from functools import lru_cache
import hashlib
from io import StringIO
import json
from pathlib import Path
import posixpath
import re
import subprocess
from urllib.parse import unquote, urlsplit

PRODUCT = "9a1c17c726b7d7aeab192ebf62292dd839124ef9"
FREEZE = "1e44c412"
ROOT = "rust/reports/studio07"


def git(*args):
    return subprocess.check_output(["git", *args]).decode()


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def path(folder, link):
    return posixpath.normpath(posixpath.join(folder, unquote(link)))


def rows(text, **kwargs):
    return list(csv.DictReader(StringIO(text), delimiter="\t", **kwargs))


def indexed(entries, key):
    by_key = {entry[key]: entry for entry in entries}
    require(len(entries) == len(by_key), f"Duplicate {key}")
    return by_key


class Evidence:
    def __init__(self, rev):
        self.rev = git("rev-parse", "--verify", rev + "^{commit}").strip()
        self.files = set(git("ls-tree", "-r", "-t", "-z", "--name-only", self.rev).split("\0"))
        git("merge-base", "--is-ancestor", PRODUCT, self.rev)
        git("diff", "--exit-code", PRODUCT, self.rev, "--", "Cargo.toml", "Cargo.lock",
            "rust/Cargo.toml", "rust/src", "rust/studio", "rust/hybrid", "rust/rsmpi",
            "rust/rayon", "rust/mpi", "rust/python", "gui.py", "rust/tests",
            "rust/IONERDSS_FEATURE_MATRIX.tsv")
        print("PASS product and acceptance sources still match", PRODUCT)

    @lru_cache(maxsize=None)
    def get(self, name):
        require(name in self.files, "Missing file " + name)
        return git("show", self.rev + ":" + name)

    def table(self, name):
        return rows(self.get(ROOT + "/" + name + ".tsv"))

    def links(self):
        count = 0
        pages = []
        missing = []
        for page in sorted(self.files):
            if not page.endswith(".md"):
                continue
            if not (page.startswith((ROOT + "/", "docs/studio", "rust/NATIVE_")) or page in
                    {"README.md", "docs/README.md", "docs/platform-support.md", "rust/SHARED_WORKFLOW_API.md",
                     "rust/GUI_DEFAULT_DECISION.md", "rust/GUI_MIGRATION_ROADMAP.md", "rust/releases/v0.7.0.md"}):
                continue
            pages.append(page)
            for target in re.findall(r"\]\(([^)\s]+)\)", self.get(page)):
                address = urlsplit(target)
                if address.scheme:
                    continue
                count += 1
                resolved = path(posixpath.dirname(page), address.path) if address.path else page
                if resolved not in self.files:
                    missing.append((page, target))
                elif address.fragment:
                    titles = re.findall(r"^#{1,6} +(.+)$", self.get(resolved), re.M)
                    names = {re.sub("[^a-z0-9_ -]", "", head.lower()).replace(" ", "-") for head in titles}
                    if unquote(address.fragment) not in names:
                        missing.append((page, target))
        require(not missing, f"Broken paths or anchors {missing}")
        print("PASS", len(pages), "pages and", count, "local references including figures")

    def scope(self):
        current = "rust/NATIVE_STUDIO_FEATURE_MATRIX.tsv"
        old = rows(git("show", FREEZE + ":" + current))
        new = rows(self.get(current))
        frozen = list(old[0])[:20]
        require([[row[k] for k in frozen] for row in old] ==
                [[row[k] for k in frozen] for row in new], "Changed operation scope")
        need = [r for r in new if r["required"] == "yes"]
        require(len(need) == 29 and all(r["status"] == "verified" for r in need), "Operation checks")
        for item in need:
            for number in item["verification"].split():
                require(ROOT + "/jobs/" + number + ".log.txt" in self.files, item["id"] + " " + number)
            for source in item["revision"].split():
                git("merge-base", "--is-ancestor", source, PRODUCT)
        progress = "rust/NATIVE_STUDIO_REMAINING_WORK.md"
        weights = r"^\| (N\d+) \| (\d+) \| ([^|]+) \|"
        points = re.findall(weights, self.get(progress), re.M)
        require(points == re.findall(weights, git("show", FREEZE + ":" + progress), re.M)
                and sum(int(weight) for _, weight, _ in points) == 100, "Changed effort")
        print("PASS 29 native operations at unchanged scope and", len(points), "original weighted stages")

        reference = "rust/reports/studio06/delivery/contracts.tsv"
        known = indexed(rows(git("show", "v0.6.0:" + reference)), "id")
        contracts = indexed(self.table("delivery/contracts"), "id")
        require(contracts.keys() == known.keys() and len(known) == 44, "Workflow identity")
        for tag, row in contracts.items():
            for field in list(known[tag])[:8]:
                require(row[field] == known[tag][field], f"Changed {tag} {field}")
            require(row["candidate_revision"] == PRODUCT, tag)
            for link in row["evidence"].split():
                require(path(ROOT + "/delivery", link) in self.files, f"Missing {tag} {link}")
        require(sum(int(r["original_weight"]) for r in known.values()) == 173, "Workflow points")
        print("PASS 44 reference contracts and 173 original points including all referenced paths")

    def results(self):
        tests = self.table("delivery/serial-checks")
        require(all(t["378599"] in ("-", t["378845"]) for t in tests), "Test status change")
        require(Counter(t["378845"] for t in tests) == {"ok": 1115, "ignored": 63}, "Default outcomes")
        installed = self.table("delivery/cases")
        require(len(installed) == 12 and all(r["exit"] == "0" for r in installed), "Client checks")
        print("PASS 1,115 default successes, 63 opt-in cases, 12 installed client groups")
        statuses = {}
        exception_log = self.get(ROOT + "/exceptions.md")
        for rec in self.table("jobs"):
            num = rec["job"].split(".")[0]
            state = self.get(f"{ROOT}/jobs/{num}.pbs.txt")
            require("job_state = F" in state and "queue = " + rec["queue"] in state, num)
            code = int(re.search(r"Exit_status = (-?\d+)", state)[1])
            if code:
                require(num in exception_log, "Unexplained job " + num)
            if code != -3:
                require(f"{ROOT}/jobs/{num}.log.txt" in self.files, "No process record for " + num)
            require(num not in statuses, "Repeated job " + num)
            statuses[num] = code
        print("PASS PBS receipts in jobs.tsv including explained exceptions", dict(Counter(statuses.values())))
        ledger = indexed(rows(self.get("rust/ISSUE_RESOLUTION_AUDIT.tsv"), quoting=csv.QUOTE_NONE), "number")
        remaining = {n for n, row in ledger.items() if row["current_status"] == "OPEN"}
        require(remaining == {r["number"] for r in self.table("issues/open")}, "Open issue mismatch")
        resolved = self.table("issues/resolved")
        require(all(ledger[n]["blocks_delivery"] == "no" for n in remaining), "Delivery issue")
        require({int(r["number"]) for r in resolved} == set(range(686, 707)), "Issue IDs")
        for r in resolved:
            require(r["current_status"] == "CLOSED" and r["resolution_url"].startswith("https://github.com/")
                    and r.items() <= ledger[r["number"]].items(), r["number"])
        print("PASS", len(resolved), "closed branch issues and", len(remaining), "open historical issues")
        raw = self.table("performance/raw")
        summary = self.table("performance/summary")
        require(len(raw) == 180 and len(summary) == 45, "Timing record count")
        for item in summary:
            trials = indexed([r for r in raw if all(r[k] == item[k] for k in ("application", "name", "family"))], "trial")
            require(set(trials) == set("0123"), "Timing selection")
            lo, median, hi = sorted(Decimal(trials[i]["time_ns"]) for i in "123")
            for ns, field in [(lo, "min_ms"), (median, "median_ms"), (hi, "max_ms")]:
                require(Decimal(item[field]) * 1000000 == ns, "Summary discrepancy " + item["name"])
        print("PASS 180 existing timing records and every measured median and range")

    def delivery(self, folder):
        inventory = indexed(self.table("handoff/inventory"), "file")
        descriptions = indexed(self.table("handoff/requirements"), "file")
        sums = self.get(ROOT + "/handoff/SHA256SUMS")
        require((folder / "SHA256SUMS").read_text() == sums, "Manifest changed")
        require(set(p.name for p in folder.iterdir()) == set(inventory) | {"SHA256SUMS"}, "Staged files")
        require(inventory.keys() == descriptions.keys(), "Per-artifact information")
        for key, r in inventory.items():
            require(r["revision"] == PRODUCT and descriptions[key]["version"] == "0.7.0", key)
            require(f"{r['sha256']}  {key}" in sums.splitlines(), key)
            require((folder / key).stat().st_size == int(r["bytes"]), key)
            sha = hashlib.sha256()
            with (folder / key).open("rb") as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b""):
                    sha.update(block)
            require(sha.hexdigest() == r["sha256"], "Changed staged file " + key)
        print("PASS byte counts, sources, requirements and digests for", len(inventory), "private files")
        print(hashlib.sha256(sums.encode()).hexdigest(), " SHA256SUMS")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision")
    parser.add_argument("package_dir", type=Path, nargs="?")
    args = parser.parse_args()
    evidence = Evidence(args.revision)
    evidence.scope()
    evidence.results()
    evidence.links()
    if args.package_dir:
        evidence.delivery(args.package_dir)
