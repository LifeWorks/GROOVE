"""Exercise installed wheels against frozen ioNERDSS reference data."""
import json
from pathlib import Path
from shutil import copytree
import sys

import groove
import numpy as np
import pandas as pd
import pytest
from scipy.sparse import csc_array

from groove.analysis import Analyzer, DataLoader, LegacyPlotInterface
from groove.analysis.core.simulation import Simulation
from groove.analysis.processing import transitions as gn

from ionerdss import __version__ as reference_version
from ionerdss.analysis import Analyzer as Original
from ionerdss.analysis.processing import transitions as ref


def exact(a, b):
    np.testing.assert_array_equal(a, b, strict=True)


def compare(a, b):
    pd.testing.assert_frame_equal(a, b, check_exact=False, rtol=1e-14, atol=0.0)


def check_directory_behaviour(root):
    for name in (".", "left/one", "left/one/deeper", "left/one/deeper/over", "right/one",
                 "left/one/DATA/ignore"):
        (root / name / "DATA").mkdir(parents=True, exist_ok=True)
    loader = DataLoader(root)
    ref_loader = Original(root).loader
    for depth in range(4):
        actual = loader.discover_simulations(depth)
        expected = ref_loader.discover_simulations(depth)
        assert [(s.path, s.id) for s in actual] == [(s.path, s.id) for s in expected]
        assert all(s._data is None for s in actual)
    a = Analyzer(root)
    x = a.get_simulation("left/one")
    assert x.path == root / "left/one" and a.get_simulation(0).path == root
    with pytest.raises(KeyError, match="ambiguous"):
        a.get_simulation("one")
    with pytest.raises(KeyError):
        a.get_simulation("absent")
    for index in (-1, 4):
        with pytest.raises(IndexError):
            a.get_simulation(index)
    assert a.load_simulations() is a.simulations
    assert a.load_simulations([0, -1, "absent", "left/one"], time_frame=(0, 2)) == [a.simulations[0], x]
    assert x.data.transitions == x.data.lifetimes == []
    assert x.get_lifetimes(1) == [] and x.get_transition_matrix().size == 0
    assert x.data.hist_matrix.shape == (0, 0) and x.data.copy_numbers.empty
    empty = Original(root).get_simulation(0)
    compare(a.compute_free_energy(x), Original(root).compute_free_energy(empty))
    assert x.get_time_series({"B": 1})[1].shape == (0,)
    assert x.get_largest_size_time_series()[0].size == 0
    print("PASS traversal, relative IDs, typed exceptions, list selection and missing files")


def check_data(root):
    actual, original = Analyzer(root), Original(root)
    assert groove.Analyzer is Analyzer
    for name in ("one", "two"):
        a = Analyzer(root, kind="A" if name == "two" else None).get_simulation(name)
        r = original.get_simulation(name)
        assert a._data is None
        assert a.data is a.data
        pd.testing.assert_frame_equal(a.data.copy_numbers, r.data.copy_numbers, check_exact=True)
        exact(a.data.hist_times, r.data.hist_times)
        assert a.data.hist_comps == r.data.hist_comps
        assert isinstance(a.data.hist_matrix, csc_array)
        exact(a.data.hist_matrix.toarray(), r.data.hist_matrix.toarray())
        for query in ("A: 1.", {"A": 2}, [{"B": 1}, {"A": 1}], ["A: 1.", "A: 2.", "Z: 1."]):
            for ar, rr in zip(a.get_time_series(query), r.get_time_series(query)):
                exact(ar, rr)
        for method in ("get_average_size_time_series", "get_largest_size_time_series"):
            for args in ((), ("A",), (None, ["A"]), (["A"], "B", ["A"]), (None, None, "Z")):
                (t, arr), (tr, rr) = getattr(a, method)(*args), getattr(r, method)(*args)
                exact(t, tr)
                np.testing.assert_allclose(arr, rr, rtol=1e-14, atol=0, equal_nan=True)
        print("PASS exact columns, sparse histogram and series", name, a.data.hist_matrix.shape)
    s, r = actual.get_simulation("one"), original.get_simulation("one")
    assert len(s.data.transitions) == len(r.data.transitions) == 5
    for x, y in zip(s.data.transitions, r.data.transitions):
        assert x["time"] == y["time"]
        exact(x["matrix"], y["matrix"])
    assert s.data.lifetimes == r.data.lifetimes
    for size in (1, 2, 20, 21):
        assert s.get_lifetimes(size) == r.get_lifetimes(size)
    for bounds in (None, (3e-7, 9e-7), (0, 0), (3, 4)):
        exact(s.get_transition_matrix(bounds), r.get_transition_matrix(bounds))
    compare(actual.compute_size_distribution(s), original.compute_size_distribution(r))
    for kt in (1.0, 2.0, 1.0):
        e = actual.compute_free_energy(s, kt)
        assert actual.compute_free_energy(s, kt) is e
        compare(e, original.compute_free_energy(r, kt))
    for mat in (s.get_transition_matrix(), np.zeros((2, 2), dtype=int), np.array([])):
        compare(gn.compute_size_distribution_transition_matrix(mat),
                ref.compute_size_distribution_transition_matrix(mat))
        for symmetric in (False, True):
            compare(gn.compute_transition_probabilities(mat, symmetric),
                    ref.compute_transition_probabilities(mat, symmetric))
    with pytest.raises(ValueError, match="positive"):
        actual.compute_free_energy(s, 0)
    with pytest.raises(ValueError, match="square"):
        gn.compute_transition_probabilities(np.ones((3, 4), dtype=int))
    with pytest.raises(ValueError, match="multiple tracked"):
        actual.get_simulation("two").load()
    for kind, offset in (("A", 0), ("B", 16)):
        g = Analyzer(root, kind=kind).get_simulation("two")
        t = original.get_simulation("two")
        # bind.inp samples histograms every step and transitions every fifth step (#656).
        stamps = [float(f"{step}e-7") for step in range(11)]
        exact(g.data.hist_times, np.asarray(stamps))
        source = root / "two" / "DATA" / "transition_matrix_time.dat"
        headers = [float(line.split(":")[1]) for line in source.read_text().splitlines()
                   if line.startswith("time:")]
        assert headers == stamps[::5] == [0.0, 5e-7, 1e-6]
        for data in (g.data, t.data):
            assert [row["time"] for row in data.transitions] == headers
        for x, y in zip(g.data.transitions, t.data.transitions):
            assert y["matrix"].shape == (32, 16)  # #652 mixes A and B in the reference.
            exact(x["matrix"], y["matrix"][offset:offset+16])
    print("PASS 5 single and 6 type-specific frames, cumulative windows, lifetimes, "
          "statistics, undefined entries, zero counts, temperature cache")
    return actual


def check_refresh(root):
    copytree(root / "one", "refresh")
    sim = Simulation("refresh")
    before = sim.get_time_series("A: 1.")[1]
    Path("refresh/DATA").rename("refresh/saved")
    exact(before, sim.get_time_series("A: 1.")[1])
    sim.load()
    assert sim.data.hist_matrix.shape == (0, 0)
    print("PASS cached queries after moving files and explicit reload")


def check_estimates():
    for i in range(3):
        d = Path("ensemble") / str(i) / "DATA"
        d.mkdir(parents=True)
        (d / "copy_numbers_time.dat").write_text(f"Time (s),A\n0,4\n1,{1+2*i}\n")
    analyzer = Analyzer("ensemble")
    result = analyzer.ensemble(["0", "1", "2"], "A")
    assert list(result) == ["time_s", "column", "n", "mean", "sample_sd", "sem"]
    assert result["n"].tolist() == [3, 3]
    assert result["mean"].tolist() == [4., 3.]
    assert result["sample_sd"].tolist() == [0., 2.]
    assert result["sem"].tolist() == [0., 2/np.sqrt(3.)]
    files = [str(s.path / "DATA/copy_numbers_time.dat") for s in analyzer.simulations]
    raw = groove.analyze(["ensemble", "--json", *files])
    compare(result, pd.DataFrame(json.loads(raw), dtype=None).astype({"time_s": float,
            "mean": float, "sample_sd": float, "sem": float}))
    with pytest.raises(ValueError, match="repeated"):
        analyzer.ensemble(["0", "0"])
    with pytest.raises(KeyError):
        analyzer.ensemble(["0", "1", "unknown"])
    print("PASS statistical estimates, JSON, no silent loss of observations")


def check_figures(a):
    from matplotlib import pyplot as plt
    from PIL import Image
    from groove.analysis.visualization.config import PlotStyle
    PlotStyle.set_style("darkgrid", "notebook")
    assert plt.rcParams["font.size"] == 12
    sim = a.get_simulation("one")
    fig, axs = plt.subplots(2, 2)
    energy, bars, motion, heat = axs.flat
    assert a.plot.free_energy("one", ax=energy, color="purple") is energy
    assert energy.lines[0].get_color() == "purple"
    exact(energy.lines[0].get_ydata(), a.compute_free_energy(sim).free_energy.to_numpy())
    assert a.plot.size_distribution("one", ax=bars, log_scale=False) is bars
    assert bars.get_yscale() == "linear"
    exact(np.array([b.get_height() for b in bars.patches]),
          a.compute_size_distribution(sim).probability.to_numpy())
    assert a.plot.transitions("one", ax=motion) is motion
    mat = sim.get_transition_matrix()
    assert len(motion.lines) == 2
    exact(motion.lines[0].get_ydata(), ref.compute_transition_probabilities(mat).growth_prob.to_numpy())
    assert a.plot.heatmap("one", ax=heat, title="Test", cmap="magma") is heat
    assert not heat.yaxis_inverted() and heat.get_title() == "Test"
    exact(np.asarray(heat.collections[0].get_array()).reshape(mat.shape), np.log1p(mat))
    fig.tight_layout()
    fig.savefig("panels.png")
    with Image.open("panels.png") as img:
        assert img.width >= 640 and np.unique(np.asarray(img.convert("L"))).size > 64
    plt.close(fig)
    legacy = LegacyPlotInterface(a)
    for kind, y in [("line", "free_energy"), ("line", "probability"), ("hist", "count"), ("heatmap", "")]:
        ax = legacy.plot_figure(kind, x="size", y=y, simulations=["one"])
        assert ax.get_title() and ax.has_data()
        plt.close(ax.figure)
    with pytest.warns(UserWarning, match="Unsupported"):
        assert legacy.plot_figure("missing") is None
    empty = Analyzer("traversal").plot.heatmap()
    assert empty.texts[0].get_text() == "No data available"
    plt.close(empty.figure)
    print("PASS actual axes, style, bar heights, line and heatmap data, saved image and four legacy routes")


if __name__ == "__main__":
    print(groove.__file__, reference_version, sys.version)
    assert reference_version == "2.2.5"
    root = Path("observations")
    check_directory_behaviour(Path("traversal"))
    analyzer = check_data(root)
    check_refresh(root)
    check_estimates()
    check_figures(analyzer)

    # pandas infers timestamps from the input representation, including on a single frame.
    from groove.analysis.io import parser as reader
    from ionerdss.analysis.io import parser as reference

    for values in ("0,3\n", "0,3\n1,4\n", "0.0,3\n", "0,3\n1e0,4\n", ""):
        path = Path("timestamp.csv")
        path.write_text("Time (s),A\n" + values)
        pd.testing.assert_frame_equal(reader.parse_copy_numbers(path),
                                      reference.parse_copy_numbers(path), check_exact=True)
    print("PASS #674 empty, integer, fractional and exponent timestamp dtypes")

    path.write_text("Time (s),A,B\n0,1,3\n1,2,18446744073709551615\n")
    actual = reader.parse_copy_numbers(path)
    pd.testing.assert_frame_equal(actual, reference.parse_copy_numbers(path), check_exact=True)
    assert list(actual.dtypes.astype(str)) == ["int64", "int64", "uint64"]
    assert int(actual["B"].iloc[-1]) == (1 << 64) - 1
    print("PASS separate signed and unsigned columns with exact largest count")
