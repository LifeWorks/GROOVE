"""Import the original unmarked point cuts on MPI and restart after two workers per rank."""
import csv
import itertools
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory

from rank_mixed import ROOT, COLS, frame, invoke, load, observe
from point_free_counts import compare, recorded


def paths(src, stage, case, out):
    shared = stage == "9rw"
    shutil.copyfile(src/"parms.inp", src/"model.inp")
    step = 3
    options = ["--cpp-free-counts", "free.tsv"] if shared else []
    original = ["--import-cpp", f"restart{step}.dat", *options]
    first = invoke(src, "serial", [*original, "--cpp-rng", f"rng_state{step}", "--export-cpp"], step)
    before = [frame(src, i) for i in range(1, step+1)]
    assert frame(first) == before[-1]
    prefix = [0] + [int(bool(row[0][1])) for row in before]
    if shared:
        assert recorded(first) == int((src/"free.tsv").read_text().split()[-1])
    seed = case[-1]
    results = {}
    for name, args, start, end, n, threads, balance in [
        ("native", ["-s",seed,"--import-native","serial/restart.rsdat"], step,10,1,1,False),
        ("text", ["-s",seed,*original], step,10,4,1,True),
        ("pause", ["-s",seed,*original], step,6,2,2,False),
        ("resume", ["-r","pause/restart-6/manifest"], 6,10,4,1,False),
    ]:
        folder = invoke(src, name, args, end, n, threads, balance)
        series = results["pause"][1] if name=="resume" else prefix
        rows, history, details = observe(folder, n, start, end, series[:start], shared)
        if start == step:
            assert history[:step+1] == prefix and rows[step][2] == before[-1][2]
        if name != "native":
            control, expected = results["native"]
            assert history == expected[:end+1]
            assert rows == {t: control[t] for t in range(start,end+1)}, (case, name)
        results[name] = rows, history
        out.writerow([stage,case,name,start,end,n,threads,int(balance),*details])
    return results


def main(shape, root, stream):
    assert shape in ("box", "sphere")
    for stage in ("9rq", "9rw"):
        (root/stage).mkdir()
        assert len(load(root/stage, stage)) == 640
    out = csv.writer(stream, delimiter="\t", lineterminator="\n")
    out.writerow(COLS)
    for mode, seed in itertools.product(("middle","last","double"),range(1,5)):
        case = f"{shape}-{mode}-{seed}"
        a, b = [root/stage/case for stage in ("9rq","9rw")]
        total, free = compare(frame(a, 3), frame(b, 3), 0)
        (b/"free.tsv").write_text(f"step\tlabel\ttotal\tfree\n3\tnet\t{total}\t{free}\n")
        separate = paths(a, "9rq", case, out)
        shared = paths(b, "9rw", case, out)
        for name, (rows, history) in separate.items():
            combined, check = shared[name]
            assert check == history
            for t,(state, counts, labels) in rows.items():
                net = sum(labels.values()) - int(mode=="double")
                assert combined[t] == (state, counts, {"net":net}), (case,name,t,labels,combined[t][2])
        stream.flush()
        print(case, "free", free, "total", total, "checked eight segments")


if __name__ == "__main__":
    shape = sys.argv[2]
    with TemporaryDirectory(dir="/tmp") as tmp, (ROOT/(shape+".tsv")).open("x") as f:
        main(shape, Path(tmp), f)
