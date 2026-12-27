"""Check the 17 named controls against the 1.4 writer and exercise planar continuation."""
import json
from runner import TEST, SRC, RUST, MPI, CPP, identical, invoke

settings = {
    "integrationAbsError": 1e-8, "integrationRelError": 1e-8, "integrationFallbackError": 2e-7,
    "integrationTailCutoff": 1e-24, "normalizationAbsError": 1e-8, "normalizationRelError": 1e-8,
    "tableRateAbsTolerance": 2e-8, "tableRateRelTolerance": 3e-8,
    "tableDiffusionAbsTolerance": 5e-5, "tableDiffusionRelTolerance": 3e-5,
    "explicitLipidFlatDiffusion": 2e-10, "implicitLipidFlatDiffusion": 2e-15,
    "associationSameAngleAbsTolerance": 8e-5, "associationSameAngleRelTolerance": 3e-5,
    "associationRotationTolerance": 6e-9, "associationEndpointSignTolerance": 1e-12,
    "vec3DCoordinatePrecision": 20000,
}
lines = "\n".join("    numerics"+k[0].upper()+k[1:]+" = "+str(v) for k,v in settings.items())


def model(name):
    return (TEST / name).read_text().replace("end parameters", lines+"\nend parameters")


point = {"case.inp": model("pair/short.inp")}
ref = invoke("peer", CPP, "-f", "case.inp", "-s", "123", "-m", TEST/"pair", inputs=point)
observed = json.loads((ref / "DATA/restart.json").read_text())["parameters"]["numerics"]
assert observed == settings, observed
print("PASS peer serialized", len(observed), "numerical fields", sorted(observed.items()))
templates = SRC / "sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D"
args = ["--nerdss-1.4", "-f", "case.inp", "-m", templates]
plane = {"case.inp": model("plane/contact.inp")}
initial = [*args, "-c", TEST/"plane/contact.txt", "-s", "123"]
a = invoke("full", RUST, *initial, inputs=plane)
b = invoke("workers", MPI, *initial, inputs=plane)
c = invoke("prefix", RUST, *initial, "--until", "5", inputs=plane)
suffix = [*args, "-r", c/"DATA/restart.rsdat"]
d = invoke("resumed", RUST, *suffix, inputs=plane)
for out in [a,b,c,d]:
    assert "ignoring unknown parameter numerics" not in (out/"run.log").read_text()
identical([out/"DATA/restart.rsdat" for out in (a,b,d)], "planar numerical settings")
bad = {"case.inp": plane["case.inp"].replace("Precision = 20000","Precision = 10000")}
invoke("changed_settings", RUST, *suffix, inputs=bad, bad=True)
for key, invalid in [("IntegrationAbsError", "0"), ("TableRateAbsTolerance", "-1"),
                     ("Vec3DCoordinatePrecision", "0")]:
    data = {"case.inp": (TEST/"pair/short.inp").read_text().replace("end parameters",
            "    numerics"+key+" = "+invalid+"\nend parameters")}
    out = invoke("reject_"+key, RUST, "--nerdss-1.4", "-f", "case.inp", "-m", TEST/"pair",
                 "-s", "123", inputs=data, bad=True)
    assert key in (out/"run.log").read_text()
