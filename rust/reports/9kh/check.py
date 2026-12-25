"""Keep the two original build failures and all passing batch controls."""
import csv
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def read(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def main():
    jobs,receipts = read("queue"),read("receipts")
    expected = [("batches","c0496c60",0), ("collect","ad55d3a4",0), ("ranges","fc5dc0a6",18),
                ("metadata","9fa9383e",18), ("serial","9fa9383e",803),
                ("functional","9fa9383e",693), ("regions","9fa9383e",12)]
    assert len(jobs) == len(receipts) == len(expected)
    print("job\tsuite\trevision\texit\tpassed")
    for job,status,(name,rev,tests) in zip(jobs,receipts,expected):
        number = job["job"]
        assert all(job[k] == status[k] for k in ("job","test","queue"))
        assert job["test"] == name and job["variables"].startswith("REVISION="+rev)
        assert status["state"] == "F" and status["exit"] == ("0" if tests else "101")
        log = (here/(number+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1]+"\n")
        assert log.endswith("exit="+status["exit"]+"\n")
        assert sum(map(int,re.findall(r"test result: ok\. (\d+) passed",log))) == tests
        if not tests:
            assert ("E0277" if name == "batches" else "needless_range_loop") in log
        elif name != "regions":
            for case in ("an_empty_rigid_parent_accepts_two_new_types_in_one_batch",
                         "births_before_two_template_batches_keep_their_ids_after_stops_and_losses"):
                assert "test "+case+" ... ok" in log
        print(number,name,rev,status["exit"],tests,sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
