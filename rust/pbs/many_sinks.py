"""Two distinct sink templates with shared or separate signed observations."""
import csv
import re

from mixed_body_inputs import Mixture, prepare as original

scenarios = ("empty","replace","state","overlap")


class Sinks(Mixture):
    def __init__(self,target,scenario):
        super().__init__(target,(target+1)%3)
        self.scenario = scenario
        self.other = target if scenario == "overlap" else (target+2)%3
        self.sinks = (self.sink,self.other)
        self.source = None if scenario == "empty" else target
        self.selective = {self.sink} if scenario in ("state","overlap") else set()
        if scenario == "overlap":
            self.selective.add(target)
        self.mode = "state" if scenario == "overlap" else scenario
        self.shared = scenario == "replace"

    def retirable(self,i):
        return self.member(i)[0] in self.sinks

    def losses(self,retired):
        primary = len(set(retired) & {self.sink})
        return primary,len(retired)-primary

    def schema(self):
        source = ("-","-") if self.source is None else tuple(map(str,self.member(self.source)))
        return (*source,",".join(f"{kind}:{self.member(kind)[1]}" for kind in self.sinks))


def prepare(folder,target,scenario,sphere,serial):
    mix = Sinks(target,scenario)
    _,_,labels,_ = original(folder,target,mix.mode,sphere,serial,sink=mix.sink)
    path = folder/"model.inp"
    text = path.read_text()
    if scenario == "overlap":
        pattern = re.search(r"^0 -> (.+)$",text,re.M)[1]
    else:
        name = "ABC"[mix.other]
        pattern = f"{name}({name.lower()}2,{name.lower()}1)"
    labels["other"] = "lost" if mix.shared else "other"
    rate = 1e12 if scenario == "empty" else 7.5e5
    final = f"{pattern} -> 0\n    rate = {rate}\n    observeLabel = {labels['other']}"
    path.write_text(text.replace("end reactions",final+"\nend reactions"))
    return folder,mix,labels


def validate(folder,mix,rows,identities):
    for row in rows:
        ca,ab = row[-2:]
        assert min(row) >= 0 and ca+ab <= (2 if mix.kind == 0 else 1)
        counts, on = [], [0,0,0]
        pos = 0
        for kind,(x,y) in enumerate(((ca+ab,0),(0,ab),(ca,0))):
            total = row[pos]+x
            assert row[pos+1]+y == total
            counts.append(total)
            pos += 2
            width = mix.member(kind)[1]
            state = mix.mode == "state" and mix.editable(kind)
            for _ in range(width-2-int(state)):
                assert row[pos] == total
                pos += 1
            if state:
                assert row[pos]+row[pos+1] == total
                if kind == mix.kind:
                    assert row[pos] == 1
                on[kind] = row[pos+1]
                pos += 2
            if kind != mix.source:
                assert total <= 1
            if kind not in mix.sinks:
                assert total >= 1
        assert pos+2 == len(row)
    issued,live = identities(folder,mix)
    assert counts == [sum(mix.member(i)[0] == k for i in live) for k in range(3)]
    retired = set(range(issued))-set(live)
    births = issued-3
    first,other = mix.losses(retired)
    expected = {"bound":ca+ab,"lost":1-first}
    if mix.shared:
        expected["lost"] -= other
    else:
        expected["other"] = 1-other
    if mix.source is None:
        assert not births
    else:
        expected["added"] = 1+births
    if mix.mode == "state":
        expected["changed"] = on[mix.sink]+first
        assert expected["changed"] in (0,1)
        assert mix.kind in live and on[mix.kind] == births-(other if mix.other==mix.kind else 0)
    with (folder/"observables_time.dat").open() as f:
        header,*obs = csv.reader(f)
    assert header[1:] == sorted(expected)
    observed = dict(zip(header[1:],map(int,obs[-1][1:])))
    assert observed == expected,(folder,observed,expected)
    return len(live),births,len(retired),sum(sum(r[-2:]) for r in rows),expected.get("changed",0)
