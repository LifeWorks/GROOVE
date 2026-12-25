"""Verify the exact prefix of each #222 continuation and compare each radius once."""
import argparse
import csv
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
original = here.parent/"9hq"
sys.path.insert(0, str(original))
import check as grid


def records(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def rate_markers(lines, prior):
    # Each run echoes its own rate. The wrapper also prints every
    # matching line from the previous log when it checks the prefix.
    found = [line for line in lines if line.startswith("Input rate ")]
    assert found == ["Input rate 10000000"]*(prior+1), (found, prior)
    return len(found)


def check(pbs=None, output=None):
    archived = records(here/"queue.tsv")
    receipts = records(here/"receipts.tsv")
    assert len(archived) == len(receipts) and archived
    assert len({r["job"] for r in receipts}) == len(archived)
    previous = "318478"
    markers = rate_markers((original/"reference.log.txt").read_text().splitlines(), 0)
    progress = original/"progress.tsv"
    manifest = (original/"reference.sha256").read_bytes()
    assert len(progress.read_text().splitlines()) == 220
    assert grid.digest(original/"plane-grid.tsv") == (original/"tables.sha256").read_text().split()[0]
    chain = ["job\tprior\texit\tprior_rows\tadded\treturned\tmissing\tprogress_sha256"]
    for index, (job, receipt) in enumerate(zip(archived,receipts)):
        assert all(job[k] == receipt[k] for k in ("test","job","queue"))
        assert job["script"] == "rust/pbs/plane_rows.pbs"
        assert job["variables"] == "REVISION="+grid.driver+",RATE=10000000,PRIOR_JOB="+previous+".bcm11"
        label = job["job"]
        if receipt["state"] != "F":
            assert index == len(receipts)-1 and receipt["exit"] == "-"
            print("Still in PBS", label, receipt["state"])
            break
        assert receipt["ended"] != "-" and receipt["cores"] == "32"
        assert receipt["exit"] in ("0","-29")
        before = progress.read_bytes()
        progress = here/(label+"-progress.tsv")
        assert progress.read_bytes().startswith(before) and progress.read_bytes().endswith(b"\n")
        saved = here/(label+"-manifest.sha256")
        assert saved.read_bytes() == manifest
        log = here/(label+".log.txt")
        lines = log.read_text().splitlines()
        assert lines[0] == "Testing "+grid.driver
        markers = rate_markers(lines, markers)
        assert all(line in lines for line in ("integrator.o: OK","survival_function.o: OK",
                                              "Computing 352 radii at k=2.5e+06"))
        prior = before.count(b"\n")
        rows = len(progress.read_text().splitlines())
        assert prior <= rows <= 352
        if receipt["exit"] == "0":
            assert rows == 352 and lines[-1] == "exit=0"
            radii, known = grid.reference(progress)
            complete = here/(label+"-rows.tsv")
            assert [tuple(map(float,line.split())) for line in complete.read_text().splitlines()] == [
                (r,known[grid.rates[2],i]) for i,r in enumerate(radii)]
            assert any(line.startswith(grid.digest(complete)+"  rows_") for line in lines)
        else:
            assert lines[-1] != "exit=0" and rows < 352
        if pbs:
            folder = pbs/(label+".bcm11")
            for name, path in (("progress.tsv",progress),("job.log",log),("manifest.sha256",saved)):
                assert (folder/name).read_bytes() == path.read_bytes()
        chain.append("\t".join(map(str,(label,previous,receipt["exit"],prior,rows-prior,rows,
                                         352-rows,grid.digest(progress)))))
        previous = label
    print("\n".join(chain))
    comparison = grid.compare(original/"plane-grid.tsv", progress)
    for name,data in [("chain.tsv","\n".join(chain)+"\n"),("comparison.tsv",comparison)]:
        if output is None:
            assert (here/name).read_text() == data, name
        else:
            (output/name).write_text(data)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pbs",type=Path)
    parser.add_argument("--output",type=Path)
    args = parser.parse_args()
    if not __debug__:
        raise SystemExit("enable assertions")
    check(args.pbs,args.output)
