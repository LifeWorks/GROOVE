# Repeated point rate changes and mixed writer stages

[349507](349507.log.txt) stopped after [112 rows](first.tsv).
The sweep assumed that restoring the initial reaction was always
possible. After [#404](https://github.com/LifeWorks/GROOVE/issues/404)
the [second run](349529.log.txt) retained exactly the same 112 rows
and compared both readers in every case. Solver `f001776cb83d168f297e482c5a096628725c0db6`
was fixed for both attempts. See the [driver IDs](queue.tsv).

The strict [result](stages.tsv) is 1,150/1,152 continuations. Both
attempts exit 1. Each successful edit reproduces the native and
text saves and RNG at the second edit and step ten. All 384 immediate
cases also compare an unmarked file at stage zero, its marked
equivalent and the two refusal controls. The intermediate schedule
does not increment the writer stage. The [summary](summary.tsv)
separates original and Rust origins. `previous` counts saves using
an earlier encounter table after edit one, `switched` after edit two.

In box-back-4 and box-equal-back-4 from original cut 1 the stopped
reverse rule leaves B in state P after one step. Both readers recover
the [unchanged stopped writer](refused.zip). The separation is
1.9635090941188706 nm, below the required 2 nm when the reverse
channel is reactivated. Both reject the second edit. Keep these
distinct from the three unmodified writer cases in #402.

```bash
python3 -B rust/reports/9rf/check.py | diff -u rust/reports/9rf/summary.tsv -
```
