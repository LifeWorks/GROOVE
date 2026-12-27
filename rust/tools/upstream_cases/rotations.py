"""Compare the first rigid frames independently of subsequent diffusion streams."""
from collections import Counter
from runner import RUN, CPP, LEGACY, RUST, MPI, identical, invoke

sample = RUN / "upstream/sample_inputs/VALIDATE_SUITE/unimol_state_change_reversible"
case = (sample / "uni_state_rev.inp").read_text().split("    # forwardRxns[1]:")[0]
case = case.replace("nItr = 20000", "nItr = 6\n    overlapSepLimit = 0.1\n    scaleMaxDisplace = 100")
inputs = {"case.inp": case.replace("200 (", "3 (") + "end reactions\n"}
args = ["-f", "case.inp", "-m", sample]
start = [*args, "-s", "123"]


def frame(d):
    lines = (d / "trajectory.xyz").read_text().splitlines()
    assert lines[:2] == ["21", "iteration: 0"], lines[:2]
    rows = [r.split() for r in lines[2:23]]
    assert Counter(r[0] for r in rows) == {"A": 12, "B": 9}
    return rows


def run(label, exe, *options, bad=False):
    return invoke(label, exe, *options, inputs=inputs, bad=bad) / "DATA"


frames = []
for label, peer, mode, other in [("historical", LEGACY, [], ["--nerdss-1.4"]),
                                  ("optimized", CPP, ["--nerdss-1.4"], [])]:
    ref = run(label+"_peer", peer, *start)
    rust = run(label+"_rust", RUST, *mode, *start)
    workers = run(label+"_mpi", MPI, *mode, *start)
    prefix = run(label+"_prefix", RUST, *mode, *start, "--until", "3")
    resume = [*args, "-r", prefix / "restart.rsdat"]
    resumed = run(label+"_resumed", RUST, *mode, *resume)
    run(label+"_other", RUST, *other, *resume, bad=True)
    identical([d / "restart.rsdat" for d in (rust, workers, resumed)], label+" restart")
    a, b = frame(ref), frame(rust)
    assert [r[0] for r in a] == [r[0] for r in b]
    assert b == frame(workers)
    diff = max(abs(float(x)-float(y)) for p,q in zip(a,b) for x,y in zip(p[1:],q[1:]))
    print(label, "initial coordinates", len(a)*3, "max_abs_nm", diff)
    assert diff <= 1.00001e-6, (a[:4], b[:4])
    frames.append(b)
assert frames[0][0] == frames[1][0] and frames[0][1:] != frames[1][1:]
print("PASS distinct samplers, six centers, 15 sites, MPI and continuation")
