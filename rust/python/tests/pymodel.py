"""Use an installed package and the matching upstream read-only controls."""
import io
from contextlib import redirect_stdout
from pathlib import Path
import shutil
import sys

from groove import Simulation
from groove.nerdss_simulation.simulation import Simulation as Internal

assert "ionerdss" not in sys.modules
assert "numpy" not in sys.modules
assert Simulation is Internal

import pytest
import ionerdss

assert ionerdss.__version__ == "2.2.5"
fixtures = Path("source/rust/tests/fixtures")
project = Path("workspace")
sim = Simulation(project)
for before, after in [("model.inp", "parms.inp"), ("A.mol", "A.mol")]:
    shutil.copyfile(fixtures / "sites/replay" / before, project / after)
deck, template = project / "parms.inp", project / "A.mol"
raw = deck.read_text()
ref = ionerdss.Simulation(str(project))
with redirect_stdout(io.StringIO()):
    expected = ref.pull_parameter_file_information(str(deck))
    # #657. Preserve the actual upstream error on this exact input.
    with pytest.raises(ValueError, match=r"0\.010\.010\.01"):
        ref.pull_mol_file_information(str(template))
    spaced = (fixtures / "rigid/A.mol").resolve()
    original_mol = ref.pull_mol_file_information(str(spaced))
    original_rx = ref.pull_reaction_information(str(deck))
assert sim.pull_parameter_file_information(deck.resolve()) == expected
assert sim.pull_mol_file_information(spaced) == original_mol
compact = sim.pull_mol_file_information("A.mol")
assert compact == {"Name": "A", "checkOverlap": "true", "countTransition": "true",
                   "transitionMatrixSize": "20", "D": [0.01, 0.01, 0.01], "Dr": [0., 0., 0.]}
print("PASS #657 preserved upstream exception and verified compact and spaced vectors", compact)
r = sim.pull_reaction_information("parms.inp")
assert list(r) == list(original_rx)
equation = next(iter(r))
for key in ["onRate3Dka", "offRatekb", "sigma", "observeLabel"]:
    assert r[equation][key] == original_rx[equation][key]
assert r[equation]["norm1"] == [-0.051846, -0.002660, 0.998652]
assert sim.inventory("A.mol")[-1]["name"] == "q"
text = io.StringIO()
with redirect_stdout(text):
    sim.print_inp_file()
    sim.print_mol_parameters("A")
assert raw in text.getvalue() and template.read_text() in text.getvalue()
print("PASS common upstream dictionaries, bracketed vector forms, source positions and text views")

sim.modify_inp_file({"isSphere": True, "sphereR": 30})
sphere = deck.read_text()
assert sphere == raw.replace("WaterBox = [60, 60, 60]", "isSphere = true\n    sphereR = 30")
sim.modify_inp_file({"isSphere": True, "sphereR": 31})
assert deck.read_text().count("sphereR") == 1
sim.modify_inp_file({"WaterBox": [60, 60, 60]})
assert deck.read_text() == raw
for bad in [{"sphereR": 99}, {"isSphere": True, "sphereR": -4}, {"A": -1},
            {"nItr": 2, "unknown": True}, {"nItr": "3\nnItr = 5"}]:
    with pytest.raises(ValueError):
        sim.modify_inp_file(bad)
    assert deck.read_text() == raw
with pytest.raises(FileNotFoundError):
    sim.modify_mol_file("Missing", {"mass": 2})
sim.modify_inp_file({"a": 4, "nitr": 8, equation: {"onRate3Dka": 12.5}}, output="copy.inp")
assert raw == deck.read_text()
assert sim.pull_parameter_file_information("copy.inp")["A"] == "4"
assert sim.pull_parameter_file_information("copy.inp")["nItr"] == "8"
assert sim.pull_reaction_information("copy.inp")[equation]["onRate3Dka"] == "12.5"
sim.modify_mol_file("A", {"D": [0.02] * 3})
assert sim.pull_mol_file_information("A.mol")["D"] == [0.02] * 3
sim.add_interface_state("A", "c", ["U", "P"])
before = template.read_bytes()
assert before.endswith(b"state = c~U~P\n")
for states in (["AA"], ["U"], []):
    with pytest.raises(ValueError):
        sim.add_interface_state("A", "c", states)
    assert template.read_bytes() == before
print("PASS #655 round trip, repeated sphere edits, parameter and scoped edits, templates and failed writes")
