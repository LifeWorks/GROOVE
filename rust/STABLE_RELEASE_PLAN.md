# GROOVE 1.0 · release candidate plan

[Starting release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.9.0) · [Inherited evidence](MODELING_INDEPENDENCE_FINAL_ACCEPTANCE_REPORT.md) · [Original contracts](reports/studio09/delivery/contracts.tsv)

The work on `feature/stable-platform` started from `73507500166696e304679645d0d423659c08984e`. After [candidate qualification](https://github.com/LifeWorks/GROOVE/commit/e1dc77c73f99bf0f37f55824c86ce49d2b993fa3) the maintainer approved integration, the annotated tag and the [GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v1.0.0). [Release verification](reports/release-100/) preserves the original program build. Registry publication remains outside this plan.

The [candidate decision](STABLE_RELEASE_ACCEPTANCE.md) and [six results](reports/stable10/tasks.tsv) use these original gates. The documented absence of an Apple Silicon host leaves that platform unqualified.

## Frozen work and exit conditions

| ID | Points | Deliverable | Evidence required |
|---|---:|---|---|
| S1 | 20 | Scientific continuity | Preserve the 44 existing workflow definitions and 173 historical points. Compare test identities, review the source delta and run a single combined regression. Exercise the previous release and candidate on an identical longer run, including an upgraded checkpoint and a joined time series. Keep the installed serial, Rayon and Open MPI 4/5 checks. |
| S2 | 15 | Stable interfaces | Describe the public CLI, Python surface, project and run files, JSON evolution, outputs and upgrade boundaries. Check tagged samples, command behavior, errors and machine-readable fields. Record a version and deprecation policy. |
| S3 | 15 | First use | Produce a writable example from the same small model on the desktop and CLI, away from the installation. Check a fresh destination, refusal to overwrite, input validation, recorded seed, results and export. Provide actionable installation diagnostics and a first-run guide. |
| S4 | 20 | Deployment | Require an independently installed Linux x86-64 desktop. Exercise real installed programs on available Windows x86-64, Linux ARM64 and Mac hosts. Record the distinction between a wheel, frame probe and interactive run. Keep limited builds as previews. No unsupported desktop redistribution or paid runner. |
| S5 | 10 | Maintenance | Review actual open issues against current gates, explain legacy material, verify citation metadata and document maintenance, upstream review and distribution decisions. No registry or archive activation. |
| S6 | 20 | Reproducible delivery | Check all product versions and guide targets before freezing one build SHA. Collect the installed serial, desktop, MPI, offline source, installer and verified wheel files. Reconcile manifests, job IDs, hosted evidence, original failures, support levels and a final acceptance report. |

The 100 points estimate work in this cycle only. A missing required check keeps its item open. A hosted platform without evidence receives no claim of support. A confirmed regression in a supported path blocks delivery. No new physics, MPI backend, GPU, 3D rewrite, specialist provider replacement, registry publication or performance campaign. Keep Qt, Tk, optional Python, the original model files and the M09/M10 decisions.

## Test budget and recovery

Use targeted jobs at each change. Reuse the original [0.9.0 release inventory](reports/studio09/delivery/inventory.tsv), the public download readback from PBS 381484, the installed workflow in PBS 381450 and the earlier acceptance tables. One representative longer run supplements the existing short examples. Use the established scientific tolerances. Require exact deterministic output where applicable. Keep both nominal and failed observations. Rerun only affected checks after a real defect or an unavailable environment.

Kodiak builds, benchmarks, simulations, interaction checks and installation tests run inside PBS. Select available resources using current queue status, node assignments and startup history across zeke, maggard, rose, craven, capybara and kevlishvili. Keep all jobs in `target/pbs/<id>.bcm11` and scheduler output in `target/pbs-logs`. Public standard GitHub runners are restricted to small checks on systems unavailable on Kodiak. Allow at most one recovery attempt for an unavailable platform. Retain exact source identifiers, packages, logs and screenshots. Stop after the private handoff.
