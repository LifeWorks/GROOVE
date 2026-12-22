"""Rebuild parallel catalytic segments, including the marked return at the second edit."""
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
spec = spec_from_file_location("worker", here.parent / "9hg/measure.py")
worker = module_from_spec(spec)
spec.loader.exec_module(worker)
solver = "59ecc369003abc0f2a907ec321ad5c788426f3d7"
driver = "c1ef21c768443e48e414eb8ae1efa43c6ee3caba"
jobs = {"point": 318904, "trailing": 318907, "leading": 318908}


def controls():
    for r in worker.read(here.parent/"9hm/rates.tsv"):
        if r["seed"] in ("17","123"):
            yield tuple(r[k] for k in ("group","variant","seed","action")), r


def collect(root):
    for key, row in controls():
        path = root/f"{jobs[key[0]]}.bcm11"/"-".join(key)
        for name in ("edit1","stage1"):
            assert sha256((path/name/"restart.dat").read_bytes()).hexdigest()==row["cut_sha256"]
    return worker.build(root,jobs,solver,driver,"rigid_rates_catalytic_")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("measure.py PBS_ROOT DESTINATION")
    (Path(sys.argv[2])/"segments.tsv").write_text(collect(Path(sys.argv[1])))
