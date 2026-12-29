# GROOVE 0.5.0 integration acceptance

**Decision on 29 December 2026** · The release candidate passed the
44 required workflows frozen for this milestone. The maintainer approved the
[v0.5.0 release](releases/v0.5.0.md) with the name **GROOVE Studio** for
modeling, analysis and visualization. Full compatibility uses optional Python and external tools.
Two specialist components remain unverified. GROOVE makes no claim of a
line-for-line Rust port or a drop-in replacement for all upstream imports.

[Full matrix](IONERDSS_FEATURE_MATRIX.tsv) · [Source audit](IONERDSS_FEATURE_AUDIT.md)
· [Criteria](IONERDSS_DEFINITION_OF_DONE.md) · [Open work](IONERDSS_REMAINING_WORK.md)
· [Packages and checksums](reports/io05/delivery/README.md) · [Release notes](releases/v0.5.0.md)

| Reference | Commit or record |
|---|---|
| Starting branch | [feature/ionerdss at 895ab88a](https://github.com/LifeWorks/GROOVE/commit/895ab88a3e27e35fd6ee0f43d09184edff014754), based on the released 0.4.1 |
| Reference software | [ioNERDSS 2.2.5](https://github.com/JohnsonBiophysicsLab/ionerdss/releases/tag/v2.2.5) at `763dfe8c96d405b0694953342607260b551f97aa`. [PyPI](https://pypi.org/project/ioNERDSS/2.2.5/) and [source tree comparison](reports/io05/audit/online.tsv) agree. Reviewed main d2149a42 changed one troubleshooting notebook. |
| Final program and all distributed files | [0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a](https://github.com/LifeWorks/GROOVE/commit/0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a) |
| Installed evidence | [1dbdfa963c4caaec3cafcf7b5417f9cd2e1d5ffa](https://github.com/LifeWorks/GROOVE/commit/1dbdfa963c4caaec3cafcf7b5417f9cd2e1d5ffa) |
| Release | [v0.5.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.5.0) includes the [accepted revision](https://github.com/LifeWorks/GROOVE/commit/e0d93f05cf3fbaa64e9db8f2b97ec54a9b5e5838) plus publication records. The GitHub wheel uses `import groove`. No Python index upload. |

## 1–3 · Coverage and implementation

**1. Required workflows.** The original [inventory](reports/io05/audit/)
examined 171 Python files, 1,998 definitions, 16 public names, 17 documentation
pages and 13 tutorials. The [frozen matrix](https://github.com/LifeWorks/GROOVE/blob/5525893a67872bbaf87dbc52fd85d653e07277d1/rust/IONERDSS_FEATURE_MATRIX.tsv)
assigns each workflow a scientific or user-visible test, independent of
how many low-level functions contribute. Only an exercised workflow earns
its original weight. At the start 12 required rows earned 36/173 (20.8%).
The completed set earns 173/173 (100% of this integration scope). Of 47
rows, 23 meet exact checks, four meet numerical criteria, four intentionally
correct a documented discrepancy, 13 depend on exercised external
interfaces, two are unverified and one covers retired or developer tooling.
This percentage does not measure native code coverage.

| Area | Required | Weight | Direct evidence |
|---|---:|---:|---|
| Output loading, numerical analysis and statistics | 11/11 | 38 | [Original tables](reports/ionerdss/), [selection and statistics](reports/io05/analysis/), [1,944 segments](reports/io05/schedules/) |
| Model inputs and object exchange | 8/8 | 36 | [Scoped editing](reports/io05/workspace/), [geometry and object checks](reports/io05/objects/) |
| Launch, restart and provenance | 7/7 | 27 | [Replica controls](reports/io05/batch/), [PBS continuation](reports/io05/segments/), [installed study](reports/io05/delivery/378447.log.txt) |
| Mathematical calculations | 3/3 | 12 | [Analytic and saved-output checks](reports/io05/numerical/) |
| Plots, video, viewers and interactive applications | 7/7 | 27 | [SVG](reports/io05/cli/), [rendered frames](reports/io05/visuals/), [desktop events](reports/io05/desktop/) |
| User interfaces, deployment and evidence | 8/8 | 33 | [Public API](reports/io05/python-api/), [kernel](reports/io05/notebook/), [examples](reports/io05/guides/), [clean installs](reports/io05/delivery/) |

**2. Unavailable workflows.** M09, a specialist optional prediction
component, and M10, standalone reconstruction scripts, were recorded as
H at scope freeze. Neither has an accepted implementation or independent
run here. The [notebook mapping](reports/io05/notebook/README.md) distinguishes
their scope from the ordinary user paths. Internal imports, custom widgets
and every upstream example unchanged are outside the demonstrated coverage.
The original System class loader can lose data. Use the GROOVE loader.
A center-only exported template can be inspected but cannot simulate
without the required site data. Both solvers rejected this input.

**3. Native Rust.** The solver and existing checkpoint formats are
retained. Rust implements deck inspection, scoped validated edits, batch
planning, seed tracking and local execution, directory discovery, table
and history readers, joins and rank reductions, exact compositions,
size and transition summaries, independent-run statistics, CSV and JSON
exports, trajectory tables and standalone SVG. There is a single reader
implementation for the CLI and [PyO3 extension](PYTHON_BINDINGS.md).
The [architecture](IONERDSS_ARCHITECTURE.md) records the API boundaries.

## 4–7 · Runtime choices

**4. Python.** The [verified public surface](reports/io05/audit/exports.tsv)
includes two integrated facades (`Analyzer` and `Simulation`) and fourteen
names delegated to the original 2.2.5 package. Analysis calls the extension
in-process. The launcher selects an installed solver in its own working
directory. NumPy, pandas and SciPy supply typed and sparse objects as
needed. The compatibility layer retains external object classes, original
ODE integrations, plotting, notebooks and desktop operations. The optional
stochastic adapter combines Rust event tracking with Python helpers and
the reference random stream. `groove study` uses the existing Python
standard-library driver.

**5. Other tools.** MPI runtime libraries must match the parallel build.
Movie encoding requires a compatible FFmpeg. Simularium uses its own
converter. Qt and Tk need an appropriate display. OVITO and PyMOL run
in their own host environments. The [driver logs](reports/io05/delivery/cases.tsv)
cover these paths under Xvfb on Kodiak. [Optional profiles](../docs/python-installation.md)
keep the serial program independent of them.

**6. Without Python.** The serial program supports validation, editing,
running, restarting, local batches, numeric analysis, table export and
SVG. [378446](reports/io05/delivery/378446.log.txt) ran a serial example
with no Python or MPI on PATH. Full ioNERDSS compatibility still requires
Python. A wheel alone does not install the solver.

**7. Without the C++ NERDSS executable.** Yes for the accepted workflows.
The Rust application owns simulation and continuation. The old program
is a historical control. Keep the [documented input and restart limits](COMPATIBILITY.md)
and the original profile with archived data. Parallel and third-party
components can have their own compiled dependencies.

## 8–9 · Moving existing work

**8. Migration.** Follow the [migration table](../docs/migrating-from-ionerdss.md).
Start with a copy of one result directory. Match times and type labels.
Use new directories for jobs and select a specific executable. Keep the
original environment until the comparison passes. Use `groove.load_system`
or `groove.system_from_dict` for the documented JSON cases.

**9. Script changes.** Simple analysis cells often need only
`from groove import Analyzer`. Programs that launch replicas, use private
submodules, depend on implicit working directories or customize widgets
need specific review. Make seed lists, continuation mode and the requested
tracked type explicit. There is no measured whole-notebook edit percentage.
The [GROOVE notebook](../docs/examples/analysis.ipynb) ran in a clean
kernel. The thirteen reference notebooks were mapped to workflows. They were
not all executed unchanged.

## 10–11 · Analysis timings

**10. Installed API comparison.** [PBS 378419](reports/io05/optimized/)
compared the GROOVE release wheel and ioNERDSS 2.2.5 on the same saved
data on one AMD EPYC 9655 core. One warm-up and three measured runs per
path. The table reports medians. Larger ratios favor GROOVE. Inputs were
local and warm. This measures analysis, without simulation or cold imports.

| Workload | ioNERDSS ms | GROOVE ms | Ratio |
|---|---:|---:|---:|
| Count tables | 23.157 | 17.133 | 1.352× |
| Discover 1,944 saved segments | 21.827 | 12.359 | 1.766× |
| Time series | 5.364 | 4.652 | 1.153× |
| Two transition histories and final statistics | 101.975 | 25.443 | 4.008× |
| Five-frame Simularium output | 499.994 | 501.780 | 0.996× |
| Load and summarize all 1,944 segments to CSV | 1739.787 | 628.318 | 2.769× |

[First trials](reports/io05/timing/round1/raw.tsv) · [Second trials](reports/io05/optimized/round2/raw.tsv)
· [Timing ranges and controls](IONERDSS_PERFORMANCE_REPORT.md)

PBS 378413 and 378415 make up round one. The only performance change was
typed column construction, reducing the count-table time from 35.022 to
17.133 ms. Pure Rust parsing of these 64 tables took 5.855 ms. Returning
lists through PyO3 took 7.139 ms. Those paths return different objects
from pandas and receive no public speedup score. The measured commit was
[6b8b1584](https://github.com/LifeWorks/GROOVE/commit/6b8b158453ed7159610f32268cef536d7a4a59d0).
The reader, Python implementation files, extension source and harness are
unchanged through the final build. Release packaging and conditional
spatial re-exports changed. No timing round was repeated for packaging.

**11. No demonstrated improvement.** Simularium uses the same external
converter. Its timing ranges overlap and its median is slightly slower.
The whole-directory speedup was already present before the single column
optimization. Three trials give descriptive results on these inputs.
There is no new performance claim for the simulation engine.

## 12–13 · Practical use

**12. Installation.** On Linux x86-64 start with the serial archive. Add
the matching Open MPI 5 or Open MPI 4 build when needed. The vendored
parallel source covers standalone Rayon. Use a separate CPython 3.12
environment with `analysis` or `notebook` for interactive work. Choose
`compat` or `full` for the retained external functionality. The local
wheel uses the CPython 3.10 stable ABI and was tested with 3.12.8 on
glibc 2.34. Other platforms require their own build or compatibility check.
The [installation guide](../docs/python-installation.md) explains the
private wheel cache and [visualization guide](../docs/visualization.md)
explains viewer requirements.

**13. Unified commands.** These are steps from the [tested Bash and Fish
example](../docs/examples/workflow.sh). Use a fresh copy of the
[replay directory](tests/fixtures/sites/replay/) with the package `bin`
on PATH. On Kodiak execute inside a PBS allocation. The exact count series
is 3, 2, 3, 2, 3. The [installed run](reports/io05/delivery/378446.log.txt)
covered each command below.

```bash
groove doctor
groove model show --json model.inp > model.json
groove run model.inp -c coords.txt -s 123 --out direct
groove analyze counts --column 'A(c)' direct/copy_numbers_time.dat > counts.csv
groove plot counts.csv --y 'A(c)' --title 'Sites & time' --y-label 'Count' --ylim 0 4 --out counts.svg
```

The [Python example](../docs/examples/replay.py) also ran two independent
streams through `Simulation` and `Analyzer`. The [walkthrough checks](reports/io05/guides/)
compare results and numeric values across both interfaces. See
[CLI help and usage](../docs/cli-reference.md), [PBS](../docs/examples/batch.pbs)
and [continuation](../docs/reproducibility.md) for longer runs.

## 14–16 · Interpreting results and future maintenance

**14. Differences that matter.** No unresolved critical discrepancy was
found in the accepted paths. Do not infer that arbitrary scripts will
produce identical results. Use the [issue links and individual evidence](reports/io05/delivery/issues.tsv)
for the scope of each change.

* [#652](https://github.com/LifeWorks/GROOVE/issues/652) preserves type
  identity in multi-type histories. [377798](reports/ionerdss/comparison.tsv)
  has 15 upstream comparisons and two independent raw block checks. The
  original 377799 launch and 377808 command examples are retained. Integer
  data match exactly. The validated floating summaries use relative
  tolerance 1e−14 with zero absolute tolerance and the same undefined entries.
  Matrix snapshots are cumulative. MPI fragments, restart segments and
  independent observations have different [combination rules](../docs/analysis.md).
* [#654](https://github.com/LifeWorks/GROOVE/issues/654) corrected reuse
  of the default stream across indices. Batches derive seeds from run
  indices unless specified. Seeds 0 and 4357 select the same underlying
  stream and cannot be counted as independent. A native restart continues
  the saved state. A supported historical restart can require an additional
  state file ([#658](https://github.com/LifeWorks/GROOVE/issues/658)).
* #655 and #657 cover edits and numeric vectors. #663–665 document object
  loading and invalid exports. [Model evidence](reports/io05/objects/) includes
  a rigid fit below 1e−13 nm and the distinct residual of a perturbed control.
* The [optional numerical adapter](reports/io05/numerical/) addresses
  repeat iteration, default propensity updates and absorbing states
  (#660–662). The ODE example reproduced the reference output and stayed
  within the separately justified solver error. #666, #669 and #672 affect
  overlay times, playback and selection. #673 and #674 cover disabled
  schedules and integer time columns. The original upstream classes remain
  unchanged. Use the documented GROOVE routes to receive the corrections.

**15. Tracking.** The [manual comparison](UPSTREAM.md) uses
`python3 -B rust/tools/ionerdss_upstream.py --online` and the existing
[NERDSS tracker](tools/upstream.py). Review [both sets of pins](IONERDSS_UPSTREAM_TRACKING.tsv),
compare changed APIs and record evidence for affected workflows before
adopting another release. The script never advances the frozen reference.

**16. Follow-up candidates.** Prioritize additional native coverage only
where reliance on a specific external class or graphics stack causes a
real deployment problem. A broader wheel platform matrix and automatic
migration of internal imports would be separate projects. M09 and M10
remain explicitly unsupported. None of this work has started.

## 17 · Release decision and reproducible evidence

**Approved for release within the frozen scope.** The v0.5.0 tag adds
release documentation and evidence to the tested program revision.
The acceptance results below refer to the exact build and package hashes.

1. [Initial integration](reports/io05/initial/) used fba9813b. PBS 378434
   passed 1,111 tests with 63 ignored. [378435](reports/io05/initial/378435.log.txt)
   exposed the feature collision [#677](https://github.com/LifeWorks/GROOVE/issues/677).
   [378436 and 378437](reports/io05/batch-api/) tested the conditional fix
   at 0e86fd99, both APIs and all twelve historical and current commands.
   [CI on the build commit](https://github.com/LifeWorks/GROOVE/actions/runs/52493290605)
   passed. All [63 excluded cases](reports/io05/delivery/default-suite.tsv)
   match the earlier [376427 inventory](reports/9aea/376427.results.tsv).
   These historical runs are separate from current default-suite results.
2. [PBS 378439–378443](reports/io05/delivery/receipts.tsv) rebuilt the
   artifacts from 0e86fd99. The [standalone and MPI studies](reports/io05/delivery/378447.log.txt)
   and [installed applications](reports/io05/delivery/378446.log.txt)
   passed. Step 3 on the published 0.4.1 solver through step 10 on the
   candidate matched the uninterrupted native checkpoint and combined
   table exactly. Both MPI runtimes passed adapter and rank changes.
   Existing [distributed runner evidence](MPI_BACKEND_FEATURE_MATRIX.md)
   remains applicable. The integration does not change distributed
   algorithms, the solver RNG, precision or checkpoint formats.
3. [All 88 PBS records](reports/io05/delivery/jobs.tsv) retain the job,
   commit, arguments, host, result and portable log path. [Failure review](reports/io05/delivery/README.md)
   explains the 18 nonzero or unstarted submissions. [Live reconciliation](reports/io05/delivery/live-issues.txt)
   checked 676 issue states, finding 21 open and zero delivery blockers.
   #652–653 were already closed. All 24 issues from #654 through #677
   were individually resolved and verified. See the [open issues ledger](ISSUE_RESOLUTION_AUDIT.tsv).
4. [PBS 378445](reports/io05/delivery/378445.log.txt) assembled the
   [six files](reports/io05/delivery/artifacts.tsv) under
   `target/pbs/378445.bcm11/packages/`. Use the exact [SHA256SUMS](reports/io05/delivery/SHA256SUMS)
   in that directory. Its SHA-256 is
   `847ec18ae7d0cf4ec52022b43b5829186c293d9409a99e6816a32fee421e49c8`.
   These include serial, Open MPI 4, Open MPI 5, offline parallel source,
   offline Python source and the local wheel. [Dependency identities](reports/io05/delivery/private-dependencies.sha256)
   describe the private installation cache outside the six files.
   No third-party wheel collection is proposed for public distribution.

[Recovery and local paths](MAINTENANCE_RECOVERY.md) · [Reproduction](TESTING.md)
· [Issue history](ISSUE_RESOLUTION_AUDIT.md) · [Product documentation](../docs/README.md)
