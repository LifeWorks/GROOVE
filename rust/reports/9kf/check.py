"""Verify the retained #309 failure and fixed native/RX1 test inventories."""
import csv
from pathlib import Path
import re

here = Path(__file__).resolve().parent
case = "population_rules_enter_at_a_rigid_addition_and_survive_prefixes_and_rate_stops"


def rows(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    jobs, receipts = rows("queue"), rows("receipts")
    assert len(jobs) == len(receipts) == 5
    fixed = "3822f901672272ba80b310f2129b07de9c40e0df"
    expected = {"add": 15, "recover": 16, "serial": 801, "functional": 691, "regions": 12}
    assert [r["test"] for r in jobs] == list(expected)
    print("suite\tjob\texit\tpassed\tfailed")
    for job, receipt in zip(jobs, receipts):
        assert all(job[k] == receipt[k] for k in ("job","test","queue"))
        name, number = job["test"],job["job"]
        failing = name == "add"
        assert (receipt["state"],receipt["exit"]) == ("F","101" if failing else "0")
        rev = job["variables"].split(",")[0].split("=")[1]
        assert rev == ("7e9a2cedd9d148f708941d5244996dabfd67ed0f" if failing else fixed)
        text = (here/(number+".log.txt")).read_text()
        assert rev in text and text.endswith("exit="+receipt["exit"]+"\n")
        results = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed",text)
        passed, failed = (sum(map(int,col)) for col in zip(*results))
        assert (passed,failed) == (expected[name],int(failing)), (name,passed,failed)
        if name != "regions":
            assert "test "+case+" ... "+("FAILED" if failing else "ok") in text
        assert ("invalid encounter mobility" in text) == failing
        print(name, number, receipt["exit"], passed, failed, sep="\t")
