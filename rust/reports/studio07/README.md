# Native Studio evidence · 0.7.0

[Acceptance report](../../NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md) · [Release files](handoff/) · [Download v0.7.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.7.0) · [Host outcomes](platforms/) · [SHA256SUMS](handoff/SHA256SUMS)

**Start with [the installed example](delivery/desktop/)**. It includes
the input, edit, full-screen window captures, actual keystrokes,
recorded streams, saved-state comparisons, original CSV, vector output
and rendered PNG. [The tutorial](../../../docs/studio-tutorial.md)
describes the same operation in the application.

| Question | Read first | Further evidence |
|---|---|---|
| Is the candidate usable? | [Installed programs and joint checks](delivery/) | [Control comparison](delivery/readback/crosscheck.log.txt) and [44 original contracts](delivery/contracts.tsv) |
| What was the user able to do? | [Complete interaction sequence](journey/) | [Screenshots](screenshots/), [drafts](editor/), [picker and keyboard](dialog/), [processes and stops](run/) |
| Are saved results and figures faithful? | [Ten analytical exports](analysis/) | [Large dataset](explore/), [tight reversals](reversals/), [0.6 viewer](viewer/) |
| Is the upgrade independent? | [Installed extraction](standalone/) | [Existing state](upgrade/), [seeded initialization](placement/) and [preflight](preflight/) |
| How large and fast? | [Matched installations and raw timing](performance/) | [Results and limits](../../NATIVE_STUDIO_PERFORMANCE_REPORT.md) |
| What went wrong? | [Failure register](exceptions.md) | [Issue records](issues/) and [platform results](../../NATIVE_STUDIO_PLATFORM_MATRIX.md) |
| What can I download? | [Release files](handoff/) | [File list](handoff/inventory.tsv), [requirements](handoff/requirements.tsv) and [378876 copy checks](jobs/378876.log.txt) |
| Which source ran? | [Submission index](jobs.tsv) | [Process logs and PBS status](jobs/), [two shell submissions](delivery/guides/) |

Each PBS run has a separate `target/pbs/<id>.bcm11/` in the corresponding
worktree. The two shell examples in [delivery](delivery/) use the same
layout in separate sample projects. Preserve original archives and
observations there. The branch stores the readable measurements,
screenshots and selected raw outputs. It contains no binary release
archives. Revision 9a1c17c7 identifies the Linux candidate and the
primary external builds. Earlier 0.6.0 labels in development captures
predate the version bump. Use the [candidate screen set](delivery/desktop/screens/)
for final visual evidence.

[Record verification](reconcile.py) reads a specific Git commit.
[PBS 378870](jobs/378870.log.txt) independently reconciled the
frozen criteria, pinned jobs, historical tests and issue records,
every measured range and median, and 1,111 links on 61 pages.
[The PBS driver](reconcile.pbs) also accepts the final handoff ID
to compare the candidate manifests to the exact bytes on Kodiak.
This is a documentation and file audit. It never executes a solver.
