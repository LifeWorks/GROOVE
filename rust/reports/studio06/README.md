# GROOVE Studio 0.6.0 evidence

[Final acceptance](../../STUDIO_FINAL_ACCEPTANCE_REPORT.md) · [Scope and weights](../../STUDIO_INDEPENDENCE_PLAN.md) · [Acceptance conditions](../../STUDIO_DEFINITION_OF_DONE.md) · [Register](../../STUDIO_REMAINING_WORK.md)

Each PBS record identifies an isolated source object, inputs and a job
directory. Keep the original job directories and hosted artifacts. Logs
here are readable extracts. The scripts and manifests give the connection
to the unmodified originals. Pilot files have their own build identity
and cannot qualify a later artifact.

| Question | Records |
|---|---|
| What was installed before these changes? | [Dependency audit](audit/) and [version probes](versions/) |
| Which ordinary activities work without ioNERDSS? | [Isolated profiles](profiles/), [movies and interchange](media/), [Qt desktop](desktop/) |
| What can run without Python? | [Native preview](native/) and [command diagnostics](doctor/) |
| What can the static converter preserve? | [Tagged notebooks, examples and measured outputs](migration/) |
| Where did the first native builds work? | [Platform pilots](platform/) and [Windows correction](windows/) |
| What changed in deployment cost and analysis time? | [Paired observations](performance/) |
| Which package checks ran before the freeze? | [Guide routing](guides/), [viewer](viewer-package/), [Linux wheel](wheel-package/) and [upgrade](upgrade/) |
| What did the integrated candidate retain? | [Linux readback](delivery/), [44 original contracts](delivery/contracts.tsv) and [optional study dependency](study-driver/) |
| Which native wheels passed? | [Hosted installations](platform-final/) and [x86-64 Linux](delivery/378597.log.txt) |
| Are issue closures verified? | [Issue receipts](issue-check/) and [the branch register](../maintenance/branches.tsv) |

The [release inventory](handoff/) identifies the 11 verified packages
and gives their exact runtime and build records. The Apple Silicon
jobs did not receive a runner. No file for that target is included.

Use the [recovery record](../../MAINTENANCE_RECOVERY.md) for the current
build, the Kodiak paths and the hosted run history.
