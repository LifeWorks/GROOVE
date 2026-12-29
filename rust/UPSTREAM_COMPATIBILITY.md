# Compatibility with NERDSS after the original rewrite

For the candidate workflow, consult [the 2.2.5 compatibility guide](../docs/migrating-from-ionerdss.md)
and [the dual register](IONERDSS_UPSTREAM_TRACKING.tsv). The integrated
launcher keeps native checkpoints and adds explicit seed provenance.
The optional external model and viewer adapters pin ioNERDSS 2.2.5.
These choices leave both solver profiles unchanged.

## ioNERDSS is a separate compatibility surface

[The 2.2.5 matrix](IONERDSS_FEATURE_MATRIX.tsv) tracks Python entry points,
file handoffs, optional integrations and acceptance evidence. Keep the
[NERDSS solver profile](UPSTREAM.md) separate. A change to an analysis
API does not imply a change in input, trajectory or restart formats.
See the [0.5.0 readback](reports/io05/delivery/) for original and 1.4
continuation checks and the [migration notes](../docs/migrating-from-ionerdss.md)
for differences at the analysis and launch boundaries.

[GROOVE 0.3.0](releases/v0.3.0.md) retains the [reviewed scope](FINAL_ACCEPTANCE_REPORT.md) of [0.2.0](releases/v0.2.0.md)
for the [1.4 development snapshot](reports/9acl/README.md) at `64827a11`.
Use `--nerdss-1.4` on the initial run and each native continuation for this
profile. Keep the original settings when continuing older simulations.
The [register](UPSTREAM_TRACKING.tsv) distinguishes the 31 groups tested
in this increment, seven supported by existing evidence, four reference
groups and one reserved group. It covers this pinned revision only.

See the [combined checks](reports/9agi/README.md), [tested packages](reports/9agk/README.md)
and [single-core timings](reports/9agj/README.md). The [open upstream differences](ISSUE_RESOLUTION_AUDIT.md#remaining-reviewed-exceptions)
include external centers (#608), state-change search radius (#615) and
release precision (#631). The Rust corrections are retained.

## Reference behavior

The optimized solver changes orientation sampling, Gaussian draws, pair
ordering, loop acceptance and the spherical search. A matching seed alone
does not imply identical time histories across these implementations.
Use the legacy-stream binary only for its declared controls. Ordinary
reference output and the Rust deterministic stream remain separate.
The established Rust corrections and original checkpoint formats remain
part of the compatibility contract.

## Incremental checks

The new coordinate reader, model-directory options, schedule controls,
state histograms, numerical settings, reaction changes, JSON continuation
and MPI output are tracked separately. Each completed item needs its own
revision and evidence. Earlier PBS results only count for their recorded
scope. The [original distributed contract](mpi/README.md) distinguishes
deterministic workers from independently advancing ranks.

## Initial positions, model directories and steps

[9acm](reports/9acm/README.md) covers #581, #584 and #585 in the shared
Rust CLI. Examples assume the model declares the named types.

```bash
groove -f case.inp -c centers.xyz -M library -s 123
groove --parmfile case.inp --coordinate centers.csv --mol-dir flat -s 123
```

* Use one centered position per molecule in nm. Assignment follows file
  order within each type. Unspecified copies keep their seeded positions.
  PDB uses fixed ATOM columns and COM only. XYZ has a decimal row count, one
  comment line (possibly blank) and `name x y z` rows. Extra XYZ rows after
  the count are ignored with a warning. CSV uses four comma-separated
  fields and an optional header identified by nonnumeric x or y.
  Extensions ignore case. With other names, ATOM/HETATM selects PDB, then
  the first nonblank line selects XYZ by count or CSV by comma.
  Rust continues to reject a missing file, an empty assignment, unknown
  types, implicit surfaces, excess copies, invalid centers and nonfinite
  values. The upstream fallback in some of those cases can leave a
  generated position in place. A trajectory also has site rows and uses
  a different schema.
* Without an option, look beside the declaring file. `-m` selects one flat
  directory. `-M` or `--mol-dir-recursive` traverses visible subdirectories,
  skipping directory links and accepting links to regular files. File
  names are case sensitive. Duplicate matches for a requested name require
  a mapping. Use `start molFiles`, one `A = ../other/first type.mol` per line
  and `end molFiles` in the input or add file. Each path is relative to that
  file unless absolute. Mappings override both options. Unused mappings
  warn. Rust rejects invalid identifiers and unreadable directories and
  keeps underscores in names. The existing `--template` and
  `--template-dir` modes retain their own restrictions.
* An integral decimal such as `2.5e6` is interpreted exactly. The original
  native unsigned range remains available. Fractional counts and malformed
  options are errors even where an upstream optional field falls back.

## Selecting 1.4 conventions

Use `--nerdss-1.4` (Rust API `Model::load_optimized`) on the initial run
and every native continuation. This choice enters the model fingerprint.
Omit it to replay a 0.1.0 input. The [output comparison](reports/9acn/README.md)
records #583, #586, #593 and #594 and the upstream sample's equilibrium test.

| Parameter in 1.4 mode | Nonpositive setting |
|---|---|
| timeWrite | Write initial and final statistics only. |
| restartWrite | Save the final restart while suppressing periodic updates. |
| trajWrite | Suppress the trajectory, including initial and final trajectory frames. Separate start and final coordinates remain available. |
| pdbWrite, bondedComplexWrite | Suppress the corresponding file family including rank CIF for disabled PDB. |
| checkPoint, transitionWrite | Use the integer quotient nItr / 10 for -1. Zero or any other negative value suppresses periodic output. The initial transition section remains. |

Positive periods retain the established native endpoint behavior. Use
`--export-cpp` for numbered positional checkpoints. The upstream MPI writer
can omit intermediate trajectory frames and a final CIF between periods.
The deterministic Rust output retains the serial frames.

With `histogramMolStates=true` in the parameters or an add schedule,
composition entries use the multi-state interfaces in template order.
The implicit surface stays a plain name. Repeat schedule files in order
on a native continuation. Only the input model identifies a native
snapshot, so output-only schedules can be changed. Match the whole label,
including internal commas, for example

```bash
nerdss-data histogram --composition 'pair:A(ser~P,tag~U)=1,B(thr~U)=1' DATA/histogram_complexes_time.dat
```

The 1.4 mode accepts a reversible free change such as
`A(ser~U) <-> A(ser~P)` with `rate` and `offRatekb` in inverse seconds.
For multi-site bulk association it uses overlapSepLimit=0.1 and
scaleMaxDisplace=100 when those fields are absent. A point that changes
to a different encounter radius starts a new encounter in either mode.

## Placement orientations and ring opening

`--nerdss-1.4` samples a uniform three-draw bulk rotation and uses the reverse Poisson correction only when breaking a bond leaves its endpoints connected. Preserve the launch mode on native resume. Historical input without the switch retains the prior draw count and closing-only factor. A common seed does not imply identical later trajectories across modes. See [evidence](reports/9aco/README.md).

## Numerical settings

In the parameters block, each of the [17 numerical settings](reports/9acp/README.md) is named `numerics` followed by the listed suffix. Explicit settings apply to the model and its added templates. Use the same input on native resume. Solver precision requests are interpreted by the Rust radial solver. Fixed planar declarations use the ordered tolerance lookup, while dynamically generated tables stay specific to a product and its exact parameters. See [evidence](reports/9acp/README.md).

## Whole-box bonded snapshots

With `--distributed` and a positive `bondedComplexWrite`, the 1.4 switch adds `COMPLEXES/STEP.json`. Ordered global groups include all owners, and empty frames contain `[]`. Retain the local files as an alternative representation of the same step. [MPI usage](mpi/README.md) covers both layouts. See [evidence](reports/9acq/README.md).

## JSON and positional exchange

Use `--nerdss-1.4 --export-cpp` to write `DATA/restart.json` and
`DATA/rng_state`. With `legacyRestartFormat=true` the external file
is a version-3 `.dat`. Use `--export-cpp-json` for an explicit JSON
export with either numerical policy. Ordinary runs still write
`DATA/restart.rsdat`. Without the optimized flag or a format override,
`--export-cpp` keeps the original positional writer.

```bash
groove --nerdss-1.4 -f parms.inp -s 17 --until 4 --export-cpp --out first
groove -r first/restart.json --out from-json
groove --nerdss-1.4 -f parms.inp --import-cpp first/restart.json --cpp-rng first/rng_state --out paired
groove --nerdss-1.4 -f parms.inp -r first/restart.rsdat --out resumed
```

The input must allow the selected endpoint. Numbered files are under
`DATA/RESTARTS/` by default. The standalone reader looks for
`rng_state<N>` beside `restart<N>.json` or `restart<N>.dat`. With
no such companion it uses seed 1. Pass `-s` explicitly to start a new
stream. To use a Rust-native cut made from external declarations, supply
`--cpp-model original.json -r restart.rsdat`. To continue in the
upstream program, copy the selected archive and its matching stream
into a fresh run directory as `restart.json` and `rng_state`, then run
`nerdss -r restart.json -s 1`. The existing stream replaces the seed.

The versioned JSON field `groove` can carry Rust-specific declaration or
history details. A trip through another writer can remove those details.
The positional 1.4 writer rejects histories it cannot represent.
Use the native format to preserve complete Rust history. An upstream
gathered file supplies global state. It does not recreate all per-rank
random streams or guarantee identical paths under another solver. See [evidence](reports/9acu/README.md).

## Optimized placement

With `--nerdss-1.4` a supplied bulk center is retained. If a randomized assembly pose crosses the wall, the simulation retries its orientation at that center. Out-of-domain centers, two conflicting fixed particles and unresolved crowding are errors. The upstream file_direction control includes two out-of-domain centers (#608). See [evidence](reports/9acw/README.md).

## Catalyst equilibrium

With `--nerdss-1.4`, free-site conversions on rigid bulk bodies accept reversible intrinsic rates. An unconstrained pair of centered sites can react. The unchanged catalyst keeps its other binding site, and the reverse direction updates the same signed observable. See [evidence](reports/9acx/README.md).

## Conjugate checkpoint exchange

Optimized rigid contacts have a single forward declaration and a separate conjugate record. A preceding free change can shift their relative positions. Restore of an active conversion verifies the prior channel against the saved survival and contact geometry. See [evidence](reports/9acy/README.md).

## Stationary births

In optimized mode an entirely stationary system of free centered points with intrinsic pair exclusions and free sources uses a placement-only path. Existing points do not diffuse or form bonds. Creation rejects every candidate closer than its pair radius before inserting it. See [evidence](reports/9acz/README.md).

## Implicit lipid review

In the 1.4 peer a nonempty forward list containing only bimolecular state changes can produce a zero spatial search radius. See #615. The independent placement and conservation checks are retained. See [evidence](reports/9ada/README.md).

## Single-surface lipid changes

A single implicit lipid may be listed first or second in the optimized reaction. A reversible conversion draws against the actual reactant state in each direction. Its observable is signed. The original one-way behavior remains supported. Standalone conversion archives lacking an observable use the current pool as an unobserved origin. See [evidence](reports/9adb/README.md).

## Multi-state lipid lookup

For the optimized centered implicit carrier in a box, a single membrane-facing protein site can select distinct lipid states and auxiliary-site conditions. Native v56 carries the free state counts and the bound channel. The checked profile uses unrestricted capture angles and unlabelled lipid conversions. Previous native layouts are unchanged. See [evidence](reports/9adc/README.md).

## Multi-state lipid exchange

In the same centered lookup profile, a JSON restart retains the free pools, occupied product and omitted state labels. Later conditional rates inherit the same geometry. Both paired and standalone incoming modes are verified on the original checkpoint. See [evidence](reports/9add/README.md).

## Transition accounting

The optimized profile reports tracked populations and counts only live groups in transition stays. The historical comparison can overcount a merged component on the diagonal. Use the optimized profile for the corrected time totals. See [evidence](reports/9ade/README.md).

## Optimized restart additions

Optimized restarts can add the supplied B and both product species to the original box and sphere examples. GSL Ziggurat and polar sampling produce different paths at an identical uniform stream position. Preserve the seed and solver identity for reproducibility. See [evidence](reports/9adf/README.md).

## Deterministic MPI rank tables

Optimized deterministic MPI with `--rank-output` writes six more families and their global counterparts. Live counts follow whole components and the coordinator retains cumulative decisions. See [partitioned output](mpi/README.md#partitioned-output). See [evidence](reports/9adg/README.md).

## MPI checkpoint streams

Keep the original gathered restart with all its sidecars. The deterministic bridge uses the unqualified rank-zero stream or an explicit companion. Sharded execution has a separate seed and key contract. See [MPI usage](mpi/README.md). See [evidence](reports/9adh/README.md).

## Spherical transport

The CPU implementation indexes Cartesian sites, uses a pole-aware tangent frame and handles a soluble spherical trimer without a surface carrier. The single trajectory verifies exact accounting and geometric bounds. See [evidence](reports/9adi/README.md).

## Current loop distance

Both standard and optimized solvers now reject stale encounters outside the current strict same-component cutoff before committing an in-place bond. The optimized spherical surface uses the mean-radius arc. See [evidence](reports/9adj/README.md).

## Cluster partner sites

The optimized serial comparison counts each physical pair once, including multi-arm implicit clusters. Two distinct sites on one partner remain distinct. The historical directed path remains available. See [evidence](reports/9adk/README.md).

## Compartment contact removal

Optimized transmission removes all visits tied to the departing species before selecting later reactions. Historical replay keeps its previous scan. See [evidence](reports/9adl/README.md).

## Planar density tables

Eight finite-rate keys and the ideal absorbing Green function meet the upstream table thresholds. Tiny releases retain the stable formula. The exact upstream discrepancy on the spherical key is recorded in #631. See [evidence](reports/9adn/README.md).

## Implicit disk endpoints

The optimized numerical path bounds capture using both radial endpoints. A sub-threshold positive reverse rate and an exactly zero reverse rate have different blocking limits. The independently checked stable release is retained. See [evidence](reports/9ado/README.md).

## CPU pilot

The upstream peer can repeat a scheduled last count row at shutdown. The benchmark verifies every field in both copies. Rust emits that row once. See [evidence](reports/9adp/README.md).

## Measured CPU changes

A single-layer search keeps full 3D distances. The dimer graph keeps the original release order. A change in radius or diffusion length forces recomputation of the old scaled gap. Targeted comparisons retained every native file. See [evidence](reports/9adr/README.md).

## Candidate corrections

In the optimized profile a symmetric inactive center rule retains the original defaults. Periodic external checkpoints and the matching random streams follow the selected JSON or positional format. See [evidence](reports/9adv/README.md).
