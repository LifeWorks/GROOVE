"""Diagnostic reference for #167, applied to a PBS-local copy only."""
import sys
from pathlib import Path

src=Path(sys.argv[1])/"src/reactions/initialize_molecule_after_transmission_reaction.cpp"
text=src.read_text()
assignment="            tmp.interfaceList[rxnIface.relIfaceIndex].stateIden = rxnIface.requiresState;"
assert text.count(assignment)==1
src.write_text(text.replace(assignment,"            if (!rxnIface.requiresState) continue;\n"+assignment))
