"""Verify input controls and a mixed old/new payload round trip on PBS."""
import json
from pathlib import Path
import shutil
import sys
import tempfile
from zipfile import ZipFile

from round_review import archive, baseline, ledger, original, pack, reports, review
import round_profiles


def profiles(campaign, tmp):
    config = json.loads((campaign.folder/"config.json").read_text())
    if not config.get("profiles"):
        return
    (tmp/"config.json").write_text(json.dumps(config))
    receipts, tables = [], []
    references = campaign.references()
    sources = {(r["test"], r["file"]): reports / r["source"]
               for r in review.table(campaign.folder/"references.tsv")}
    for kind, test in config["profiles"].items():
        job = "335607" if kind == "rigid" else "335738"
        source, = {sources[test, name].parent for name in round_profiles.profiles[kind]}
        assert all(sources[test, name] == source/name for name in round_profiles.profiles[kind])
        output = tmp/(job+".bcm11")
        output.mkdir()
        receipts.append([job, test, "F", "0"])
        for name, skip in round_profiles.profiles[kind].items():
            data = (source/name).read_bytes()
            assert references[test, name] == (review.normalize(data, skip), skip)
            tables.append([job, test, name, review.digest(data)])
            (output/name).write_bytes(data)
        if kind == "rigid":
            for file in source.glob("*.txt"):
                shutil.copyfile(file, output/file.stem)
    (tmp/"receipts.tsv").write_bytes(review.tsv("job test state exit", receipts))
    (tmp/"tables.tsv").write_bytes(review.tsv("job test file sha256", tables))
    round_profiles.verify(tmp, review, tmp)
    round_profiles.verify(tmp, review)
    for kind, test in config["profiles"].items():
        file = tmp/kind/("traffic.tsv" if kind == "balance" else "steps.tsv")
        raw = file.read_bytes()
        file.write_bytes(raw+b"\n")
        try:
            round_profiles.verify(tmp, review)
        except AssertionError as error:
            assert error.args[0][1] == file.name
        else:
            raise AssertionError("different raw profile accepted")
        file.write_bytes(raw)


def prior_launches(tmp):
    target = tmp / "campaign"
    (target / "scheduling").mkdir(parents=True)
    assert review.prior_launches(target, tmp) == []
    prior = target / "scheduling/prior.tsv"
    prior.write_bytes(review.tsv("stage job", [["9aa", 100]]))
    source = tmp / "9aa/attempts"
    source.mkdir(parents=True)
    (source / "queue.tsv").write_bytes(review.tsv("job test queue script",
        [[100, "fixture", "maggard", "rust/pbs/domain_assemblies.pbs"]]))
    for issue, state, code, queue, valid in (
        (246, "F", 1, "maggard", True),
        (247, "F", 1, "maggard", False),
        (246, "F", 0, "maggard", False),
        (246, "R", 1, "maggard", False),
        (246, "F", 1, "craven", False),
    ):
        (source / "issues.tsv").write_bytes(review.tsv("job issue", [[100, issue]]))
        (source / "receipts.tsv").write_bytes(review.tsv("job test state queue exit",
            [[100, "fixture", state, queue, code]]))
        try:
            failed = review.prior_launches(target, tmp)
        except AssertionError:
            assert not valid
        else:
            assert valid and failed == [(100, "maggard", "rust/pbs/domain_assemblies.pbs")]
    print("Checked prior launch receipts and rejected unrelated interruptions")


def aligned_output_correction(tmp):
    folder = tmp / "output"
    source = folder / "attempts"
    source.mkdir(parents=True)
    shared, model = "domain_output_sparse", "domain_output_flat"
    rev = "a"*40
    script = "rust/pbs/domain_output.pbs"
    args = "REVISION=@candidate,EVENT_LOG=1,SNAPSHOTS=1,SPARSE=1"
    rows = [[shared, script, args], [model, script, args+",POINTS=flat"]]
    plan = review.tsv("test script variables", rows)
    (folder/"plan.tsv").write_bytes(plan)
    campaign = review.Round(folder, rev, plan.decode, None)
    (source/"issues.tsv").write_bytes(review.tsv("job issue", [[1, 566]]))
    fix = [model, 1, 566, "b"*40, "c"*64, "d"*64]
    (folder/"driver_corrections.tsv").write_bytes(review.tsv(
        "test original issue driver sha256 python_sha256", [fix]))
    for witness, flags, valid in (
        (shared, args, True), (model, args, False),
        (shared, args.replace("SPARSE=1", "SPARSE=0"), False),
        (shared, args.replace("@candidate", "d"*40), False),
    ):
        attempt = [1, witness, flags.replace("@candidate", rev)]
        (source/"queue.tsv").write_bytes(review.tsv("job test variables", [attempt]))
        try:
            correction = campaign.corrections()
        except AssertionError:
            assert not valid
        else:
            assert valid and correction[model]["original"] == "1"
    print("Checked shared output check against its exact failed driver, model and flags")


def free_counts_correction(tmp):
    folder = tmp / "counts"
    source = folder / "attempts"
    source.mkdir(parents=True)
    name, rev = "9sr_witness", "a"*40
    script = "rust/pbs/point_free_counts.pbs"
    args = "REVISION=@candidate,DRIVER=@candidate"
    (source/"issues.tsv").write_bytes(review.tsv("job issue", [[1, 570]]))
    for test, driver, flags, digest, valid in (
        (name, script, args, "d"*64, True),
        ("9ry_shared", script, args, "d"*64, False),
        (name, "rust/pbs/point_mixed_exchange.pbs", args, "d"*64, False),
        (name, script, args.replace("DRIVER=@candidate", "DRIVER="+"b"*40), "d"*64, False),
        (name, script, args, "-", False),
    ):
        plan = review.tsv("test script variables", [[test, driver, args]])
        (folder/"plan.tsv").write_bytes(plan)
        campaign = review.Round(folder, rev, plan.decode, None)
        fix = [test, 1, 570, "b"*40, "c"*64, digest]
        (folder/"driver_corrections.tsv").write_bytes(review.tsv(
            "test original issue driver sha256 python_sha256", [fix]))
        attempt = [1, test, flags.replace("@candidate", rev)]
        (source/"queue.tsv").write_bytes(review.tsv("job test variables", [attempt]))
        try:
            correction = campaign.corrections()
        except AssertionError:
            assert not valid
        else:
            assert valid and correction[name]["original"] == "1"
    print("Checked the shared-label witness correction and rejected unrelated changes")


def trace_correction(tmp):
    folder = tmp / "trace"
    source = folder / "attempts"
    source.mkdir(parents=True)
    name = "9ko_review_trace"
    rev = "a"*40
    campaign = review.Round(folder, rev, None, None)
    (source / "issues.tsv").write_bytes(review.tsv("job issue", [[1, 383], [2, 383]]))
    fields = "test original issue driver sha256 python_sha256"
    correction = [name, "1,2", 383, "b"*40, "c"*64, "d"*64]
    path = folder / "driver_corrections.tsv"
    args = "REVISION=" + rev + ",PARENT=90.bcm11"
    for row, other, valid in (
            (correction, args, True),
            (correction, args.replace("90.", "91."), False),
            (correction, args+",DRIVER="+"e"*40, False),
            (correction[:-1]+["-"], args, False),
            ([name, "1,1"]+correction[2:], args, False)):
        (source / "queue.tsv").write_bytes(review.tsv("job test variables",
            [[1, name, args], [2, name, other]]))
        path.write_bytes(review.tsv(fields, [row]))
        try:
            result = campaign.corrections()
        except AssertionError:
            assert not valid
        else:
            assert valid and result[name]["driver"] == "b"*40
    print("Checked repeated observer failures with the same fixed parent")


def failed_launch(tmp):
    data = {"job":"23","state":"F","queue":"maggard","exit":"-2","elapsed":"00:00:00",
            "cores":"4","started":"start","ended":"finish"}
    report = ("Job Id: 23.bcm11\njob_state = F\nqueue = maggard\nExit_status = -2\n"
              "resources_used.cput = 00:00:00\nresources_used.walltime = 00:00:00\n"
              "resources_used.ncpus = 4\nstime = start\nobittime = finish\n"
              "exec_host = n099/0*4\ncomment = Job run and failed\n")
    path = tmp/"23.pbs.txt"
    path.write_text(report)
    review.failed_launch(tmp,data)
    for changes in ({"exit":"0"},{"queue":"craven"},{"started":"later"},{"cores":"8"},
                    {"elapsed":"00:00:01"},{}):
        if not changes:
            (tmp/"23.log.txt").write_text("exit=1\n")
        try:
            review.failed_launch(tmp,dict(data,**changes))
        except AssertionError:
            continue
        raise AssertionError("accepted inconsistent failed launch")
    print("Checked failed launch without solver output")


def held_launch(tmp):
    status = {"job":"24","test":"sample","state":"F","queue":"maggard","exit":"-3","elapsed":"-",
              "cores":"4","started":"start","ended":"finish","limit":"00:15:00"}
    placement = {"job":"24","test":"sample","queue":"maggard","host":"n097",
                 "selection":"select=1:ncpus=4:mem=9gb"}
    shared = ("Job Id: 24.bcm11\nJob_Owner = user\nJob_Name = fixture\nqueue = maggard\n"
              "Resource_List.select = 1:ncpus=4:mem=9gb:host=n097\nResource_List.ncpus = 4\n"
              "Resource_List.walltime = 00:15:00\nHold_Types = s\nExit_status = -3\n"
              "stime = start\nobittime = finish\nrun_count = 21\n")
    reason = "comment = job held, too many failed attempts to run"
    (tmp/"24.held.txt").write_text(shared+"job_state = H\nsubstate = 20\n"+reason+"\n")
    after = shared+"job_state = F\nsubstate = 91\n"+reason+" and terminated\n"
    path = tmp/"24.after.txt"
    path.write_text(after)
    review.held_launch(tmp,status,[placement])
    for original,wrong in (("held","cancelled"),("n097","n099"),("21","1"),("Job_Name = fixture","Job_Name = other"),
                           ("Exit_status = -3","Exit_status = 0"),("00:15:00","00:30:00"),("Hold_Types = s","Hold_Types = u")):
        path.write_text(after.replace(original,wrong))
        try:
            review.held_launch(tmp,status,[placement])
        except AssertionError:
            continue
        raise AssertionError("accepted altered hold record")
    print("Checked held launches and matching terminal reports")


def exercise(tmp):
    # Reuse one real content hash, keep one new payload and all four
    # ledger files. Rebuild into a second directory with no raw capture.
    raw = tmp/"capture"
    scratch = tmp/"replay"
    raw.mkdir()
    scratch.mkdir()
    data = b"test\tvalue\nfresh\t1\n"
    with ZipFile(baseline/"raw.zip") as z:
        key = next(name for name in z.namelist() if name.startswith("data/"))
        log = z.read(key)
    assert review.digest(log) == key[5:]
    files = {
        "queue.tsv": b"job\ttest\n1\tfixture\n",
        "receipts.tsv": b"job\tstate\n1\tF\n",
        "outcomes.tsv": f"job\ttest\tlog_sha256\tmanifest_sha256\n1\tfixture\t{key[5:]}\t-\n".encode(),
        "tables.tsv": f"job\ttest\tfile\tsha256\n1\tfixture\tcases.tsv\t{review.digest(data)}\n".encode(),
    }
    for folder in (raw, scratch):
        for name, payload in files.items():
            (folder/name).write_bytes(payload)
    with ZipFile(raw/"raw.zip", "x") as z:
        for name, payload in files.items():
            pack.put(z, name, payload)
        pack.put(z, key, log)
        pack.put(z, "data/"+review.digest(data), data)
    archive(raw, False)
    with ZipFile(raw/"delta.zip") as z:
        assert set(z.namelist()) == set(files) | {"data/"+review.digest(data)}
    (scratch/"delta.zip").symlink_to(raw/"delta.zip")
    archive(scratch, True)
    with ZipFile(scratch/"raw.zip") as z:
        assert z.read(key) == log and z.read("data/"+review.digest(data)) == data
        assert all(z.read(name) == payload for name, payload in files.items())


if __name__ == "__main__":
    if len(sys.argv) != 2 or not __debug__:
        raise SystemExit("supply report stage with assertions enabled")
    for numeric, named in (("1", "pass"), ("0", "fail")):
        assert review.interval_verdict({"pass": numeric}) == numeric
        assert review.interval_verdict({"decision": named}) == numeric
        assert review.interval_verdict({"pass": numeric, "decision": named}) == numeric
    for unknown in ({}, {"decision": "uncertain"}, {"pass": "1", "decision": "fail"}):
        assert review.interval_verdict(unknown) == "-"
    campaign = ledger(reports/sys.argv[1])
    review.inputs(True, campaign)
    before, after = original(), campaign.references()
    assert set(before) <= set(after)
    for key in sorted(before):
        assert before[key][1] == after[key][1]
        if before[key] != after[key]:
            print("Updated", *key)
    print(len(after), "tables,", len(set(after)-set(before)), "added")
    with tempfile.TemporaryDirectory() as tmp:
        prior_launches(Path(tmp))
        trace_correction(Path(tmp))
        aligned_output_correction(Path(tmp))
        free_counts_correction(Path(tmp))
        failed_launch(Path(tmp))
        held_launch(Path(tmp))
        exercise(Path(tmp))
        profiles(campaign, Path(tmp))
    print("Restored original and new payloads")
