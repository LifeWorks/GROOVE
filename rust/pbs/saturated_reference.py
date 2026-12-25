"""Leave a certain live contact out of the next 3D survival list (#369)."""
from pathlib import Path
import sys

path = Path(sys.argv[1])/"src/reactions/determine_3D_bimolecular_reaction_probability.cpp"
text = path.read_text()
start = "            moleculeList[proA].currprevsep.push_back(R1);"
end = "            moleculeList[proA].currps_prev.push_back(1.0 - rxnProb * currnorm);"
assert text.count(start) == text.count(end) == 1
i = text.index(start)
j = text.index(end, i)+len(end)
lines = text[i:j].splitlines()
assert len(lines) == 6 and all("push_back(" in line for line in lines)
body = "\n".join("    "+line for line in lines)
path.write_text(text[:i]+"            if (rxnProb * currnorm < 1.0) {\n"+body+"\n            }"+text[j:])
