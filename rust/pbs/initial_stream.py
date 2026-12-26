"""Original fromRestart in a fresh parameter file, distinct from -r."""
import csv
import os
from pathlib import Path
import shutil

from transfer_site import root, cpp, rust, run
from input_options import digest, model


def execute(case, table):
    d = root / case
    args = model("defaults", d)
    original = root.parent / (os.environ["BASE_JOB"] + ".bcm11")
    assert digest(original / "cpp") == digest(cpp)
    base = original / "defaults"
    for p in d.iterdir():
        assert digest(base / p.name) == digest(p)
    text = (d / "model.inp").read_text()
    if case == "notes":
        text = text.replace("start parameters", "start parameters\n    archivedNote = trial")
        text = text.replace("start boundaries", "start boundaries\n    modelNote = box")
    else:
        text = text.replace("start parameters", "start parameters\n    fromRestart = true")
    (d / "model.inp").write_text(text)
    if case == "present":
        shutil.copy(base / "RESTARTS/rng_state10", d / "rng_state")
    if prior := os.environ.get("ORIGINAL_JOB"):
        ref = root.parent / (prior + ".bcm11") / case
        assert digest(ref.parent / "cpp") == digest(cpp)
        for p in d.iterdir():
            if p.name != "rng_state":
                assert digest(ref / p.name) == digest(p)
        rc = int((ref / "cpp.exit").read_text())
    else:
        ref = d
        rc = run(d, "cpp", [cpp, *args])
        (d / "cpp.exit").write_text(str(rc) + "\n")
    rs = run(d, "rust", [rust, *args, "--out", "rs", "--export-cpp"])
    for solver, code, path in (("cpp", rc, ref / "DATA"), ("rust", rs, d / "rs")):
        values = [case, solver, code]
        for f in ["initial_crds.xyz", "final_coords.xyz", "rng_state"]:
            values.append(digest(path / f) if (path / f).is_file() else "-")
        table.writerow(values)
        print(*values)
        if code:
            print((path.parent / (solver + ".log")).read_text(errors="replace")[-200:])
    if not prior:
        return
    assert rc == rs == 0
    for f in ("initial_crds.xyz", "final_coords.xyz", "rng_state"):
        assert digest(ref / "DATA" / f) == digest(d / "rs" / f)
        assert (digest(base / "DATA" / f) == digest(d / "rs" / f)) == (case != "present" or f=="initial_crds.xyz")
    for step in range(2, 21, 2):
        f = "RESTARTS/rng_state" + str(step)
        assert digest(ref / f) == digest(d / "rs" / f)
    if case == "notes":
        for path in (ref / "cpp.log", d / "rust.log"):
            info = path.read_text().lower()
            assert "archivednote" in info and "modelnote" in info
    if case == "present":
        # Keep a different stream next to the model on resume. The
        # numbered serial save is authoritative, including its generator.
        shutil.copy(base / "RESTARTS/rng_state2", d / "rng_state")
        assert run(d, "resume", [rust, "-f", "model.inp", "--import-cpp", "rs/RESTARTS/restart6.dat",
                                "--cpp-rng", "rs/RESTARTS/rng_state6", "--out", "resume", "--export-cpp"]) == 0
        for f in ("final_coords.xyz", "rng_state"):
            assert digest(d / "resume" / f) == digest(d / "rs" / f)


with (root / "streams.tsv").open("w") as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow("case solver exit initial final stream".split())
    for case in ("absent", "present", "notes"):
        execute(case, table)
