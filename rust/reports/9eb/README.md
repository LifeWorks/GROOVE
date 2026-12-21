# Ordered contact edits in native and deterministic runs

Solver `a1bed47` applies the same contact retirement after restoring
an earlier template set as after a rate-only edit. The parent is
validated before the changes. The failing combination in
[#160](https://github.com/LifeWorks/GROOVE/issues/160) appended a template
and disabled a reverse contact with no save in between.

PBS 317393 ran [200 native sequences](edits.tsv). The 136 prior
[controls](../9dc/README.md) are joined by 64 box sequences covering
disabling before, after or between additions. All 1,920 sampling
points and 752 transition tables matched across direct and staged
continuations. Among the 24 C++ starts, importing directly or converting
before editing produced identical files. Six matched the native comparison
exactly and the other 18 differed by at most 3.56 × 10⁻¹⁵.

317398 ran [600 deterministic parallel segments](parallel.tsv).
Four ranks ran the uninterrupted case and the local-contact prefix,
then two ranks with two threads resumed the prefix. All 8,744 files
matched their native serial counterparts, including the restart files.

317394 passed 626 serial checks and 317395 passed 537 overlapping
functional checks. 317408 at `2c679d0` verified every recorded output
directory and the stage tables. See [commands](../../TESTING.md#ordered-additions-and-contact-retirement).
