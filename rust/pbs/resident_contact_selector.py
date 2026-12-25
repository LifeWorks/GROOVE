"""Isolate the two original single-rate selector decisions in PBS copies only."""
from pathlib import Path
import sys

path = Path(sys.argv[1])/"src/reactions/find_which_reaction.cpp"
mode = sys.argv[2]
assert mode in ("index","rate","both")
src = path.read_text()
if mode in ("index","both"):
    gate = "if (oneRxn.conjBackRxnIndex > 0) {"
    assert src.count(gate) == 1
    src = src.replace(gate,gate.replace("> 0",">= 0"))
if mode in ("rate","both"):
    hit = """                        if (matches == 1) {
                            rxnIndex = oneRxn.relRxnIndex;
                            isStateChangeBackRxn = true;"""
    assert src.count(hit) == 1
    src = src.replace(hit,hit+"""
                            if (backRxns[oneRxn.conjBackRxnIndex].rateList.size() == 1
                                && oneRxn.rateList.size() == 1)
                                rateIndex = 0;""")
path.write_text(src)
