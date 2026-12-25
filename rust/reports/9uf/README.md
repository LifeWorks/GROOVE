# Original reader across both immediate and independent returns

PBS 360539, 360543 and 360544 used `e3c3b949`, driver `37829241`
and the unmodified C++ executable 317103. See [criteria](protocol.md)
and [summary](summary.tsv).

All 972 original self-restarts reproduce 4,860 later frames. For
each of the 966 accepted starting files, a Rust read and immediate
serial write followed by the same C++ reader gives exactly the same
state, label, cumulative formation count and generator decisions and
all coordinates agree to 1e-10. This covers 4,806 later frames.
Six step-one refusals remain explicit under [#436](https://github.com/LifeWorks/GROOVE/issues/436).

For the independent Rust writer, continuing in C++ matches all
3,240 one-way and zero reverse frames. With an active reverse, C++
running a Rust checkpoint agrees with Rust continuation on state at
1,554/1,620 frames and coordinates at 834/1,620. This comparison
measures subsequent solver decisions as well as transfer. Keep all
rows alongside the [9ue](../9ue/README.md) strict discrepancies.

```sh
python3 -B rust/reports/9uf/check.py | diff -u rust/reports/9uf/summary.tsv -
```
