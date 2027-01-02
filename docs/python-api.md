# Python guide and API

## Read experiment records

For [several saved counts](experiment-review.md#read-a-copy-elsewhere), use
`ex = groove.Experiment(path)` and the following read-only methods.

| Call | Result |
|---|---|
| `ex.columns()` | Ordered names, roles, primary and source. `verified_tasks` counts live tables checked. A plan or archive opens zero original tables. |
| `ex.review(columns=None, *, row=None, time=None, last=False, partial=False)` | Dictionary with ordered per-column observations, groups and slopes. Omit the list for the planned column on a live study or all stored columns offline. Pass a list or tuple of distinct literal names. |
| `ex.review_summary(view)` | A list of records keyed by column, role, group and sample, suitable for a DataFrame. Unavailable statistics remain `None`. |

Choose one positive one-based row, an exact printed time string or `last=True`,
or omit all three. `partial=True` permits descriptive live results. Request
a stored row explicitly for a legacy single-row export. A legacy report has
no new segment trace. A report omitting the primary supports `review()`
for the saved columns. `compare()` still asks for the primary and raises
`ValueError` if it was omitted. Use a list instead of a bare column string
to avoid `TypeError`. Invalid names, unavailable rows and inconsistent
bundles raise `ValueError`. [Run the multi-column Notebook](examples/experiment-review.ipynb).

`groove.Experiment(path)` opens a frozen plan, study or [export](experiments.md#review-bundle). The `plan` property is a detached dictionary. A plan file alone has no status or results. From a study or an export containing the primary use `status()`, `compare()` and `summary()`. The last returns rows for a data frame. `compare(partial=True)` and `summary(partial=True)` can describe an unfinished study. Check the complete flag, exclusions and row numbers in the comparison. Missing files and inconsistent IDs raise exceptions. No reading operation starts a solver.

The [Notebook](examples/experiments.ipynb) reads the [tutorial](experiments-tutorial.md) export. The base wheel suffices for the dictionaries. Add the notebook profile for the interactive example.

[Supported interfaces and upgrade guidance](compatibility-policy.md) · [How to cite a run](citing.md)

[GROOVE Studio](README.md#groove-studio) · [Installation](getting-started.md)

[Install](python-installation.md) · [Migrate a script](migrating-from-ionerdss.md)
· [Notebook](examples/analysis.ipynb) · [Implementation boundary](../rust/PYTHON_BINDINGS.md)

Use the [native workbench](studio.md) for point-and-click operations.
The [3D viewer](studio-trajectory.md) opens the same run directory
without requiring a Python interpreter. The Python movie and exchange
interfaces retain their own dependency profiles.
Existing scripts and Jupyter notebooks can keep the same imports.
Both interfaces read the same saved run layout and sampled clock.

Import `groove` from the locally installed wheel. The name
`groove.Simulation` manages a project. The objects returned by
`groove.Analyzer` represent saved runs. A separate executable is only
needed to simulate. The reader, model checker and calculations run in
the interpreter process.

## Choose dependencies by task

Use `Simulation` with the base installation. Add `analysis` for `Analyzer`,
`movie` for `render_trajectory_movie` or `simularium` for
`convert_simularium`. These four names have independent routes. Installing
`compat` restores the original external objects, including its two media
functions. To force the independent route in a mixed installation use
`groove.media` or pass `backend="studio"` to `Trajectory.movie` or
`Trajectory.simularium`. The corresponding media dependencies are still
needed. See the [API map](../rust/IONERDSS_API_MAPPING.tsv).

## Read an existing simulation

Run the [two-replica example](analysis.md#check-one-result-first), then
start Python in that same working directory with the analysis profile.

```python
from pathlib import Path
import groove as g

root = Path("replicas")
print(g.discover(root))
study = g.Analyzer(root)
first = study.get_simulation("1")
seconds, pairs = first.get_time_series({"A": 2})
assert pairs.tolist() == [0, 1, 0, 1, 0]
assert first.get_transition_matrix().shape == (20, 20)
print(study.compute_size_distribution(first))
print(study.compute_free_energy(first, temperature=1.0))
summary = study.ensemble(["1", "2"], columns=["A(c)"])
summary.to_csv("estimates.csv", index=False)
```

The five consecutive estimates of the free c-site count `A(c)` have means 3, 2.5, 3,
2.5 and 3. At the second observation the sample deviation is √0.5 and the
standard error is 0.5. This small example verifies arithmetic. Two runs
alone do not establish convergence.

## Choose the right entry point

| Call | Result or behavior |
|---|---|
| `g.check_model(path, optimized=False)` | Last iteration of a valid deck, including template checks. Use the matching profile. |
| `g.analyze(args)` | Text output from the Rust data reader, including the CSV header or JSON array. Supply arguments without the executable name. |
| `g.discover(root, max_depth=3)` | Tuples of path, basename and relative key for each directory containing DATA. The root has key `.`. |
| `g.DataLoader(root).discover_simulations()` | Lazy simulation objects. A direct solver output should be placed under a directory named DATA for this interface. |
| `g.Analyzer(root, kind=None, max_depth=3)` | Discovery and the `plot` facade. Supply a molecule type for multi-type histories. |
| `study.get_simulation(selector)` | Exact selector. Integer 1 means the second discovered entry. String `"1"` means a name. Use a relative path for duplicate names. |
| `study.load_simulations(selectors)` | Compatibility selection skips unavailable IDs. The optional `time_frame` parameter has no effect on this list. |
| `first.data` and `first.load()` | Read once on demand or explicitly refresh after files change. Counts are a DataFrame, histogram values a SciPy CSC array, times a NumPy array and histories lists of records. |
| `first.get_time_series(query)` | Seconds and exact composition counts. A list of queries returns a series per composition with singleton dimensions squeezed. |
| `first.get_largest_size_time_series()` and `first.get_average_size_time_series()` | Seconds and sizes. The optional `include`, `exclude` and `only_count_these` filters control selection and weighting. |
| `first.get_transition_matrix(time_range=None)` | Last cumulative matrix or the difference inside an inclusive pair of times. An empty history or fewer than two snapshots in a requested window gives an empty array. |
| `first.get_lifetimes(size)` | Observed durations in seconds from the last lifetime record. |
| `study.compute_free_energy(first, temperature=1.0)` | Derived DataFrame. The positive energy multiplier participates in caching. |
| `g.ensemble(files, columns=None)` | Aligned count estimates. At least two independent inputs. Missing or ambiguous IDs in `study.ensemble` raise errors. |
| `study.plot.size_distribution("1")` | Matplotlib axes. Also see `free_energy`, `transitions` and `heatmap`. Each accepts `ax=`. |
| `g.Trajectory("replicas/1")` | Saved trajectory and timestamps. [Playback, movies and exchange](visualization.md) have separate dependencies. |

Direct model and reader failures raise `ValueError` with context.
Unknown names and invalid numerical selectors raise `KeyError` and
`IndexError`. Missing optional dependencies give `ImportError`. A
failed solver process raises `RuntimeError` with log context. Consult
`project.status()` and the individual run directories before retrying.

## Launch a simulation

[The complete runnable example](examples/replay.py) creates a new
project with `parms.inp`, `A.mol` and `fixCoordinates.pdb`. It launches
two processes, checks the seeds in the records, reads the saved data and
exports `ensemble.csv`. The [installation example](python-installation.md)
runs this script. Allocate at least two CPU slots and use an unused project
directory. For an existing model, set `project.parmfile` to its relative
filename. The method returns a list of run records in requested order.

```python
import groove
project = groove.Simulation(".")
project.parmfile = "model.inp"
records = project.run_new_simulations(
    [1, 2], sim_dir="python-runs", coordinate="coords.txt",
    seeds=[123, 124], jobs=2, parallel=True, until=2, progress=False,
)
finished = project.run_restart_simulations(
    [1, 2], sim_dir="python-runs", restart_sim_name="finish",
    parallel=True, jobs=2, progress=False,
)
assert [r["initial_seed"] for r in finished] == [123, 124]
assert all(r["seed"] is None for r in finished)
```

This uses `groove` on PATH. To select an executable explicitly pass
`nerdss_path` to each launch. For another continuation, give
`restart_from="finish"` and a new segment name. Use
[the study driver](studies.md) for PBS resources and MPI layouts.
Keep the full run tree to preserve provenance.

## Model files and System records

The [base wheel example](studio-model-projects.md#python-equivalent) uses
`groove.ModelProject`. Pass an input and optional `coordinates=`. The
`optimized=True` option selects the NERDSS 1.4 profile. Use `files`,
`geometry` and `inventory()` for inspection. `edit(name, value, file=...)`
and `with_text(file, text)` return a new checked model. `open` and
`from_json` read a snapshot from a path or string. `save` creates a file,
`to_json` returns text and `export` returns the new input path.

For an ioNERDSS 2.2.5 record use `groove.SystemRecords.from_json(path)`
or `from_dict(data)`. The record view needs only the standard library.
It exposes saved names, units and linked records. `get_summary()` and
`validate_system()` operate on those records. A valid set of links
alone cannot establish that a model is suitable for simulation.

## Optional scientific modules

Use `groove.load_system` and `groove.system_from_dict` for the
[record round trip](modeling.md). With `compat` installed, `System` is the
original upstream class and the loaders reconstruct provider objects.
Without it, `System` aliases `SystemRecords` for inspection. The ODE
pipeline, original object methods and specialized graphics retain their
optional dependencies. The adapter under
`groove.gillespie_simulation.simple_gillespie` retains the optional
scientific provider for weight evaluation and draws. See the
[mathematical controls](../rust/reports/io05/numerical/) for the
reference cases, interpolation, units and corrected termination.
No general translation of arbitrary notebook code is implied.
