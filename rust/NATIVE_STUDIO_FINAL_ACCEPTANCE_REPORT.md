# GROOVE 0.7.0 · Native Scientific Desktop and Workflow Integration

**Candidate result — pass for the frozen Linux x86-64 desktop scope.**
An installed copy completed the project, simulation, continuation,
analysis and figure workflow in a graphical session without Python,
Qt, ioNERDSS or MPI in its execution path. The command defaults are
unchanged. [Decision B](GUI_DEFAULT_DECISION.md) keeps both interfaces,
with the native application recommended for this local workflow.

[Installed example with screenshots](reports/studio07/delivery/desktop/) · [Install](../docs/studio-installation.md) · [Tutorial](../docs/studio-tutorial.md) · [Files and digests](reports/studio07/handoff/) · [Release notes](releases/v0.7.0.md) · [Download v0.7.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.7.0)

| Scope | Acceptance result | Trace |
|---|---|---|
| Application | 29/29 required operations have direct evidence. Four specialist paths remain optional. Two extensions and the earlier M09/M10 decision stay outside the count. | [Full register](NATIVE_STUDIO_FEATURE_MATRIX.tsv) · [Original definition](NATIVE_STUDIO_DEFINITION_OF_DONE.md) |
| Engineering | 11/11 stages, 100/100 original points. Each stage earns its fixed weight once its conditions pass. These weights estimate work for this version only. | [Weights](NATIVE_STUDIO_REMAINING_WORK.md) · [Frozen scope](https://github.com/LifeWorks/GROOVE/commit/1e44c412f82b2d31dfe6f44da3a84ee296486cf9) |
| Compatibility | 44/44 required earlier workflows, 173/173 original points. Each row maps the earlier evidence to affected candidate checks. | [All 44 rows](reports/studio07/delivery/contracts.tsv) · [Client boundaries](NATIVE_STUDIO_COMPATIBILITY.md) |
| Regression | One integrated campaign, 1,115 passed, 0 failed, 63 opt-in tests skipped. All 1,174 earlier case statuses preserved. Separate client, desktop and study checks passed. | [Joint record](NATIVE_STUDIO_REGRESSION_REPORT.md) · [Per-case comparison](reports/studio07/delivery/serial-checks.tsv) |
| Distribution | 11 files plus the manifest. Full desktop coverage on Linux x86-64. Four qualified Python wheels. | [Inventory](reports/studio07/handoff/inventory.tsv) · [SHA256SUMS](reports/studio07/handoff/SHA256SUMS) · [Per-file conditions](reports/studio07/handoff/requirements.tsv) |
| Issue review | All 21 issues filed for this branch closed with evidence. None of the 21 remaining historical records blocks the candidate. | [Resolutions and commits](reports/studio07/issues/resolved.tsv) · [Open records](reports/studio07/issues/open.tsv) |

**Build identity** — [9a1c17c726b7d7aeab192ebf62292dd839124ef9](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9)
on [feature/native-studio](https://github.com/LifeWorks/GROOVE/tree/feature/native-studio)
from [v0.6.0](https://github.com/LifeWorks/GROOVE/commit/06935ab13558e8769b3fad7bcf8b5ace77acb8d6).
The later evidence commits preserve the product, tests and lockfiles.
Use the build identity for the files and [the branch recovery record](MAINTENANCE_RECOVERY.md)
for the final report revision. The [file manifest commit](https://github.com/LifeWorks/GROOVE/commit/d4c8c437dca7643cd43de40e2eb44c87998a9f4e)
pins the entire candidate inventory. The maintainer subsequently approved
integration and publication with decision B. The [original acceptance
record](https://github.com/LifeWorks/GROOVE/blob/8cc87edcad486fe263786a238f20cba52ba7808e/rust/NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md)
documents the decision before publication.

## What the native candidate delivers

1. **Changes since 0.6.0.** The standalone results viewer has become
   an editor and local workbench. It retains the original viewer shortcuts.
   It adds projects, checked copies, run supervision, replicate and restart
   history, multi-run statistics, interactive two-dimensional figures and
   off-screen figure export. The [source audit](NATIVE_STUDIO_AUDIT.md)
   records the old Qt, Tk, Python and Rust paths.
2. **Daily tasks.** From [a fresh installation](../docs/studio-installation.md),
   open an existing input or project, edit and check, configure local jobs,
   follow sampled progress and logs, stop, replay or continue, join history,
   inspect statistics, plot and export. The [A–H evidence](NATIVE_STUDIO_WORKFLOW_REPORT.md)
   covers new and existing clients.
3. **Without Python.** Everything in the preceding native desktop sequence,
   ordinary serial CLI work, local Rust batches, data queries and the
   command-line plot route work without a Python installation. The
   separate `groove-study` script has its own Python requirement.
4. **Without Qt.** All six native workspaces, the solver, command-line
   analysis and notebook use are independent of the Qt front end. The
   Rust binary never selects Qt to finish an operation.
5. **Without ioNERDSS.** The native workbench has no calls to the upstream
   Python distribution. The optional Python package retains independent
   base, analysis, notebook and GROOVE desktop profiles. Four of the 16
   historical top-level names have GROOVE implementations available without
   the provider. The [previous dependency survey](STUDIO_INDEPENDENCE_REPORT.md)
   is still the reference for the wider set of 36 end-user operations.
6. **What still needs extra software.** Scripting, notebooks, guided Tk
   creation and Qt playback retain their respective environments.
   Twelve historical Python interfaces require the 2.2.5 provider,
   including specialist structure, equation-pipeline and OVITO entry
   points. In a provider environment two additional functions can return
   the historical objects for compatibility. The [call-path notes](NATIVE_STUDIO_COMPATIBILITY.md)
   explain all 16 names. M09 and M10 retain their prior unverified status.
7. **Reuse.** At the scope freeze, 3 of 29 operations were demonstrated
   in the native viewer, 10 connected directly to existing operations
   and 8 needed a limited shared interface. Thus 21/29 (72.4%) had a
   reusable Rust path. The remaining 8 required new desktop logic.
   These are operation counts. They cannot quantify shared source lines.
8. **Single calculation path.** [Typed shared APIs](SHARED_WORKFLOW_API.md)
   supply the parser, edit offsets, compatibility messages, execution
   plan, effective streams, progress, joins, signed and unsigned tables,
   histogram, transitions and ensemble. The desktop invokes the solver
   as a child. Python supplies its existing containers and compatibility
   code. Widget interactions and output rendering stay in their clients.
   The native client uses the same engine and the same Rust analysis
   functions as the data tools. Client-specific presentation remains.
   For example, the existing Qt chart can sum displayed columns in
   Python. [The comparison](reports/studio07/delivery/readback/crosscheck.log.txt)
   checked those output values against the native route.
9. **Editing.** [The editor](../docs/studio-model-editor.md) opens existing
   `.inp` and `.mol` documents, groups recognized fields by section,
   exposes raw text and changes, supports undo, redo, reload, diagnostic
   locations and save-as. Replacement requires confirmation and a backup.
   Check the parent input again after a template change. A parse pass
   cannot predict simulation success.
10. **Replication and restart.** [Local control](../docs/studio-simulation.md)
    supports automatic nonzero streams, by-index, initial seed and lists,
    concurrency, preview, cancellation, records and replay. The existing
    0/4357 equivalence is enforced. A [continuation](../docs/studio-restart.md)
    uses the saved stream, a new segment and an absolute endpoint. Use
    the CLI for standalone, distributed or historical C++ states.
11. **GUI versus CLI.** Both explicit seeds and both automatic streams
    matched their corresponding controls. The edited experiment's
    continuation and replay had [identical final state bytes](reports/studio07/delivery/desktop/checkpoints.sha256).
    [Upgrade comparison](reports/studio07/delivery/desktop/upgrade.sha256)
    restored a published 0.6.0 run at step 2 in the new desktop and
    matched both uninterrupted versions at step 4.
12. **GUI versus Python and Qt.** The [installed cross-check](reports/studio07/delivery/readback/crosscheck.log.txt)
    matched ten export selections, all seven n/mean/SD/SEM records in
    the public DataFrame, original Qt count and sum exports, five
    checkpoints, a PDB frame and three complete histories. The original
    scientific definitions and missing-value rules remain in force.
13. **Figures.** [Line charts and distribution bars](../docs/studio-plotting.md)
    include selectable traces, per-run and mean curves, SD or SEM bands,
    labels and units, styles, zoom, pan, reset, inspection and positive
    log Y where appropriate. [Exports](../docs/studio-export.md) include
    full or interval CSV, vector SVG and separately rendered PNG with
    JSON provenance. Camera changes or display thinning cannot reduce
    exported rows. [Tests](NATIVE_PLOTTING_REPORT.md) checked actual
    geometry, series, bands, units and decoded pixels.
14. **Specialist graphics.** Keep Qt for saved 3D playback and specialist
    external viewers for their own workflows. The native transition view
    is numerical. For heatmaps, custom statistical graphics or publication
    formats such as PDF and TIFF, use the Python or external route.

## One complete installed session

[All 20 candidate captures](reports/studio07/delivery/desktop/screens/)
· [Event trace](reports/studio07/delivery/desktop/actions.txt)
· [Original files, receipts and measured outputs](reports/studio07/delivery/desktop/)
· [Step-by-step tutorial](../docs/studio-tutorial.md)

PBS [378837](reports/studio07/jobs/378837.log.txt) exercised a real
window in Xvfb. The program and local solver ran from an unpacked
directory outside the checkout with an empty PATH, new home and host
graphics. The controller, XTest event source and independent verifiers
ran separately. Kodiak was not physically stripped of system software or
disconnected from the network. See the
[library trace and isolation limits](NATIVE_STUDIO_DEPENDENCY_REPORT.md).

| Step | Actual action and observation |
|---|---|
| Open | [Select the bundled project](reports/studio07/delivery/desktop/screens/project.png) with [input](reports/studio07/delivery/desktop/model.inp), [A.mol](reports/studio07/delivery/desktop/A.mol) and [coordinates](reports/studio07/delivery/desktop/coords.txt). |
| Edit | [Open nItr](reports/studio07/delivery/desktop/screens/editor.png), observe the [zero diagnostic](reports/studio07/delivery/desktop/screens/invalid.png), undo, change 5 to 7 and recheck the [saved copy](reports/studio07/delivery/desktop/model-edited.inp). The source stays intact. |
| Run | [Preview](reports/studio07/delivery/desktop/screens/preview.png) seed 123 and stop index 2, then [review completion](reports/studio07/delivery/desktop/screens/completed.png). There are three initial samples. |
| Resume | Select [Continue](reports/studio07/delivery/desktop/screens/restart.png). The inherited final index is 6. The [second receipt](reports/studio07/delivery/desktop/receipts/resume.json) has no new seed. |
| Analyze | [Join segments](reports/studio07/delivery/desktop/screens/joined.png) and select three columns. The shared endpoint appears once. Both free-site series coincide. |
| Save | [Export the entire table](reports/studio07/delivery/desktop/screens/joined-export.png) and [inspect the result](reports/studio07/delivery/desktop/screens/joined-files.png). The table retains seconds and the axis uses µs. |
| Repeat | [Compare seeds 123 and 124](reports/studio07/delivery/desktop/screens/sem.png). At 0.3 µs the observed A(c) values are 2 and 3, mean 2.5, sample SD 0.7071067811865476 and SEM 0.5. Two runs illustrate the method without establishing convergence. |

![Input and notices after the saved copy was checked](reports/studio07/delivery/desktop/screens/checked-copy.png)

![Continuation preview with the step 2 checkpoint and step 6 endpoint](reports/studio07/delivery/desktop/screens/restart.png)

![The on-screen figure after the join](reports/studio07/delivery/desktop/screens/joined-chart.png)

![Completion record for all seven rows and the three formats](reports/studio07/delivery/desktop/screens/joined-files.png)

[CSV](reports/studio07/delivery/desktop/joined/counts.csv)
· [SVG](reports/studio07/delivery/desktop/joined/counts.svg)
· [PNG](reports/studio07/delivery/desktop/joined/counts.png)
· [Method and original fields](reports/studio07/delivery/desktop/joined/provenance.json)
· [Run history](reports/studio07/delivery/desktop/joined/studio-history.json)
· [Ensemble](reports/studio07/delivery/desktop/ensemble.csv)

The [initial coordinate file](reports/studio07/delivery/desktop/coords.txt)
was held fixed for the edited run. The final checkpoint digest from
continuation, direct CLI execution and replay was
`e05a4b3f92363b39d78a1c6c75d2aabd7955de4954df00c24e15d731b5bf2363`.
At 0, 0.3, 0.6, 0.9, 1.2, 1.5 and 1.8 µs, the two free-site
fields each read 3, 2, 3, 2, 3, 2, 3. The bound field read 0, 1, 0, 1, 0, 1, 0.
The [input check](reports/studio07/delivery/desktop/screens/checked-copy.png)
retains the existing experimental rigid-assembly notice about possible
differences in ordering, rejection and loop dynamics from C++. The
control compares GROOVE clients using the same scientific engine.

The separate [running window](reports/studio07/delivery/desktop/screens/running.png)
uses a longer established example so progress can be observed.
[Close confirmation](reports/studio07/delivery/desktop/screens/close-running.png)
and [cancellation](reports/studio07/delivery/desktop/screens/cancelled.png)
produced a retained journal. The short example can finish before the first
progress refresh.

## Deployment and timing

15. **Relative responsiveness.** The observed Qt/native ratio was
    25.54× to a visible window and 15.89× to an observed resize response
    from launch. These ratios measure startup. Qt repainted after mapping
    and stopped an active job sooner. The measurement offers no estimate
    of solver speedup or of an entire project's duration.
16. **Cost.** The matched desktop payload was 94.16% smaller, allocated
    file blocks fell by 94.88%, and the required third-party Python
    distribution count went from 16 to zero. The frozen Linux desktop
    archive occupies **10,373,368 bytes**. The table uses the paired
    rehearsal archive. Its difference of 228 bytes is documented in
    [the deployment comparison](NATIVE_STUDIO_DEPLOYMENT_COMPARISON.md).
17. **Large data.** Discovery and the first selected table for 1,944
    saved segments took 60.159 ms and a 500 × 500 matrix opened in
    48.502 ms. All 250,000 integers matched. [Cancel, refresh, switch,
    zoom, reset and full export](reports/studio07/explore/) passed.
    Virtual scrolling draws visible rows. A complete selected table is
    still retained. A slow individual read may finish before cancellation.

| Matched measurement | 0.6 native viewer | 0.6 Qt and serial | 0.7 native workbench |
|---|---:|---:|---:|
| Staged installation payload in bytes | 5,456,318 | 177,703,699 | 10,373,140 |
| Allocated space in MiB | 14.08 | 457.27 | 23.41 |
| Local installation in ms | 69.730 | 3,832.623 | 115.151 |
| Mapped window in ms | 43.746 | 1,166.365 | 45.665 |
| Launch to resize response in ms | 66.990 | 1,170.053 | 73.625 |
| Map to resize response in ms | 22.621 | 2.929 | 28.003 |
| User stop to cancellation in ms | — | 31.982 | 56.907 |

One warm-up and three observations per measurement on gpu015, AMD EPYC
9655 with Xvfb and Mesa. Medians cover one complete six-family comparison,
no dedicated optimization project and no simulation tuning. The old
viewer did fewer tasks. [Full methods and limits](NATIVE_STUDIO_PERFORMANCE_REPORT.md)
include the different event paths. [Raw measurements](reports/studio07/performance/raw.tsv)
and [ranges](reports/studio07/performance/summary.tsv) come from 378814,
reconciled in 378820. The graphical correction for
[#705](https://github.com/LifeWorks/GROOVE/issues/705) had its own
[378825 and 378828 readback](reports/studio07/reversals/).
It eliminated 509 outlying colored pixels on the recorded rapid changes.
A 1,001-sample plot then opened in 50.634 ms. Changing a field and
adding a trace took 39.992 and 49.534 ms. All twelve exported files
were byte-identical to the earlier controls.

## Where to run it and what to retain

18. **Platforms.** [Linux x86-64](NATIVE_STUDIO_PLATFORM_MATRIX.md)
    qualifies for CLI, native desktop, both Open MPI versions and the
    Python base wheel. The latter passed CPython 3.10–3.14. Linux ARM64,
    Intel macOS and Windows x86-64 passed model and CLI startup checks
    and base-wheel tests on 3.12 and 3.15. ARM Linux and Intel macOS
    rendered a frame only. The hosted Windows display could not create
    the required OpenGL context. Neither Apple Silicon request obtained a host. The
    [hosted workflow](reports/studio07/platforms/attempt-2.json) is
    marked failed for that reason. No file for that platform is included.
19. **Install.** Download the [Linux desktop](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-studio-0.7.0-9a1c17c726b7-linux-x86_64.tar.gz)
    and [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/SHA256SUMS).
    Verify and extract into a fresh folder. Open `bin/groove-studio`
    in an X11 session with OpenGL. The [Bash and Fish commands](../docs/studio-installation.md)
    also show how to check a display.
20. **Script-free use.** Yes for the local task above. The file manager,
    application, bundled solver, input and coordinates suffice. The
    [keyboard guide](../docs/studio-keyboard-shortcuts.md) covers the
    same controls. A compute cluster can require a PBS allocation even
    when the application is graphical.
21. **Default.** Recommend **B**. Start the native application explicitly
    on the supported machine. Keep `groove studio` and `groove gui` on
    the current Qt route. Coverage outside Linux and compatibility with
    established playback and launchers still matter.
22. **Older GUIs.** Keep Qt for trajectory playback and existing
    integrations. Keep Tk for the input wizard. Both can be installed
    separately. [Transition conditions](GUI_MIGRATION_ROADMAP.md)
    cover a future decision on each route.
23. **Limits.** Progress comes from the last written sample. A sparse
    file can lag the solver. A selected table is loaded in full. An
    individual file operation can delay cancellation. The desktop
    manages local serial children. Use the established CLI for
    distributed work and special restart routes. Only a virtual Linux
    desktop had full interaction checks. Physical displays, screen
    readers and all user graphics drivers have no general qualification.
    The [controls](NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md) establish
    consistency on specified inputs. Actual research still needs model
    validation.
24. **Future dependencies.** The remaining provider APIs are separate
    from this end-to-end use case. Prioritize one only if real user
    demand, a deployment obstacle and a reference check justify it.
    There is no need to remove the compatibility layer to use the
    installed desktop.
25. **Ready for a release decision.** Yes, with Linux x86-64 as the
    only complete standalone desktop, the documented interpreter
    targets and unchanged defaults. No required workflow remains
    unresolved. Do not distribute a native package for other targets
    on the strength of a wheel or a first frame.

## Reconstruct the decision

| Record | Jobs or original evidence |
|---|---|
| Baseline and architecture | [Source decisions](NATIVE_STUDIO_AUDIT.md), [core and workers](NATIVE_STUDIO_ARCHITECTURE.md), [interface tests](SHARED_WORKFLOW_API.md), 378712 and 378714 |
| GUI and scientific checks | [External events](NATIVE_STUDIO_INTERACTION_TESTS.md), [validation rules](NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md), [usability](NATIVE_STUDIO_USABILITY_REPORT.md), 378762, 378766, 378774, 378780, 378782, 378835, 378837 and 378853 |
| Installed programs | [Distribution jobs](reports/studio07/delivery/), 378837 desktop and offline desktop source, 378843 serial, 378844 Open MPI 4, 378838 Open MPI 5, 378841 offline parallel, 378840 Python sources, installer and Linux wheel, 378850 initial collection |
| Joint evidence | [378845 default checks](reports/studio07/jobs/378845.log.txt), [378853 twelve installed groups](reports/studio07/delivery/cases.tsv), [378854 studies](reports/studio07/jobs/378854.log.txt), [378856 and 378857 PBS guides](reports/studio07/delivery/guides/), [378863 issue audit](reports/studio07/jobs/378863.log.txt) |
| Additional platforms | [Actions 52628302765](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765) and [52629984455](https://github.com/LifeWorks/GROOVE/actions/runs/52629984455), [original outcomes and host limits](reports/studio07/platforms/). The ARM display check addressed [#706](https://github.com/LifeWorks/GROOVE/issues/706) with host libraries. |
| Exceptions | [All scheduler records](reports/studio07/jobs.tsv), [logs](reports/studio07/jobs/), [retained failures and explanations](reports/studio07/exceptions.md), including 378839 and 378842 which never ran on n050. Their two assignments completed elsewhere. |
| Private collection | [PBS 378876](reports/studio07/jobs/378876.log.txt) read back each staged file and verified the complete manifest. [Record reconciliation](reports/studio07/reconcile.py) compares the records at a specified Git commit and verifies those exact bytes independently. |

The [evidence index](reports/studio07/) maps each finding to its inputs.
Raw job directories remain under `target/pbs/<job-id>.bcm11/` in the
0.7.0 worktree on Kodiak. Preserve the original logs and all stage files
at `target/pbs/378876.bcm11/packages/`.
The SHA-256 of the combined manifest is
`0ec87238ee625f3fe895f01e1edb4e8d740b262578a09362447c9ec28dc40978`.
