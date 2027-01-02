# GROOVE command reference

Run `groove --help` for the workflow menu and the historical solver flags.
`groove --version` reports the installed version. `groove doctor` reports
the executable location and nearby tools. Finding a launcher on PATH does
not prove its MPI version. Use `groove study doctor` in an installed package
to verify the package manifest and its matching runtime.

Use `groove model example --out DIR` with a **new** directory to
create a [writable example](first-project.md). The command prints the
same JSON summary as `groove model unpack`. See the [1.x policy](compatibility-policy.md)
for scripting, error handling and upgrades.

## Experiment commands

For an existing `study`, first use `groove experiment columns study`.
Use `groove experiment compare study --column 'A(c)' --column 'A(q)' --row 2`
for an ordered selection. Use `export` with the same flags and `--out NEW_DIR`
for a [portable result](experiment-review.md). Omit all `--column` options
to preserve the planned single-column format. `--last`, `--row` and
`--time` are mutually exclusive. All saved rows are included by default.

Follow the [worked example](experiments-tutorial.md) for Bash, Fish and PBS. Use
`create`, `inspect` and `preview` before `run`. Check `status` before `stop`,
`resume`, `retry`, `continue` or `replay`. Use `compare` to read results and
`export` to write a new review folder. All successful experiment actions emit
JSON. The [command table](experiments.md#execution-and-recovery) lists required arguments.

## A short reproducible run

Use a fresh copy of the [replay input](../rust/tests/fixtures/sites/replay/)
with `model.inp`, `A.mol` and `coords.txt`. Run inside a compute allocation
on Kodiak. These lines work in Bash and Fish.

```bash
groove model edit model.inp --set nItr=7 --out longer.inp
groove check longer.inp
groove run model.inp -c coords.txt -s 123 --out direct
groove analyze counts --column 'A(c)' direct/copy_numbers_time.dat > counts.csv
groove plot counts.csv --y 'A(c)' --title 'Sites & time' --y-label 'Count' --ylim 0 4 --out counts.svg
```

The [complete example](examples/workflow.sh) includes a model edit,
a split run, two independent runs, result discovery and a summary. Use
a new working copy for each invocation. [PBS 378370](../rust/reports/io05/cli/)
compares results from Bash and Fish.

## Command groups

| Question | Entry point | Output |
|---|---|---|
| Which components are installed? | `groove doctor --json` | Read-only interpreter, wheel, runner and MPI inventory |
| Can I port an old project? | `groove migrate inspect docs/migration-examples` | [Static migration report](migration-tool.md) with the base wheel |
| How do I inspect a trajectory? | `groove studio --native --trajectory replicas/1` | [3D playback, picking and export](studio-trajectory.md) |
| How can I view results without Python? | `groove studio --native replicas` | [Native result tables and charts](studio.md#explore-with-rust) |
| What is in my model? | `groove model show --json model.inp` | Ordered fields with source lines, section, reaction and value |
| How can I change one field? | `groove model edit model.inp --set nItr=7 --out longer.inp` | Validated sibling file |
| Is this deck usable? | `groove check longer.inp` | Validation result and solver warnings |
| How do I compare conditions? | `groove experiment --help` | [Frozen plans, selective recovery and group statistics](experiments.md) |
| Where did a run stop? | `groove batch status replicas` | JSON array of recorded attempts |
| Can I continue? | `groove restart model.inp -r first/restart.rsdat --out second` | New segment using the saved generator state |
| Which runs have DATA? | `groove inspect --json replicas` | JSON with index, id, relative path and path |
| Which fields can I plot? | `groove analyze counts --help` | Syntax for the selected reader |
| How can I combine results? | `groove export join counts first/copy_numbers_time.dat second/copy_numbers_time.dat` | CSV with one copy of the shared endpoint |
| What can I convert? | `groove convert --help` | Reader catalog, including XYZ and rank-file conversion |
| How do I install or submit a packaged study? | `groove study --help` | The optional Python study driver's commands |

`analyze`, `export` and `convert` share the [data readers](../rust/DOWNSTREAM.md).
Always redirect data separately from stderr. Discovery, ensemble, model inventory,
batch status, diagnosis and migration reports support JSON.
`groove batch` can run several local processes inside a PBS job. Set
`--jobs` to fit the allocation. It does not submit PBS jobs.

See [compatibility](cli-migration.md), [studies](studies.md) and
[installation](getting-started.md).

## Portable inputs

Use `groove model pack` to assemble an input, referenced templates and optional
initial coordinates. `model summary` reads the snapshot. `model edit` makes a
checked copy. `model unpack` writes a new directory. See the [complete
example](studio-model-projects.md#terminal-equivalent) and [restart rules](studio-restart.md).

## Optional commands

`groove movie --help`, `groove convert simularium --help` and
`groove gui --help` work in the serial distribution. `groove studio`
prefers `groove-studio` when installed. `groove gui` keeps the Python default.
The `--native` option requires `groove-studio`.
Use `groove studio --native --check-display` to verify an OpenGL frame.
Use `groove studio --qt` to request the established Qt window explicitly.
See [the desktop tutorial](studio-tutorial.md).
Movie, migration and Python desktop actions start the installed Python wheel in the environment chosen by
`GROOVE_PYTHON`, falling back to `python3`. See [charts and trajectories](visualization.md)
for runnable examples, input requirements and the GUI workflow.
