"""Reconstruct changed rank checkpoint contents before comparing digests."""
import csv
from hashlib import sha256
from pathlib import Path
import struct
import sys

ROOT = Path(sys.argv[1])
REPORT = Path("rust/reports/9rp")
OLD = "c8784b2ac791112439c9d98d45d93a3d12d8a158"
NEW = "7819e46c3574645f3af935060864472a6c8aa0a5"


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def digest(raw):
    return sha256(raw).hexdigest()


def table(info, field, rev, expected):
    folder = ROOT.parent/(info[field]+".bcm11")
    log = (folder/"job.log").read_text().splitlines()
    assert log[0]=="Testing "+rev and log[-1]=="exit=0"
    file = folder/info["file"]
    assert digest(file.read_bytes())==info[expected]
    data = read(file)
    assert len(data)==int(info["rows"])
    return folder,data


def subdir(folder, row):
    return folder / row.get("model",row.get("variant")) / row["seed"] / row.get("layout",row.get("case"))


def checkpoint(base, t, row, files):
    folder = base/f"restart-{t}"

    def item(name):
        content = (folder/name).read_bytes()
        files[f"{folder.name}/{name}"] = digest(content)
        return content

    lines = item("manifest").decode().splitlines()
    label, *fields = lines[0].split()
    version = int(label[4:])
    assert label==f"NRDM{version}" and 1<=version<=6
    model, step, seed, n, *ext = map(int,fields)
    assert step==t and seed==int(row["seed"]) and n==int(row["ranks"])==len(lines)-1
    members, owner, bonds, history, counts = [], {}, {}, {}, []
    stamps = []
    for r in range(n):
        rank, stamp = map(int, lines[r+1].split())
        assert rank==r
        stamps.append(stamp)
        data = item(f"rank-{r}.bin")
        assert data[:5]==b"NRDS"+bytes([version])
        cursor = 5

        def take(fmt="Q"):
            nonlocal cursor
            fields = struct.unpack_from("<"+fmt,data,cursor)
            cursor += struct.calcsize("<"+fmt)
            return fields

        assert take("5Q")== (model, t, seed, n, r)
        assert list(take("Q"*len(ext)))==ext
        if version>=2:
            counts.append(take("q"*take()[0]))
        while cursor < len(data):
            size, = take()
            stateful = size==0
            if stateful:
                size, = take()
            sourced = size==0
            if sourced:
                size, = take()
            assert size in (1,2)
            group = [take("QQdddQ" if stateful else "QQddd") for _ in range(size)]
            members.append((r,group))
            for pos,(i,*_) in enumerate(group):
                assert i not in owner
                owner[i] = r
                bonds[i] = group[1-pos][0] if size==2 else None
            for _ in range(take()[0]):
                a = group[0][0]
                b,d,w = take("Qdd")
                state = take()[0] if stateful else None
                source = take()[0] if sourced else 0
                assert size==1 and a<b and (a,b) not in history
                history[a,b] = d,w,state,source
        assert cursor==len(data)
    assert all(a in owner and b in owner and bonds[a] is None for a,b in history)
    return (lines[0],members,owner,bonds,counts),history,stamps


def verify_outputs(base, files, row, histories, remote):
    if "files_sha256" in row:
        images = sorted((base/"COMPLEXES").glob("*.json"))
        assert len(images)==int(row["json"]) and len(histories)==int(row["archives"])
        for image in images:
            files[str(image.relative_to(base))] = digest(image.read_bytes())
        stream = "".join(f"{files[name]} {name}\n" for name in sorted(files))
        assert digest(stream.encode())==row["files_sha256"]
    else:
        assert sum(map(len,histories.values()))==int(row["histories"])
        if "histories_sha256" in row:
            assert digest(repr(histories).encode())==row["histories_sha256"]
        if "remote" in row:
            assert remote==int(row["remote"])
            assert len(histories)*int(row["ranks"])==int(row["shards"])


def compare(test, index, dirs, rows, frames, removed, verify=verify_outputs, observe=None):
    assert all(rows[0][k]==rows[1][k] for k in list(rows[0])[:3])
    bases = [subdir(folder,r) for folder,r in zip(dirs,rows)]
    def times(path):
        return sorted(int(f.name.split("-")[1]) for f in path.glob("restart-*") if f.is_dir())
    steps = times(bases[0])
    assert steps and steps==times(bases[1]), (test,index,steps,bases)
    files, histories, remote = [{},{}], [{},{}], [0,0]
    total = 0
    for t in steps:
        (state,before,stamps),(current,after,fresh) = (
            checkpoint(base,t,r,f) for base,r,f in zip(bases,rows,files))
        assert current==state
        header,_,owner,bonds,_ = state
        if observe is not None:
            observe(header,owner,before,after)
        missing = {k:v for k,v in before.items() if bonds[k[1]] is not None}
        assert {k:v for k,v in before.items() if k not in missing}==after
        for (a,b),(d,w,s,source) in sorted(missing.items()):
            assert bonds[b]!=a
            removed.writerow([test,index,t,owner[a],a,owner[b],b,bonds[b],d,w,
                              "-" if s is None else s,source])
        touched = {owner[a] for a,b in missing}
        assert {i for i,(p,q) in enumerate(zip(stamps,fresh)) if p!=q}==touched
        for rank in range(len(stamps)):
            path = f"restart-{t}/rank-{rank}.bin"
            assert (files[0][path]!=files[1][path])==(rank in touched)
        for i,h in enumerate((before,after)):
            histories[i][t] = sorted((k,v[:2]) for k,v in h.items())
            remote[i] += sum(owner[a]!=owner[b] for a,b in h)
        frames.writerow([test,index,t,header.split()[0],len(stamps),len(owner),
                         len(before),len(after),len(missing),len(touched)])
        total += len(missing)
    for i in range(2):
        verify(bases[i],files[i],rows[i],histories[i],remote[i])
    assert files[0].keys()==files[1].keys()
    for k in files[0]:
        if k.endswith(".json"):
            assert files[0][k]==files[1][k]
    assert total>0
    return total


def main():
    assert __debug__ and sys.argv[2]==NEW
    changed = read(REPORT/"values.tsv")
    count = records = 0
    with (ROOT/"frames.tsv").open("x") as f,(ROOT/"removed.tsv").open("x") as g:
        frames,removed = [csv.writer(h,delimiter="\t",lineterminator="\n") for h in (f,g)]
        frames.writerow("test row step format ranks live previous current removed changed_ranks".split())
        removed.writerow("test row step owner point other_rank peer partner distance weight state source".split())
        for info in read(REPORT/"tables.tsv"):
            test,name = info["test"],info["file"]
            if name not in ("rules.tsv","pairs.tsv","snapshots.tsv"):
                continue
            left,a = table(info,"previous",OLD,"old_sha256")
            right,b = table(info,"current",NEW,"new_sha256")
            indices = sorted({int(r["row"]) for r in changed if r["test"]==test and r["file"]==name})
            assert len(indices)==int(info["changed"])
            assert indices==[i for i,(x,y) in enumerate(zip(a,b),1) if x!=y]
            total = 0
            for i in indices:
                total += compare(test,i,[left,right],[a[i-1],b[i-1]],frames,removed)
            print(test,len(indices),"changed rows",total,"removed")
            count += len(indices)
            records += total
            f.flush()
            g.flush()
    assert count==150
    print(count,"changed rows",records,"removals")


if __name__=="__main__":
    main()
