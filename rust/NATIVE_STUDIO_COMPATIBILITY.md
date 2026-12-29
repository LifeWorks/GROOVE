# Interface compatibility · 0.7.0

[Shared calls](SHARED_WORKFLOW_API.md) · [Scientific checks](NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md) · [Runtime](NATIVE_STUDIO_DEPENDENCY_REPORT.md)

| Client | Selection | What to keep |
|---|---|---|
| Serial CLI | `groove` or the legacy solver name in the serial package | Established flags, input profiles, files, restart and data commands. No GUI dependency. |
| Native | `groove-studio` or `groove studio --native` | Local solver, draft, project and table operations. F5 refresh, F6 selection and F7 export to `--out` have [a real viewer regression](reports/studio07/viewer/). |
| Qt | `groove studio`, `groove gui` or explicit `--qt` | Unchanged default and optional Python desktop program. Leave the original controls available to users of the pinned provider. |
| Tk | `groove gui --tk` | Original input wizard and optional Python/Tk stack. |
| Scripts and notebooks | `import groove` from `groove-nerdss` | Stable interfaces and [migration program](../docs/migration-tool.md). Shared sampling helper used for progress. |
| Parallel | Existing separate binaries | Rayon, MPI 4 and 5, rsmpi, direct and hybrid programs remain available. Use the scheduler and CLI for multi-rank applications. |

The [dispatcher](src/workflow.rs) only chooses the native executable
when asked. Qt remains the default even with a native installation.
Existing flags can be forwarded to the matching window. A native path
uses an input or project and optional new export folder. Configure seeds
and coordinates in the native UI. Explicit Qt and native selectors
cannot be mixed.

## Boundaries retained from 0.6.0

The [public register](IONERDSS_API_MAPPING.tsv) and [44 required workflows](IONERDSS_FEATURE_MATRIX.tsv)
retain their original scope. The earlier [dependency matrix](STUDIO_DEPENDENCY_MATRIX.tsv)
has 36 distinct end-user operations. The desktop-specific U01–29
[register](NATIVE_STUDIO_FEATURE_MATRIX.tsv) is a different denominator.
Moving a window to Rust does not remove upstream Python objects.

Of 16 original top-level API names, `Analyzer`, `Simulation`,
`convert_simularium` and `render_trajectory_movie` have independent
GROOVE routes. In a mixed environment the last two also retain the
historical identity. The [optional layer](python/python/groove/compat.py)
continues to constrain ioNERDSS to 2.2.5. Nine specialized modeling and
structure APIs, two equation-pipeline exports and the OVITO entry require
that layer. Third-party tool availability remains a separate condition.
M09 and M10 stay outside required acceptance with no new claim.

[Installed cases](reports/studio07/delivery/cases.tsv) passed on the
candidate. The [provider environment](reports/studio07/delivery/readback/pyapi.log.txt)
observed two GROOVE names and 14 upstream identities. The
[provider-free environment](reports/studio07/delivery/readback/studio.log.txt)
also performed movie rendering and conversion. Those two dispatch
choices explain the distinction between provider identities and
required dependencies. [Paired scripts and notebooks](reports/studio07/delivery/comparison.json)
returned identical original and migrated times, counts and copy values.
The [44-row crosswalk](reports/studio07/delivery/contracts.tsv) keeps
historic checks and candidate-specific evidence separate.

Use real experiments for stochastic inference. Replaying the same seed
does not create a new independent start. Historical C++ continuation,
distributed rank combination and remote scheduling stay on the existing
routes. Three-dimensional playback, script migration and the optional
widget layouts still use Python. [Upstream differences](COMPATIBILITY.md)
continue to apply when the same models are run from a new window.
