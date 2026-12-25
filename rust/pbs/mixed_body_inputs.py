"""Three binding partners with a separately selected soluble population."""
import math
from pathlib import Path
import shutil

templates = Path("sample_inputs/VALIDATE_SUITE")
fixtures = Path("rust/tests/fixtures")
extras = ["x 0.15 0.1 0.05", "y -0.1 0.2 -0.2", "z 0.3 0.3 0.3"]


class Mixture:
    def __init__(self, target, sink=None):
        self.kind = target
        self.width = 3+target
        self.sink = target if sink is None else sink

    def member(self, i):
        kind = i if i < 3 else self.kind
        return kind, 3+kind if kind in (self.kind, self.sink) else 2

    def editable(self, i):
        return self.member(i)[0] in (self.kind, self.sink)

    def retirable(self, i):
        return self.member(i)[0] == self.sink

    def bond(self, i, a, j, b):
        ends = {(self.member(i)[0], a), (self.member(j)[0], b)}
        return ends in ({(0, 0), (1, 1)}, {(0, 0), (2, 0)})


def prepare(folder, target, mode, sphere, serial=False, *, sink=None):
    mix = Mixture(target, sink)
    folder.mkdir()
    shutil.copy(fixtures/"trimers/shared-both.txt", folder/"coords")
    script = (fixtures/"trimers/shared-cycle.inp").read_text()
    script = script.replace("start parameters", "start parameters\n    assocDissocWrite = true")
    script = script.replace("restartWrite = 10", "restartWrite = 1").replace("trajWrite = 1", "trajWrite = 2")
    script = script.replace("pdbWrite = 1000000", "pdbWrite = 1")
    if serial:
        script = script.replace("start parameters", "start parameters\n    RNGwrite = 1")
        script = script.replace("trajWrite = 2", "trajWrite = 1")
    volume = 4*math.pi*25**3/3 if sphere else 42**3
    if sphere:
        script = script.replace("WaterBox = [321.47, 321.47, 321.47]", "isSphere = true\n    sphereR = 25")
    else:
        script = script.replace("321.47", "42")
    labels = {"bound":"bound"}
    script = script.replace("loopCoopFactor = 0.0", "loopCoopFactor = 0.0\n    observeLabel = bound")
    rules = []
    patterns = {}
    for kind, name in enumerate("ABC"):
        text = (templates/f"hetTrimer/{name}.mol").read_text()
        text = text.replace("countTransition = true", "countTransition = false")
        if mix.editable(kind):
            active = "xyz"[kind]
            names = [name.lower()+"1", name.lower()+"2", *"xyz"[:kind+1]]
            lines = text.splitlines()
            at = next(i+1 for i, line in enumerate(lines) if line.startswith(name.lower()+"2 "))
            lines[at:at] = extras[:kind+1]
            text = "\n".join(lines)+"\n"
            if mode == "state":
                text += f"state = {active}~U~P\n"
                names[-1] += "~P"
                script = script.replace(f"{name} : 1", f"{name} : 1({active}~U)")
                if kind == mix.sink:
                    labels["changed"] = "changed"
                    rules.append(f"{name}({active}~U) -> {name}({active}~P)\n    rate = 2e6\n    observeLabel = changed")
            patterns[kind] = name+"("+",".join(reversed(names))+")"
        (folder/f"{name}.mol").write_text(text)
    loss = 1e12 if mode == "empty" else 1.5e6
    if mode != "empty":
        labels["added"] = "added"
        rate = 2.5/(0.6022*volume*3e-7)
        rules.append(f"0 -> {patterns[target]}\n    rate = {rate}\n    observeLabel = added")
    if mode != "birth":
        labels["lost"] = "lost"
        rules.append(f"{patterns[mix.sink]} -> 0\n    rate = {loss}\n    observeLabel = lost")
    (folder/"model.inp").write_text(script.replace("end reactions", "\n".join(rules)+"\nend reactions"))
    return folder, mix, labels, (2.5, loss)
