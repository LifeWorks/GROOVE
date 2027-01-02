# Maintaining the GROOVE 1.x line

For [1.2.0](releases/v1.2.0.md), retain the [qualified Linux artifacts](reports/review12/artifacts.tsv) from `4109a8ec2c2420a5204c9c2671dd09a466578719`. The [distribution record](reports/release-120/) links the release checks and the public manifest. Use the original 1.1.0 task receipts for the producer and the 1.2.0 revision for the analysis. Keep both with a published review.

For [1.1.0](releases/v1.1.0.md), keep the product SHA separate from reporting commits and use the [qualification record](EXPERIMENTS_ACCEPTANCE.md). Only the eight locally qualified Linux products belong to this manifest. See the [release record](reports/release-110/) for the pinned source, Linux distribution and readback instructions. Do not reuse prior platform files.

[Release plan](STABLE_RELEASE_PLAN.md) · [Public interfaces](../docs/compatibility-policy.md) ·
[First project](../docs/first-project.md) · [Validation receipts](reports/stable10/jobs/index.tsv)

[Qualification report](STABLE_RELEASE_ACCEPTANCE.md) · [Packages](reports/stable10/delivery/inventory.tsv) · [Previews](reports/stable10/delivery/previews.tsv)

## Scope and compatibility

Treat the command, JSON, model, output, checkpoint and Python contracts
as release inputs. Record an exceptional scientific correction with the
old input, independent justification and affected profile. Preserve prior
evidence. Changes to the example must pass the same scientific checks
through the command and the installed desktop. The distribution version
and build revision serve different purposes. A release commit can add
acceptance records after the program build. Verify the source delta.

Use the existing [NERDSS and ioNERDSS review process](UPSTREAM.md).
Compare changes with both tracked references. Reconcile the exposed
behaviors before updating a pin. Keep the original tests and official
data. Historical [C++ notes](../docs/changelog.md) and the archived
source stay available for interpreting earlier work. The active release
does not add a second simulation engine or a new default backend.

## Issue decisions

The [issue ledger](ISSUE_RESOLUTION_AUDIT.tsv) retains individual reasons,
references and remaining work. The [open snapshot](reports/stable10/open.tsv)
and [PBS 381733](reports/stable10/jobs/381733.log.txt) cover the preflight
after #726. Each new issue gets a separate record. [PBS 381998](reports/stable10/jobs/381998.log.txt) reconciled the [final 732 states](reports/stable10/issue-states.tsv).

- Keep #246, #247, #403, #452 and #641 visible for specific launch,
  timeout, partial diagnostic and site configuration evidence. A clean
  launch elsewhere cannot establish that the affected host is repaired.
- #459, #530, #608, #615 and #631 remain upstream or shared-input
  questions. Do not close an upstream defect based on a GROOVE test.
- Retain the ten earlier insufficient-evidence decisions. A changed
  symptom or an old commit reference alone cannot establish resolution.
  #102 is future work.
- Search open and closed issues before filing. Link each fix to one
  reproducible case. Check the remote commit and the test receipts before
  posting a resolution. Include branch and release status. Keep original
  failures in the job directories. A new delivery blocker stops handoff.

## Reproducing a candidate on Kodiak

Run from `feature/stable-platform`. Freeze and push the full build SHA
after the package guides and versions pass. Use the same source for hosted
tests. The [candidate tool](tools/stable_release.py) defaults to showing
the submission command, records the current queue and node information
and submits one stage only when given `--submit`. Its [selector](tools/native_submit.py)
uses the six eligible queues. Set `REQUIRE_HOSTS` for a known platform
prerequisite and `SKIP_HOSTS` for recent site failures. The selector
checks the current driver against the commit. It never edits a user profile.

| Order | Stages | Inputs or decision |
|---|---|---|
| 1 | `desktop`, `wheel`, `serial`, `ompi4`, `ompi5`, `parallel` | Independent builds. Preserve the prior release and the existing trajectory fixture. For the wheel use a host with system CPython 3.11 in addition to the four shared interpreters. |
| 2 | `regression`, `issue_review` | One complete combined test and a separate issue audit. Both may overlap the builds. |
| 3 | `collect` | Require six successful build logs and check each artifact digest. |
| 4 | `accept`, `study`, `continuity` | Independent installation, PBS study runner and the old control supplied with `--control`. Use a compatible graphical node for acceptance. |
| 5 | `installed` | Compare public commands with 0.9.0 and run the actual packaged first-project guide in Bash and Fish. |
| 6 | `handoff` | Supply `--actions` with the completed hosted run ID and check each build and install record. |

Set `REV` to the recorded product commit in a fresh worktree. A typical
submission for the serial package uses

```bash
python3 -IB rust/tools/stable_release.py serial --revision "$REV" --submit
```

Keep the private ledger at `target/verify10/jobs.tsv`, submissions and
scheduler snapshots at `target/verify10/sched-*`, per-job files at
`target/pbs/<job>.bcm11` and scheduler output under `target/pbs-logs`.
Save the final `qstat -xf` receipt in each job directory as `scheduler.txt`.
The tool refuses stale or unsuccessful prerequisites. It rejects a
duplicate stage unless the operator identifies a terminal failed attempt
with `--retry` and supplies its scheduler record. Diagnose the cause and
keep both attempts. No timer, automatic retry or publishing step is involved.

For a clean reproduction, retain the previous [public readback](reports/release-090/),
the 0.9.0 installation in PBS 379536, the Studio 0.8 data in 379243, and
the offline [Python caches](reports/io05/environment/). See the actual
[recovery paths](MAINTENANCE_RECOVERY.md) for this checkout. The detailed
toolchain, vendoring and display setup remain in the PBS drivers.

## Hosted systems

Use the [manual platform workflow](../.github/workflows/studio-wheels.yml)
on the exact branch head. The repository must be public. The allowed
[standard runner labels](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
cover Windows x86-64, ARM Linux and both Mac architectures. The
[billing distinction](https://docs.github.com/en/billing/concepts/product-billing/github-actions)
excludes paid larger runners from this plan. The Apple Silicon target
uses `macos-15` after earlier assignment failures on `macos-26`.
A single recovery attempt is allowed for an unavailable machine.
A missing assignment needs the job and service annotations, and supplies
no platform evidence. Check both status and artifact identity.

Store the GitHub run status as `target/verify10/<run>-status.json`,
the extracted artifacts under `platform-final-<run>/studio-<runner>-<attempt>`
and any failed assignment receipts as `job-<id>.json` and
`job-<id>-annotations.json` in the same verification root. A base wheel,
CLI result, rendered frame and input-driven export are separate checks.
Keep unsigned previews in a different manifest. Keep the Mac desktop
inside the runner pending the [notice review](tools/studio_notices/README.md).
Use the original product SHA, the run, job and attempt on every receipt.

For 1.0.0, preserve the [three-way Windows check](reports/stable10/windows/) alongside the original program receipt. The [hosted overview](reports/stable10/platforms/) explains the two attempts and the separate job numbers. The [archive verifier](reports/stable10/archive.py) compares the original upload bytes, the job inputs and the private copies. Keep all original job folders. See [the handoff record](MAINTENANCE_RECOVERY.md) for the local paths.

## Citation and distribution decision

The [citation metadata](../CITATION.cff) uses collective credit. The
[GitHub citation feature](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-citation-files)
can present this file from the default branch. Validate it against the
[CFF 1.2.0 schema](https://github.com/citation-file-format/citation-file-format/blob/396f738fb025b1d8acdb02a56ffc923f95dc8999/schema.json).
[PBS 381686](reports/stable10/jobs/381686.log.txt) records the schema
digest, matching project version, third-party locks and packaged guides.

Use [GitHub Releases](https://github.com/LifeWorks/GROOVE/releases/tag/v1.0.0) for the 1.0.0 distribution.
The [release verification record](reports/release-100/) includes both
manifest digests and the procedure for checking public downloads.
[Zenodo archiving](https://docs.github.com/en/repositories/archiving-a-github-repository/referencing-and-citing-content)
can provide persistent release identifiers after the owner approves the
account link, archive contents and credit. Check an actual deposited
record before adding a DOI. No DOI or publication date is reserved here.

Keep the distribution name `groove-nerdss` and Python import `groove`.
Consider a registry only after confirming account ownership, distribution
name, supported wheels, source build policy and a release operator.
[PyPI Trusted Publishing](https://docs.pypi.org/trusted-publishers/)
is a possible future publishing route. The candidate workflow has
read-only repository access and uploads only temporary test artifacts.
It creates no registry project and publishes no release.
