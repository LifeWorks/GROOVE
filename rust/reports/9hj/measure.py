"""Reconstruct worker histories using the shared 9hg file inventory."""
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
spec = spec_from_file_location("worker", here.parent / "9hg/measure.py")
worker = module_from_spec(spec)
spec.loader.exec_module(worker)

solver = "1818eb7e405cb87ac7cfc953ac3e589beb7ee008"
driver = "cf4dd3c00c45a6c12fd2b70986c72a172df7079b"
jobs = {"box": 318869, "sphere": 318870, "switch_pair": 318871, "switch_reverse": 318872}


def collect(root):
    return worker.build(root, jobs, solver, driver, "rigid_rates_unary_")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("measure.py PBS_ROOT DESTINATION")
    (Path(sys.argv[2]) / "segments.tsv").write_text(collect(Path(sys.argv[1])))
