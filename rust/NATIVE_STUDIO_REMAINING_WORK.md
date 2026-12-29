# Native Studio delivery register

[Plan](NATIVE_STUDIO_PLAN.md) · [Evidence criteria](NATIVE_STUDIO_DEFINITION_OF_DONE.md) · [Operation-level matrix](NATIVE_STUDIO_FEATURE_MATRIX.tsv)

Verified weight **48/100**. Points estimate the new engineering and
qualification work, frozen before implementation. Each row earns its
weight only after its criteria pass. Existing workflows carry no new points.

| ID | Weight | Deliverable | State | Evidence |
|---|---:|---|---|---|
| N01 | 5 | Baseline and scope | verified | [Source review](NATIVE_STUDIO_AUDIT.md) |
| N02 | 7 | Shared interfaces | verified | [Typed API and tests](SHARED_WORKFLOW_API.md) |
| N03 | 9 | Desktop shell | verified | [XTest, themes and resize](reports/studio07/editor/) |
| N04 | 12 | Workspace and model | verified | [Checked copy and backup](NATIVE_MODEL_EDITOR_REPORT.md) |
| N05 | 15 | Execution and restart | verified | [Launch, history and exact comparisons](NATIVE_SIMULATION_MANAGER_REPORT.md) |
| N06 | 11 | Analysis and history | pending | Independent, consecutive and sparse data, F |
| N07 | 12 | Figures and exports | pending | Geometry, units, PNG, SVG and exact CSV |
| N08 | 6 | Interaction and usability | pending | A–G and captured states |
| N09 | 5 | Performance and deployment | pending | Six families with raw times |
| N10 | 10 | Candidate distribution | pending | Frozen builds, offline installs and platform records |
| N11 | 8 | Integrated acceptance | pending | H, regression, issues, guides, decision and handoff |

No new blocking issue identified at baseline. Keep unverified items open
until a linked test covers the actual change.
