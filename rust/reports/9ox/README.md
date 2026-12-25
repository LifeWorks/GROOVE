# Separate the two state trials in the 8159fc9 MPI schedule

[348598](receipts.tsv) compared fresh one-rank runs at both 9ou rates.
The [observer](../../pbs/rank_trials.py) records the 108 state labels
before the general first-order call, after that call and after the
dedicated state check. Both calls use the same step. A separate build
disables state trials only during the general call. These controls
leave the repository's C++ sources untouched.

**The accelerated first step had 27 U to P changes in the general call
and another 25 in the dedicated call.** On the recorded 12 steps the
first call made 391 changes and the second made 281. No particle changed
twice in a step. The single-call control made 403 changes. With the
original rates both builds made zero changes, but the extra trials
still changed the random sequence ([#389](https://github.com/LifeWorks/GROOVE/issues/389)).

The [two-call control](passes.tsv) reproduced 24/24 MPI count rows,
generators and observed rank records. The single-call control matched
Rust serial on 22/22 comparable times, counts and generators, including
both rates. The MPI endpoint at 12 lies beyond the last serial step.
These checks do not establish equality of poses or particle traversal
order. No original MPI return was used.

[Replay the count audit](check.py) from the three [state vectors](vectors.tsv)
per step. Choose a queue with free MPI resources to regenerate the
experiment with the pinned driver and archived inputs.

```bash
python3 -B rust/reports/9ox/check.py | diff -u rust/reports/9ox/summary.tsv -
qsub -q "$Q" -v REVISION=2f4567e4bbeb4cc22814dd9d8d97186e23cf1b33,DRIVER=7f820541674d0b38a9797c7af131d37b80a0cced,STATE_TRIALS=1 rust/pbs/rank_clock.pbs
```
