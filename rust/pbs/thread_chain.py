"""Chain successively later restarts with ascending and descending Rayon widths."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import re
import subprocess
import sys

models = {"growth": (164, 200), "large": (4, 12)}
widths = ("1","2","4","8","16","32","64")
paths = {"serial": ("serial",)*8,
         "ascending": (*widths, "serial"),
         "descending": (*reversed(widths), "serial")}


def digest(path):
    result = sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024*1024), b""):
            result.update(block)
    return result.hexdigest()


def schedule():
    for model, (mid, end) in models.items():
        for name, runners in paths.items():
            first = mid
            for i, runner in enumerate(runners, 1):
                last = mid + (end-mid)*i//len(runners)
                yield model, name, runner, first, last
                first = last


def run(bin_dir, source, dest):
    available = len(os.sched_getaffinity(0))
    print("Available CPUs", available, flush=True)
    assert available >= 64
    with (dest/"chain.tsv").open("x") as steps, (dest/"files.tsv").open("x") as files:
        out = csv.writer(steps, delimiter="\t", lineterminator="\n")
        index = csv.writer(files, delimiter="\t", lineterminator="\n")
        out.writerow("model path runner first last previous checkpoint files".split())
        index.writerow("model path last file bytes sha256".split())
        for model, name, runner, first, last in schedule():
            base = dest/"segments"/model/name
            prev = source/(model+"-split") if first == models[model][0] else base/str(first)
            before = prev/"restart.rsdat"
            input_hash = digest(before)
            target = base/str(last)
            target.parent.mkdir(parents=True, exist_ok=True)
            exe = bin_dir/("nerdss-rs" if runner=="serial" else "nerdss-rs-rayon")
            args = [exe, "-f", source/(model+".inp"), "-r", before, "--until", str(last), "--out", target]
            if model == "growth":
                args.append("--serial-neighbors")
            env = os.environ.copy()
            if runner!="serial":
                env["RAYON_NUM_THREADS"] = runner
            subprocess.run(args, check=True, env=env, timeout=60)
            assert digest(before) == input_hash
            records = {}
            for f in sorted(target.rglob("*")):
                if f.is_file():
                    rel = f.relative_to(target).as_posix()
                    records[rel] = (f.stat().st_size, digest(f))
                    index.writerow((model, name, last, rel, *records[rel]))
            after = records["restart.rsdat"][1]
            out.writerow((model,name,runner,first,last,input_hash,after,len(records)))
            if last == models[model][1]:
                assert after == digest(source/(model+"-full")/"restart.rsdat")
            files.flush()
            steps.flush()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check(folder, original):
    expected = {}
    for r in read(original/"restarts.tsv"):
        assert r["sha256"] == expected.setdefault(r["model"], r["sha256"])
    assert expected.keys() == models.keys()
    rows = read(folder/"chain.tsv")
    plan = list(schedule())
    assert len(rows) == len(plan) == 48
    records = {}
    count = 0
    for row in read(folder/"files.tsv"):
        key = row["model"],row["path"],int(row["last"])
        files = records.setdefault(key, {})
        assert row["file"] not in files and re.fullmatch("[0-9a-f]{64}",row["sha256"])
        files[row["file"]] = int(row["bytes"]),row["sha256"]
        if row["path"] != "serial":
            count += 1
    anchors, serial, previous = {}, {}, {}
    for r, (model,name,runner,first,last) in zip(rows, plan):
        assert (r["model"],r["path"],r["runner"],int(r["first"]),int(r["last"])) == (
            model,name,runner,first,last)
        files = records.pop((model,name,last))
        assert len(files) == int(r["files"])
        assert {"restart.rsdat","trajectory.xyz","final_coords.xyz","copy_numbers_time.dat"} <= files.keys()
        assert files["restart.rsdat"][1] == r["checkpoint"]
        if first == models[model][0]:
            assert re.fullmatch("[0-9a-f]{64}",r["previous"])
            assert anchors.setdefault(model,r["previous"]) == r["previous"]
        else:
            assert previous[model,name] == r["previous"]
        previous[model,name] = r["checkpoint"]
        if name == "serial":
            serial[model,last] = files
        else:
            assert files == serial[model,last], (model,name,last)
        if last == models[model][1]:
            assert r["checkpoint"] == expected[model]
    assert not records
    print(f"48 segments, 32 worker changes, {count} files match the serial segments")


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    if len(sys.argv)==5 and sys.argv[1]=="--run":
        run(*map(Path,sys.argv[2:]))
    elif len(sys.argv)==3:
        check(*map(Path,sys.argv[1:]))
    else:
        raise SystemExit("thread_chain.py [--run BIN SOURCE DEST | CHAIN_DIR THREAD_DIR]")
