# Rust compatibility and release evidence

[Version 1.2 reads existing experiment counts](../docs/experiment-review.md). The default comparison and seven-file bundle retain the 1.1 contract. Explicit column requests use a separate review index. Source tables, seeds, model plans, executables, checkpoints and parallel defaults keep their existing roles. See the [qualification record](MULTI_COLUMN_REVIEW_ACCEPTANCE.md).

The [1.1 parameter studies](../docs/experiments.md) keep the existing solver, RNG, adapters and statistics. [PBS 382201](reports/experiments11/382201.log.txt) compared ordinary batch fields, error exits, exported CSV and 20 run files with the 1.0.0 distribution.

## Supported surfaces for 1.0

See the [1.x policy and upgrade procedure](../docs/compatibility-policy.md)
and the [checked public fields](reports/stable10/interfaces/interfaces.json).
`groove model example --out DIR` uses the existing snapshot reader and
writes into a new folder. `package_revision` adds the optional build
identity to the installation inventory. The solver and parallel execution
semantics retain their existing scope and limitations.

## Model projects in 0.9.0

The [snapshot format](../docs/studio-model-projects.md) is additive.
The native checkpoint, original model files and solver output keep their
formats. [Verified source comparisons](reports/studio09/jobs/379505.log.txt)
separate the model and launcher changes from the parallel and numerical paths.
`groove studio` now prefers a local native installation. Use `groove gui`
or `groove studio --qt` for Qt. Read the [migration guide](../docs/migrating-from-ionerdss.md)
before using an original Python object method.

## Studio 0.8.0

The [trajectory viewer](../docs/studio-trajectory.md) reads saved GROOVE
PDB and XYZ. It uses native receipt lineage and does not change a
checkpoint. Conventional biomolecular structure files, continuous tracking
through population changes and arbitrary external trajectory conventions
are outside this viewer. Missing site pairs and states remain unknown.
The [source comparison](pbs/native_sources.sh) pins reviewed changes
to readers and help text and retains the previous scientific controls.

## Studio 0.7.0

The [independent workbench](../docs/studio.md) opens existing input and
result trees. Use the matching local solver and the original input
profile. [PBS 378780](reports/studio07/upgrade/) continued an actual
0.6.0 batch into the current desktop, with unchanged parent data and
the same checkpoint and series as uninterrupted simulation. Keep the
CLI for historical C++ inputs and distributed restarts. The desktop
preserves the [shared analysis contracts](NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md).
See [the interface boundary](NATIVE_STUDIO_COMPATIBILITY.md) and the
[current platform matrix](NATIVE_STUDIO_PLATFORM_MATRIX.md).

## Studio 0.6.0

The [44 inherited contracts](IONERDSS_FEATURE_MATRIX.tsv) remain the
baseline. Follow [the dependency register](STUDIO_DEPENDENCY_MATRIX.tsv)
for independent and compatibility paths. Keep `compat` or `full` when
using the original objects, numerical modules or specialized renderers.
The independent media adapters preserve time and coordinates. Colors
and composition can change. The [static converter](../docs/migration-tool.md)
reports risks and leaves scientific parameters as written. Check an
existing result before changing a workflow. [Platform limits](PLATFORM_SUPPORT_MATRIX.md)
apply to compiled extensions.

## Analysis and launch compatibility in 0.5.0

GROOVE's legacy flags, checkpoint formats, execution defaults and MPI
profiles follow the existing solver evidence below. [The ioNERDSS
contract](IONERDSS_FEATURE_MATRIX.tsv) is a separate baseline for
analysis, model files and optional interfaces against 2.2.5.
[Migration notes](../docs/migrating-from-ionerdss.md) cover independent
seeds, cumulative type-specific histories, JSON object round trips,
numerical adapters, rendering and missing data. The pinned Python package
is necessary for the external classes and some interactive operations.
It is optional for the Rust binaries and the independent analysis wheel.
A structure file that imports successfully can still describe an invalid
simulation input. Preserve the diagnostics from `groove check`.
[The 0.5.0 upgrade check](reports/io05/delivery/README.md) compares a
split 0.4.1 to 0.5.0 checkpoint and joined tables against a direct run.

For [GROOVE 0.5.0](releases/v0.5.0.md), start with [choosing a workflow](#choosing-a-workflow)
and [differences that affect interpretation](#differences-that-affect-interpretation).
The [current MPI matrix](MPI_BACKEND_FEATURE_MATRIX.md) covers runner and
restart combinations. Earlier evidence below identifies the versions that
established each behavior.

The [opt-in 1.4 profile](UPSTREAM_COMPATIBILITY.md) was introduced in [0.2.0](releases/v0.2.0.md).
Use `--nerdss-1.4` on fresh runs and native continuations that use that profile.
The [record of tested behavior](UPSTREAM_TRACKING.tsv) identifies the
upstream changes and limitations. The default profile retains earlier
input and output conventions. For comparisons with an older snapshot,
keep the source model, flags and schedule together with the archive.
Two solvers can use different stochastic streams even with the same seed.

## Original 0.1.0 scope

The [final evidence](reports/9va/README.md) uses
Rust `7a1c86ea` and the original C++ reference `8159fc90`. Keep separate
output directories. Check the [input register](reports/9va/inputs.tsv),
[functional audit](FEATURE_PARITY_AUDIT.md) and
[known upstream issues](ISSUE_RESOLUTION_AUDIT.md) for model-specific
limits and intentional differences.

For a serial-order trajectory use serial, Rayon, deterministic MPI or
the deterministic hybrid runner with the same input, seed and options.
[Distributed execution](mpi/README.md) uses separate keyed streams,
rank-local output and sharded checkpoints on supported point and rigid
models. Use the [P7–P11 results](reports/9aca/README.md) to interpret
the statistical comparisons, rank changes and scaling. Check
[serial text exchange](SERIAL_EXCHANGE.md) and [original MPI entry
points](mpi/LEGACY_ENTRY.md) before recovering historical output.
The older comparisons below describe specific formats and revisions.

The [PSF writer](src/topology.rs) now declares all three title rows.
The original C++ writer declares two. In the [segment comparisons](reports/9cv/psf.tsv)
the remaining bytes are unchanged for all 368 files.

The [GUI export tests](DOWNSTREAM.md#gui-and-rotation-checks) cover
free motion in boxes and spheres. With no reactions, contact settings
do not enable assembly. A requested transition table contains zero
entries and empty lifetime bins. Independent centered points can also
exchange those zero tables through serial text.
The box run matches the C++ reference up to its repeated final output.
The sphere run has only a native split comparison.

The [17 GUI reaction cases](reports/9cw/README.md) add point association,
release, state labels, independent parent creation and native continuation
on cf7da14. Deterministic MPI and hybrid modes match the full serial
directories across 83 segments. Both sink cases preserve
the documented C++ trajectory header and ordering differences in the
comparison.

[Serial GUI exchange](reports/9cy/README.md) supports independent stateless
parent creation, empty tables on centered independent points and recorded
point-pair tables without removal. At splits 1, 4 and 8 the 51 Rust text
round trips reproduce the full native snapshot. Existing C++ files without
RX1 lose original identities after deletion. The optional serial peer
carries IDs, the next ID and the interleaving of the removal lists through
30 independent continuations. Use native files for mixed independent parent
and source or sink rules.

[Contact-triggered state changes](reports/9cx/README.md) use native v28 or
v29 for two soluble points in bulk. The 144 runs include explicit
controls for reference differences in species counts (#126), the
first reverse direction (#130) and spherical displacement (#131).
The original and adjusted references are tracked separately. The 432
deterministic MPI segments reproduce serial outputs on 40a29b6.

[Two-site population exchange](reports/9cp/README.md) requires stable
particle identities after removal. For [independent state labels](reports/9cq/README.md)
the v25 counter records repeated transitions across a split.
[Live C++ test peers](reports/9co/README.md) exercise message exchange
with the original record methods on little-endian LP64 builds.

[9bd](reports/e2e89a33e784/README.md) extends five models to 32→64
steps and tests v18 through empty pools and subsequent slot reuse.
Use a C++ build including `d54c7ca` for these controls. All 108 printed
coordinate and GSL checks passed. The largest unrounded coordinate
difference was 4.095 × 10⁻¹¹ nm. Retain native v23 when there are
unprojected open edges. See the [version-specific limits](CHECKPOINT_MATRIX.md).

[9bc](reports/567d38852001/README.md) reaches 78 exports for 78
standalone inputs and 77 Rust continuations. The remaining input ends
at step 1. The five newly covered files and a v18 control use an actual
serial driver built with the corrections through `e70069b`. An older
binary may ignore or lose RX1, use zero placement bounds on restart
or count retired coordinate rows. Check [the export conditions](README.md#exporting-a-serial-restart)
before exchanging files. These results cover selected states and seeds.

The [9bb evidence](reports/9df5cf2ce0dd/README.md) covers 73 exports
in 78 standalone runs, including 25 new continuations through the actual
C++ binary and one same-step read. See the
[export conditions](README.md#exporting-a-serial-restart) for v18.
A matching printed frame and GSL file establish a short continuation.
Neither measures long-term convergence or sub-print precision.

The [9ba evidence](reports/ea5cc6e5f4f2/README.md) includes recovered
natural cycle breaks, collision retries with simultaneous population edits,
longer three-seed plane controls and optional distributed decisions.
The [archive audit](ARCHIVE_AUDIT_2026-12-19.md) separates native
continuation, Rust exchange through C++ files and C++ executable comparisons.
An old C++ run can contain a lipid displaced from its plane after joining
sites at incompatible heights. Keep such files separate from valid resumes.
The corrected reference counts an impossible planar pose in the geometry
bin and drops reweighting history for a certain encounter. Older invalid
weights still fail validation. Rust now supplements the 3D candidate
list for anchored endpoints within the xy disk. This affects selection
and RNG consumption while leaving the 3D exclusion tests in place.

The [9az compatibility results](reports/16a045d51067/README.md) compare
all eleven paired trajectories with a corrected serial C++ driver and
preserve the three divergences from the original driver. All 150 printed
post-import v16 frames agree. Raw binary64 ap2 coordinates still differ.
Multi-particle v17 exchange requires the in-place C++ transmission fix
to maintain particle order. Native copies preserve offsets exactly.
Absolute-site TX1 reconstruction can change their low bits.

The previous [9ay compatibility results](reports/482cb62c75ac/README.md) cover
the 11 paired collision trajectories, the v16 restarts at steps 10, 50
and 90, and eight forced v17 crossings. The paired comparison still has
three unsafe C++ poses. Six v16 frame comparisons differ in printed ap2
coordinates. Forced transmission requires the corrected C++ serial driver
and replacement counters. Native v23 records surviving unprojected links
after ring opening and requires an updated reader.

See the [parallel validation report](reports/8c938223ce1d/README.md)
for optional build modes, restart compatibility and performance measurements.
See the [serial chain report for 862475ae9e0a](reports/862475ae9e0a/README.md)
for growth comparisons, the high-rate numerical limitation and archived package checks.
See the [verification report for 96f29ffdd333](reports/96f29ffdd333/README.md)
for package checksums, inventory rows and a checkpoint upgrade test.

## Choosing a workflow

A current self-contained C++ serial file can supply the original declarations
with `groove -r restart.dat --cpp-rng rng_state --out next`. For a later
native segment, retain the serial file and pass `--cpp-model restart.dat`
with `-r next/restart.rsdat`. See the [commands and limits](README.md#continue-from-a-c-archive-without-the-input),
[paired C++ comparison](reports/9wm/README.md) and [remaining cases](reports/9wu/README.md).
Use the original model for incomplete histories. Always distinguish a new
stream from exact continuation.

| Task | Rust entry point | Scope |
| --- | --- | --- |
| Inspect an input | `groove -f FILE --inspect` | Reads blocks without loading templates. |
| Validate an executable model | `groove -f FILE --check` | Loads templates and compiles supported rules. Check historical overrides in the [serial guide](README.md). |
| Run a serial segment | `groove -f FILE -s 123 --until 10 --out first` | Iteration 0 is the initial frame. Choose an endpoint no later than nItr minus one. Use a new output directory. |
| Resume native state | `groove -f FILE -r first/restart.rsdat --until 20 --out next` | Includes the random stream and model fingerprint. Repeat dynamics flags. Certain schedule, rate and species changes are supported with `-a`. |
| Exchange state with serial C++ | `--import-cpp FILE --cpp-rng FILE` or `--export-cpp` | [Supported point models](README.md#exporting-a-serial-restart), [independent rigid bodies](README.md#independent-rigid-restarts), [two-site chains and rings](README.md#two-site-assembly-restarts), [single-rule implicit surfaces](README.md#single-rule-implicit-surface-restarts), [fixed implicit dimers](README.md#implicit-dimer-restarts) and selected v14 networks with [indirect and axial partners](README.md#indirect-and-axial-restarts) or [conditional adapters](README.md#conditional-adapter-restarts), including the [five-type network](README.md#five-type-serial-restarts) and [six-site thin box](README.md#six-site-serial-restarts). See also the [v15 multi-anchor controls](README.md#multi-anchor-serial-restarts), [v16 explicit plane](README.md#explicit-plane-serial-restarts) and [v17 compartments](README.md#spherical-compartment-inside-a-box). Keep the text and binary files from the same step together. The GSL file lacks an iteration ID. |
| Run with MPI | `groove-mpi` | [rsmpi with Open MPI 5 or 4, or MPICH](MPI_COMPATIBILITY.md). Use PBS for all MPI runs. Restart through the shared Rust checkpoint. |
| Combine outputs | `nerdss-data` | [Counts, histograms, XYZ and rank CIF](DOWNSTREAM.md). Join consecutive segments in time order. Sum rank contributions at a common time. [Extract a PDB frame](DOWNSTREAM.md#converting-a-trajectory-frame-to-pdb) using the model. |
| Inspect individual sites | `--print-system-info` | Stable Rust IDs, reciprocal partners and explicit components. [Diagnostic event flags](README.md#forcing-events-for-diagnostics) change the dynamics. |

## Verified scope

The inventory distinguishes syntax checks, short runs, native continuation,
C++ comparisons and agreement between Rust execution modes. Passing one
does not establish the others.

| Evidence | What passed | Remaining limit |
| --- | --- | --- |
| [Primary inventory](TESTING.md#all-validation-inputs-at-original-population-sizes) | All 23 validation inputs ran through 10 updates at original population sizes, with serial, MPI and split-run checks. | A [four-seed restart comparison](TESTING.md#planar-point-selection-and-longer-continuation) covers 200 updates per case. Full Rust runs also cover [two-state switching](TESTING.md#full-two-state-schedule) and [source and removal](TESTING.md#full-source-and-removal-schedule). Other long-run distributions require separate evidence. |
| [Secondary inventory](TESTING.md#secondary-inventory-execution) | Of 68 entries, 66 ran through a split at the first or second update. These include 55 direct loads, five additions and six explicit historical choices. | One parent input has missing templates and conflicting rates. A rate-only file lacks a matching base. Neither can be treated as a complete runnable model. |
| [Serial checkpoint exchange](TESTING.md#several-independent-point-types) | Fixed independent points including [mixed planar and bulk populations](TESTING.md#independent-bulk-and-planar-points) and [rigid bodies](TESTING.md#independent-rigid-restarts), [planar capture-step imports](TESTING.md#importing-at-the-instant-of-capture), selected [population changes](TESTING.md#spherical-population-checkpoints) and [reversible pairs](TESTING.md#explicit-plane-pair-restarts) including [labeled sites](TESTING.md#labeled-point-pair-checkpoints) and [coupled state changes](TESTING.md#coupled-point-restart-exchange) have bidirectional tests. These also cover [single-rule implicit surfaces](TESTING.md#single-rule-implicit-surface-restarts) and [two-site chains and rings](TESTING.md#two-site-assembly-restarts) including [three types, three products and transition histories](TESTING.md#typed-two-site-restarts). | Two-site exchange requires fixed populations and distinct endpoints within each product. Conditional rules for one product must share a release rate and loop factor. General C++ assemblies, larger implicit-surface networks and C++ rank checkpoints require other formats. Continue those Rust runs with native snapshots. |
| [Fixed implicit dimers](reports/4e1605fdfe04/README.md) | Rods or rotating bodies in a box with one shared carrier type, one soluble dimer product and one direct anchor per particle. The writer preserves separate capture and pair counts, symmetric rates and labels. | Fixed populations and stateless sites only. Use native checkpoints for multi-anchor dimers, spherical multi-rule models, transition tables and cluster overlap checks. |
| [Indirect and axial networks](reports/823eb50c694f/README.md) | Fixed `fel` and `fela` box models with one implicit carrier type and five or seven products. Ordered site conditions, product lists, separate counts and 60 event bins. | Stateless sites and at most one anchor per particle. Unsupported transition tables still require native checkpoints. |
| [Conditional adapters](reports/09c49ae179c4/README.md) | Fixed `ap2cla` box model, three gated targets, six conditional leg pairs and one shared leg count. The disabled table width survives serial exchange. | Stateless sites, no cluster retries or active transition tables. Keep matching GSL files with each checkpoint. |
| [Five-type networks](reports/ccdd768ba5fc/README.md) | Fixed `parmscross` box model with 17 products, direct anchors on `f` and `ap2` and an optional `clat` transition table. Each conditional row retains its converted release rate. | Excludes cluster retries, alternate dual-binder topologies and changing populations. Use the templates from the `test` directory. |
| [Six-site thin boxes](reports/093438f6446d/README.md) | One irreversible side anchor, five symmetric site pairs including a zero-rate tip, optional transition statistics and a fixed carrier pool. | Two-particle checkpoints through step 10. For the four 200-body controls at seed 123 use steps 1–9. Rust rejects step 10 because two free sites overlap. |
| [Multi-anchor v15](reports/14afba39b3c8/README.md) | One seven-site body, three direct contacts with one implicit carrier type, ordered sites and an unbound removal pool. 1,120 imports and 876 three-way C++ restarts passed. | These controls disable cluster checks and keep one body. Only 43 C++ reloads matched the uninterrupted final RNG. Keep the same solver revision for replay across the release correction. |
| [Cluster and growth v15](reports/e5cf4c2768ad/README.md) | 23 fixed controls with cluster checking enabled and one growth run from one to seven bodies. All 240 imports and 216 three-way reloads passed. | Start with one body and retain all allocated IDs. Use native recovery through deletion or replacement. With the extreme capture rate, Rust agrees with refined C++ integration on four seeds. Three differ from stock C++. |
| [Cluster threshold and turnover](reports/df3662f93c71/README.md) | 516 serial sweeps, 68 retries, native splits for 192 runs of 10,000 steps, 64 paired single-body controls. Retired IDs require native checkpoints. |
| [Long v16 and closed v17 wall](reports/a8ac1ce55014/README.md) | Plane exchange at 10, 50 and 90 through step 100. The patched C++ exterior monomer matches four 500-step runs. | The plane resumed at 10 diverges at 15. Two isolated last-decimal differences from 50. Historical invalid wall poses remain unsupported. |
| [Multi-anchor follow-up](reports/a8ac1ce55014/README.md) | 16 × 80,000 steps. Two last-anchor losses. Three-member retries at 29 and 31 with branched random streams. | Median whole-particle lifetime unresolved. Six stock replay mismatches localized, five distinct histories. |
| [Distributed state transitions](reports/a8ac1ce55014/README.md) | Single-site deterministic target per state. Uneven three-state hybrid to MPI continuation across hosts. | Prefix draws and remote motion replay remain. No measured two-host speedup over serial. |
| [Extended v16 and v17 exchange](reports/7a44d4797da7/README.md) | 21,600 particles at steps 1–3. Rebuilt C++ reads TX1 directly. 16 legacy and four new site cases checked. | Old text requires the original `-f` model for one reversible monomer transfer. Pre-fix C++ remains unsafe. |
| [Natural contacts and slow release](reports/7a44d4797da7/README.md) | 1,024 native splits. Trimer and tetramer retries observed during 480,000 follow-up steps. | Five of 11 targeted replays matched C++ through the next step. No complete last-anchor lifetimes were observed at the low off-rate. |
| [Resident switches](reports/7a44d4797da7/README.md) | Distributed binary decisions, two-way MPI and hybrid continuation at 5,003 copies, timings at 65,536 copies. | Four CPUs on one host. Serial was fastest at 256 steps. |
| [v16 and v17 exchange](reports/df3662f93c71/README.md) | 5,400 explicit particles. For v17, Rust imports 156 valid archives and rejects four closed-wall violations. | Use the paired model. The pre-fix C++ compartment reader crashes on reload ([#25](https://github.com/LifeWorks/GROOVE/issues/25)). |
| [Explicit plane v16](reports/6120304655de/README.md) | 38 three-type cases, 380 imports and 342 three-way C++ restarts. All matched the uninterrupted final RNG. | Reduced populations with a single planar point, no state switching or cluster checks. Large native scaling runs do not establish C++ archive compatibility. |
| [Cluster retries and turnover](reports/6120304655de/README.md) | 68 matched retries in 80 runs with serial neighbor ordering. Four native checkpoints have first attachment, birth and removal in the same step. | Raw lists differ in 11 dual-body cases. Keep native checkpoints whenever IDs retire. The 32-seed count tests use irreversible attachment. |
| [Competing two-site partners](reports/724e084b52be/README.md) | Two products compete for the same site. Both products are exercised as the winner. Four cases passed 40 imports and 12 three-way C++ continuations. | Fixed populations in a box. All 3,003 frames of three 300-particle runs had identical printed XYZ rows and counts with `--serial-neighbors`. Identical endpoints and arbitrary networks remain unverified. |
| [Conditional two-site rates](reports/43bc84b50f71/README.md) | Six conditional cases cover ordered rate rows, auxiliary sites and a change of mobility and rate after binding. 60 imports and 18 three-way C++ restarts passed. | Three 300-particle runs with the serial neighbor option. Shared-site competition and general reaction networks remain outside this test. |
| [Three-type two-site runs](reports/9b2425ae5ec2/README.md) | All 60 sampled GSL states and transition tables matched. Counts agreed across 6,006 frames. All 60 sampled C++ imports and all six native midpoint restarts passed. | Six 1,000-step trajectories with the C++ neighbor option. 371 of 11,702,691 XYZ rows differed by up to 1.415e-6 nm in Euclidean distance. No all-seed or long-time guarantee. |
| [Two-site runs](TESTING.md#original-two-site-populations-through-1000-steps) | Six 1,000-update trajectories agreed with C++ at all 60 sampled checkpoints. Separate traces covered 1,203 frames with one 0.000001 nm difference. | The hexamer comparison uses `--serial-neighbors`. The controls reached three particles per complex at most. Longer trajectories and larger clusters require separate tests. |
| [Parallel ownership](TESTING.md#resident-motion-with-variable-populations) | Serial and MPI files match on short controls, with rank changes and direct transfers of free particles and fixed groups. | Dynamic interacting models still need global state for ordered decisions. The default path replicates state. Timing varies with the model and output interval. |
| [Local distributions](README.md#local-release-archives) | Offline builds, extracted executables, documentation and checksums. | Open MPI is an external dependency. Archive checksums test integrity. They do not establish publisher identity. |

The [48-particle growth control](TESTING.md#p0-serial-chain-controls) reached
six members. Its 600 sampled frames, event counters and random states matched.
79 of 42,856 retained weights exceeded 1e-12 absolute difference from C++.
At the same Rust inputs each of those updates matched the independent
decimal reference within 5.26e-16.

## Differences that affect interpretation

* A grouped free-state transition uses the last eligible rate. A rigid
  association uses the most required ancillary sites and the first tie.
  See the [free-switch exchange](reports/9xf/README.md) and [association
  selection](reports/9xb/README.md). Older C++ writers can undercount
  species by one per extra free rate (#464). Rust writes the physical total.
  For a historical file the two declared totals must agree, and the
  templates, product identifiers and all rate rows must match.

* On the documented reversible two-body state changes, Rust executes the
  enabled reverse rate and decrements its own observable. The original
  selector skips the index-zero or single-rate cases. See [the independent
  return controls](reports/9wx/README.md) and [four resident paths](reports/9wy/README.md).
* For dual captures Rust imposes both anchor and distance constraints. The
  spherical reader preserves an eligible measured pose. A legacy unmarked
  planar span is corrected around its mass center only under the recorded
  height and attachment conditions. [Full poses and numerical criteria](reports/9wz/README.md)
  also document the 16 original planar timeouts and independent quadrature.
  The trajectory comparison for those timeouts uses a diagnostic cache.

- The [complete source and removal schedule](TESTING.md#full-source-and-removal-schedule)
  passed in Rust with a restart at 30,000. The unmodified serial C++
  stopped at update 133 in the overlap loop. A private empty-slot guard
  allowed the first 500 updates to be compared. All count rows matched.
- For a [thin box](TESTING.md#six-site-thin-box), the C++ neighbor search missed
  an overlap across nonadjacent center cells. The [isolated sweep
  test](reports/093438f6446d/README.md#what-happened-at-step-10)
  confirms the cause. Rust checks proposed positions and resamples
  even with `--serial-neighbors`.
- In a [closed compartment](TESTING.md#compartment-comparisons), one C++
  trajectory crossed a boundary at zero entry rate. Rust reflected it.
- The unmodified serial executable can access an absent surface table in a
  [sphere without an implicit surface](TESTING.md#independent-particles-in-a-sphere).
  The corresponding comparisons use a guarded executable built privately in PBS.
- Rust writes live XYZ row counts after removals and a single final frame.
  The original program can retain retired rows in its header and repeat the
  endpoint. C++ also restarts some box sources at x = 0. Use native continuation
  to preserve the Rust placement distribution.
- After a join, a free end of a dimer can retain an encounter with a
  monomer or another dimer. The [reweighting correction](TESTING.md#auditing-the-encounter-weight-correction)
  changes some v5 history fields. Older files lack the discarded weights.
  Keep the original binary for exact replay of an earlier path.
- On all 60 [single-rule implicit surface reloads](TESTING.md#single-rule-implicit-surface-restarts),
  C++ produced the same result with both writers. Its final RNG state
  differed from uninterrupted C++ in all 60 cases. Rust imports matched
  the uninterrupted reference on all 200 short continuations.
- For [fixed implicit dimers](reports/4e1605fdfe04/README.md),
  compare uninterrupted C++ with stock reloads separately from writer
  compatibility. All 102 converted pairs reproduced the original
  reader's trajectory. Only 1 of the 102 stock restarts preserved
  the RNG state of uninterrupted C++.
  The [rounding table](reports/4e1605fdfe04/rounding.tsv) identifies
  every allowed printed difference. For exact continuation within
  Rust keep `restart.rsdat` and the same neighbor setting.
- For the [indirect and axial controls](reports/823eb50c694f/README.md)
  all 470 Rust imports matched the original endpoint XYZ and GSL.
  Four `carry` starts show one intermediate coordinate crossing a
  rounding boundary. All 141 converted pairs reproduced the original
  reload trajectory. Only eight original C++ reloads preserved the
  uninterrupted RNG state.
- For [conditional adapters](reports/09c49ae179c4/README.md), the
  original, re-exported and independently generated pairs gave the
  same trajectories and final GSL bytes in all 111 C++ comparisons.
  Only three original reloads preserved the uninterrupted RNG state.
- For [five-type networks](reports/ccdd768ba5fc/README.md) compare
  uninterrupted C++ to Rust imports separately from the original
  reader's three-way comparison. Only 10 of 105 stock reloads
  reproduced the uninterrupted final RNG in the ten-step controls.
- In the [C++ MPI control](TESTING.md#c-mpi-reference), 15 of 16 four-rank
  runs changed a fixed population. Rust retained all 108 IDs. Duplicating
  those particles would violate the ownership invariant.

## Before changing the default executable

1. Resolve or document the input choices and agree on which legacy formats
   and downstream readers must be supported. Preserve the reference inputs.
2. Repeat the [test procedures](TESTING.md) and [check the archived candidate](TESTING.md#checking-a-committed-candidate).
   Check longer seeded distributions for each intended model class, with
   particular attention to geometry, rejection, state changes and restart.
3. Check conservation and resource use on the intended rank counts and
   hardware. Record the actual output interval and population in comparisons.
4. Verify the extracted archives and the intended downstream tools, keep
   a working rollback path and obtain release approval.

The original build and install targets remain unchanged. No archive is
published by the PBS jobs.

## Axial and mixed points

The [9be controls](reports/67a6b14986fb/README.md) include 192
numeric cases, 20 single-pair trajectories, 160 serial exchanges, 60
multiple-pair trajectories and 120 native recovery points. The signed
zero-radius kernel is tested separately from the end-to-end simulations.
C++ builds predating `3ae528c` can leave two free sites less than one
contact radius apart after simultaneous axial releases.

The [9bf mixed controls](reports/37a2b3eaa688/README.md) cover one point
of each type, both declaration orders and four initial geometries. Keep
the full-space 3D encounter for this mixed case. The restricted motion of
the bound pair does not justify using a planar half-space reaction rate.
Additional models that require orientation changes or a bulk protein
engaging another site while attached are outside these controls.
