# ioNERDSS integration in GROOVE

This work is on `feature/ionerdss`, based on [GROOVE v0.4.1](releases/v0.4.1.md).
The first milestone covers numerical analysis of existing output files with
`nerdss-data`. Keep the solver, run settings, checkpoint formats and Python
installation independent of the reader.

## Reference

The [official release](https://github.com/JohnsonBiophysicsLab/ionerdss/releases/tag/v2.2.5)
and [PyPI](https://pypi.org/project/ioNERDSS/2.2.5/) both identify 2.2.5
on 2026-10-01. At the 2026-12-28 review, [main](https://github.com/JohnsonBiophysicsLab/ionerdss/commit/d2149a42093280a070d43b4957767eba168030fa)
had one later change to `tutorials/troubleshoot_structure_validation.ipynb`.
Both revisions have the same `ionerdss/` tree. Pin the tag for comparisons.

| Reference | Git object |
|---|---|
| `v2.2.5^{commit}` | `763dfe8c96d405b0694953342607260b551f97aa` |
| `main` at review | `d2149a42093280a070d43b4957767eba168030fa` |
| `ionerdss/` in both | `8e43ce737c4ed866e5ae378302b5ba90deeff3da` |

Use a separate checkout for reference work. From that checkout, inspect
the names and the package tree before deciding whether a new comparison
is needed.

```bash
git remote get-url origin
git ls-remote origin HEAD refs/heads/main refs/tags/v2.2.5
git rev-parse 'v2.2.5^{commit}' HEAD 'v2.2.5^{commit}:ionerdss' HEAD:ionerdss
git diff --name-only v2.2.5 HEAD
```

## Scope by public entry point

The [public names](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/__init__.py)
map to several independent workflows. A native command covers a data operation.
It does not imply Python API, graphical interface or notebook compatibility.

| Upstream entry points | GROOVE starting point | Migration boundary |
|---|---|---|
| `Analyzer` | [counts, histogram, clusters and coordinates](DOWNSTREAM.md#rust-data-reader) | First milestone covers transition statistics, lifetimes and filtered size series. Keep plotting and directory discovery separate. |
| `Simulation` | [Running a study](../docs/studies.md), [parallel runs](mpi/README.md) | Direct execution and restart are available. Python discovery, management and object APIs remain external. |
| `System`, `platonic_solid_generator`, `build_system_from_plat` | Read existing model files and validate them with `groove --check` | Model construction, geometry generation and serialization need independent exported-input comparisons. |
| `build_system_from_pdb` | Accept exported NERDSS decks within [documented model support](COMPATIBILITY.md) | Structure preparation and coarse graining remain upstream. |
| `prepare_structure_validation_for_system`, `compare_structure_to_design`, `StructureValidationConfig`, `StructureValidationArtifacts`, `StructureAlignmentResult` | No equivalent validation pipeline | Treat structure validation as its own workflow with independent acceptance examples. |
| `ODEPipelineConfig`, `run_ode_pipeline` | The simulator implements spatial stochastic dynamics | ODE and the separate Gillespie modules require their own mathematical validation. |
| `convert_simularium`, `visualize_trajectory_ovito`, `render_trajectory_movie` | [XYZ, PDB and CIF operations](DOWNSTREAM.md) | Conversion to Simularium, interactive visualization and rendering remain external. |

## First milestone

1. Read the labeled transition and lifetime sections produced by
   [GROOVE](src/transitions.rs) and [NERDSS](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/io/write_transition.cpp).
   Preserve molecule identities and the original files. See [#652](https://github.com/LifeWorks/GROOVE/issues/652).
2. Compare single-type values with the
   [simulation queries](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/analysis/core/simulation.py)
   and [numerical functions](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/analysis/processing/transitions.py).
   Cover cumulative totals, a time window, symmetry corrections and observed lifetimes.
3. Reuse the histogram reader to select compositions and report maximum and
   mass-weighted sizes. Compare whole tables, including absent compositions.
4. Verify the commands using the existing single-type and two-type models.
   Keep the reference Python stack optional and separate from the Rust build.

Reference methods are credited to the [ioNERDSS authors](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/pyproject.toml)
under [GPL-3.0-only](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/LICENSE).
No third-party Python package is bundled in GROOVE.
