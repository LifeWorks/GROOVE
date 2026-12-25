"""Rebuild the original and adjusted contact checkpoints on their registered controls."""
import csv
import gzip
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile

ROOT, BIN, PREVIOUS = map(Path, sys.argv[1:])
INPUTS = ("A.mol", "B.mol", "parms.inp", "initial.txt")
OUTPUTS = ("trajectory.xyz", "observables_time.dat", "copy_numbers_time.dat", "final_coords.xyz")


def archive(tar, stem, name, data):
    entry = tarfile.TarInfo(f"{stem}/{name}")
    entry.size = len(data)
    tar.addfile(entry, BytesIO(data))
    return sha256(data).hexdigest()


def run(record, variant, tar, out):
    seed = record["seed"]
    case = "-".join(record[k] for k in ("shape", "case", "seed"))
    original = PREVIOUS/case/variant
    folder = ROOT/case/variant
    folder.mkdir(parents=True)
    stem = f"{case}/{variant}"
    for name in INPUTS:
        shutil.copy(original/name, folder)
    path = folder/"parms.inp"
    text = path.read_text().replace("start parameters", "start parameters\n    RNGwrite = true")
    text, hits = re.subn(r"(restartWrite|checkPoint) = 100\b", r"\1 = 1", text)
    assert hits == 2
    path.write_text(text)
    for name in INPUTS:
        archive(tar, stem, name, (folder/name).read_bytes())
    app = "cpp" if variant == "nominal" else "geometry" if record["reference"] == "geometry" else "counted"
    if record["shape"] == "sphere":
        app = "sphere-"+app
    with (folder/"run.log").open("w") as f:
        subprocess.run([BIN/app, "-f", "parms.inp", "-s", seed, "-c", "initial.txt"],
                       cwd=folder, stdout=f, stderr=f, check=True, timeout=30)
    for name in OUTPUTS:
        data = (folder/"DATA"/name).read_bytes()
        assert data == (original/"DATA"/name).read_bytes(), (stem, name)
        archive(tar, stem, name, data)
    for t in range(1, 11):
        data = (folder/f"RESTARTS/restart{t}.dat").read_bytes()
        rng = (folder/f"RESTARTS/rng_state{t}").read_bytes()
        assert re.search(rb"currItr\s*=\s*(\d+)", data)[1] == str(t).encode()
        assert len(rng) == 5000
        reactions = data.split(b"#Reactions")[1].splitlines()[1].decode().split()
        observations = data.split(b"#Observables")[1].split(b"#")[0].decode().splitlines()[1:]
        assert int(observations[0]) == len(observations)-1
        out.writerow([case, variant, app, t, *reactions, ",".join(observations[1:]),
                      archive(tar, stem, f"restart{t}.dat", data),
                      archive(tar, stem, f"rng_state{t}", rng)])


def main():
    with Path("rust/reports/9db/results.tsv").open() as f:
        records = list(csv.DictReader(f, delimiter="\t"))
    assert len(records) == 80
    with (ROOT/"archive.tsv").open("w") as table, (ROOT/"serial.tar.gz").open("wb") as file:
        out = csv.writer(table, delimiter="\t", lineterminator="\n")
        out.writerow("case variant program step reactions forward back edits transmit species labels text gsl".split())
        with gzip.GzipFile(fileobj=file, mode="wb", mtime=0) as z, tarfile.open(fileobj=z, mode="w|") as tar:
            for record in records:
                for variant in ("nominal", "adjusted"):
                    run(record, variant, tar, out)
                table.flush()
                print(record["shape"], record["case"], record["seed"], "ok")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
