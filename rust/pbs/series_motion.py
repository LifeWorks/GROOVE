"""Toggle one ordered sweep only in the experimental PBS source copy."""
import csv
import os
from pathlib import Path
import sys

from explicit_rates import root, rust, invoke, outputs, rows

sys.path.insert(0, str(Path("rust/reports/9nj").resolve()))
from prepare import prepare


def instrument():
    for name, old, new in (
        ("assembly.rs", "&& self.model.serial_neighbors\n                && !trial.sweep_plane",
         '&& std::env::var("MOTION_SWEEP").map_or(self.model.serial_neighbors, |s| s=="on")\n'
         '                && !trial.sweep_plane'),
        ("assembly/cluster.rs", "while attempts < 10 && contacts.iter().any(|p| p.overlaps(self)) {",
         'while attempts < 10 && contacts.iter().any(|p| p.overlaps(self)) {\n'
         '                eprintln!("ordered_retry {} {}", before.iteration + 1, i);')
    ):
        path = Path("rust/src")/name
        text = path.read_text()
        assert text.count(old) == 1
        path.write_text(text.replace(old, new))


def run(folder, tag, compatibility, sweep):
    os.environ.pop("MOTION_SWEEP", None)
    if sweep:
        os.environ["MOTION_SWEEP"] = sweep
    cmd = [rust, "-f", "model.inp", "-s", folder.name, "-c", "coords.txt", "--until", "10", "--out", tag]
    if compatibility:
        cmd.append("--serial-neighbors")
    assert not invoke(folder, tag, cmd)
    copies = rows(folder/tag, outputs[0])[2:]
    states = "".join(str(r[1:5].index("1")) for r in copies)
    retry = [line.split()[1] for line in (folder/(tag+".log")).read_text().splitlines()
             if line.startswith("ordered_retry ")]
    data = (folder/tag/outputs[2]).read_bytes().splitlines()
    assert len(states) == 10 and len(data) == 198
    xyz = [data[k:k+18] for k in range(0, 198, 18)]
    rng = [(folder/tag/f"RESTARTS/rng_state{t}").read_bytes()[:4996] for t in range(1, 11)]
    return states, retry[0] if retry else "-", xyz, rng


def compare(a, b):
    return ["".join("1" if x == y else "0" for x, y in zip(a[k], b[k])) for k in (2, 3)]


def main():
    with Path("rust/reports/9nl/modes.tsv").open() as f:
        cases = [r for r in csv.DictReader(f, delimiter="\t") if r["first"] != "0"]
    assert len(cases) == 65
    with (root/"motion.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("seed first ordinary compatibility enabled disabled first_compatibility_retry "
                      "first_enabled_retry enabled_xyz enabled_rng disabled_xyz disabled_rng").split())
        for case in cases:
            folder = root/case["seed"]
            folder.mkdir()
            prepare(folder)
            a = run(folder, "ordinary", False, None)
            b = run(folder, "compatibility", True, None)
            c = run(folder, "enabled", False, "on")
            d = run(folder, "disabled", True, "off")
            assert a[0] == case["default"] and b[0] == case["compatibility"], case["seed"]
            assert a[1] == d[1] == "-"
            out.writerow([case["seed"], case["first"], a[0], b[0], c[0], d[0], b[1], c[1],
                          *compare(c, b), *compare(d, a)])
            print(case["seed"], c[0] == b[0], d[0] == a[0], flush=True)
            f.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    if sys.argv[1:] == ["instrument"]:
        instrument()
    else:
        main()
