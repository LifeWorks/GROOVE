"""Check all rank and thread replacements against independent catalytic controls."""
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
import sys
import measure as m


def check(root):
    path = m.here/"segments.tsv"
    assert (m.here/"tables.sha256").read_text() == sha256(path.read_bytes()).hexdigest()+"  segments.tsv\n"
    if root:
        assert m.collect(root)==path.read_text()
    groups = defaultdict(list)
    for r in m.worker.read(path):
        assert r["group"] == r["shape"]
        groups[tuple(r[k] for k in ("group","variant","seed","schedule"))].append(r)
    assert Counter(k[0] for k in groups) == {key:32 for key in m.jobs}
    total = matched = files = paired = 0
    labels = {}
    for key, ref in m.controls():
        records = groups.pop(key)
        assert len(records)==20
        observed = {}
        for r, (name, engine, source, step, changes) in zip(records,m.worker.plan(1,3,between=True)):
            assert int(r["job"])==m.jobs[key[0]]
            assert (r["part"],r["engine"],r["reference"])==(name,engine,source)
            _, ranks, threads, local = m.worker.layouts[engine]
            assert [int(r[k]) for k in ("ranks","threads","local","step","changes")] == [
                ranks,threads,int(local),step,changes]
            total += 1
            files += int(r["files"])
            if source!="-":
                assert all(r[k]==observed[source][k] for k in
                           ("files","version","full_sha256","restart_sha256","physical_sha256"))
                matched += 1
                paired += int(r["files"])
            observed[name] = r
        assert observed["direct"]["restart_sha256"]==observed["tail"]["restart_sha256"]==ref["sha256"]
        assert observed["direct"]["physical_sha256"] == observed["imported"]["physical_sha256"]
        if key[0]=="point":
            assert observed["stage0"]["version"]==observed["stage1"]["version"]=="13"
        else:
            trace = ref["counts"], ref["xyz_sha256"], ref["mt_sha256"]
            assert labels.setdefault(key[1:], trace)==trace
    assert not groups and len(labels)==32
    assert (total,matched,files,paired)==(1920,1152,34208,21072)
    print(total, "segments,", matched, "matched worker runs,", paired, "paired files, 96 serial controls")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [PBS_ROOT]")
    check(Path(sys.argv[1]) if len(sys.argv)>1 else None)
