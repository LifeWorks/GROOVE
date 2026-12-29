# Analyze GROOVE output

For 0.5.0, `groove analyze`, `groove export` and the native operations of
`groove convert` use these readers directly. Start with [the analysis
walkthrough](../docs/analysis.md) for replicas, [visualization](../docs/visualization.md)
for charts and exchange, and [Python](../docs/python-api.md) for
in-process operations. The historical `nerdss-data` commands still work.

Use `nerdss-data` from the same installation as the solver. For a first
run, [read the counts and join a restart](../docs/getting-started.md#resume-and-compare).
Keep the original model and checkpoints with the output.

| Input | Task |
|---|---|
| `copy_numbers_time.dat` or `histogram_complexes_time.dat` | [Select time series](#extracting-multiple-series) |
| Consecutive segments of one run | [Join counts, histograms or XYZ frames](#joining-consecutive-restart-segments) |
| `trajectory.xyz` and a model | [Extract a PDB frame](#converting-a-trajectory-frame-to-pdb) |
| [Rank tables and CIF files](mpi/README.md#partitioned-output) | [Combine a rank frame](#combining-a-rank-frame) |
| A distributed run directory | [Read spatial owner data](#files-from-spatial-owners) |
| A serial C++ text checkpoint | [Extract or edit fragments](#serial-checkpoint-fragments) |

The serial runner writes to the directory supplied with `--out`.
Deterministic MPI can also emit rank files. Combine simultaneous rank
data separately from consecutive time segments.

## Inventory at the C++ baseline

| Component | File contract and current scope |
| --- | --- |
| `python_scripts/plot_copy_numbers_time.py` | Sums column 1 of four hard-coded rank CSV files by time. Rank mode places these files under `DATA`. For repeated rounded times, preserve row order when combining ranks. |
| `python_scripts/mergePDB.py`, `plotPDB.py` | Assume four rank-prefixed PDBs and `PDB/mergePDB`. The current C++ MPI writer emits CIF. Standard Rust PDB files are already global. Use [merge-cif](#combining-a-rank-frame) for the current MPI format. |
| `helper_scripts/pull_complex*.py`, `pull_1col.py`, `pull_2col.py`, `clat_*.py` | Use fixed species names, fixed column positions or historical iteration headers. The native histogram records time in seconds and a row for each nonempty composition. Use [multiple series](#extracting-multiple-series) to reproduce the eight time columns from the historical reader. |
| `helper_scripts/write_pdb_from_xyz.py` | Assumes fixed site multiplicity, a literal space separator and three placeholder atoms. [Convert a native frame](#converting-a-trajectory-frame-to-pdb) with the original model and `nerdss-data xyz-pdb`. |
| `helper_scripts/concatenate_files.py`, `combine_MABMruns.bsh` | Join selected historical output tables. Consecutive native restart segments both include the shared endpoint. Appending segments and summing simultaneous rank counts require different operations. |
| `helper_scripts/get_crds_complex.py`, `remove_*.py`, `gen_delete_*.bsh` | Extract [serial checkpoint fragments](#serial-checkpoint-fragments). Both shell workflows use `nerdss-data restart-edit` for current records. The two historical Python pairs consume older fragments. |
| `helper_scripts/clean_push.bsh`, `text_search.bsh` | Repository housekeeping and text search. Outside the simulation file formats. |
| `gui.py` | Generates parameter and molecule files. Run validation on exported models before starting a trajectory. |
| `MATLAB_functions` | Seven coordinate, rotation, time-step and plotting routines. No direct runtime file reader was identified. |
| Nine tracked notebooks | The bimolecular and flat assembly notebooks name the global count file. The trimer and ODE examples read the histogram. Other notebooks include commands, analysis and input generation. The inventory examines code cells only. |

See [GUI and rotation checks](#gui-and-rotation-checks) for the tested
subset. The remaining GUI configurations, notebooks and MATLAB applications
need separate validation.

## Serial checkpoint fragments

[The original writer](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io/write_restart.cpp) places the particle and complex sections between the reaction definitions and the observables. The two counts after each heading are followed by records and finally a vacant-slot list. Current complexes have nine lines each. Site and encounter records vary in length. The mass, number of header rows and number of observable rows cannot locate the section boundaries.

Use the [Rust command](src/bin/nerdss-data/restart.rs) with a serial text file. With no selection it writes `crds.inp` including the particle trailer, `complex1.inp` including the complex trailer and `complex.inp` without that trailer. Standard output gives the number of complex lines in the last file. For a supported edit it also writes both original-to-new ordinal maps, the replacement sections and a complete `new_restart.inp`. An existing output file stops the command. Keep the source and companion random stream together.

```bash
reader=$PWD/target/release/nerdss-data
exe=$PWD/target/release/groove
text=$PWD/rust/tests/fixtures/flat_free/states-5.txt
stream=$PWD/rust/tests/fixtures/flat_free/states-5.bin
work=$(mktemp -d target/serial-edit.XXXXXX)
"$reader" restart-edit --out "$work/parts" "$text"
"$reader" restart-edit --remove-free A:U --out "$work/edit" "$text"
edited=$work/edit/new_restart.inp
"$exe" -r "$edited" --cpp-rng "$stream" --until 7 --out "$work/start"
"$exe" --cpp-model "$edited" -r "$work/start/restart.rsdat" --out "$work/next"
```

`A:U` selects free A particles with a site in state U. A bare `U` selects across types. A bound site anywhere on the particle preserves the whole particle. The edit applies to fixed explicit populations and single-character states. It keeps the source clock, drops encounters with removed particles, remaps surviving partners and reverse pools and updates template, lipid and unit counts. The maps `Original_ReducedMolecule.dat` and `Original_thenReducedComplex.dat` contain retained old and new slot numbers. `UPDATED_RENUM_cleancrds.dat` is for inspection. Use the complete edited archive when restarting. The edited system has a new population and numbering.

For a C++ return copy the complete file to `restart.dat` and the original matching stream to `rng_state` in a **new** directory, then run `nerdss -r restart.dat -s 123` there. For a numbered archive from `--export-cpp`, use the pair `RESTARTS/restartK.dat` and `RESTARTS/rng_stateK` at the selected iteration K. A script that chooses a sample by time and copies an archive is a file selector. A stream from a later sample does not reproduce the selected trajectory. See the [exchange matrix](SERIAL_EXCHANGE.md) for additional paths. Native `restart.rsdat` is a separate format. Never splice it or replace its matching model with the pre-edit model.

The two shell commands `helper_scripts/gen_delete_inp.bsh` and `helper_scripts/gen_delete_puc.bsh` call this same reader. Set `NERDSS_DATA` to the program path or install it on PATH. Arguments default to `U`, the current directory and `restart.dat`. Supply e.g. `A:U new-directory path/to/restart.dat` to select the same inputs as above. The Python 3 `get_crds_complex.py` extractor also works standalone. The paired `remove_molecules_step1.py` / `remove_molecules_4inputs.py` and `remove_empty1.py` / `remove_empty2.py` passes are retained for historical six-row fragments with the historical mass spelling. Use the new commands on current archives.

The edit rejects changing populations, implicit carriers, additional identity or compartment records, transition tables, vacant particle slots and removal of the whole population. These require more state than the historical operation provides. Extraction is independent of those edit restrictions. Standalone sample preparation packages and hand-edited scientific models have no general editing interface in the original simulator. They are outside the command's edit contract. For existing simulation archives use the matching entry in [serial exchange](SERIAL_EXCHANGE.md).

[372536](reports/9abf/README.md) independently checks both historical passes and standalone extraction. [372657](reports/9abg/README.md) checks both command names against a plane with 9 removals and a bound pair with no removal, including direct C++ and Rust returns and a native split. These tests preserve the unedited source files.

## Rust data reader

Build from the repository root with `cargo build --locked --offline -j1`. The simulator remains the default for `cargo run`. The second binary has no third-party dependencies. These examples assume an existing MPI output directory with `--rank-output`, four ranks and the state-change control.

```bash
reader=target/debug/nerdss-data
run=DATA
"$reader" counts "$run"/DATA/copy_numbers_time_*.dat | cmp - "$run/copy_numbers_time.dat"
"$reader" counts --column 'A(ser~P)' "$run/copy_numbers_time.dat"
"$reader" histogram "$run"/DATA/histogram_complexes_time_*.dat
"$reader" histogram --composition A=1 "$run/histogram_complexes_time.dat"
"$reader" clusters --type A "$run/histogram_complexes_time.dat"
"$reader" centers --ranks 4 --id 0 "$run/PDB"
"$reader" xyz "$run/trajectory.xyz"
```

- `observables` sums signed observation columns by row. Use it for reversible contact changes and removal labels. It accepts the same `--column NAME` selections as `counts`.
- `counts` sums nonnegative integer columns by row. Headers must agree. A requested label must occur exactly once. `histogram` combines identical compositions irrespective of type order. It sorts the resulting keys. Use `--composition A=1,B=2` for an exact match. A missing composition contributes zero.
- `clusters` counts complexes containing a type, including monomers, and reports the largest copy count of that type in a single complex. Times are in seconds. All table inputs must be simultaneous observations with the same printed times and row count. Repeated times caused by decimal rounding stay separate. A repeated path or symlink to the same file is rejected. Do not combine a global table with its component ranks.
- `xyz` reads the native trajectory with iteration headers and whitespace-padded coordinates. The CSV row number starts at zero within each frame. One particle can have several rows, and a row can change identity over time. Zero-particle frames have no coordinate rows. Coordinates stay centered.
- `centers` reads the NERDSS MPI CIF layout, with one `RANK_ITER.cif` file per rank per frame. It verifies rank coverage, header identity, cell dimensions and unique particle IDs and emits coordinates in the original positive box convention. It orders iterations and IDs numerically. Omit `--id` for all centers. A particle contributes no row when absent. General CIF structures and other XYZ dialects are outside the supported input formats.

Use stdout for data and stderr for errors. The reader streams results and may already have emitted earlier rows when a later one fails. Check the exit status before publishing redirected output. Use PBS for large data sets.

### ioNERDSS calculations

[Analysis commands](IONERDSS.md#use-the-rust-commands) in `feature/ionerdss`
add `sizes` for filtered histogram statistics and `transitions` and `lifetimes`
for a single cumulative transition file. The v0.4.1 release predates these
commands. Use the name of the tracked molecule when several occur in a file.
See [the comparison with ioNERDSS 2.2.5](reports/ionerdss/README.md).

### Legacy XYZ

For a serial trajectory with stale lengths after removal (#7) or
a repeated final frame (#8), use the exact input with its molecule
files and copy-number table. Keep the raw file and use the converted
output only if the command succeeds.

```bash
reader=target/debug/nerdss-data
"$reader" legacy-xyz --model parms.inp --counts DATA/copy_numbers_time.dat \
  DATA/trajectory.xyz > clean.xyz &&
"$reader" xyz clean.xyz > coordinates.csv
```

If the first counts row represents a checkpoint and the trajectory starts
later, insert `--restart-step N` before the filename, with the checkpoint
iteration as N. When earlier steps had a different duration, use
`--restart-step N --restart-time SECONDS` with the exact `currSimTime (s)`
from the starting checkpoint. Use this only with a time column in seconds.
Integer iteration columns already use the absolute step. See the
[time origin check](reports/9wk/README.md).
Every trajectory step needs a matching row. Intermediate
counts on the configured schedule are checked too. Use the original
`Time (s)` or `Itr` header with the complete model column order.

The reader counts explicit centers and sites from free populations and
both ends of each bond. Site totals for each type must agree. Four-character
type labels must be unambiguous. After step zero the reader accepts an
excess declaration only for multiples of a removable template's width.
It preserves point order, titles and values and permits one repeated
terminal frame if its normalized contents match. If the scheduled frame
had a stale length after removal, the shutdown frame can list the
same complete particles in a different order. The comparison retains
multiplicity and site order within each particle. Errors go to stderr.
The strict `xyz`, `xyz-pdb` and `join xyz` commands retain their original
rules. See [2,622 import checks](reports/9di/README.md).

## Extracting multiple series

Repeat `--column` to select count fields in a particular order. Repeat
`--composition` to extract exact compositions in a single pass through
the histogram. The commands below show a two-state count table and the
eight columns from `helper_scripts/pull_complex_allMABM_time.py` on their
respective model outputs.

```bash
reader=target/debug/nerdss-data
"$reader" counts --column 'A(ser~P)' --column 'A(ser~U)' states/copy_numbers_time.dat
"$reader" histogram \
  --composition MABM:A=1,B=1,M=2 --composition AB:A=1,B=1 \
  --composition AM:A=1,M=1 --composition BM:B=1,M=1 \
  --composition A:A=1 --composition B:B=1 \
  --composition ABM:A=1,B=1,M=1 --composition M:M=1 \
  run/histogram_complexes_time.dat
```

The output is CSV with a `Time (s)` field. The original helper writes
whitespace-separated fields with a `time` heading. An unlabeled single
query keeps the `count` heading. For several queries, give each one a
distinct label of ASCII letters, digits or underscores followed by a
colon. Repeating a field or the same composition in a different order
is an error. Missing compositions contribute zero. A larger complex
containing the selected types contributes only to its exact composition.
All queries use the same input frame, including across rank files.

## Converting a trajectory frame to PDB

Use `xyz-pdb` for native trajectories. Supply the original executable
model, with the same template names and site order, and an iteration
that appears in the trajectory. This example runs from the repository
root and writes a frame to a new temporary directory.

```bash
work=$(mktemp -d)
input=rust/tests/fixtures/rigid/short.inp
target/debug/groove -f "$input" -s 123 --out "$work/run"
target/debug/nerdss-data xyz-pdb --model "$input" --step 7 "$work/run/trajectory.xyz" >"$work/7.pdb"
```

The reader scans one file up to the requested frame. It keeps only that
frame in memory. Rows begin with a center followed by all sites in template
order. The reader uses each type's own site count and accepts frames with
zero particles or a changing population. The four-character XYZ label
must identify exactly one explicit type. The model must load with its
normal template paths. A different template with the same truncated name
and a different site order can lead to incorrect atom names.

The PDB uses the simulator's coordinate units and half-box shift, atom
labels, serial numbering and residue columns. It includes no placeholder
atoms. Columns 61–66 are blank because XYZ lacks component membership.
The original six-decimal rounding can affect a final PDB rounding tie.
For exact topology or stable particle identities use the original
simulation outputs. Check the exit status before using the file, since
a malformed later particle can leave incomplete output.

## Joining consecutive restart segments

Use `join` with files in chronological order. Redirect the result to a new path outside the input files. For example, after running a simulation in two stages with outputs in `first` and `last`, use these commands from the repository root.

```bash
reader=target/debug/nerdss-data
"$reader" join counts first/copy_numbers_time.dat last/copy_numbers_time.dat >counts.dat
"$reader" join histogram first/histogram_complexes_time.dat last/histogram_complexes_time.dat >histogram.dat
"$reader" join xyz first/trajectory.xyz last/trajectory.xyz >trajectory.xyz
```

Pass two or more files of one kind. Each file must contain at least one observation. The final observation of each segment must match the complete first observation of the next, including printed times, values, spacing and row order. Count headers must also match. The program checks native row formats, writes a single header for counts and drops exactly one shared observation per boundary. It normalizes line endings to LF. It preserves empty frames and repeated rounded times inside each segment. These files cannot establish checkpoint identity. Only combine segments from the same history.

The simulator emits both endpoints even when the split falls between scheduled writes. That extra observation stays in the joined file. A split at an ordinary output step gives the same output as a continuous run for the tested models. A join across a schema change, for example an addition of a new species, requires separate analysis. Join consecutive global files when changing rank counts. To process rank shards, first combine the ranks within each segment using the table commands above.

The command buffers two adjacent observations for comparison, so memory depends on the largest frame. As with the other commands, discard partial output if the process fails.

## Combining a rank frame

For a run with `--rank-output`, use the exact number of ranks and an iteration written by the simulator. For example, with four ranks and the initial frame

```bash
mkdir "$run/combined"
target/debug/nerdss-data merge-cif --ranks 4 --step 0 "$run/PDB" > "$run/combined/0_0.cif"
target/debug/nerdss-data centers --ranks 1 "$run/combined"
```

Keep merged files outside the source directory. A combined frame uses the one-rank naming convention `0_ITER.cif`. It keeps the cell, positions, entity IDs, site labels and values in rank and row order. Only atom numbers are reassigned, beginning at one. Each site stays with its center. Empty ranks still need a header and terminator. The reader checks the complete selected frame before writing to stdout and uses memory proportional to that frame. Shell redirection can still leave an empty destination if a command fails.

This command accepts the simulator's rank CIF layout. It rejects duplicate entities, orphan sites, different box dimensions and missing ranks. It does not infer missing particles, reconcile conflicting copies, or convert CIF to the historical PDB dialect.

## Verifying the data reader on the primary inventory

Use the ID of a successful [continuation job](TESTING.md#checking-a-committed-candidate).
The PBS check uses the packaged reader extracted by that job and verifies
the input and package checksums before processing the data.

```bash
qsub -v LONG_JOB=313552.bcm11 rust/pbs/downstream.pbs
```

Job 313553 exercised four seeds for each of the 23 primary models.
The Rust reader joined counts, complex histograms and XYZ trajectories
across iteration 97. The independent check in `pbs/downstream.py`
compared both copies of the split observation, verified one copy in the
join, and compared all remaining observations with the uninterrupted run.
This covered 704 joined count observations, 704 histogram observations
and 280 XYZ frames, including the extra observations at the split.

For each final XYZ frame the reader also produced a PDB at iteration 200.
The check verified 253,028 ATOM records, including the type in the
segment field and all three shifted coordinates. It allows half a unit
of the last printed decimal place plus 1e-9 for rounding. This validates
the packaged commands with simulator outputs. The original notebooks,
GUI and MATLAB routines have separate dependencies.

## GUI and rotation checks

The [packaged check](reports/9ct/README.md) uses the real Tk widgets in
gui.py on a virtual display. The Dr field now defaults to three 0.1
components. An implicit lipid must be added first. A rejected later
addition leaves the list, selectors and exported files unchanged.

[Two native runs](reports/9ct/gui.tsv) use the files as exported, one
centered site per particle, 12 particles and no reaction. Both match
continuous output after a native restart at step four. The final frame
converts to 24 PDB atoms in each case. [Only the box](reports/9ct/comparison.tsv)
has a completed C++ comparison. The implicit-first case checks file generation
only. The Octave job checks rotations against the same Rust source as the
package. See [reproduction](TESTING.md#candidate-f39e5a9).

The [reaction checks](pbs/gui_reactions.py) use the real widgets for all
seven original templates and the separate reversible state change option.
An exported reaction label uses `rxnLabel`. Site states follow the selected
molecule and fractions are apportioned by largest remainder, with ties in
declaration order. The [run record](STATUS.md#9cw-恢复点) distinguishes form
checks from simulation support. Point reactions with transition counting
require [native v26 or v27](CHECKPOINT_MATRIX.md) for resumption. Graphics,
notebooks and MATLAB applications remain outside these tests.

## PSF title count and segment checks

Starting at 5a6f546, the writer derives NTITLE from the three emitted
remarks. The original two-row declaration in C++ is retained in the
historical fixtures. A PSF describes the particles at the **start**
of each output segment. Pair it with initial_crds.xyz for that segment.
A restarted run can already contain bonds absent in the original frame.

[The comparison](reports/9cu/psf.tsv) reads 368 segment files in order,
using the declared title length to locate the atom and bond records.
It checks the atom order and names against each segment's XYZ file and
compares every byte with the previous package except the title count.
The [downstream runs](reports/9cu/downstream.tsv) also verify the joins
and final PDB frames for all 23 primary models and four seeds each.

## Files from spatial owners

For MPI or hybrid `--distributed` runs, enable `--rank-output` for
partitioned tables and CIFs. Observation labels enable their own tables
independently. [9dl](reports/9dl/README.md) covers all these commands,
including empty ranks and a change in grid and worker count.

```bash
reader=target/debug/nerdss-data
for part in first last; do
    "$reader" counts "$part"/DATA/copy_numbers_time_*.dat > "$part/counts.dat"
    "$reader" histogram "$part"/DATA/histogram_complexes_time_*.dat > "$part/hist.dat"
done
"$reader" join counts first/counts.dat last/counts.dat > counts.dat
"$reader" join histogram first/hist.dat last/hist.dat > hist.dat
"$reader" domains --ranks 4 first > first.tsv
"$reader" domains --ranks 2 last > last.tsv
"$reader" centers --ranks 2 last/PDB > last-centers.csv
```

For labeled inputs, combine signed observations separately in each
segment. A reverse change can give one rank a negative contribution,
even with a positive total. See [#156](https://github.com/LifeWorks/GROOVE/issues/156).

```bash
for part in first last; do
    "$reader" observables "$part"/DATA/observables_time_*.dat > "$part/observations.dat"
done
"$reader" join observables first/observations.dat last/observations.dat > observations.dat
```

A single distinct label includes the initial sample.
Several labels omit step zero. A segment containing only that omitted
step has a header but no observation to join. If all rank headers
match and none has samples, `observables` emits only the header,
including for selected columns. `join observables` accepts any number
of these leading segments and keeps the first actual sample. Once
sampling starts, each new segment must repeat the preceding endpoint.
An empty file, unequal rank lengths or a change in labels is an error.
Use separate histories across label changes. See [9oh](reports/9oh/README.md).
The rank owning a given particle may change. Always combine all ranks
before joining segments.

For [variable populations](reports/9du/README.md) the event table adds
`allocated`, `created_ids` and `removed_ids`. The first is the common
next ID. The other two are local comma-separated lists with a dash
for none. Keep all rank event files together. The `domains` reader
tracks live IDs between trajectory samples, including entirely empty
steps. Use the ID column to join particles across frames. Old IDs can
leave gaps after a removal.

## Merging bond changes

For [soluble rigid assemblies](reports/9iw/README.md), the same
`domains` and `changes` commands handle multiple sites per particle.
The turnover event table includes the site count in `sites` before the
three ID fields. For [mixed templates](reports/9ji/README.md) it
also gives the zero-based template index in `edit_kind` before `sites`.
Here `sites` applies to the edited type. The first frame in the
segment supplies each fixed partner's own type and site count.
This lets the reader follow each endpoint through
unsampled steps, including when a whole population is replaced between
two frames. The last trajectory column has one record per site in
template order, with offsets, state and reciprocal particle and site IDs.

For spatial point runs with `assocDissocWrite = true`, keep the trajectory,
event table and log of each rank together. Use the rank count for each
segment. Consecutive segments from the same checkpoint chain have no
repeated change at the boundary.

```bash
reader=target/debug/nerdss-data
"$reader" changes --ranks 4 first > first.dat &&
"$reader" changes --ranks 2 last > last.dat &&
cat first.dat last.dat > changes.dat
```

The command emits serial-format ITR rows ordered by absolute step,
association before release, then lower endpoint ID. Within each row
the two ends stay in reactant order. Initial bonds establish the starting
state. The reader checks particle and dimer totals at every step, per-rank
events, reciprocal links at sampled frames, and the deciding owner when
the previous frame was saved. A missing intermediate trajectory cannot
identify a particular rank's particles. Discard partial output if a
command fails. See [9do](reports/9do/README.md) for the sparse comparison.

In [axial runs](reports/9fi/README.md) use both fixed coordinates to
identify a line. A soluble point can return from a different line.
Use the event log to follow a release and recapture between saved
frames. Always identify a binding by both particle IDs.
