# Conditional rates sharing a catalytic action

[335858](conditional_release.tsv) compares 144 starts with two competing
partners at commit `69c7067`. The [driver](../../pbs/conditional_release.py)
at `0ccf6e5` used the original 316507 and 311745 executables.
Every start matches the projected active-rate control and the original
program on labels, counts, printed coordinates and random state. Native
continuation, reimport of the Rust serial export and both cross-language
directions pass all 144 cases. The five observation checks all pass.
See the [protocol](protocol.md) for the two independent cut positions.

| Placement | Starts | Changed after B | Changed after C | No change |
|---|---:|---:|---:|---:|
| Box | 48 | 6 | 18 | 24 |
| Sphere | 48 | 18 | 6 | 24 |
| Near wall | 48 | 18 | 6 | 24 |

Each row of [the summary](summary.tsv) includes all six declaration
arrangements for each of eight physical inputs. A dot denotes an
unbound U site, B or C the current partner, P the activated site.
For each arrangement the catalytic action must agree across the
conditional rates of one product, after aligning the two endpoints.
Different actions on the same product still fail model validation.
The [distributed experiment](../9jb/protocol.md) changes the auxiliary
state while that product remains bound.

[335855 and 335856](receipts.tsv) passed 776 serial and 667 functional
tests with overlapping coverage. [Reproduction](../../TESTING.md#conditional-catalytic-release)
includes the log and trace checks.
