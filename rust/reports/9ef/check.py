"""Validate both directions and the step after transfer, including the historical controls."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
before = "cfef33ea6d9db4e2ff3fcf8355ec0faeb0f0e769"
reset = "39dda4b05c85d56c9562435e792bccdb79805ec7"
blank = "78d3d0e2deb46bf8d8a770385f6f3bb4032ef6d9"
fixture = "0c91d71ad55305224ee7c8f09492a98d80dd3ffb"
fixed = "e09441ac9f574c5b3a2d5abd5ee10372c7aac644"
standard = "cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"
diagnostic = "b0c01c3100266d825c3c7e7056d7bd831bd098af8bf3d69aa553522950d4d619"
complete = "80acc8ca3aea7f82c64fc4f48b9d428e4ca1d6c3d0ceec50037d5e5363c0a062"
hashes = {
    "before": "e436b68ef38eca6f1f63d15bf3a5cdf59246707b2017901bef12c7fe05e4423f",
    "intermediate": "5800da48bf0f766bc88444d27c56da57aa71e538e9b8378711e39a52e3ccf336",
    "states": complete, "switch": complete,
    "switch_before": "856f116b64ade714b70bfea4f1fddbedb89de6b1f6b8aeda3510e35e91e6a22b",
}


def digest(p):
    return sha256(p.read_bytes()).hexdigest()


def check(name):
    f = here/(name + ".tsv")
    assert digest(f) == hashes[name]
    with f.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    missing = set(product(("enter", "exit"), ("alternate", "initial"), ("1", "5"), ("1", "17", "123", "832")))
    for r in rows:
        key = (r["direction"], r["case"], r["gap"], r["seed"])
        missing.remove(key)
        direction, state, gap, seed = key
        entering = direction == "enter"
        cross = ({"123": "1", "832": "2"}.get(seed, "-") if entering
                 else "1" if gap == "1" and seed == "832" else "-")
        assert (r["origin"], r["destination"]) == (("clat", "inr") if entering else ("inr", "clat"))
        assert r["cross"] == cross and r["result"] == "ok"
        fail = name == "before" and cross != "-" and state == "alternate"
        assert r["cpp_states"] == ("1010" if cross != "-" else "-")
        assert r["rust_states"] == ("0101" if fail else r["cpp_states"])
        assert r["counts_diff"] == (cross if fail else "-")
        assert r["xyz_diff"] == r["rng_diff"] == "-"
        assert r["native"] == r["to_cpp"] == "1"
        imported = name in ("states", "switch") or (name == "intermediate" and cross == "-")
        assert int(r["from_cpp"]) == imported
    assert not missing
    print(name, "counts", sum(r["counts_diff"] == "-" for r in rows), "imports", sum(int(r["from_cpp"]) for r in rows))
    return rows


def job(root, number, commit, tests=0):
    base = root/f"{number}.bcm11"
    log = (base/"job.log").read_text()
    assert log.startswith("Testing "+commit+"\n") and log.endswith("exit=0\n"), number
    if tests:
        assert sum(map(int, re.findall(r"^test result: ok\. (\d+) passed", log, re.M))) == tests
    return base


def counts(p):
    with (p/"copy_numbers_time.dat").open() as f:
        labels, *samples = csv.reader(f)
    return labels[1:], [tuple(map(int, row[1:])) for row in samples]


def verify_case(d, r, switch):
    labels, values = counts(d/"rs")
    assert len(values) == 11
    cpp_header, cpp = counts(d/"DATA")
    assert labels == cpp_header and values == cpp[:11]
    assert digest(d/"rs/restart.rsdat") == digest(d/"native/restart.rsdat")
    for other in ["import", "back/DATA"]:
        _, samples = counts(d/other)
        assert samples[:8] == values[3:] and samples[8:] in ([], [values[-1]])
        assert digest(d/other/"final_coords.xyz") == digest(d/"rs/final_coords.xyz")
    first = 11 if r["cross"] == "-" else int(r["cross"])
    poses = (d/"rs/trajectory.xyz").read_text().splitlines()
    assert len(poses) == 110
    assert poses == (d/"DATA/trajectory.xyz").read_text().splitlines()[:110]
    for i, v in enumerate(values):
        kind = r["destination"] if i >= first else r["origin"]
        assert poses[10*i+2].split()[0] == kind
        on = int(switch and i > first) if i >= first else int(r["case"] == "alternate")
        alt = int(i < first and r["case"] == "alternate")
        row = dict(zip(labels, v))
        assert [row[f"{kind}({k})"] for k in ("td1~U", "td1~P", "td2~B", "td2~A")] == [1-on, on, 1-alt, alt]
        if i == 3:
            for relative in ("RESTARTS/restart3.dat", "split/restart.dat"):
                molecule = (d/relative).read_text().split("#All Molecules and coordinates")[1].splitlines()
                for index, value, label in [(3, on, "UP"[on]), (4, alt, "BA"[alt])]:
                    if relative.startswith("RESTARTS") and first <= i and not switch:
                        label = "\x00"
                    species = 9*(kind == "inr") + (3 if index == 3 else 5) + value
                    assert molecule[9+2*index].split() == [str(species), str(index), str(int(kind=="inr")),
                                                         str(value), label, "0"], (d, relative, index)
        if i:
            path = f"RESTARTS/rng_state{i}"
            expected = (d/"rs"/path).read_bytes()[:4996]
            assert len(expected) == 4996
            for other in (["."] if i <= 3 else [".", "import", "back", "native"]):
                assert (d/other/path).read_bytes()[:4996] == expected


def verify(root, tables):
    for n, commit, total in [(317438, reset, 635), (317445, blank, 635), (317451, fixed, 636)]:
        job(root, n, commit, total)
        job(root, n+1, commit, total-89)
    for i, (name, expected) in enumerate([
        ("crossing", "f7ed516330c3b20e3a48548b8dda31f10ccbe679992239fb1d6b6955a2e51232"),
        ("concurrent", "a32983722b38a4112fa6d4c9394b3d8a631bd09b4e00ab788f07d9ae3db0affe"),
        ("competition", "543a23640927067aa42de17c56d89e35672da9ecf87d8387590034936ac86c19"),
        ("exterior", "09d263589e64e329e9bf9656b7faa15cc38aa5dfc89b16d55de4eec6cce3337b")]):
        assert digest(job(root, 317440+i, reset)/(name+".tsv")) == expected
    for number, commit, name, ref in [
        (317434, before, "before", standard), (317437, reset, "intermediate", standard),
        (317444, blank, "states", standard), (317447, fixture, "states", diagnostic),
        (317448, fixture, "switch_before", diagnostic), (317449, fixed, "switch", diagnostic),
        (317450, fixed, "states", standard)]:
        base = job(root, number, commit)
        switch = name.startswith("switch")
        assert digest(base/"cpp") == ref
        assert digest(base/("compartment_switch.tsv" if switch else "compartment_states.tsv")) == hashes[name]
        for r in tables[name]:
            d = base/"-".join(r[k] for k in ("direction", "case", "gap", "seed"))
            if r["from_cpp"] == "0":
                reason = {"before":"record 428", "intermediate":"invalid assembly state", "switch_before":"record 226"}
                assert reason[name] in (d/"import.log").read_text()
            if commit == fixed:
                verify_case(d, r, switch)
    print("64 complete trajectories and 192 continuations checked against raw PBS outputs")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    tables = {name: check(name) for name in hashes}
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]), tables)
