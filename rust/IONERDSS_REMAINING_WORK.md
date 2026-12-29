# ioNERDSS work remaining for GROOVE 0.5.0

[Audit](IONERDSS_FEATURE_AUDIT.md) · [Matrix](IONERDSS_FEATURE_MATRIX.tsv) · [Acceptance](IONERDSS_DEFINITION_OF_DONE.md)

Verified 12/44 mandatory contracts, 36/173 weighted points (20.8%). 32 mandatory contracts remain, worth 137 points.

All open rows below block delivery. E requires an exercised external interface. P0 covers critical paths, P1 covers standard workflows and P2 covers narrower checks. See the matrix for current findings, source paths and receipts.

## P0

| ID | Work | Points | Closure condition |
|---|---|---:|---|
| A08 | Discovery and selection | 4 | Depth 0 through 3, skip DATA descendants, handle missing or ambiguous IDs and indices |
| A09 | Lazy SimulationData and typed queries | 6 | Single and list selectors, missing tables, raw histories, cumulative windows, tracked types, identical shapes and values |
| M02 | Workspace editing | 5 | Preserve comments and other fields, change parameters, geometry, species and scoped reaction fields, add states, reject invalid changes before writing |
| X03 | Independent replicas | 6 | Compare two final checkpoints with explicit direct seeds, reject duplicate indices and effective seeds including 0 and 4357, support explicit replay |
| X04 | Batch execution and status | 5 | Isolated paths, bounded concurrency, recorded commands, job ID, seed, failure and output logs. Preserve prior attempts |
| X05 | Python restart | 4 | Use native checkpoint without reseeding and compare to uninterrupted run. Keep historical layout entry distinct |
| P01 | Unified user commands | 5 | Discover commands, help and version, useful errors and exact legacy flag behavior in Bash and Fish |
| P02 | Python bindings and module paths | 6 | Install independent wheel, call Rust without subprocesses for analysis, verify public imports, exceptions and optional imports |
| P05 | CPU and parallel candidates | 4 | Independently install and exercise all candidate packages, Rayon, direct, rsmpi, hybrid and restart |
| P08 | Documentation and final acceptance | 5 | Verify examples, reports, archive checksums, issues, frozen revision, evaluation and no open delivery gate |

## P1

| ID | Work | Points | Closure condition |
|---|---|---:|---|
| A10 | Analyzer statistics and cache | 3 | Match names, dtypes, repeated calls, temperature changes and empty transitions |
| A11 | Independent-run summaries and export | 4 | Analytical mean, sample dispersion and n. Reject mismatched grids and duplicate input files. No rank pooling |
| M03 | Model inventory and parameter queries | 3 | Inspect both file kinds, reaction sections, common dict keys and text views, verify readback |
| M04 | System and component registries | 5 | Round-trip nonempty system, restore references and match summaries, coordinates and validation |
| M05 | Geometric models and deck export | 4 | Compare a geometric reference and actual exported deck inventory, record parser and short-run compatibility |
| M06 | General structure file workflow | 7 | Verify standard local file route, configuration round-trip and exported files on a generic fixture, report unsupported inputs |
| M07 | Validation data and alignment | 5 | Check dataclass identities, known rigid transform, nonzero residual and generic deck artifact paths |
| X06 | Executable selection and installation | 3 | Resolve explicit file, directory, PATH and missing executable. Verify archive installation and legacy opt-in |
| X07 | PBS lifecycle | 3 | Submit on a live idle queue, check job receipt, status, logs and resume. No implicit submission |
| N01 | ODE system, solve and save | 5 | Match returned tuple, analytic decay and existing ODE tests, CSV and figure, preserve solver tolerances |
| N02 | Reaction parsing and graph conversion | 3 | Check symbolic example, ordering and geometric object path or documented guard |
| V01 | Analysis plots and legacy dispatch | 4 | All four plot types, styles, custom axes, heatmap values, legacy dispatch and saved image readback |
| V02 | Noninteractive plotting | 3 | Output well-formed labeled plot, correct finite points, gaps and limits without a display |
| V04 | Movie export | 4 | Render short geometric trajectory offscreen, check image content and actual frames with controls |
| V05 | Simularium conversion | 4 | Read back exported times and participants on a local fixture. Preserve upstream #106 limitation |
| V07 | Interactive desktop entry points | 6 | Open both frontends in a virtual display, exercise user actions and data-bound plots, verify event loop and clean close |
| P03 | Interactive notebooks | 3 | Run migrated notebook with clean kernel, inspect data, plotting and exceptions, map 13 notebooks |
| P04 | Offline Python and visualization distribution | 5 | Clean offline environment, wheel metadata, installation, serial independence and real optional feature tests |

## P2

| ID | Work | Points | Closure condition |
|---|---|---:|---|
| M08 | Graph, component, geometry and file helpers | 3 | Check import identity, representative registry, graph, vector, units, string and parameter operations with existing tests |
| N03 | Optional stochastic solver and time alignment | 4 | Check solver identity, fixed-state replay, conserved total and time alignment on simple mathematical control |
| V06 | Optional visualization integrations | 3 | Check PyMOL frame output and legacy OVITO smoke where installed, diagnose missing runtime |
| P06 | Finite timings | 3 | At most six tasks, warm-up and three measured runs, same inputs and hardware, no timing correctness shortcuts |

## Separate disclosures

- M09 (H) Specialized optional prediction sidecar. Non-default component outside the standard upstream installation. No independent evidence.
- M10 (H) Specialized reconstruction scripts. No top-level export, website API or maintained tutorial entry and no independent evidence.
- F01 (F) Retired examples and internal tools. The retired examples point to tutorials. Developer-only code is not an application API.

To refresh this view after updating evidence, run `python3 -B rust/tools/io_coverage.py --git --write`. The script checks the register structure and paths. Reviewers still have to evaluate the actual results.
