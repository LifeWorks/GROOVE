"""Installed import surface, in-process execution and optional-dependency behavior."""
import csv
import gzip
import inspect
from pathlib import Path
import sys
from unittest.mock import patch

import groove
from groove import compat, Simulation
from groove.nerdss_simulation import resolve_nerdss_executable
from groove.nerdss_simulation.executable import resolve_nerdss_executable as resolve

assert not {"matplotlib", "numpy", "pandas", "ionerdss"}.intersection(sys.modules)
assert resolve is resolve_nerdss_executable
assert not hasattr(groove, "not_exported")
import pytest

with patch.object(compat, "version", return_value="3.0.0"):
    with pytest.raises(ImportError, match="Expected ioNERDSS==2.2.5"):
        compat.reference()

from groove import Analyzer
from groove.analysis.io.parser import parse_copy_numbers

table = Path("one/DATA/copy_numbers_time.dat")
table.parent.mkdir(parents=True)
gz = Path("source/rust/tests/fixtures/io05") / (str(table) + ".gz")
table.write_bytes(gzip.decompress(gz.read_bytes()))
assert "ionerdss" not in sys.modules
with patch("subprocess.Popen", side_effect=AssertionError("expected in-process analysis")):
    rows = parse_copy_numbers(table)
    assert rows["A(c)"].tolist() == [3, 2, 3, 2, 3]
    csv_text = groove.analyze(["counts", "--column", "A(c)", str(table)])
    assert [int(r["A(c)"]) for r in csv.DictReader(csv_text.splitlines())] == [3, 2, 3, 2, 3]
    with pytest.raises(ValueError, match="absent.dat"):
        groove.analyze(["counts", "absent.dat"])
    with pytest.raises(TypeError):
        groove.analyze(None)
    assert inspect.isbuiltin(groove.analyze) and groove.analyze.__module__ == "groove._native"
print("PASS in-process reader, exception types, lazy imports and optional version guard")

ref = compat.reference()
with open("source/rust/reports/io05/audit/exports.tsv") as names:
    expected = {row["public_name"] for row in csv.DictReader(names, delimiter="\t")}
assert set(compat.PUBLIC) | {"Analyzer", "Simulation"} == expected == set(ref.submodules)
assert expected <= set(dir(groove))
for name in sorted(expected):
    obj = getattr(groove, name)
    if name in ("Analyzer", "Simulation"):
        assert obj.__module__.startswith("groove.") and obj is not getattr(ref, name)
    else:
        assert obj is getattr(ref, name) is getattr(compat, name)
    print(name, obj.__module__, obj.__name__)

import groove.analysis as analysis
import groove.analysis.visualization as vis
import groove.api as api
import groove.ode as ode
import groove.model as model
import ionerdss.analysis.visualization as reference_visualization
import ionerdss.ode as reference_ode

for name in reference_ode.__all__:
    assert getattr(ode, name) is getattr(reference_ode, name)
for name in reference_visualization.__all__:
    assert hasattr(vis, name)
    if name not in ("plots", "PlotStyle"):
        assert getattr(vis, name) is getattr(reference_visualization, name)
assert model.PlatonicSolidsModel is ref.platonic_solid_generator
assert api.compare_structure_to_design is ref.compare_structure_to_design
assert analysis.Analyzer is Analyzer
assert all(hasattr(analysis, name) for name in ref.analysis.__all__)
assert groove.Simulation is Simulation
print("PASS all 16 frozen names, two GROOVE implementations, 14 identities and subpackage exports")
