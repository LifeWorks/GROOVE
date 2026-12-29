# GROOVE 0.6.0 development plan

[Audit](STUDIO_DEPENDENCY_AUDIT.md) · [Contracts](STUDIO_DEPENDENCY_MATRIX.tsv) · [Progress](STUDIO_REMAINING_WORK.md) · [Acceptance](STUDIO_DEFINITION_OF_DONE.md)

Start at the v0.5.0 release commit `5a41e07e` on
`feature/studio-independence`. Keep existing clients, `groove-nerdss`,
`import groove`, the Tk and Qt applications, optional compatibility with
ioNERDSS 2.2.5 and the original solver. No automatic publication.

The work estimates cover implementation, review, tests and evidence.
They sum to 100. A small packaging or documentation decision costs six
points, an integrated desktop or platform path twelve and a multi-format
static converter sixteen. Historical and per-symbol rows carry zero new
points so an unchanged solver cannot inflate progress. Count a work
package only after its complete evidence is checked.

| ID | Points | Work package | Acceptance |
|---|---:|---|---|
| S01 | 8 | Freeze the dependency graph | Pin 44 gates, 16 routes and resolve nine installs |
| S02 | 10 | Saved trajectory and ordinary movies | Match source centers, labels, times and controls, read GIF, MP4 and PNG without provider |
| S03 | 8 | Independent Simularium adapter | Read binary and JSON, compare exact labels and times, positions to source float32 spacing |
| S04 | 6 | Isolated Studio profiles | Run model, replicas, continuation, tables, plots, notebook and export, check distributions, import boundary and old provider identities |
| S05 | 12 | Platform wheels | Validate interpreter, tags, install, data, edit, exception, notebook basics per real host or document unavailability |
| S06 | 16 | Migration assistant | Inspect 13 notebooks, handle scripts, folders and manifests, preserve metadata and inputs, idempotence, compare trusted example results |
| S07 | 12 | Independent Qt application and GUI decision | Virtual display run, inspect, plot, save, pause, resume, close, retained compatibility window and Tk, decision on four routes |
| S08 | 6 | Read-only diagnosis and CLI integration | Absent components nonfatal, explicit interpreter, version and status, aliases and help in installed layouts |
| S09 | 6 | Paired deployment and operation measurements | Same bytes and node, one warmup plus three trials, cold and local-cache distinction, report all measurements |
| S10 | 10 | Candidate distribution and integration | Freeze docs before assembly, check manifests, isolated installs, old restart, both MPI stacks and all changed gates |
| S11 | 6 | Documentation and release review | Examples, issue resolutions, complete report, commit, remote and recovery verification |

## Frozen implementation choices

* R1 covers S02's native saved-frame reader, small display projection
  and Python image/codec adapters. R2 covers S03's native model display
  metadata reused with an external exchange library. R3 covers S08's
  native read-only CLI diagnostics. The maintainer asked about native
  UI feasibility after the audit. Count one limited egui desktop study
  within S07 as R4. It uses the reserved prototype slot, has no additional
  weight and must demonstrate opening results, selection, plotting and
  export without Python. Keep the existing GUI entry points available.
  CLI migration dispatch and the Studio alias reuse existing optional
  dispatch. Target two additional independent public call paths and a
  desktop that can run the verified ordinary workflow without the provider.
  Preserve exact provider object identity under explicit compatibility
  installations, with an explicit independent route available for comparison.
* Preserve the nine external object names, two ODE exports, deprecated
  OVITO entry, legacy model window, specialized renderer classes and
  viewer hosts. Keep the underlying version check. The scientific Python
  stack remains optional. M09, M10 and F01 keep their frozen decisions.
* S05 evaluates Linux x86-64 and arm64, macOS arm64 and Intel, and
  Windows x86-64. Use one compatible wheel per platform with runtime
  probes, standard free GitHub runners only for native hosts missing on
  Kodiak. Keep general Linux validation on PBS and existing pull-request
  checks. No paid resources. Include only independently verified artifacts.
* S06 uses syntax positions, manifest fields and Notebook JSON. Conversion
  needs a new explicit output. Never execute the inspected project. Static
  inspection covers the 13 tagged notebooks. Only controlled reference
  examples with known inputs can enter a separate execution comparison.
* S07 compares Qt reuse, egui, Tauri and separate entry points. At most
  one prototype with a new framework. Reuse first. Keep CLI and headless
  paths. S09 measures installation, import, GUI start, count reading,
  directory loading and migration with existing inputs. Record bytes and
  package counts with the installations. Use one warm-up and three trials.
* At most two major attempts per direction and two measurement rounds.
  Stop exploring native work after two successive directions without
  benefit. One final integration pass, then only necessary corrections.
  Freeze the product guides before packing. Verify all archives and links,
  preserve original failed jobs and the full evidence index. Do not extend
  into a simulation optimization, upstream audit or further release.
