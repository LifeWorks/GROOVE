# Native Studio delivery register

[Plan](NATIVE_STUDIO_PLAN.md) · [Evidence criteria](NATIVE_STUDIO_DEFINITION_OF_DONE.md) · [Operation-level matrix](NATIVE_STUDIO_FEATURE_MATRIX.tsv)

Verified weight **100/100**. Points estimate the new engineering and
qualification work, frozen before implementation. Each row earns its
weight only after its criteria pass. Existing workflows carry no new points.

| ID | Weight | Deliverable | State | Evidence |
|---|---:|---|---|---|
| N01 | 5 | Baseline and scope | verified | [Source review](NATIVE_STUDIO_AUDIT.md) |
| N02 | 7 | Shared interfaces | verified | [Typed API and tests](SHARED_WORKFLOW_API.md) |
| N03 | 9 | Desktop shell | verified | [XTest, themes and resize](reports/studio07/editor/) |
| N04 | 12 | Workspace and model | verified | [Checked copy and backup](NATIVE_MODEL_EDITOR_REPORT.md) |
| N05 | 15 | Execution and restart | verified | [Launch, history and exact comparisons](NATIVE_SIMULATION_MANAGER_REPORT.md) |
| N06 | 11 | Analysis and history | verified | [Directory, data and statistics](NATIVE_ANALYSIS_REPORT.md) |
| N07 | 12 | Figures and exports | verified | [Chart interaction and figure verification](NATIVE_PLOTTING_REPORT.md) |
| N08 | 6 | Interaction and usability | verified | [XTest scenarios A–G](NATIVE_STUDIO_WORKFLOW_REPORT.md) |
| N09 | 5 | Performance and deployment | verified | [Matched comparison](NATIVE_STUDIO_PERFORMANCE_REPORT.md) and [installation cost](NATIVE_STUDIO_DEPLOYMENT_COMPARISON.md) |
| N10 | 10 | Candidate distribution | verified | [Private files and per-host requirements](reports/studio07/handoff/) and [host outcomes](NATIVE_STUDIO_PLATFORM_MATRIX.md) |
| N11 | 8 | Integrated acceptance | verified | [Joint checks](NATIVE_STUDIO_REGRESSION_REPORT.md) and [final decision](NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md) |

PBS 378770 resolved the dialog and keyboard conditions in #695–697.
PBS 378779 resolved #698. [Display check](reports/studio07/reversals/) 378825 and 378828 fixed and verified rapid reversals in #705. The [branch issues](ISSUE_RESOLUTION_AUDIT.md)
include all earlier failures and their successful checks. N08 covers the
installed journey. [PBS 378837](reports/studio07/delivery/desktop/)
qualified U01–03 on the installed candidate. [PBS 378853](reports/studio07/delivery/)
completed H. The [issue readback](reports/studio07/jobs/378863.log.txt)
has no open delivery gate. [PBS 378876](reports/studio07/jobs/378876.log.txt) verified all eleven
payloads and the manifest. [Both Apple Silicon attempts](reports/studio07/platforms/)
lacked a runner. That platform has no file. [Joint acceptance](NATIVE_STUDIO_REGRESSION_REPORT.md),
[decision B](GUI_DEFAULT_DECISION.md), [user guides](../docs/studio-tutorial.md)
and [the final report](NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md) close N11.

No required work remains on the 0.7.0 candidate. Keep the private
files and launch defaults as they are. A maintainer decision is
required for any default change, merge, tag or release. The
[recorded platform limits](NATIVE_STUDIO_PLATFORM_MATRIX.md) stay
visible. No additional hosted run or feature development is planned.
