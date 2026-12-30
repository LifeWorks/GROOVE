# GROOVE v0.8.0 · Native 3D visualization and interactive analysis

Work on `feature/native-3d` from [v0.7.0](https://github.com/LifeWorks/GROOVE/tree/v0.7.0) at `511b6373018237c0b86c6719b783ec3fb728fb9e`. Deliver an optional Linux x86-64 native desktop candidate. Preserve the existing launch selectors and simulation, files, restart, Python, Qt, Tk and MPI behavior.

The [v0.8.0 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.8.0) covers V1–V6. [Final report](NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md) · [Installed example](reports/studio08/delivery/) · [Platform limits](reports/studio08/platforms/) · [Inventory](reports/studio08/delivery/inventory.tsv)

## Frozen user tasks

| ID | Work | Required evidence |
|---|---|---|
| V1 | Open a saved simulation and switch between numeric PDB snapshots and trajectory XYZ. | Read centers and sites, original steps and physical time when known. Reject ambiguous layouts, handle sparse frames and cancelled reads. |
| V2 | Play, pause, change speed, step and seek. Inspect the scene with rotate, pan, zoom and fit. | Actual desktop events and screenshots from installed binaries. Draw cell, sphere and compartment when specified. |
| V3 | Select a molecule, change species color and display size, isolate species, inspect groups and bonds. | Cross-check positions, units, composition and explicit edges. Never infer reactions from proximity or silently reuse an earlier state. |
| V4 | Link playback to measured copy-number data. | Clicking the time plot lands on the nearest saved frame and shows its actual time. No interpolation. Test gaps and linked restart segments. |
| V5 | Export a publication-size image, selected data and reproducible view settings. | Read back pixels, labels, step and unrounded coordinates independently of the UI. Preserve existing files. |
| V6 | Qualify the installed native workbench. | Reuse the earlier acceptance controls. Verify the new interactions, legacy launchers and unaffected source paths. Test offline packaging. Document platform evidence and limits. |

## Scope and stopping rule during development

Use the existing egui shell. Compare the installed Glow path and a bounded wgpu build and display probe before deciding how to present the scene. Reuse the 0.7.0 replay fixture, paired trajectory outputs and existing graphics drivers. Include one larger trajectory check. Keep the same scientific inputs, model rules and output cadence. Graphics are for inspecting recorded results. Neither movie production nor persistent particle tracking across changing populations is required. Do not fabricate missing state, coordinates or bonds. Use existing professional tools for specialist exports.

Run builds, solver work, graphics checks and packaging on Kodiak PBS with the six approved queues selected from live availability. Keep raw logs under `target/pbs/<job-id>/`, receipts under `target/pbs-logs/` and selected evidence in [the register](reports/studio08/). No full engine study, new GUI framework, installer project, default change, merge, publication or next version. Stop after the candidate and report.
