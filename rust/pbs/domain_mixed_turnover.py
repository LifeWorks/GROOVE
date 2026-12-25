"""Distributed changes on one type with fixed competing partners of other widths."""
import csv
from itertools import product
import math
import shutil

import domain_assembly_turnover as check
from domain_assemblies import fixtures, templates, root, run, digest


class Mixture:
    def __init__(self, target):
        self.kind = target
        self.width = 3+target

    def member(self, i):
        kind = i if i < 3 else self.kind
        return kind, self.width if kind == self.kind else 2

    def editable(self, i):
        return self.member(i)[0] == self.kind

    def bond(self, i, a, j, b):
        ends = {(self.member(i)[0], a), (self.member(j)[0], b)}
        return ends in ({(0, 0), (1, 1)}, {(0, 0), (2, 0)})


def setup(target, mode, sphere):
    mix = Mixture(target)
    tag = "ABC"[target]
    folder = root/(tag+"_"+mode+("_sphere" if sphere else "_box"))
    folder.mkdir()
    shutil.copy(fixtures/"trimers/shared-both.txt", folder/"coords")
    script = (fixtures/"trimers/shared-cycle.inp").read_text()
    script = script.replace("start parameters", "start parameters\n    assocDissocWrite = true")
    script = script.replace("restartWrite = 10", "restartWrite = 1").replace("trajWrite = 1", "trajWrite = 2")
    script = script.replace("pdbWrite = 1000000", "pdbWrite = 1")
    volume = 4*math.pi*25**3/3 if sphere else 42**3
    if sphere:
        script = script.replace("WaterBox = [321.47, 321.47, 321.47]", "isSphere = true\n    sphereR = 25")
    else:
        script = script.replace("321.47", "42")
    labels = {"bound":"bound"}
    script = script.replace("loopCoopFactor = 0.0", "loopCoopFactor = 0.0\n    observeLabel = bound")
    rules = []
    active = "xyz"[target]
    names = [tag.lower()+"1", tag.lower()+"2", *"xyz"[:target+1]]
    for name in "ABC":
        text = (templates/f"hetTrimer/{name}.mol").read_text()
        text = text.replace("countTransition = true", "countTransition = false")
        if name == tag:
            lines = text.splitlines()
            at = next(i+1 for i, line in enumerate(lines) if line.startswith(tag.lower()+"2 "))
            lines[at:at] = check.extras[:target+1]
            text = "\n".join(lines)+"\n"
            if mode == "state":
                text += f"state = {active}~U~P\n"
                names[-1] += "~P"
                script = script.replace(f"{tag} : 1", f"{tag} : 1({active}~U)")
                labels["changed"] = "changed"
                rules.append(f"{tag}({active}~U) -> {tag}({active}~P)\n    rate = 2e6\n    observeLabel = changed")
        (folder/f"{name}.mol").write_text(text)
    pattern = tag+"("+",".join(reversed(names))+")"
    loss = 1e12 if mode == "empty" else 1.5e6
    if mode != "empty":
        labels["added"] = "added"
        rate = 2.5/(0.6022*volume*3e-7)
        rules.append(f"0 -> {pattern}\n    rate = {rate}\n    observeLabel = added")
    if mode != "birth":
        labels["lost"] = "lost"
        rules.append(f"{pattern} -> 0\n    rate = {loss}\n    observeLabel = lost")
    (folder/"model.inp").write_text(script.replace("end reactions", "\n".join(rules)+"\nend reactions"))
    return folder, mix, labels, (2.5, loss)


def compare(target, mode, sphere, out, detail, result, history):
    folder, mix, labels, rates = setup(target, mode, sphere)
    path = folder/"model.inp"
    sparse = path.read_text()
    initial = {name:int(name in ("added","lost")) for name in set(labels.values())-{"bound"}}
    checkpoints = {0: (({0:0, 1:0, 2:0}, set(), 3, 0, initial), 0, "")}
    for label, layout, workers, start, end, parent, hierarchical in check.layouts:
        path.write_text(sparse.replace("trajWrite = 2", "trajWrite = 1") if label == "one" else sparse)
        dest, n = run(folder, start, end, label, layout, workers, parent, hierarchical=hierarchical)
        merged, frames = check.physical(mode, labels, dest, n, start, end, checkpoints, detail,
                                        rates, width=mix.width, mixture=mix)
        if label == "one":
            full = merged
        else:
            expected = check.interval(full, folder, start, end, frames)
            for key in check.outputs:
                assert merged[key] == expected[key], (folder, label, key)
        out.writerow([folder.name, label, n, workers, start, end, *(digest(merged[k]) for k in check.outputs)])
        result.flush()
        history.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"mixture.tsv").open("w") as result, (root/"mixed_components.tsv").open("w") as history:
        out = csv.writer(result, delimiter="\t", lineterminator="\n")
        detail = csv.writer(history, delimiter="\t", lineterminator="\n")
        out.writerow(["case", "run", "ranks", "threads", "start", "end", *check.outputs])
        detail.writerow(("case run step writer allocated live created removed bonds bound "
                         "active retained components").split())
        for args in product(range(3), ("birth", "empty", "replace", "state"), (False, True)):
            compare(*args, out, detail, result, history)
    print("144 mixed-template turnover segments matched")
