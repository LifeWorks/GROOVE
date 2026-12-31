# GROOVE 0.9.0 · Modeling independence

Start at [v0.8.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.8.0), commit `6a927e2eec0b1a08c2e725195227f0c2acaeeaee`. Development on `feature/modeling-independence` ended with an independently installed candidate. The maintainer authorized [v0.9.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.9.0) after review. See the [release checks](reports/release-090/).

## What a user should be able to do

Take a working GROOVE input directory to another machine, inspect its template geometry, edit one value, save it, restore into a new folder and run with the same science. Use one Rust implementation through the terminal, the desktop or an optional base Python wheel. Independently read existing ioNERDSS 2.2.5 object records without installing its full modeling stack. Keep the original provider available for its specialized operations.

| ID | Scope and engineering weight | Acceptance |
|---|---|---|
| M1 · 24 | Portable Rust model and CLI | A saved snapshot contains the exact input, relative templates, optional coordinate text and dialect. Round-trip an existing model, validate edits with the solver parser, refuse partial, conflicting and unsupported inputs. Compare an original and restored fixed run. |
| M2 · 19 | Python interface and record independence | The base wheel uses the Rust project object, reloads original registry records with links, units and names, and rejects ambiguous records. Verify against original output. With the pinned provider installed retain class identities and scientific integrations. |
| M3 · 22 | Native Studio editor | Inspect actual local template sites and states in a rotating view. Carry a model out and back through the visible UI, review the destination, edit, check and run. Require real display events, screenshots and output comparisons. |
| M4 · 9 | Desktop selection | Prefer the installed native desktop for `groove studio`. Preserve explicit native, Qt and Tk choices, the historical `groove gui` command and a documented route for Qt-only installations. Verify installed binaries and error handling. |
| M5 · 11 | Deployment | Independent Linux x86-64 installation. Probe Windows x86-64, Apple Silicon, Intel macOS and Linux ARM64 on free standard public runners. Record actual evidence separately for each CLI, desktop and wheel. At most one recovery attempt for an unavailable runner. |
| M6 · 15 | Candidate | Updated English guides before packaging. One general regression, installed example, inherited contracts, version upgrade, reviewed solver and parallel diffs, hashes, reproducible handoff and issue reconciliation. |

Weights measure accepted work in this iteration. The 44 accepted workflows and the [v0.8.0 delivery](NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md) are the starting point. Record any failed attempt. Use focused checks when a real defect or implementation change affects a result. Preserve CLI-only serial installation, the optional wheel and existing MPI providers. No changes to scientific mathematics, RNG, restart semantics or simulation output. No new simulation benchmark, framework migration, remote scheduler client, structure generation or general exchange standard. M09 and M10 retain their existing scope.

## Source audit

* `rust/src/input.rs` already resolves each template and compiles from a callback. `input/editor` preserves source fields. `workflow/model.rs` only exports a field inventory. Expose a portable value backed by the existing parser and text edits. The serial crate stays dependency-free.
* `rust/studio/src/project.rs` indexes a directory. `.groove-studio.json` stores local UI settings. The trajectory reader inspects recorded frames. A template view needs the original COM-relative site offsets. A portable input and a recorded trajectory must stay distinguishable.
* `rust/python/src/model.rs` currently exposes file-level edits and checks. `groove.model` eagerly asks the optional provider for its classes. `model/records.py` restores the provider's wire records through its registries, including the corrections tracked by #663 and #664. A base installation should support inspection, link recovery and faithful reserialization. Specialized provider class methods still belong to the compatibility extra.
* Four of the original sixteen public names already have independent routes. A partial object API must be counted separately. The twelve other names have different deployment costs. Do not infer full replacement from a successful import.
* `rust/src/workflow.rs` directs unqualified desktop commands to Python. Both the Rust distribution and optional Python entry points need explicit tests. The [previous platform evidence](reports/studio08/platforms/) identifies a Windows graphics constraint and unavailable Apple Silicon runner. An uploaded executable alone cannot establish desktop support.
