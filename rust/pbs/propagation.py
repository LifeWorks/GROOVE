"""Short serial references for the two propagation regression inputs."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

root = Path(__file__).resolve().parents[2] / "run_code_tests/PropagationOnSphereTest"
cases = {
    "flat": "ParticleDiffusionOnFlatMembrane",
    "curved": "SingleParticleBindingToImplicitLipid",
}
modes = ("free", "population", "near", "capture", "cycle")


def prepare(label, mode):
    folder = root / cases[label]
    model = (folder / "parms.inp").read_text()
    fields = dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10)
    if mode == "cycle":
        fields.update(offRatekb=1e15)
    for key, value in fields.items():
        model, count = re.subn(rf"(?im)^ *{key} *=.*$", f"    {key} = {value}", model)
        assert count == 1
    model = model.replace("start parameters", "start parameters\n    checkPoint = 1")
    copies = 10 if mode == "population" else 1
    model = model.replace("A  : 10", f"A  : {copies}")
    if mode in ("capture", "cycle"):
        sites = 90000 if label == "flat" else 3200
        model = re.sub(r"(?m)^ *IL *:.*$", f"    IL : {sites}", model)
    coords = None
    if mode not in ("free", "population"):
        x, y, z = (0., 0., -69.) if label == "flat" else (35., 34., 0.)
        coords = f"ATOM  {1:5} COM    A  {1:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
    model = "\n".join(line.rstrip() for line in model.splitlines()).strip()+"\n"
    return model, copies, coords, folder


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for mode in modes:
        for label in cases:
            model, copies, coords, folder = prepare(label, mode)
            run_trace(run / (label+"-"+mode), exe, model, copies, 10, coords, templates=folder)
