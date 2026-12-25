# A complete turn through explicit plane states

Solver `38b0d8aa` accepts a single isolated directed cycle together
with the existing acyclic paths. Multiple catalysts may supply a
given edge. The predecessor is fixed by the incoming state, even
when the point returns to its initial substrate. The original
v44 counter and encounter formats are unchanged.

At a restore, the shortest walk from the initial substrate to the
current state fixes a minimum visit count for every edge. Each
point has its own remaining step budget. The sum of possible
complete turns covers the integers from zero to the sum of those
budgets divided individually by the cycle length and rounded down.
For a given total the count assignment first routes every named
label. If this fails, more turns are needed. If completing the
anonymous assignments then fails, fewer turns are needed. The
search uses aggregate integer counts.

[348934](348934.log.txt) passed 48 plane tests, including the
return to U, a disabled return reaction later restored, separate
and shared labels, a silent edge and incompatible counts.
[348936](348936.log.txt) passed 904 serial tests including the
4,900 enumerated assignments and a trillion-turn example.
[348938](348938.log.txt) passed 786 release tests. The suites overlap.
A branch off the cycle or more than one cycle still needs additional
history. See [9px](../9px/README.md) and [9py](../9py/README.md).
