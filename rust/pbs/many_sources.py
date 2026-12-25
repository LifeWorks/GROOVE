"""Infer every issued type from independent serial observation counters."""
import csv
import math

from mixed_body_inputs import Mixture, prepare as original

scenarios = ("birth","reverse","separate","state","overlap","triple")


class Sources(Mixture):
    def __init__(self,target,scenario):
        super().__init__(target,(target+1)%3)
        self.scenario = scenario
        self.third = (target+2)%3
        self.issued = [0,1,2]
        self.mode = "state" if scenario in ("state","overlap") else "replace"
        self.creation = {target:"added",self.sink:"second"}
        self.removal = {}
        if scenario == "triple":
            self.creation[self.third] = "third"
            self.removal = {self.sink:"lost",self.third:"other",target:"last"}
        if self.mode == "state":
            self.removal[self.sink] = "lost"
            if scenario == "overlap":
                self.removal[target] = "lost"
        if scenario == "separate":
            self.removal[self.third] = "lost"
        self.sources = tuple(self.creation)
        if scenario == "reverse":
            self.sources = tuple(reversed(self.sources))
        self.sinks = tuple(self.removal)
        self.selective = set(self.sinks) if self.mode == "state" else set()

    def member(self,i):
        return super().member(self.issued[i])

    def retirable(self,i):
        return self.issued[i] in self.sinks

    def mean(self,kind,value):
        return value / (1 if kind == self.kind else 2 if kind == self.sink else 4)

    def schema(self):
        def pairs(types):
            return ",".join(f"{kind}:{self.member(kind)[1]}" for kind in types) or "-"
        return pairs(self.sources),pairs(self.sinks)

    def expected(self,counts,end=None):
        counters = dict.fromkeys(self.removal.values(),1)
        for kind in range(3):
            missing = self.issued[:end].count(kind)-counts[kind]
            assert missing >= 0
            if kind in self.sinks:
                counters[self.removal[kind]] -= missing
            else:
                assert missing == 0
        return counters


def prepare(folder,target,scenario,sphere,serial):
    mix = Sources(target,scenario)
    _,_,labels,_ = original(folder,target,mix.mode,sphere,serial,sink=mix.sink)
    volume = 4*math.pi*25**3/3 if sphere else 42**3
    path = folder/"model.inp"
    initial = path.read_text().split("0 ->",1)[0]
    labels.pop("lost")
    patterns = {}
    for kind,name in enumerate("ABC"):
        names = [name.lower()+"1",name.lower()+"2"]
        if kind != mix.third:
            names += list("xyz"[:kind+1])
            if mix.mode == "state":
                names[-1] += "~P"
        patterns[kind] = name+"("+",".join(reversed(names))+")"
    rules = []
    for kind in mix.sources:
        mean = {target:2.5,mix.sink:1.25,mix.third:0.625}[kind]
        label = mix.creation[kind]
        labels[label] = label
        rules.append(f"0 -> {patterns[kind]}\n    rate = {mean/(0.6022*volume*3e-7)}\n    observeLabel = {label}")
    for j,kind in enumerate(mix.sinks):
        label = mix.removal[kind]
        labels[("lost","other","last")[j]] = label
        rules.append(f"{patterns[kind]} -> 0\n    rate = {1.5e6/2**j}\n    observeLabel = {label}")
    path.write_text(initial+"\n".join(rules)+"\nend reactions\n")
    return folder,mix,labels


def validate(folder,mix,rows,identities):
    with (folder/"observables_time.dat").open() as f:
        header,*obs = csv.reader(f)
    assert len(obs) == 10
    for t,row in enumerate(rows):
        ca,ab = row[-2:]
        assert min(row) >= 0
        counts = []
        inactive = {}
        pos = 0
        for kind,(x,y) in enumerate(((ca+ab,0),(0,ab),(ca,0))):
            count = row[pos]+x
            assert row[pos+1]+y == count
            counts.append(count)
            pos += 2
            stateful = kind != mix.third and mix.mode == "state"
            for _ in range(mix.member(kind)[1]-2-int(stateful)):
                assert row[pos] == count
                pos += 1
            if stateful:
                assert row[pos]+row[pos+1] == count
                inactive[kind] = row[pos]
                pos += 2
        assert pos+2 == len(row)
        if not t:
            assert counts == [1,1,1]
            continue
        observed = dict(zip(header[1:],map(int,obs[t-1][1:])))
        expected = {"bound":ca+ab}
        for kind in mix.sources:
            label = mix.creation[kind]
            n = observed[label]-mix.issued.count(kind)
            assert n >= 0
            mix.issued.extend([kind]*n)
            expected[label] = mix.issued.count(kind)
        expected.update(mix.expected(counts))
        if inactive:
            assert inactive[mix.kind] == 1 and inactive[mix.sink] in (0,1)
            expected["changed"] = 1-inactive[mix.sink]
        assert expected == observed,(folder,t,expected,observed)
    allocated,live = identities(folder,mix)
    assert allocated == len(mix.issued)
    assert counts == [sum(mix.issued[i]==kind for i in live) for kind in range(3)]
    if mix.mode == "state":
        assert mix.kind in live
    return len(live),allocated-3,allocated-len(live),sum(sum(r[-2:]) for r in rows),expected.get("changed",0)
