"""Check free and coupled removal from either end of a distributed bond."""
from contextlib import nullcontext
import csv
import os
from pathlib import Path
import sys
import domain_death as model
from domain_catalytic import groups, layouts, seeds, peers

# The two rules remove opposite endpoints. Keep the total release rate fixed.
schedules = {
    "pause": [(0,0,0,0), (1,1,0,0)],
    "force": [(0,0,0,1), (1,1,0,1)],
    "inverse": [(0,0,1.5e6,.80), (1,1,2e6,.40)],
    "back": model.config("mixed"),
}


def prepare(root, directory):
    model.prepare(root,directory)
    inputs = root/"input"
    for variant in groups:
        path = inputs/f"{variant}.inp"
        text = path.read_text().replace("restartWrite=8", "restartWrite=1")
        if os.environ.get("SPHERE")=="1":
            text = text.replace("WaterBox=[60,60,60]", "isSphere=true\n    sphereR=30")
        path.write_text(text)
        expressions = [r.strip() for r in text.splitlines() if "->" in r]
        assert len(expressions)==4
        for name, rules in schedules.items():
            rows = []
            for index, _, rate, chance in reversed(rules):
                rows.append(f"{expressions[2*index]}\nkcat={chance*1e10:.0f}\nonRate3Dka=1e7\noffRatekb={(1-chance)*1e10:.0f}")
                rows.append(f"{expressions[2*index+1]}\nrate={rate}")
            (inputs/f"{variant}-{name}.inp").write_text("start reactions\n"+"\n".join(rows)+"\nend reactions\n")
    for name, values in [("variants", groups), ("seeds", seeds)]:
        (inputs/name).write_text("".join(f"{v}\n" for v in values))
    (inputs/"layouts").write_text("".join(" ".join(map(str,row)).rstrip()+"\n" for row in layouts))


def check(root, reader, stream=None):
    shared = {}
    with ((root/"removal_rates.tsv").open("w") if stream is None else nullcontext(stream)) as f:
        writer = csv.writer(f,delimiter="\t",lineterminator="\n")
        writer.writerow(["variant","seed","case","ranks","first","last",*model.keys,
                         "frames_sha256","counts_sha256","observations_sha256","changes_sha256"])
        for variant in groups:
            ids = {}
            for seed in seeds:
                saved = {}
                for layout in layouts:
                    label,_,_,_,source,start,stop,_,edits = layout
                    folder = root/variant/str(seed)/label
                    head = (folder/f"restart-{stop}/manifest").read_text().splitlines()[0].split()
                    identity = int(head[1])
                    assert ids.setdefault(edits,identity)==identity and len(set(ids.values()))==len(ids)
                    if source!="-":
                        parent = root/variant/str(seed)/source/f"restart-{start}/manifest"
                        fields = parent.read_text().splitlines()[0].split()
                        previous = int(fields[5] if fields[0]=="NRDM5" else fields[1])
                    def prefix(t):
                        return (identity,seed,previous if t==start else identity) if edits else None
                    rules = schedules.get(edits.split("+")[-1])
                    row, frames = model.inspect(folder,reader,variant,seed,layout[:8],None,
                                                edit=rules,prefix=prefix)
                    if source!="-":
                        assert frames[start]==saved[source][start]
                    if label in peers:
                        other = saved[peers[label]]
                        assert all(frame == other[t] for t,frame in frames.items()), (variant,label,seed)
                    saved[label] = frames
                    key = seed,label
                    assert shared.setdefault(key,(row[-4],row[-3],row[-1]))==(row[-4],row[-3],row[-1])
                    writer.writerow(row)
                    f.flush()
                if reader is not None:
                    print(variant,seed,"ok",flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    {"prepare":prepare, "check":check}[sys.argv[1]](*map(Path,sys.argv[2:]))
