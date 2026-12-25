"""Separate the rate of a consumed contact from its next substrate."""
import csv
from hashlib import sha256
from itertools import product
import os
import re

from explicit_rates import root, rows, outputs, rust, cpp, compare, invoke, returned
from plane_series import setup

rate = os.environ["SECOND_RATE"]
assert rate in ("10", "10000")


def stock(folder, full):
    records = []
    for key in outputs[:2]:
        expected = rows(full, key)
        actual = rows(folder/"DATA", key)
        assert len(actual) == len(expected)+1
        records.append(int(actual[:-1] == expected))
    expected = (full/"trajectory.xyz").read_bytes().splitlines()
    actual = (folder/"DATA/trajectory.xyz").read_bytes().splitlines()
    assert len(expected) == 11*18 and len(actual) == 12*18
    records.append(int(expected == actual[:len(expected)]))
    records.append(sum((folder/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                       (full/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1, 11)))
    final = rows(folder/"DATA", outputs[0])[-2]
    records.append(final[1:4].index("1") if "1" in final[1:4] else 3)
    return records


def contacts(params, output):
    folder = root/"-".join(map(str, params))
    for t in (1, 2, 3):
        raw = (folder/f"RESTARTS/restart{t}.dat").read_bytes()
        body = raw.split(b"#All Molecules and coordinates", 1)[1].splitlines()
        assert body[1].split() == [b"4", b"4"] and body[2].split()[:2] == [b"0", b"0"]
        state = body[9].split()[4].decode()
        entries = [row.decode().split() for row in body[11:17]]
        if entries[0] == ["0"]:
            assert all(e == ["0"] for e in entries)
            values = ["-"]*3
        else:
            assert entries[:3] == [["1", "3"], ["1", "0"], ["1", "1"]]
            assert all(e[0] == "1" and len(e) == 2 for e in entries)
            values = [e[1] for e in entries[3:]]
        output.append([rate, *params, t, state, *values])


def measure(params):
    length, order, label, seed = params
    folder = root/"-".join(map(str, params))
    setup(folder, *params)
    inp = folder/"model.inp"
    expr = r"(syn\(pi\) \+ pip2\(head~P\) -> syn\(pi\) \+ pip2\(head~Q\)\s+onRate3Dka\s*=\s*)\S+"
    text, n = re.subn(expr, lambda m: m[1]+rate, inp.read_text())
    assert n == 1
    inp.write_text(text)
    cmd = [rust, "-f", "model.inp", "--serial-neighbors", "--export-cpp"]
    start = ["-s", seed, "-c", "coords"]
    for dest, end, args in (("full", 10, start), ("parent", 1, start),
                            ("direct", 10, ["-r", "parent/restart.rsdat"])):
        assert not invoke(folder, dest, cmd+args+["--until", str(end), "--out", dest])
    full, direct = folder/"full", folder/"direct"
    same = compare(full, direct, ("rng_state", "restart.rsdat", "final_coords.xyz"))
    code = invoke(folder, "cpp", [cpp, "-f", "model.inp", *start])
    results = []
    for tag, restart, rng in (("serial", "parent/restart.dat", "parent/rng_state"),
                              ("incoming", "RESTARTS/restart1.dat", "RESTARTS/rng_state1")):
        if tag == "incoming" and code:
            results.append("stock-"+str(code))
            continue
        rc = invoke(folder, tag, cmd+["--import-cpp", restart, "--cpp-rng", rng, "--until", "10", "--out", tag])
        if rc:
            print(tag, (folder/(tag+".log")).read_text().splitlines()[-1], flush=True)
        results.append("exit-"+str(rc) if rc else compare(direct, folder/tag))
    back = returned(folder, "parent", 1, seed)
    reference = ["-"]*5 if code else stock(folder, full)
    state = rows(full, outputs[0])[-1][1:length+2].index("1")
    return [same, *results, back, *reference, state,
            *(sha256((full/key).read_bytes()).hexdigest() for key in outputs)]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    trace = []
    with (root/"rates.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("rate length order label seed native serial incoming return1 cpp_counts cpp_obs "
                      "cpp_xyz cpp_rng cpp_state state counts obs xyz last rng").split())
        for params in product((2, 3), ("forward", "reverse"), ("distinct", "shared"), ("123", "17", "832")):
            print(rate, *params, flush=True)
            result = measure(params)
            out.writerow([rate, *params, *result])
            f.flush()
            print(*result[:10], flush=True)
            if os.environ.get("SERIES_TRACE", "0") == "1":
                contacts(params, trace)
    if trace:
        with (root/"contacts.tsv").open("w") as f:
            out = csv.writer(f, delimiter="\t", lineterminator="\n")
            out.writerow("rate length order label seed step state weight survival separation".split())
            out.writerows(trace)
