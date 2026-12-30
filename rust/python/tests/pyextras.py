"""Verify an installed wheel with exactly one of the user-facing extras."""
import ast
import gzip
from importlib.metadata import distribution
from importlib.util import find_spec
from pathlib import Path
import sys

import groove


def installed_files():
    dist = distribution("groove-nerdss")
    assert dist.version == groove.__version__ == "0.9.0"
    assert dist.metadata["Requires-Python"] == ">=3.10"
    names = {str(path): dist.locate_file(path) for path in dist.files}
    assert names["groove/py.typed"].is_file()
    root = ast.parse(names["groove/__init__.pyi"].read_text())
    public = {a.asname for node in root.body if isinstance(node, ast.ImportFrom)
              for a in node.names if a.asname}
    public.update(node.name for node in root.body if isinstance(node, (ast.FunctionDef, ast.ClassDef)))
    expected = set(groove.__all__) - {"__version__"}
    assert public == expected, (sorted(expected - public), sorted(public - expected))
    assert isinstance(groove.ModelProject, type)
    licenses = [path for name, path in names.items() if ".dist-info/licenses/" in name]
    assert (Path("source") / "LICENSE").read_bytes() in [p.read_bytes() for p in licenses]
    assert names["groove/_tk.py"].read_bytes() == (Path("source") / "gui.py").read_bytes()
    assert find_spec("ionerdss") is None
    assert not {"numpy", "scipy", "pandas", "matplotlib"}.intersection(sys.modules)
    print("PASS metadata, GPL text, public type names, editor and optional imports")


def check(mode: str):
    installed_files()
    src = Path("source/rust/tests/fixtures/io05/one/DATA")
    output = Path(mode) / "one/DATA"
    output.mkdir(parents=True)
    for table in src.glob("*.gz"):
        (output / table.stem).write_bytes(gzip.decompress(table.read_bytes()))
    rows = groove.discover(output.parent)
    assert rows == [(output.parent, "one", ".")], rows
    assert "A(c)" in groove.analyze(["counts", str(output / "copy_numbers_time.dat")])
    if mode == "bare":
        assert all(find_spec(m) is None for m in ("numpy", "pandas", "matplotlib", "scipy"))
        try:
            groove.Analyzer
        except ImportError as error:
            assert "analysis extra" in str(error)
        else:
            raise AssertionError("expected base-only install")
        return
    analyzer = groove.Analyzer(output.parent)
    sim = analyzer.get_simulation(0)
    assert sim.data.copy_numbers["A(c)"].tolist() == [3, 2, 3, 2, 3]
    assert sim.data.hist_matrix.shape[0] == 5
    if mode == "analysis":
        assert find_spec("matplotlib") is None
        return
    import numpy as np

    axis = analyzer.plot.size_distribution("one")
    expected = analyzer.compute_size_distribution(sim)
    np.testing.assert_array_equal([p.get_height() for p in axis.patches], expected.probability)
    chart = output.parent / "distribution.png"
    axis.figure.savefig(chart)
    assert chart.read_bytes().startswith(b"\x89PNG")
    if mode == "plots":
        assert find_spec("ipykernel") is None


if __name__ == "__main__":
    check(sys.argv[1])
    print("PASS isolated", sys.argv[1])
