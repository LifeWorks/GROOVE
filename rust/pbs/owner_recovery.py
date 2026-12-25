"""Recompute an owner recovery, contact probabilities and draws from public output."""
import csv
import math
import os
from pathlib import Path

from domain_contact import encounter, key
from domain_states import stream
from rank_regions import ROOT, digest, invoke, merged, table

order = os.environ["ORDER"]
assert order in ("AB","BA")
a = order.index("A")
b = 1-a
seeds = (1,3,7,17,19,23,42,61,93,123,321,543)
end = 16


def prepare(folder):
    folder.mkdir()
    for k in order:
        text = Path(f"rust/tests/fixtures/point_types/{k}.mol").read_text()
        (folder/(k+".mol")).write_text(text+f"\nmass={2 if k == 'A' else 1}\n")
    (folder/"coords").write_text("".join(
        f"ATOM  {i+1:5} COM    {k} {i+1:5}    {x:8.3f}{0.:8.3f}{0.:8.3f}\n"
        for i,(k,x) in enumerate(zip(order,(-.505,.505)))))
    copies = "\n".join("A:1(x~H)" if k=="A" else "B:1" for k in order)
    contact = "B(x)+A(x~L)->B(x)+A(x~H)"
    (folder/"model.inp").write_text(f"""start parameters
nItr=17
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=1
end parameters
start boundaries
WaterBox=[40,40,40]
end boundaries
start molecules
{copies}
end molecules
start reactions
A(x~H)->A(x~L)
rate=1e11
observeLabel=recover
{contact}
onRate3Dka=250
sigma=1
observeLabel=touch
end reactions
""")
    (folder/"rate.inp").write_text(f"start reactions\n{contact}\nonRate3Dka=190\nend reactions\n")


def read(dest, n, start):
    poses = merged("domains","--ranks",n,dest)
    counts, labels = [merged(cmd,*(dest/f"DATA/{key}_time_{k}.dat" for k in range(n)))
                      for cmd,key in (("counts","copy_numbers"),("observables","observables"))]
    assert len(poses) == 1+2*(end-start+1)
    frames = {t:{} for t in range(start,end+1)}
    for row in csv.DictReader(poses,delimiter="\t"):
        t, i = int(row["step"]), int(row["id"])
        assert row["partner"] == "-" and i == int(row["kind"])
        frames[t][i] = int(row["state"]),tuple(float(row[k]) for k in "xyz")
    def values(lines):
        return {round(float(row["Time (s)"])*1e7):{k.strip():int(v) for k,v in row.items() if k!="Time (s)"}
                for row in csv.DictReader(lines)}
    return frames,values(counts),values(labels),tuple(digest(lines) for lines in (poses,counts,labels))


def mobile(seed, step, who, old, attempt):
    # Free diffusion on the 40 nm box. D=5 and dt=0.1 give unit
    # Cartesian standard deviation. Each attempt has an independent key.
    draws = stream(seed,step,who,2,attempt)
    result = []
    for x in old:
        while True:
            i,j = 2*next(draws)-1, 2*next(draws)-1
            r = i*i+j*j
            if 0 < r < 1:
                break
        v = x + i*math.sqrt(-2*math.log(r)/r)
        result.append(20-abs((v+20)%80-40))
    return result


def missed(seed,step,x,y,high):
    # A selected H->L holds A still during diffusion. A first collision
    # restores H and retries B, at which point H has no exclusion rule.
    for attempt in range(11):
        u = x if high else mobile(seed,step,a,x,attempt)
        v = mobile(seed,step,b,y,attempt)
        if attempt and high or math.dist(u,v)>=1-1e-10:
            return u,v,attempt
    return x,y,11


def replay(seed, edited, result, writer):
    frames, counts, obs, _ = result
    assert frames[0][a][0] == 1 and frames[0][b][0] == 0
    prior = None
    recover, touch = 1,0
    for t in range(1,end+1):
        before, after = frames[t-1],frames[t]
        x, y = before[a][1],before[b][1]
        u, v = after[a][1],after[b][1]
        distance = math.dist(x,y)
        rate = 190 if edited and t>1 else 250
        proposed = before[a][0]
        outside = not proposed or distance >= 1-1e-10
        event = encounter(distance,0,prior,rate) if outside else None
        fresh = encounter(distance,0,None,rate) if outside else None
        p = event[2] if event else 0.
        unweighted = fresh[2] if fresh else 0.
        draw = key(seed,t,0,1)[0]
        won = int(draw < p)
        retries = 0
        if not won:
            ua,vb,retries = missed(seed,t,x,y,proposed)
            assert math.dist(u,ua)<1e-10 and math.dist(v,vb)<1e-10, (seed,t,u,v,ua,vb,retries)
        canceled = int(proposed and retries>0)
        returned = proposed-canceled
        high = won+canceled
        recover += returned
        touch += won
        record = [order,seed,edited,t,rate,distance,draw,unweighted,p,returned,won,
                  after[a][0],obs[t]["recover"],obs[t]["touch"],proposed,retries,canceled]
        writer.writerow(record)
        assert obs[t] == {"recover":recover,"touch":touch}, record
        assert after[a][0] == high and after[b][0] == 0, record
        assert counts[t] == {"A(x~L)":1-high,"A(x~H)":high,"B(x)":1}, record
        if won:
            assert abs(math.dist(u,v)-1) < 1e-10
            for i in range(3):
                assert abs(2*u[i]+v[i]-2*x[i]-y[i]) < 1e-10
                assert abs((v[i]-u[i])*distance-y[i]+x[i]) < 1e-10
        prior = event if not canceled and p < 1 else None


def trial(seed, writer, segments):
    folder = ROOT/f"seed-{seed}"
    prepare(folder)
    origin = ["-s",str(seed),"-c","coords"]
    def resume(name,cut):
        return ["-r",f"{name}/restart-{cut}/manifest"]
    references = {}
    for name, source, start, n, threads, edited in (
            ("one",origin,0,1,1,0), ("four",origin,0,4,1,0),
            ("same",resume("four",1),1,2,2,0),
            ("slower",resume("four",1),1,1,1,1),
            ("changed",resume("one",1),1,4,1,1),
            ("again",resume("changed",3),3,2,2,1)):
        args = source+(["-a","rate.inp"] if edited else [])
        dest = invoke(folder,name,args,end,n,threads,n==4)
        result = read(dest,n,start)
        if edited not in references:
            # The initial frame and first decision precede the rate edit.
            base = references[0] if edited else result
            whole = tuple({**prev,**new} for prev,new in zip(base[:3],result[:3]))+(result[3],)
            references[edited] = whole
            replay(seed,edited,whole,writer)
        ref = references[edited]
        for i in range(3):
            assert result[i] == {t:r for t,r in ref[i].items() if t>=start}, (seed,name,i)
        if edited:
            assert all(ref[i][1]==references[0][i][1] for i in range(3))
        segments.writerow([order,seed,name,n,threads,start,end,edited,*result[3]])
    print(order,seed,"ok",flush=True)


if __name__ == "__main__":
    with (ROOT/"steps.tsv").open("w") as f, (ROOT/"segments.tsv").open("w") as g:
        writer, segments = (csv.writer(s,delimiter="\t",lineterminator="\n") for s in (f,g))
        writer.writerow("order seed edited step rate distance draw fresh probability recovered accepted high recover touch proposed retries canceled".split())
        segments.writerow("order seed run ranks threads start end edited positions counts labels".split())
        for seed in seeds:
            trial(seed,writer,segments)
            f.flush()
            g.flush()
    rows = table(ROOT/"steps.tsv")
    revived = [r for old,r in zip(rows,rows[1:]) if r["step"]!="1" and old["accepted"]=="1"]
    flipped = [r for r in revived if (float(r["draw"])<float(r["fresh"])) != bool(int(r["accepted"]))]
    print("previous contacts",len(revived),"different decisions without survival",len(flipped))
    assert revived and flipped
