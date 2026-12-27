"""Check the exact stream handoff offered by a two-rank 1.4 checkpoint."""
import json
from runner import CPP_MPI, RUST, MPI, TEST, invoke, identical

pair = TEST / "pair"
text = (pair / "short.inp").read_text().replace("restartWrite = 1000000",
    "restartWrite = 9\n    checkPoint = 6\n    rngwrite = true")
root = invoke("upstream", CPP_MPI, "-f", "case.inp", "-m", pair, "-s", 123, "-c", "centers.csv",
              inputs={"case.inp": text, "centers.csv": "A,-5,0,0\nR,5,0,0\n"})
checkpoint = root / "RESTARTS/restart6.json"
assert json.loads(checkpoint.read_bytes())["parameters"]["simItr"] == 6
for dir_, suffix in (("RESTARTS", "6"), ("DATA", "")):
    base = root / dir_ / ("rng_state"+suffix)
    tagged = [base.with_name(base.name+"_%d_np2" % rank) for rank in range(2)]
    identical([base, tagged[0]], "unqualified upstream stream "+dir_)
    assert tagged[1].stat().st_size == base.stat().st_size
    assert tagged[1].read_bytes() != tagged[0].read_bytes()
    if suffix:
        files = {p.name:p.read_bytes() for p in [checkpoint, *tagged]}
        rank_zero = tagged[0]

# The upstream build can use *both* streams when restarted with the same
# number of ranks. Omit its serial companion in this separate directory.
replay = invoke("upstream_replay", CPP_MPI, "-r", checkpoint.name, "-s", 123, inputs=files)
for rank in range(2):
    info = (replay / ("DATA/output_%d.txt" % rank)).read_text()
    assert ("RNG state of rank %d read from " % rank) in info, info[-400:]
    assert ("rng_state6_%d_np2" % rank) in info
print("MATCH two original ranks restored their tagged streams independently")

# In GROOVE's deterministic protocol there is one stream. Compare automatic
# discovery with the explicitly selected original rank-zero stream. Cut the
# MPI replay again and resume using the declarations in the gathered file.
full = invoke("serial", RUST, "-r", checkpoint, "--export-cpp") / "DATA"
cut = invoke("parallel", MPI, "-r", checkpoint, "--cpp-rng", rank_zero, "--rank-output",
             "--until", 8, "--export-cpp") / "DATA"
tail = invoke("tail", MPI, "--cpp-model", checkpoint, "-r", cut / "restart.rsdat",
              "--rank-output", "--export-cpp") / "DATA"
for data, end in ((full, 10), (cut, 8), (tail, 10)):
    assert json.loads((data / "restart.json").read_bytes())["parameters"]["simItr"] == end
for file in ("rng_state", "restart.rsdat", "final_coords.xyz"):
    identical([p / file for p in (full, tail)], "Rust gathered import and two-rank continuation "+file)
print("PASS global restart at 6, native cut at 8, serial and deterministic MPI through 10")
