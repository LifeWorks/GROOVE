# Trajectory guide figures

Unretouched X11 windows and the native frame PNG from [PBS 379253](../jobs/379253.log.txt), [development commit a3c0951e](https://github.com/LifeWorks/GROOVE/commit/a3c0951ef5194b534359972488b5e4d63293136b). The application still reported the previous version during this development check. See the [receipt](../jobs/379253.receipt.txt) and [interaction definitions](../../../pbs/trajectory_x11.sh). The captured windows show the original PBS paths.

- [Results](results.png), [complex membership from the unsplit PDB](project.png), [next step with a recorded empty list](unbound.png).
- [Bond inspector in a split run](inspector.png), [export selection](group.png), [exported PNG](frame.png), [plot seek](counts.png), [compact window](compact.png).
- [State selection](phosphorylated.png), [large XYZ](large.png), [species selection](species.png).

The verifier independently decoded all six selected PDB points, two projected centers, a stored link, rendered pixels and the scale bar. It checked the state count and all 65,536 decoded positions at step 30. Raw files are in `target/pbs/379253.bcm11/`.
