# GROOVE Studio 0.6.0 · final acceptance

**Approved for [release on GitHub](https://github.com/LifeWorks/GROOVE/releases/tag/v0.6.0).** This release
retains the 44 required 0.5.0 workflows, adds two independent public media
operations and gives users a choice between a full desktop and a small
Rust results viewer. Four native wheel targets passed. Apple Silicon
remains unverified because the hosted service supplied no runner.
The source tag includes the verification evidence and release guides.
All packaged files retain their original digests. No registry upload is included.

[Release files](reports/studio06/handoff/) · [SHA256SUMS](reports/studio06/handoff/SHA256SUMS) · [Platform records](PLATFORM_SUPPORT_MATRIX.md) · [Evidence index](reports/studio06/) · [Recovery](MAINTENANCE_RECOVERY.md)

## Decision and scope

| Item | Finding |
|---|---|
| Product | [7297914a8bfac894e67f688dfe9dbdd3e2a4751e](https://github.com/LifeWorks/GROOVE/commit/7297914a8bfac894e67f688dfe9dbdd3e2a4751e) on `feature/studio-independence`. The manifest identifies this build independently of later review records. |
| Control | Release [5a41e07e](https://github.com/LifeWorks/GROOVE/commit/5a41e07e026506c4230e843d0f038e2e330e4faf), published binaries [0e86fd99](https://github.com/LifeWorks/GROOVE/commit/0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a), ioNERDSS 2.2.5 at [763dfe8c](https://github.com/JohnsonBiophysicsLab/ionerdss/commit/763dfe8c96d405b0694953342607260b551f97aa) |
| New effort | [11 verified packages of work](STUDIO_REMAINING_WORK.md), **100/100** [preassigned points](STUDIO_INDEPENDENCE_PLAN.md). Weights include implementation, tests and records. Earlier contracts and API aliases carry zero additional weight. |
| Preserved scope | [44/44 required contracts](reports/studio06/delivery/contracts.tsv), 173/173 prior points, including 13 originally accepted with optional integrations. The [original criteria](IONERDSS_FEATURE_MATRIX.tsv) are unchanged. M09 and M10 remain unverified. F01 stays excluded. |
| Boundaries | Four Rust projects, four GUI alternatives, one prototype, five host targets, six performance families, one comparison round and one integrated run. No additional solver study or change of MPI backend. |
| Review | [#678–#685](reports/studio06/issue-check/studio-issues.tsv) closed with evidence. [684 GitHub records](reports/studio06/issue-check/closed.txt), 21 unrelated or retained open issues, zero open delivery blockers. Post-freeze changes concern the study dependency note, host availability, reports and the issue checker. No runtime or packaged installer changed. |

## Independence and features · questions 1–7

Use the [dependency matrix](STUDIO_DEPENDENCY_MATRIX.tsv) to find the
implementation, dependencies, decisions and evidence for each operation.
The [audit](STUDIO_DEPENDENCY_AUDIT.md) distinguishes user workflows,
top-level Python names and delivery checks.

| Count | 0.5.0 | 0.6.0 |
|---|---:|---:|
| Public names usable without ioNERDSS, with their relevant extras | 2/16 | 4/16 |
| Public names still requiring the provider | 14 | 12 |
| Independent end-user operations | 24/36 | 27/36 |
| End-user operations requiring the provider | 12 | 9 |
| Direct provider operation calls retained in compatibility code | 5 | 5 |
| Literal provider imports retained | 18 | 18 |

The complete [installed compatibility check](reports/studio06/delivery/readback/pyapi.log.txt)
preserves all 14 original object identities when ioNERDSS is installed.
[Independent tests](reports/studio06/delivery/readback/studio.log.txt)
verify `Analyzer`, `Simulation`, `render_trajectory_movie` and
`convert_simularium` without the provider. Choose `groove.media` or
`backend="studio"` for the local trajectory route in a mixed environment.
Use the original renderer if its exact class or layout is required.
The local route keeps the saved sample times and geometric values with
a different presentation. The 12 provider-only names comprise nine specialized
model and structure names, two equation exports and the OVITO entry.
M04–M08, N01–N03 and V06 use the original package or dedicated hosts.
A complete replacement would require revisiting numerical and object contracts.
Keep the compatibility boundary until a concrete deployment need justifies
more work.

* **No Python needed** for native input checks and edits, serial simulation,
  restart, `groove batch`, standard data commands, static SVG plots,
  the selected MPI and Rayon programs or the optional Rust results viewer.
  [The study driver](reports/studio06/study-driver/) is a separate Linux
  Python 3.9+ standard library program.
* **No ioNERDSS needed** for ordinary wheel-based model editing, local
  launches, independent seeded replicas, continuation, discovery, tabular
  statistics, standard plots, Jupyter, saved movies, Simularium conversion
  and the standalone Qt layout. The [profiles](STUDIO_INDEPENDENCE_REPORT.md)
  list additional requirements. Running a simulation still needs an
  installed executable.
* **New Rust work** covers [saved frames](python/src/frames.rs) and shared
  coordinates, [model display data](python/src/display.rs), [read-only
  component diagnosis](src/workflow/doctor.rs) and [native result
  exploration](studio/src/). The wheel, CLI and UI reuse existing readers.
  Python provides static migration and adapters for scientific containers,
  statistics, plotting, codecs, interchange and the optional workbench.
  Tk and the original Qt controls remain available. Specialist viewers
  retain separate installations.

## Deployment · questions 8–11

The [direct and indirect inventories](PYTHON_DEPENDENCY_REPORT.md) count
external runtime distributions only. Base needs zero. Analysis needs six,
plots 15, notebook 49, compatibility 51 and full 84. Simularium fell from
64 to 31, movie from 52 to two and desktop from 55 to 16. The base and
full counts stayed unchanged. Optional dependencies depend on interpreter
and platform. The reference offline cache includes 91 third-party wheels
with development and test tools and is separate from the deliverables.

| Profile | Local installation in seconds | Cold staging and installation in seconds | Installed MB | Offline MB |
|---|---:|---:|---:|---:|
| Base | 1.980 → 1.982 | 1.979 → 1.978 | 16.27 → 16.44 | 1.253 → 1.304 |
| Desktop | 5.708 → 3.852 | 5.724 → 3.862 | 781.32 → 451.24 | 275.59 → 169.75 |
| Movie | 4.953 → 2.380 | 4.981 → 2.377 | 594.39 → 117.06 | 182.73 → 37.95 |
| Full | 6.609 → 6.618 | 6.662 → 6.663 | 975.52 → 975.69 | 338.78 → 338.83 |

Each pair goes from 0.5.0 to 0.6.0 on one Linux host. The cold figure
includes staging selected local wheels into an empty directory. It excludes
internet downloads. The [paired comparison](DEPLOYMENT_COMPARISON.md)
uses a release-mode 1,303,597-byte 0.6.0 wheel, 4.03% larger than 0.5.0.
The final audited Linux x86-64 wheel is 1,303,565 bytes. Its own digest
and installation receipts govern delivery. The 32-byte size difference
does not warrant repeating the performance comparison.

[Verified base wheel builds](reports/studio06/handoff/inventory.tsv) use
the CPython stable ABI with the GIL. Linux x86-64 with glibc 2.34 used
3.10.4, 3.11.13, 3.12.8, 3.13.0 and 3.14.6 on [PBS 378597](reports/studio06/delivery/378597.log.txt).
Linux ARM64 with glibc 2.39 used 3.12.16 and 3.15.3. Windows x86-64 and
Intel macOS used 3.12.10 and 3.15.3. The Apple Silicon jobs received no machine. No arm64 macOS wheel is supplied.
See [native logs](reports/studio06/platform-final/) and
[Actions 52588745551](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551).
The recommended full setup is Linux x86-64 with CPython 3.12, the
matching [local wheelhouse](../docs/python-installation.md) and only
the requested profiles. Cross-platform base probes do not extend the
Linux solver, GUI, notebook or MPI claims to other platforms.

## Migration · questions 12–14

[The converter](../docs/migration-tool.md) inspects scripts, notebooks,
projects, requirements and supported TOML entries. It uses Python syntax
positions and parsed metadata, leaves originals untouched and writes
only to an explicit new destination. It never executes the inspected
project. The [API mapping](IONERDSS_API_MAPPING.tsv) identifies the
required installation and what can be changed.

[PBS 378568](reports/studio06/migration/) accounted for all 81 code cells
in 13 tagged notebooks. Eleven had proposed edits, two had only unmapped
deep imports. There were 14 ordinary edits, eight compatibility edits,
six unsupported deep imports and one additional review notice. The second
pass produced identical bytes. These are static results. No claim is made
that the 13 tutorials ran end to end. [Two controlled scripts and two
notebook executions](reports/studio06/delivery/comparison.json) matched
the expected time, composition and copy-number arrays before and after
migration. [The complete migration report](MIGRATION_TOOL_REPORT.md)
identifies which examples require manual work.

Review unresolved imports, dynamic attribute use, provider-only methods,
argument and return conventions, and exceptions. Compare the intended
tracked type for multi-type transitions, the recorded seed per replica,
native versus legacy restart inputs, object identities after JSON restore,
sample grids, plotting times and movie labels. Changing an import alone
cannot verify those scientific choices. Keep the source project and
compare a known input before adopting a copy.

## Desktop choice and performance · questions 15–18

Retain one integrated **optional Qt workbench** for checked input edits,
simulation start and stop, replica logs, analysis, charts and 3D playback.
Retain Tk for established editing workflows. The independent Rust
**egui/eframe** program is useful now for browsing results, selecting
a column, zooming and exporting the actual sample values. See the
[screenshot](reports/studio06/native/view.png), [installed comparisons](reports/studio06/delivery/display.tsv), [data](reports/studio06/native/counts.csv)
and [vector plot](reports/studio06/native/counts.svg). It requires X11
and OpenGL on Linux in this build. It has no model editor, simulation
launcher or 3D player. A complete replacement is unjustified until those
actions have an equally reliable native implementation.
[The four-way comparison](STUDIO_GUI_DECISION.md) and
[migration conditions](STUDIO_GUI_MIGRATION_PLAN.md) cover the alternatives.

| Workload | 0.5.0 median | 0.6.0 median | Interpretation |
|---|---:|---:|---|
| First visible integrated window | 1,965.88 ms | 1,199.70 ms | 38.97% less elapsed time |
| First visible Rust results viewer | unavailable | 45.39 ms | Narrower task, no full application ratio |
| Base import | 30.55 ms | 31.18 ms | 2.07% longer |
| Full import | 30.57 ms | 30.74 ms | 0.58% longer |
| Read 64 tables of 1,001 samples | 17.408 ms | 17.487 ms | 0.45% longer |
| Summarize 1,944 result directories | 583.244 ms | 585.355 ms | 0.36% longer |
| Inspect 13 upstream notebooks with JSON output | unavailable | 89.70 ms | New operation |

[PBS 378582](reports/studio06/performance/) used the same AMD EPYC 9655
host, fixed affinity, data and CPython 3.12.8. The six families include
installation. Each configuration had one warm-up and three timed
repetitions. [All 112 observations](reports/studio06/performance/raw.tsv),
[ranges](reports/studio06/performance/summary.tsv) and
[interpretation](STUDIO_PERFORMANCE_REPORT.md) include small regressions.
The installation and desktop gains are material. No data-processing gain
is established. The [PBS 378419 output](reports/io05/optimized/round2/end_to_end.csv)
still matches. Neither 378576 nor 378581 produced timing observations.
No second round was used.

## Integration and handoff · questions 19–20

[Original PBS IDs, hosts and exit codes](reports/studio06/delivery/receipts.tsv)
identify the Linux integration run. PBS 378593–378598 built and installed
the packages, including both MPI versions, rsmpi, direct MPI, hybrid,
Rayon and offline source. The three CPU packages passed with the respective
runtime requirements. [PBS 378599](reports/studio06/delivery/378599.log.txt)
verified the solver and parallel source comparison and all 1,111 default
tests. Each of the 63 separately scheduled cases matches an
[earlier passing entry](reports/studio06/delivery/serial-checks.tsv).
Reuse of prior evidence is explicit. The comparison does not rerun
earlier full model or scaling matrices.

PBS 378600 checked the eight local artifacts. [PBS 378602](reports/studio06/delivery/378602.log.txt)
installed the profiles, upgraded a disposable 0.5.0 environment and
checked [12 compatibility cases](reports/studio06/delivery/cases.tsv).
The published step-3 checkpoint resumed to step 10 with the exact direct
checkpoint and [joined counts](reports/studio06/delivery/table.csv).
[PBS 378603](reports/studio06/delivery/378603.log.txt) verified deterministic
split studies with four layouts. [Bash 378607](reports/studio06/delivery/guides/bash.txt)
and [Fish 378608](reports/studio06/delivery/guides/fish.txt) used the
guide's actual commands. [Windows PowerShell](reports/studio06/platform-final/windows/powershell.log.txt)
installed a separate base environment and inspected the samples.
[All eight issues](reports/studio06/issue-check/studio-issues.tsv)
have individual evidence, including the original wrong-version archive
links, fixed time label, console output and launcher identification.

### Use the release

Verify the corresponding file from [the combined manifest](reports/studio06/handoff/SHA256SUMS)
and follow [the package guide](../docs/getting-started.md). For a serial
workflow use a new copy of [the bundled replay](tests/fixtures/sites/replay/)
inside a compute allocation on Kodiak. [These installed commands](reports/studio06/delivery/readback/guides.log.txt)
work in Bash and Fish.

```bash
groove model edit model.inp --set nItr=7 --out longer.inp
groove check longer.inp
groove run model.inp -c coords.txt -s 123 --out direct
groove analyze counts --column 'A(c)' direct/copy_numbers_time.dat > counts.csv
groove plot counts.csv --y 'A(c)' --title 'Sites & time' --y-label 'Count' --ylim 0 4 --out counts.svg
```

With the base wheel selected, run `groove migrate inspect docs/migration-examples`
from the checkout. [Review the report](../docs/migration-tool.md) first.
Use the [tested notebook](../docs/examples/analysis.ipynb) for interactive
data review. See [Studio](../docs/studio.md) to choose a window or use
the serial commands above on a headless node.

### Limits and decision

The [final collector](reports/studio06/handoff/378663.log.txt)
verified 11 files at the frozen product commit. The
[inventory](reports/studio06/handoff/inventory.tsv) links every file to
an actual PBS or hosted job, target, byte count, revision and checksum.
The [handoff notes](reports/studio06/handoff/) list runtime requirements,
license information and the private location. Source archives and the
Python installer do not include the third-party Python wheelhouse.
The full desktop and specialist provider routes retain their documented
system requirements. Nominal ABI coverage is broader than measured
coverage. The combined hosted workflow reported failure because the
arm64 Mac job had no runner. Its recorded platform class is C.
The passing hosts have separate build and installation receipts.
Qualify an Apple Silicon wheel on a native machine before adding it.
The other verified builds meet the agreed delivery conditions.

The [platform guide](../docs/platform-support.md) at the branch tip
identifies Apple Silicon as unavailable. The packaged guide requires
a matching file and support record. [The study driver correction](reports/studio06/study-driver/)
supersedes the serial row in the frozen engineering report. Packaged
installation instructions already identify the Python requirement.

The original installation assets, failed attempts and maintenance
history are preserved. The full inventory and platform results were committed
in [19672e7f](https://github.com/LifeWorks/GROOVE/commit/19672e7f827765300d9776e698a48d567d4c8ac6).
Use the [release record](MAINTENANCE_RECOVERY.md)
to identify the annotated tag separately from the product build.
