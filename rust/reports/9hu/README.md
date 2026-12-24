# Two reversible point products use one declaration

[Issue #250](https://github.com/LifeWorks/GROOVE/issues/250) concerns
two partners E and F whose products each select the same S switch
or removal. Solver `f5a504b178951c1641a689be6938c583d2a4f82d` resolves
the label for both bindings and attempts one independent change per
eligible S. It also preserves interleaved serial reaction IDs. Forward
records keep declaration order, reverse records have dense indices
and the absolute IDs include both directions. The observable starts
from the first declaration.

[330313 and 330315](receipts.tsv) passed 740 serial and 640 functional
checks with overlap. Keep all three unsuccessful comparison runs.

| Job | Last retained row count | Reason |
|---|---:|---|
| [330317](initial.tsv) | 96 | C++ XYZ still declared six records when four remained. See [#7](https://github.com/LifeWorks/GROOVE/issues/7) and [#251](https://github.com/LifeWorks/GROOVE/issues/251). |
| [330318](frames.tsv) | 107 | The repeated last frame had a different order after tail compaction. See [#148](https://github.com/LifeWorks/GROOVE/issues/148). |
| [330322](terminal.tsv) | 192 | 36 C++ sphere runs lacked a complete reference. Among 156 available pairs, 33 had a coordinate difference, nine failed import and 27 failed return. These sets overlap. |

All 96 switch cases and 24 removal cases matched strictly. The other
36 complete removal references had a stale header. All 156 complete
pairs agreed on species counts, random state and the native split.
Keep [#253](https://github.com/LifeWorks/GROOVE/issues/253) separate
from the [visit order correction](../9hw/README.md). The [queue](queue.tsv)
identifies the solver and each driver. [Queue decisions](scheduling/decisions.tsv)
record the live resources at submission.
