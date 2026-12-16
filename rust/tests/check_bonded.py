"""Decode snapshots and compare two-member components against serial C++."""
import argparse
import json
import math
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "rust/tests/fixtures"
TEMPLATES = {
    "pair": FIXTURES / "pair",
    "homoTrimer-contact": ROOT / "sample_inputs/VALIDATE_SUITE/homoTrimer",
    "1-cycle": ROOT / "sample_inputs/VALIDATE_SUITE/clathrin",
}
FRAMES = {"3.json", "6.json", "9.json", "10.json"}


def invalid(value):
    raise ValueError(value)


def decode(path):
    return json.loads(path.read_text(), parse_constant=invalid)


def extract(job):
    assert (job / "job.log").read_text().splitlines()[-1] == "exit=0"
    for name, templates in TEMPLATES.items():
        src = job / name
        data = src / "DATA/COMPLEXES"
        assert {p.name for p in data.iterdir()} == FRAMES
        for mol in src.glob("*.mol"):
            assert mol.read_bytes() == (templates / mol.name).read_bytes()
        dest = FIXTURES / "bonded" / name
        dest.mkdir(parents=True, exist_ok=True)
        for path in data.iterdir():
            decode(path)
            shutil.copyfile(path, dest / path.name)
        for filename in ("short.inp", "start.txt"):
            lines = (src / filename).read_text().rstrip().splitlines()
            (dest / filename).write_text("".join(line.rstrip() + "\n" for line in lines))


def compare(actual, expected):
    assert actual.keys() == expected.keys()
    assert actual["bond_types"] == expected["bond_types"]
    for key in ("names", "coords", "rotations"):
        assert len(actual[key]) == len(expected[key]) == 2
    # C++ stores association order. Rust sorts by particle ID.
    indices = []
    for i, center in enumerate(actual["coords"]):
        j, = (k for k, ref in enumerate(expected["coords"]) if math.dist(center, ref) < 1e-10)
        indices.append(j)
        assert actual["names"][i] == expected["names"][j]
        q, r = actual["rotations"][i], expected["rotations"][j]
        assert abs(math.hypot(*q) - 1.0) < 1e-12
        assert min(math.dist(q, r), math.dist(q, [-x for x in r])) < 1e-10
    assert sorted(indices) == [0, 1]
    bond, = actual["bonds"]
    ref, = expected["bonds"]
    for k in ("molindex1", "molindex2"):
        assert type(bond[k]) is int and 0 <= bond[k] < 2
        bond[k] = indices[bond[k]]
    if ref["site1"] == ref["site2"] and expected["names"][0] == expected["names"][1]:
        bond["molindex1"], bond["molindex2"] = sorted((bond["molindex1"], bond["molindex2"]))
    assert bond == ref, (bond, ref)


def check(binary):
    for name, templates in TEMPLATES.items():
        src = FIXTURES / "bonded" / name
        with tempfile.TemporaryDirectory() as path:
            tmp = Path(path)
            for mol in templates.glob("*.mol"):
                shutil.copy(mol, tmp)
            shutil.copy(src / "short.inp", tmp)
            subprocess.run([binary, "-f", "short.inp", "-c", src / "start.txt",
                            "-s", "123", "--out", "out"], cwd=tmp, check=True)
            data = tmp / "out/COMPLEXES"
            assert {p.name for p in data.iterdir()} == FRAMES
            for frame in FRAMES:
                actual, expected = decode(data / frame), decode(src / frame)
                assert len(actual) == len(expected)
                for a, e in zip(actual, expected):
                    compare(a, e)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--extract", action="store_true")
    parser.add_argument("path", type=Path, help="Rust executable or a completed PBS job directory")
    args = parser.parse_args()
    (extract if args.extract else check)(args.path.resolve())
