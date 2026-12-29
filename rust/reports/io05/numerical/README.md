# Optional numerical solvers

[PBS receipts](receipts.tsv) · [Test](../../../python/tests/pynumerical.py)
· [Implementation](https://github.com/LifeWorks/GROOVE/commit/64e1cfc8c65aee561b148a63dad17f12014f4529)
· [Installed-wheel output](378378.log.txt)

## Reference controls

[378375](378375.log.txt) used [the unmodified package](378375.case.py)
from the [2.2.5 environment](../environment/). Both zero and two repeats
hit the unassigned iterator [#660](https://github.com/LifeWorks/GROOVE/issues/660).
The job stopped at the default single-run unassigned propensity
[#661](https://github.com/LifeWorks/GROOVE/issues/661).
[378376](378376.log.txt) ran all three original
[ODE tests](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/developer_tests/unit/ode_solver/test_ode_solver.py)
and a [full-update control](378376.case.py). An empty state gave a division
by zero and an invalid probability vector in the latter
[#662](https://github.com/LifeWorks/GROOVE/issues/662).

## Ordinary differential equations and symbolic input

378378 verified both directions of A ⇄ B with their exact ordered labels and
stoichiometric arrays. The geometric object is the existing upstream cube.
A zero graph enumeration limit on this nonempty object exercised the
documented exception. The solver, parser, graph function and configuration
remain optional upstream types.

For A → B with coefficient 0.5 and initial state (1, 0), the exact values
are exp(−t/2) and 1 − exp(−t/2). Compare 21 equally spaced times from 0 to 1.
Use the same RK45 solver, default relative tolerance and requested absolute
tolerance 1e−10 for the direct and wrapped calls. The returned time, names,
concentrations and [CSV numbers](ode_results.csv) matched exactly.
For this unit initial value the separate analytic bound of 1e−5 absolute
is one hundredth of the default 1e−3 relative scale. The measured maximum
error was 3.716e−6. The total deviated from 1 by at most one binary64 epsilon
(allowed eight). A decoded [PNG](ode_results.png) contained nonconstant pixels
at 2549 × 1651. The portable table normalizes CSV line endings only.

## Discrete count process

The [Rust event loop](../../../python/src/events.rs) owns the history and
stopping rules. The [adapter](../../../python/python/groove/gillespie_simulation/simple_gillespie.py)
keeps the original weight function and NumPy stream, recomputing weights
at every event for either update flag. Progress has no effect on sampling.
Optional rates and interpolation remain in the pinned package. This process
does not use GROOVE's particle generator.

With seed 5 and three counts in two states, both flags and the historical
call matched exact event times and states from the reference full update.
Intervals one and two yielded 10 and 6 records. Sampling follows the
original first-event convention including a selected step past the horizon.
For independent draws within a group the seed initializes the stream just
once. Both repeated histories matched direct sequential calls on the default
grid and a 13-point grid. The first trajectories differ, as required.
The sum is three at every event and after interpolation to rounding error.

An empty state has zero event weight. It returns its initial sample with no
draw. A terminal state between two scheduled observations retains its actual
arrival at 2.32894847362909, without a fabricated event at the time limit
100. Negative rates remain an error. Neither external repository was changed.
Original outputs for all three jobs are retained under `target/pbs/<job>.bcm11`.
