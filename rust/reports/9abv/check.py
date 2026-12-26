"""Probe the two sides of #448 on the exact 9rw one-way archives used by #570."""
import csv
import hashlib
from pathlib import Path
import subprocess
import sys
import tarfile

HERE = Path(__file__).resolve().parent


def old_table(path):
    with path.open() as stream:
        return {r["case"]: r for r in csv.DictReader(stream, delimiter="\t")
                if "-oneway-" in r["case"] and r["step"] == "1"}


def unpack(root):
    reference = old_table(HERE.parent / "9rw/archive.tsv")
    assert len(reference) == 8
    with tarfile.open(HERE.parent / "9rw/mixed.tar.gz", "r|gz") as archive:
        for item in archive:
            case, file = item.name.split("/")
            if case not in reference or file not in {"parms.inp", "restart1.dat", "rng_state1",
                                                       "A.mol", "B.mol", "C.mol", "D.mol"}:
                continue
            folder = root / case
            folder.mkdir(exist_ok=True)
            data = archive.extractfile(item).read()
            if file in ("restart1.dat", "rng_state1"):
                field = "text" if file.startswith("restart") else "gsl"
                assert hashlib.sha256(data).hexdigest() == reference[case][field]
            (folder / file).write_bytes(data)
    return sorted(reference)


def source(folder):
    model = (folder / "parms.inp").read_text()
    assert "A(s) + B(s~U) -> A(s) + B(s~P)" in model and "B(s~P) -> B(s~U)" in model
    raw = (folder / "restart1.dat").read_text()
    parts = raw.split("#All Molecules and coordinates")[1].split("#")[0].strip().splitlines()
    assert parts[0].split() == ["4", "4"]
    # Single-site, unbound A and B. The original A record must name B
    # on site 0, with a surviving nonzero contact at the specified radius.
    assert [line.split() for line in parts[10:13]] == [["1", "1"], ["1", "0"], ["1", "0"]]
    weight, survival, distance = [float(line.split()[1]) for line in parts[13:16]]
    assert weight == 1 and 0 < survival < 1 and distance == 2
    site = parts[23].split()
    assert site[2] == "1" and site[-1] == "0" and site[4] in ("U", "P")
    return site[4], survival


def read_channels(root, version, folder):
    dest = folder / version
    exe = root / version / "target/debug/nerdss-rs"
    with (folder / f"{version}.log").open("wb") as output:
        subprocess.run([exe, "-f", "parms.inp", "--serial-neighbors", "--import-cpp",
                        "restart1.dat", "--cpp-rng", "rng_state1", "--until", "1",
                        "--export-cpp", "--out", dest], cwd=folder, check=True,
                       timeout=30, stdout=output, stderr=subprocess.STDOUT)
    fields = (dest / "restart.dat").read_text().split(" PC1 ")[1].splitlines()[0].split()
    n = int(fields[2])
    channels = list(map(int, fields[3:3+n]))
    assert len(channels) == n and fields[3+n] == "PS1"
    assert (dest / "rng_state").read_bytes() == (folder / "rng_state1").read_bytes()
    return channels


def main(root, versions):
    old = old_table(HERE.parent / "9ry/exchange.tsv")
    changes = controls = 0
    with (root / "channels.tsv").open("w") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(["case", "state", "survival", "old_count", "prior", "after", "candidate"])
        for case in unpack(root):
            folder = root / case
            state, survival = source(folder)
            groups = [read_channels(root, version, folder) for version in versions]
            prior, after, current = groups
            writer.writerow([case, state, survival, old[case]["live"],
                             *[",".join(map(str, items)) or "-" for items in groups]])
            stream.flush()
            assert len(prior) == int(old[case]["live"]) and current == after
            if state == "P":
                assert len(after) == len(prior) + 1 and after[1:] == prior
                changes += 1
            else:
                assert prior == after
                controls += 1
        assert (changes, controls) == (5, 3)
        print(f"{changes} one-way recoveries and {controls} unchanged controls")


if __name__ == "__main__":
    main(Path(sys.argv[1]), sys.argv[2:])
