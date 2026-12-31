"""Reconcile the candidate with immutable 0.9 test IDs, workflow definitions and PBS output."""
import csv
from collections import Counter
from decimal import Decimal
import gzip
import hashlib
import io
import json
from pathlib import Path
import posixpath
import re
import shutil
import subprocess
import sys

OLD = "73507500166696e304679645d0d423659c08984e"
BUILD = "1820bcf9a368aedaa2b65562fa4afd32ddc14c53"
OLD_FILES = "rust/reports/studio09/delivery/"
OUT = Path(sys.argv[1])
DEST = OUT / "delivery"
DESKTOP = OUT / "platforms/linux-x86_64"
JOB = Path("target/pbs")
LEDGER = Path("rust/reports/stable10/jobs/index.tsv")


def git(*args):
    return subprocess.check_output(["git", *args])


def original(path, ref=OLD):
    data = git("show", ref + ":" + path).decode()
    return list(csv.DictReader(io.StringIO(data), delimiter="\t"))


def save(path, header, data):
    with path.open("x", newline="", encoding="utf-8") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(header)
        writer.writerows(data)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def evidence():
    required = set("desktop wheel serial ompi4 ompi5 parallel regression issue_review "
                   "collect accept study continuity installed".split())
    selected = {}
    with LEDGER.open() as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            key = row["stage"]
            if row["revision"] != BUILD or key not in required or row["exit"] != "0":
                continue
            assert key not in selected, ("multiple accepted jobs", key)
            job = row["job"]
            name = job.split(".")[0]
            root = JOB / job
            receipt = LEDGER.parent / (name + ".receipt.txt")
            assert re.search(r"^\s*Exit_status = 0$", receipt.read_text(), re.M)
            assert f"Job Id: {job}" in receipt.read_text()
            for log in (root / "job.log", LEDGER.parent / (name + ".log.txt")):
                text = log.read_text()
                assert text.rstrip().endswith("exit=0") and BUILD in text, log
            selected[key] = root
    assert set(selected) == required, required - set(selected)
    return selected


def test_identities(folder):
    old = original(OLD_FILES + "serial-checks.tsv")
    prior = {(t["target"], t["test"]): t["379521"] for t in old}
    assert len(prior) == len(old) and Counter(prior.values()) == {"ok":1129, "ignored":63}
    actual = {}
    suite = Counter()
    target = None
    summaries = 0
    # Preserve both attempts separately. Accept the original seven complete suites
    # and require the whole interrupted command_ux target on the repaired fixture.
    initial = (folder / "initial.log").read_bytes()
    assert initial == (JOB / "381774.bcm11/tests.log").read_bytes()
    prefix, interrupted = initial.decode().split("     Running tests/command_ux.rs (")
    assert prefix.count("test result: ok.") == 7
    bad, = re.findall(r"^test (\S+) \.\.\. FAILED$", interrupted, re.M)
    assert bad == "installed_studio_prefers_native_and_retains_python_routes"
    assert "ExecutableFileBusy" in interrupted and "4 passed; 1 failed" in interrupted
    assert (folder / "route.log").read_bytes() == (JOB / "381811.bcm11/route.log").read_bytes()
    stages = [prefix] + [(folder / name).read_text() for name in ("route.log","unstarted.log","doc.log")]
    assert [s.count("test result: ok.") for s in stages] == [7, 1, 23, 1]
    original_cases = {("tests/command_ux.rs", t):state for t,state in
                      re.findall(r"^test (\S+) \.\.\. (ok|FAILED)$", interrupted, re.M)}
    assert len(original_cases) == 5
    for line in "\n".join(stages).splitlines():
        unit = re.match(r"\s*Running (?:unittests )?(\S+) \(", line)
        if unit or line.strip().startswith("Doc-tests "):
            assert target is None, ("missing suite summary", target)
            target = unit[1] if unit else line.strip()
        elif line.startswith("test result:"):
            summary = re.fullmatch(
                r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; "
                r"0 measured; 0 filtered out; finished in .+", line)
            assert target and summary, line
            assert (suite["ok"], suite["ignored"]) == tuple(map(int, summary.groups())), target
            summaries += 1
            target = None
            suite.clear()
        elif line.startswith("test "):
            case = re.fullmatch(r"test (.+?) \.\.\. (ok|ignored)(?:, .*)?", line)
            assert target and case, line
            key = target, case[1]
            assert key not in actual, key
            actual[key] = case[2]
            suite[case[2]] += 1
            if summaries < 7:
                original_cases[key] = case[2]
    assert target is None and summaries == 32
    assert all(actual.get(k) == value for k,value in prior.items())
    case = "built_in_example_is_the_original_portable_project_in_a_fresh_directory"
    found = git("grep", "-l", "-F", f"fn {case}()", BUILD, "--", "rust/tests/*.rs").decode().splitlines()
    assert found == [BUILD + ":rust/tests/workflow.rs"], found
    extra = (found[0].split(":rust/", 1)[1], case)
    additions = actual.keys() - prior.keys()
    assert additions == {extra} and actual[extra] == "ok", sorted(additions)
    print("PASS #732 exact first-project test identity", *extra)
    assert original_cases.keys() <= actual.keys()
    assert all(actual[k] == v or v == "FAILED" and actual[k] == "ok"
               for k,v in original_cases.items())
    save(DEST / "serial-checks.tsv", ["target", "test", "379521", "381774", "381811", folder.stem, "accepted"],
         [(*k, prior.get(k, "-"), original_cases.get(k,"-"),
           actual[k] if k[0] == "tests/command_ux.rs" else "-",
           actual[k] if k not in original_cases else "-", actual[k]) for k in sorted(actual)])
    print("PASS 32 suite totals, prior test identities and new example", dict(Counter(actual.values())))


def reconcile(roots):
    """Bind the exact frozen definitions to successful statements from the installed jobs."""
    prior = original(OLD_FILES + "contracts.tsv")
    reference = {r["id"]:r for r in original("rust/IONERDSS_FEATURE_MATRIX.tsv", BUILD)
                 if r["required"] == "yes"}
    sources = {r["id"]:r for r in original("rust/STUDIO_DEPENDENCY_MATRIX.tsv", BUILD)}
    assert len(prior) == len(reference) == 44 and {r["id"] for r in prior} == reference.keys()
    assert sum(int(r["weight"]) for r in reference.values()) == 173
    changes = set(git("diff", "--name-only", OLD, BUILD).decode().splitlines())
    roles = dict(zip("379516 379536 379537 379522 379521 379528 379517 379518 379520".split(),
                     "desktop accept study serial regression wheel ompi5 ompi4 parallel".split()))
    matches = {role: (path / "job.log").read_text().splitlines() for role,path in roots.items()}
    held = {"X07", "P06", "P07"}
    for row in prior:
        key = row["id"]
        for left, right in [("original_weight", "weight"), ("original_acceptance","acceptance"),
                            ("original_revision","revision"), ("original_class","classification")]:
            assert row[left] == reference[key][right], key
        changed = [p for p in sources[key]["files"].split() if posixpath.normpath("rust/" + p) in changes]
        row.update(changed_listed_files=" ".join(changed) or "-", candidate_revision=BUILD)
        if key in held:
            assert not changed and row["supporting_jobs"] == "-", (key,changed)
            row["evidence"] = "../../studio09/delivery/contracts.tsv"
            continue
        roles_used = [roles[i] for i in row["supporting_jobs"].split()]
        if key.startswith("A") and "desktop" not in roles_used:
            roles_used.insert(0,"desktop")
        anchor = {"A07":"PASS seed 123, Qt and direct 0.9.0/1.0.0 solvers, native resume and three joined histories",
                  "P04":"PASS isolated 0.9.0 to 1.0.0 upgrade, data, model and migration",
                  "P08":"PASS 39 guides, 25 example and support files"}.get(key, row["basis"][:42])
        hit = next((line for line in matches[roles_used[-1]] if line.startswith(anchor)), None)
        assert hit and hit.startswith("PASS "), (key, anchor)
        numbers = [roots[name].stem for name in roles_used]
        if "regression" in roles_used:
            numbers.insert(numbers.index(roots["regression"].stem), "381774 381811")
        row.update(supporting_jobs=" ".join(numbers), evidence=f"../jobs/{numbers[-1]}.log.txt", basis=hit)
    save(DEST / "contracts.tsv", prior[0].keys(), [r.values() for r in prior])
    print("PASS unchanged 44 required contracts, 173 points, 41 supplemental installed checks, 3 retained")
    print("Affected listed sources", [(r["id"], r["changed_listed_files"]) for r in prior
                                      if r["changed_listed_files"] != "-"])


def wheel(root):
    DESKTOP.mkdir(parents=True)
    shutil.copy2(root / "artifacts/SHA256SUMS", DESKTOP)
    package, = (root / "artifacts").glob("*.whl")
    checksum = sha(package)
    assert f"{checksum}  {package.name}" in (DESKTOP / "SHA256SUMS").read_text().splitlines()
    shutil.copy2(root / "installed-interpreters.tsv", DESKTOP)
    with (DESKTOP / "installed-interpreters.tsv").open() as stream:
        tests = list(csv.DictReader(stream, delimiter="\t"))
    versions = set()
    for row in tests:
        stem = "python-" + row["interpreter"]
        result = json.loads((root / (stem + ".log")).read_text().splitlines()[-1])
        assert row["exit"] == "0" and result["passed"] and result["host"] == "linux-x86_64"
        assert result["wheel"] == package.name and result["sha256"] == checksum
        versions.add(result["interpreter"])
        (DESKTOP / (stem + ".json")).write_text(json.dumps(result, indent=2) + "\n")
    assert len(tests) == 5 and versions == {"3.10.4","3.11.13","3.12.8","3.13.0","3.14.6"}
    print("PASS same Linux wheel installed offline on", sorted(versions))


def continuity(root):
    prior = JOB / "381606.bcm11"
    checks = []
    for kind, names in (("restart", [prior/"full/restart.rsdat", root/"full/restart.rsdat",
                                     root/"resumed/restart.rsdat"]),
                        ("series", [prior/"full/copy_numbers_time.dat",root/"full/copy_numbers_time.dat",
                                    root/"joined.csv"]),
                        ("parent", [prior/"prefix/restart.rsdat", root/"original.rsdat"])):
        assert len({sha(p) for p in names}) == 1
        checks.extend((kind,str(p.relative_to(JOB)),p.stat().st_size,sha(p)) for p in names)
    save(DEST / "continuity.tsv", ["comparison","job_path","bytes","sha256"], checks)
    saved = DEST / "long-counts.csv.gz"
    data = (root / "joined.csv").read_bytes()
    saved.write_bytes(gzip.compress(data, mtime=0))
    assert gzip.decompress(saved.read_bytes()) == data
    with gzip.open(saved, "rt") as stream:
        table = csv.reader(stream)
        assert next(table) == ["Time (s)", "A(ser~U)", "A(ser~P)"]
        series = list(table)
    assert len(series) == 40001 and series[0] == ["0","108","0"] and series[-1] == ["2","45","63"]
    assert all(int(a)+int(b)==108 for _,a,b in series)
    print("PASS previous full, new full and upgrade, immutable parent and 40001 conserved samples")


def retain(target, source):
    file = DEST / target
    file.parent.mkdir(parents=True, exist_ok=True)
    assert not file.exists()
    shutil.copyfile(source, file)
    assert source.read_bytes() == file.read_bytes()
    return file


def fileset(root):
    return {f.relative_to(root): sha(f) for f in root.rglob("*") if f.is_file()}


def desktop(folder):
    root = folder / "installed"
    required = {
        "example": "installed-welcome installed-editor installed-check",
        "geometry": "template rotated draft-geometry small-template",
        "interaction": "editor running completed cancelled replicas ensemble joined-chart exported",
        "upgrade": "previous-restart previous-joined",
        "trajectory": "inspector large-seek",
        "launch": "checked-draft save-snapshot restore-snapshot restored-geometry snapshot-run snapshot-result snapshot-frame",
        "first": "welcome new-project existing checked preview analysis export",
    }
    captures = []
    for case, labels in required.items():
        for label in labels.split():
            source = root / case / "screens" / (label + ".png")
            copy = retain(Path("screens") / case / source.name, source)
            assert copy.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
            captures.append([copy.relative_to(DEST), source.relative_to(folder), sha(copy)])
    assert len(captures) == 33
    save(DEST/"captures.tsv", ["file", folder.name, "sha256"], captures)
    print("PASS 33 installed desktop captures including the seven first-project states")

    launch = root / "launch"
    restored = launch / "new machine β/model-restored"
    run = restored / "runs-001/1"
    for name, source in {
        "model.groove.json": launch / "example/model.groove.json",
        "prepare.log.txt": launch / "prepare.log",
        "restore.log.txt": launch / "restore.log",
        "snapshot.sha256": launch / "snapshot.sha256",
        "copy_numbers_time.csv": run / "DATA/copy_numbers_time.dat",
        "run.json": run / "run.json",
        "restart.sha256": root / "upgrade/restart.sha256",
        "graphics.txt": root / "graphics.txt",
        "display.txt": root / "display.txt",
        "no-display.txt": root / "no-display.txt",
        "interaction.log.txt": root / "interaction/interaction.log",
        "upgrade.log.txt": root / "upgrade/interaction.log",
    }.items():
        retain(name, source)
    record = json.loads((DEST / "run.json").read_bytes())
    assert record["seed"] == record["effective_seed"] == 123
    assert record["status"] == "completed" and record["exit"] == 0 and record["groove_version"] == "1.0.0"
    hashes = (DEST / "snapshot.sha256").read_text().splitlines()
    wanted = {Path(name): digest for digest, name in (line.split(None, 1) for line in hashes)}
    assert len(wanted) == len(hashes) == 23 and Path("restart.rsdat") in wanted
    assert fileset(run/"DATA") == fileset(launch/"reference-run") == wanted
    for line in (DEST / "restart.sha256").read_text().splitlines():
        expected, name = line.split(None, 1)
        assert sha(root / "upgrade" / name) == expected
    upgraded = (DEST / "restart.sha256").read_text().splitlines()
    assert len(upgraded) == 3 and len({v.split()[0] for v in upgraded}) == 1
    print("PASS 23 files from restored model and three independent upgrade checkpoints")
    return root


def counts(path, n):
    with path.open(newline="") as stream:
        reader = csv.reader(stream)
        assert next(reader) == ["Time (s)", "A(c)", "A(q)", "A(c!1).A(q!1)"]
        rows = [(Decimal(t), int(c), int(q), int(pair)) for t,c,q,pair in reader]
    assert len(rows) == n
    for i, (time,c,q,pair) in enumerate(rows):
        assert time == i*Decimal("3e-7") and c == q and c+pair == 3 and min(c,pair) >= 0
    return rows


def installed(roots, desktop):
    integration = roots["accept"]
    matrix = retain("cases.tsv", integration / "cases.tsv")
    with matrix.open() as stream:
        cases = list(csv.DictReader(stream, delimiter="\t"))
    assert {r["case"] for r in cases} == set(
        "pyapi pyanalysis pymodel pyobjects pybatch pystop pynumerical pymedia desktop-tk desktop-qt ovito pymol".split()
    ) and len(cases) == 12 and all(r["exit"] == "0" for r in cases)
    primary = integration / "independent/models"
    model = retain("cli.json", primary / "cli.json")
    bindings = retain("python.json", primary / "python.json")
    assert model.read_bytes() == bindings.read_bytes()
    base = json.loads(model.read_bytes())
    assert base == json.loads(git("show", BUILD + ":rust/src/workflow/example.json"))
    assert base["format"] == "groove-model/1" and base["optimized"] is False
    assert set(base["files"]) == {"A.mol", "model.inp", "coords.txt"}
    first = desktop / "first"
    work = first / "workspace"
    assert (first / "existing/model.inp").read_bytes() == b"Keep this file\n"
    assert len(list((first / "existing").iterdir())) == 1
    for name, source in base["files"].items():
        original = git("show", BUILD + ":rust/tests/fixtures/sites/replay/" + name)
        assert source.encode() == original
        for directory in (desktop/"launch/example", work, first/"cli"):
            assert (directory / name).read_bytes() == original
        if name == "model.inp":
            assert source.count("nItr = 5") == 1
            base["files"][name] = source.replace("nItr = 5", "nItr = 7")
        assert (desktop/"launch/new machine β/model-restored"/name).read_bytes() == base["files"][name].encode()
    assert base == json.loads((DEST/"model.groove.json").read_bytes())
    print("PASS 12 installation cases, CLI and wheel records, original files and exact single parameter edit")

    run = work / "runs-001/1"
    experiment = fileset(run / "DATA")
    assert len(experiment) == 20 and experiment == fileset(first / "reference")
    save(DEST / "first.tsv", ["file", "studio_and_cli_sha256"], sorted(experiment.items()))
    for name in ("counts.csv","counts.png","counts.svg","provenance.json"):
        retain("first/" + name, work / "export-001" / name)
    retain("first/run.json", run / "run.json")
    retain("first/actions.log.txt", first / "first.log")
    retain("first/copy_numbers_time.csv", run / "DATA/copy_numbers_time.dat")
    report = json.loads((DEST / "first/run.json").read_bytes())
    trace = json.loads((DEST / "first/provenance.json").read_bytes())
    assert report["status"] == "completed" and report["effective_seed"] == 123 and report["exit"] == 0
    assert report["groove_version"] == trace["groove_version"] == "1.0.0"
    assert trace["rows"] == 5 and trace["data_axis"] == "Time (s)" and trace["horizontal"] == "Time (µs)"
    assert trace["horizontal_scale"] == 10**6 and trace["csv_columns"] == ["A(c)"]
    step5 = counts(DEST/"first/copy_numbers_time.csv",5)
    assert [r[1] for r in step5] == [3,2,3,2,3]
    counts(DEST/"copy_numbers_time.csv",7)
    target = roots["installed"] / "candidate"
    assert counts(target/"counts.csv", 5) == step5
    details = json.loads((target/"doctor.json").read_bytes())
    assert details["version"] == "1.0.0" and details["package_revision"] == BUILD and details["serial"]
    summary = json.loads((first/"summary.json").read_bytes())
    assert summary == json.loads((target/"interfaces.json").read_bytes())["summary"]
    retain("first/summary.json", first/"summary.json")
    for file in [DEST/"first/counts.csv"] + [roots["installed"]/shell/"counts.csv" for shell in ("bash","fish")]:
        with file.open() as stream:
            reader = csv.reader(stream)
            assert next(reader) == ["Time (s)", "A(c)"]
            assert [(Decimal(t),int(c)) for t,c in reader] == [r[:2] for r in step5]
    print("PASS five timestamps and site counts in both guides, GUI, CLI and export, 20 file identities")


def main():
    assert __debug__
    roots = evidence()
    DEST.mkdir()
    test_identities(roots["regression"])
    reconcile(roots)
    wheel(roots["wheel"])
    continuity(roots["continuity"])
    installed(roots, desktop(roots["desktop"]))
    retain("linux-SHA256SUMS", roots["collect"] / "packages/SHA256SUMS")
    retain("linux-artifacts.tsv", roots["collect"] / "artifacts.tsv")
    print("PASS installed release evidence", BUILD)


if __name__ == "__main__":
    main()
