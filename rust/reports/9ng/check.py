"""Check the 9ng rate comparisons with the original 9nc measurement definitions."""
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parent
test = runpy.run_path(str(BASE/"9nc/check.py"))
if __name__ == "__main__":
    test["header"]()
    test["check"](ROOT, "9ng")
    assert (ROOT/"stock.tsv").read_bytes() == (BASE/"9ne/rates/10.tsv").read_bytes()
    rows = test["rows"]
    key = test["key"]
    before, after = (rows(ROOT/(n+".tsv")) for n in ("stock", "diagnostic"))
    for a, b in zip(before, after):
        assert all(a[k] == b[k] for k in a if k != "return1" and not k.startswith("cpp_"))
    for name in ("stock", "diagnostic"):
        entries = rows(ROOT/(name+"_contacts.tsv"))
        assert [(key(e), int(e["step"])) for e in entries] == [(key(r), i) for r in before for i in (1, 2, 3)]
        for e in entries:
            t = int(e["step"])
            third = t == 3 and e["length"] == "3"
            assert e["state"] == ("P" if t == 1 else "R" if third and name == "diagnostic" else "Q")
            if t == 1:
                assert float(e["weight"]) == 1 and 0 < float(e["survival"]) < 1
            elif name == "stock" and t == 2:
                assert float(e["weight"]) > 1 and float(e["survival"]) < 0
            elif name == "stock" and third:
                assert float(e["weight"]) < 0 and float(e["survival"]) > 1
            elif name == "diagnostic" and third:
                assert float(e["weight"]) == 1 and 0 < float(e["survival"]) < 1
            else:
                assert e["weight"] == e["survival"] == e["separation"] == "-"
