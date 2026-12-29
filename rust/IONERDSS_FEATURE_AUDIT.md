# ioNERDSS feature audit for GROOVE 0.5.0

## Outcome against the frozen scope

The [acceptance report](IONERDSS_FINAL_ACCEPTANCE_REPORT.md) closes 44
required rows with 173 weighted points, including 13 integrations that
retain optional components. The [installed checks](reports/io05/delivery/)
cover the final build. The survey and starting estimate below describe
the initial state. Compare the [original scope](https://github.com/LifeWorks/GROOVE/blob/5525893a67872bbaf87dbc52fd85d653e07277d1/rust/IONERDSS_FEATURE_MATRIX.tsv)
with the [final register](IONERDSS_FEATURE_MATRIX.tsv). All 47 workflow
names, priorities, weights, input/output contracts, required flags and
acceptance criteria are unchanged. M09 and M10 remain unverified and
F01 remains excluded.

[Matrix](IONERDSS_FEATURE_MATRIX.tsv) · [Remaining work](IONERDSS_REMAINING_WORK.md) · [Acceptance](IONERDSS_DEFINITION_OF_DONE.md) · [Schedule](IONERDSS_MIGRATION_PLAN.md)

## Reference and interpretation

The 2026-12-29 UTC baseline is GROOVE [895ab88a](https://github.com/LifeWorks/GROOVE/commit/895ab88a3e27e35fd6ee0f43d09184edff014754)
on [v0.4.1](releases/v0.4.1.md). [GitHub](https://github.com/JohnsonBiophysicsLab/ionerdss/releases/tag/v2.2.5)
and [PyPI](https://pypi.org/project/ioNERDSS/2.2.5/) both report 2.2.5.
The package tree on [main](https://github.com/JohnsonBiophysicsLab/ionerdss/commit/d2149a42093280a070d43b4957767eba168030fa)
is identical. Only one troubleshooting notebook changed. The original
[pin and checks](reports/io05/audit/online.tsv) remain fixed throughout
this release. See [source inventory](reports/io05/audit/README.md) and
[upstream tracking](IONERDSS_UPSTREAM_TRACKING.tsv).

[378337 and 378339](reports/io05/audit/audit.tsv) inspected the exact Git blobs.
The distribution includes 113 implementation and support scripts (38,631 lines)
and 13 Python test files. The independent developer suite adds 39 files.
Five benchmark modules and the build shim bring the total to 171.
The [definition index](reports/io05/audit/definitions.tsv) lists 1,998
module and class definitions including tests. The 605 non-private names
outside package tests include internal helpers and generated UI methods.
The [16 top-level exports](reports/io05/audit/exports.tsv) and
[13 notebooks](reports/io05/audit/tutorials.tsv) identify user journeys.
The audit follows dispatch, file reads, numerical transforms, process launch
and output contracts. A syntactic match or imported symbol is insufficient for acceptance.

## Entry points and boundaries

| Contract | Findings from source inspection | GROOVE at the freeze |
|---|---|---|
| A01–A11 | [Analyzer](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/analysis/api.py) calls DataLoader at construction. It walks the root through depth 3, prunes DATA, looks up names and indices, and skips missing selections in the compatibility list. Simulation loads three independent files on demand. Histogram columns follow composition identity. The energy cache depends on temperature. | Native tables, type-specific transitions and sizes exist. Python needs shape, identity, sparse data and cache tests. The reader's exact-time rank reduction and chronological joining have different meanings from averaging independent runs. |
| M01–M03 | [Simulation](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/nerdss_simulation/simulation.py) edits assignments, converts mutually exclusive boundaries, addresses molecule populations and reaction-local keys, and appends state lines. | GROOVE already checks full models. Editing and machine-readable inspection need access to the text, including unaffected fields and comments. |
| M04–M05 | [System](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/model/components/system.py) serializes metadata, units and four registries, then reconstructs cross-references. `platonic_solid_generator` names a class. `build_system_from_plat` calls the generator and exporter. | Static simulator inputs do not preserve this object graph. Test external objects through JSON, geometry and the resulting file boundary. |
| M06–M08 | [Top-level API](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/api.py) delegates to the builder, configuration and validation modules. `build_system_from_pdb` and `prepare_structure_validation_for_system` create artifacts. `compare_structure_to_design` is a separate alignment operation. Three exported validation types carry configuration and results. Graph, units, string and geometry helpers also have direct consumers. | Keep class identity and conventions through optional interfaces. Acceptance includes actual local file readback, representative helper tests and analytical controls. Track the documented external input limits [#37](https://github.com/JohnsonBiophysicsLab/ionerdss/issues/37) and [#60](https://github.com/JohnsonBiophysicsLab/ionerdss/issues/60). |
| X01–X07 | The executable resolver accepts a file, prefix or command. A new run stages inputs per index, captures logs and waits. The Python launcher never adds a seed. Continuation assumes a historical restart layout. | The study driver already records a snapshot, seed, command, PBS ID and attempts and supports exact serial and deterministic continuation. The one-run example passed [377799](reports/ionerdss/377799.log.txt). Multi-index replay is [#654](https://github.com/LifeWorks/GROOVE/issues/654). A new launcher must distinguish replica identity from a saved random state. |
| N01–N03 | [ODEPipelineConfig and run_ode_pipeline](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/ode/ode_pipeline.py) use a reaction parser, rate calculations, numerical solve, aggregation and optional CSV and figure output. Graph enumeration is separate. The lower-level stochastic solver and alignment utilities expose another time grid. | Verify these independently against mathematical controls. The spatial particle solver is not an ODE integrator. |
| V01–V07 | Plotter wraps four axes functions. Legacy routing supports a specific subset. [Movie output](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/analysis/visualization/trajectory_movie.py) reads PDB frames or XYZ and metadata. `render_trajectory_movie`, `convert_simularium` and the deprecated `visualize_trajectory_ovito` have distinct dependencies. PyMOL uses its own host. Qt and Tk have separate event loops. | Native trajectory and rank conversion is already supported. Rendering, Matplotlib objects and UI interactions have separate tests. [ioNERDSS #106](https://github.com/JohnsonBiophysicsLab/ionerdss/issues/106) constrains the Simularium environment. |
| P01–P08 | [Package metadata](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/pyproject.toml) sets Python 3.10+ and GPL-3.0-only. Lazy exports, optional groups, executable lookup, notebook imports and GUI plugins have distinct installation contracts. | Keep the dependency-free serial package. Ship optional bindings separately with a local installation check. Preserve the [v0.4.1 package tests](reports/release-041/README.md) and [MPI evidence](reports/9agw/README.md). |

## Frozen estimate

This is the starting estimate for the integration alone. See the
[generated work list](IONERDSS_REMAINING_WORK.md) for live totals.
Work units are relative engineering estimates covering implementation,
integration, evidence and documentation. A weight of 2 is a bounded mapping
or reuse decision, 3 or 4 a small workflow or adapter, and 5 through 7
a multi-interface workflow with state or deployment dependencies.
Only a completely exercised required contract earns its weight.

| Group | Verified weight | Total weight |
|---|---:|---:|
| Analysis | 21 | 38 |
| Modeling and files | 4 | 36 |
| Execution | 6 | 27 |
| Mathematical workflows | 0 | 12 |
| Presentation and trajectories | 3 | 27 |
| Interfaces, deployment and evidence | 2 | 33 |
| Total | 36 | 173 |

At entry, 9 A, 2 B and 1 C contracts have evidence. The estimate is
**20.8%**, with 80 points in 19 D contracts and 57 points in 13 E
integrations still open. E can only pass with a verified external path.
This percentage says nothing about the maturity of the previously released
simulation engine. It is also not a fraction of Python lines translated.
Of 47 rows, 44 gate delivery. The 3 remaining rows are separately visible.
M09 and M10 are H, optional specialized components with no equivalence claim.
The first is an opt-in external prediction environment outside the default
package requirements. The second is a set of specialized standalone
scripts without a public entry or maintained tutorial. F01 covers retired
examples and developer tooling. None of these earns credit. A claim of
complete replacement of every upstream module would be inaccurate.

## Scientific differences

- [#652](https://github.com/LifeWorks/GROOVE/issues/652) is the confirmed
  type-label issue. The native calculation uses each labeled block.
  Only 15 of the [17 tables](reports/ionerdss/comparison.tsv) compare directly
  to upstream calculations. Two compare with the raw labeled blocks.
- [#654](https://github.com/LifeWorks/GROOVE/issues/654) is a GROOVE
  integration problem. [378339](reports/io05/audit/378339.log.txt) has
  two identical seed-1 checkpoints, even though the direct seed-2 control
  differs. The count tables agree in this short run. They cannot diagnose
  duplicate streams on their own.
- Retain GROOVE's explicit errors for malformed data and missing selectors,
  preserve repeated printed times and state labels, and document stricter
  or different behavior at each Python and CLI boundary.
