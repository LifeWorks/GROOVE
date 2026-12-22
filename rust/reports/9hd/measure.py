"""Rebuild the rate-edit evidence from the four population grids."""
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
revision = "ac2241a169717b9f858b7d61282aca22f8fe3c0e"
grid = {("box","none"):318546, ("sphere","all"):318547,
        ("sphere","none"):318548, ("box","all"):318549}


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def snapshot(path, observed):
    _, meta, *payload = path.read_bytes().splitlines()
    # v44 inserts the underlying version after the model identity and
    # appends one shared counter in these controls.
    fields = list(map(int,meta.split()))[1+observed:]
    if observed:
        payload.pop()
    step, count, _, watermark, links, _, _ = fields
    ids = [int(row.split()[0]) for row in payload[1:1+count]]
    assert ids == sorted(set(ids)) and all(0 <= i < watermark for i in ids)
    end = 1+count+links
    releases = int(payload[end])
    end += releases+1
    return fields, payload, end, releases


def table(root):
    text = StringIO()
    w = csv.writer(text, delimiter="\t", lineterminator="\n")
    for idx, ((geometry,labels), job) in enumerate(grid.items()):
        folder = root/f"{job}.bcm11"
        log = (folder/"job.log").read_text().splitlines()
        assert log[0] == "Testing "+revision and log[-1] == "exit=0"
        cases = read(folder/"population_rates.tsv")
        assert len(cases) == 144
        if idx == 0:
            w.writerow(["job", *cases[0], "released_at_cut", "physical_sha256"])
        for row in cases:
            assert (row["geometry"],row["labels"]) == (geometry,labels)
            d = folder/"-".join(row[k] for k in ("width","ordered","mode","seed","schedule"))
            observed = labels == "all"
            first, original, end, released = snapshot(d/"first/restart.rsdat",observed)
            for cut in ("middle", "cut"):
                meta, at_cut, length, _ = snapshot(d/cut/"restart.rsdat",observed)
                assert meta == first and length == end and at_cut[:end] == original[:end]
            final = d/"full/restart.rsdat"
            assert digest(final) == row["sha256"]
            for name in ("middle_native","cut_native","resume"):
                assert digest(d/name/"restart.rsdat") == row["sha256"]
            meta, payload, _, _ = snapshot(final,observed)
            assert meta[0] == 10 and meta[1] == int(row["live"]) and meta[3] == int(row["births"])+2
            h = sha256(str(meta).encode()+b"\n"+b"\n".join(payload))
            for name in ("copy_numbers_time.dat","trajectory.xyz","final_coords.xyz"):
                h.update((d/"full"/name).read_bytes())
            for serial, local in [("first_serial","full"),("middle_serial","full"),
                                  ("cut_serial","full"),("return","resume")]:
                for name in ("copy_numbers_time.dat","trajectory.xyz","final_coords.xyz","observables_time.dat"):
                    assert digest(d/serial/name)==digest(d/local/name)
            w.writerow([job,*row.values(),released,h.hexdigest()])
    return text.getvalue()


if __name__=="__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    (Path(sys.argv[2])/"rates.tsv").write_text(table(Path(sys.argv[1])))
