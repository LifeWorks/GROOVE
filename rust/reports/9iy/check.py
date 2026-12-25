"""Review the original catalytic turnover results and the preserved serial cuts."""
import csv
from itertools import product
from pathlib import Path
import re
from zipfile import ZipFile

here = Path(__file__).resolve().parent


def table(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check():
    jobs, receipts = table("queue"), table("receipts")
    assert len(jobs) == len(receipts) == 8
    for job, receipt in zip(jobs, receipts):
        assert all(job[k] == receipt[k] for k in ("job", "test", "queue"))
        i = job["job"]
        outcome = "1" if i in {"335844", "335845", "335846"} else "0"
        log = (here/(i+".log.txt")).read_text()
        assert receipt["state"] == "F" and receipt["exit"] == outcome
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        assert log.rstrip().endswith("exit="+outcome)
        if i in {"335841", "335842"}:
            total = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log)))
            assert total == (774 if i == "335841" else 665)
        if i in {"335844", "335846"}:
            _, layout, step, live, _, issued, *_ = map(int, (here/(i+".header.txt")).read_text().splitlines()[1].split())
            last = (here/(i+".counts.txt")).read_text().splitlines()[-1].split(",")
            assert layout == 18 and step == 10 and live == issued == int(last[1])+int(last[2])+int(last[-1])
            assert step != live
    expected = list(product(("2", "4", "7"), "cq", ("birth","loss","both"), ("split","mixed"), ("123","17")))
    print("reference\tcases\tbirths\tlosses\tchanges\tbond_samples\tcompared\tfresh\timport2\trx1_2\treturn2\timport3\trx1_3\treturn3")
    for name in ("standard", "diagnostic", "sphere"):
        results = table(name)
        assert [tuple(r[k] for k in ("sites","endpoint","mode","schedule","seed")) for r in results] == expected
        assert all(int(r["live"]) == 2+int(r["births"])-int(r["losses"]) and
                   int(r["losses"]) <= int(r["changes"]) and r["native2"] == r["native3"] == "1"
                   for r in results)
        if name == "standard":
            standard = results
        if name == "diagnostic":
            assert [list(r.values())[:10] for r in results] == [list(r.values())[:10] for r in standard]
        samples = [r for r in results if r["header"] != "na"]
        assert len(samples) == (24 if name == "sphere" else 72)
        fresh = sum(r["header"] == r["xyz"] == "1" and r["counts_diff"] == r["rng_diff"] == "-"
                    for r in samples)
        summary = [sum(int(r[k]) for r in results) for k in ("births","losses","changes","bonds")]
        for step in ("2", "3"):
            assert all(r["from_cpp"+step] in ("1","RX1","0") and r["to_cpp"+step] in ("0","1")
                       for r in samples)
        exchange = [sum(r[key+step] == value for r in samples) for step in ("2","3")
                    for key, value in (("from_cpp","1"),("from_cpp","RX1"),("to_cpp","1"))]
        print(name, len(results), *summary, len(samples), fresh, *exchange, sep="\t")

    with ZipFile(here/"serial-cuts.zip") as cuts:
        def endpoints(path):
            body = cuts.read("88/"+path+".txt").decode().split("#All Molecules and coordinates")[1]
            return re.findall(r"^\d+ ([01]) 0 \d+ ([UP]) ([01])$", body, re.M)[:4]
        a, b, c, d = endpoints("cpp-step1")
        assert [a, b, c, d] == [("0","U","0"), ("1","U","1"), ("0","U","1"), ("1","U","0")]
        assert [x[1] for x in endpoints("cpp-step2")] == list("PUUU")
        assert [x[1] for x in endpoints("rust-step2")] == list("UUPU")
        def counts(file):
            return [r.split(",")[1:] for r in cuts.read(file+".txt").decode().splitlines()[1:]]
        left, right = counts("88/rs"), counts("88/DATA")
        assert left[:3] == right[:3] and left[3] != right[3]
        for width in ("2", "4"):
            prefix = "287/"+width
            assert b" RX1 " in cuts.read(prefix+"-start.txt")
            assert (b" RX1 " in cuts.read(prefix+"-step5.txt")) == (width == "4")
            left, right = counts(prefix+"-native"), counts(prefix+"-return")
            assert left[:4] == right[:4]
            assert (left[4] == right[4]) == (width == "4")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
