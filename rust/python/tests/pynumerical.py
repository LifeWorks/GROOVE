"""Typed optional numerical interfaces on elementary mathematical controls."""
import csv
from pathlib import Path
from unittest.mock import patch

from PIL import Image
import numpy as np
import pytest

import groove as g
from groove.ode import ReactionStringParser
from groove.ode.ode_pipeline import calculate_ode_solution
from groove.ode.system_ode_generator import ReactionSystem, SimpleReaction, generate_ode_model_from_system
from groove.gillespie_simulation import simple_gillespie as counts
from ionerdss.gillespie_simulation import simple_gillespie as reference
from ionerdss.ode import ode_pipeline as baseline
from ionerdss.ode import system_ode_generator as graph

equal = np.testing.assert_array_equal
assert g.run_ode_pipeline is baseline.run_ode_pipeline
assert calculate_ode_solution is baseline.calculate_ode_solution
assert generate_ode_model_from_system is graph.generate_ode_model_from_system
parser = ReactionStringParser()
names, rates, before, after = parser.parse_reaction_strings(["A -> B, k1", "B -> A, k2"])
equal(names, ["A", "B"])
equal(rates, ["k1", "k2"])
equal(before, [[1, 0], [0, 1]])
equal(after, [[0, 1], [1, 0]])
cube, _ = g.platonic_solid_generator.create_solid("cube", radius=10., sigma=1.)
with pytest.raises(ValueError, match=r"exceeding max_complex_size"):
    generate_ode_model_from_system(cube, max_complex_size=0)
print("PASS parser order, both symbolic directions, graph type and documented enumeration guard")

system = ReactionSystem()
system.reactions.append(SimpleReaction("A -> B, k1", .5))
config = g.ODEPipelineConfig(
    initial_concentrations={"A": 1.}, t_span=(0., 1.), solver_method="RK45",
    atol=1e-10, plot_sample_points=21)
t, y, names, files = g.run_ode_pipeline(system, Path("numeric"), config=config)
t0, y0, names0 = baseline.calculate_ode_solution(system, vars(config))
equal(t, t0)
equal(y, y0)
equal(names, names0)
equal(names, ["A", "B"])
equal(t, np.linspace(0., 1., 21))
decay = np.exp(-.5*t)
expected = np.column_stack((decay, 1 - decay))
assert y.shape == (21, 2)
np.testing.assert_allclose(y, expected, atol=1e-5, rtol=0)
np.testing.assert_allclose(y.sum(axis=1), 1, atol=8*np.finfo(float).eps, rtol=0)
with files["csv"].open() as stream:
    header, *rows = csv.reader(stream)
assert header == ["time", "A", "B"]
equal(np.array(rows, dtype=float), np.column_stack((t, y)))
with Image.open(files["plot"]) as image:
    assert image.format == "PNG" and image.width > 300 and image.convert("RGB").getcolors(50) is None
    print("PASS exact reference and CSV, analytic maximum", np.max(abs(y - expected)),
          "invariant maximum", np.max(abs(y.sum(axis=1) - 1)), "PNG", image.size)

case = dict(max_time=3., y_init=np.array([3, 0]), reactant_matrix=before,
            product_matrix=after, rate_constants=np.ones(2), volume_corrected=True)
seed = 5
with pytest.raises(UnboundLocalError, match="iterator"):
    reference.run_Gillespie_repeats(2, seed=seed, **case)
with pytest.raises(UnboundLocalError, match="propensities"):
    reference.run_Gillespie(seed=seed, **case)
with np.errstate(divide="ignore", invalid="ignore"):
    with pytest.raises(ValueError, match="NaN"):
        reference.run_Gillespie(seed=seed, full_update_scheme=True,
                                **(case | {"y_init": np.array([0, 0])}))
assert counts.calculate_propensity is reference.calculate_propensity
assert counts.align_gillespie_simulations is reference.align_gillespie_simulations
for interval in (1, 2):
    states, times = reference.run_Gillespie(seed=seed, record_interval=interval,
                                           full_update_scheme=True, **case)
    for flag in (True, False):
        y, t = counts.run_Gillespie(seed=seed, full_update_scheme=flag,
                                    record_interval=interval, **case)
        equal(t, times)
        equal(y, states)
        assert np.all(np.diff(t) > 0) and len(y) > 1 and np.all(y.sum(axis=1) == 3)
    np.random.seed(seed)
    y, t = counts.gillespie_simulation(3., case["y_init"], before, after,
                                       np.ones(2), record_interval=interval)
    equal(t, times)
    equal(y, states)
    print("PASS #661 exact states, times, legacy, both update flags, interval", interval,
          "recorded", len(times))
with patch("numpy.random.rand", side_effect=AssertionError("unexpected draw")):
    y, t = counts.run_Gillespie(**(case | {"y_init": [0, 0]}))
    equal(y, [[0, 0]])
    equal(t, [0.])
y, t = counts.run_Gillespie(100., [2, 0], before[:1], after[:1], [1.],
                            volume_corrected=True, record_interval=3, seed=seed)
equal(y, [[2, 0], [1, 1], [0, 2]])
assert np.all(np.diff(t) > 0) and t[-1] < 100.
with pytest.raises(ValueError, match="nonnegative"):
    counts.run_Gillespie(**(case | {"rate_constants": [-1., 1.]}))
print("PASS #662 absorbing state reached before the horizon, no fictitious final event", t.tolist())
np.random.seed(seed)
traces = [reference.run_Gillespie(full_update_scheme=True, **case) for _ in range(2)]
assert not np.array_equal(traces[0][1], traces[1][1])
grid = np.linspace(0., 3., 13)
target = np.array([[np.interp(grid, tt, single) for single in yy.T] for yy, tt in traces])
target = target.transpose((0, 2, 1))
for progress in (False, True):
    times, values = counts.run_Gillespie_repeats(2, progress, grid, **case, seed=seed)
    equal(times, grid)
    equal(values, target)
    np.testing.assert_allclose(values.sum(axis=2), 3, atol=4*np.finfo(float).eps, rtol=0)
times, values = counts.run_Gillespie_repeats(2, **case, seed=seed)
equal(times, traces[0][1])
equal(values[0], traces[0][0])
times, values = counts.run_Gillespie_repeats(0)
assert times.size == 0 and values == []
print("PASS #660 zero repeats, seeded independent traces, progress on/off and exact interpolation")
