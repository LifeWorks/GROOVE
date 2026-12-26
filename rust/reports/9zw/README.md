# Original surface replay across five entry paths

[369595](369595.log.txt) at 593d49bb. The corrected #506 reader uses each input's physical time step. All four original traces from [369522](../9zr/README.md) pass that check. [Results](surface.tsv) include count labels, complete count vectors, every ordered COM and interface coordinate at printed precision, and all 4,996 active GSL bytes after each step. Duplicate endpoints must agree. Each C++ return starts after the exported first frame.

| Control | Completed paths | Count rows | XYZ frames | Subsequent RNG states |
|---|---:|---:|---:|---:|
| Implicit box | 5 | 50 | 49 | 45 |
| Implicit sphere | 5 | 50 | 49 | 45 |
| Explicit localization | 4 | 41 | 40 | 37 |
| Competing catalysts | 5 | 50 | 49 | 45 |

Each completed comparison matches. #503 and #505 cover all five paths. For #504 fresh, paired import, native and stock return pass. The standalone second-step archive fails at model reconstruction (#507). Preserve exit 1 and see [9zx](../9zx/README.md) for the correction.
