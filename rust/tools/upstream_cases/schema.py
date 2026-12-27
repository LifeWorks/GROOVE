"""Build the 1.4 restart-format fixtures once on PBS for the two-way port."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import re

from runner import RUN, CPP, CONVERT, invoke

root = RUN / "upstream"
cases = [row.split("\t") for row in (root/"cases.tsv").read_text().splitlines()
         if row and not row.startswith("#")]


def run(case):
    name, folder, model, steps, seed = case
    src = root / folder
    inputs = {p.name:p.read_text() for p in src.glob("*.mol")}
    inputs[model], n = re.subn(r"(?im)^\s*nitr\s*=.*$", "    nItr = "+steps, (src/model).read_text())
    assert n == 1, case
    out = invoke(name, CPP, "-f", model, "-s", seed, inputs=inputs, timeout=540)
    data = out/"DATA/restart.json"
    conv = invoke(name+"_norm", CONVERT, data, "canonical.json", "reference.dat")
    assert data.read_bytes() == (conv/"canonical.json").read_bytes(), name
    trans = invoke(name+"_back", CONVERT, conv/"reference.dat", "fromdat.json", "repeat.dat")
    assert (conv/"reference.dat").read_bytes() == (trans/"repeat.dat").read_bytes(), name
    tree = json.loads(data.read_bytes())
    print("REFERENCE", name, len(data.read_bytes()), sorted(tree), flush=True)
    return [hashlib.sha256(p.read_bytes()).hexdigest()+"  "+str(p.relative_to(RUN))
            for p in [data,conv/"reference.dat",trans/"fromdat.json"]]


with ThreadPoolExecutor(max_workers=4) as pool:
    results = list(pool.map(run,cases))
assert len(results) == 11
(RUN/"archives.sha256").write_text("".join(row+"\n" for group in results for row in group))
print("PASS",len(cases),"official cases, JSON and positional canonical round trips")
