# Repeated rigid-body rate changes on spatial owners

The solver `59200e1` accepts a checkpoint written by the same
fixed bulk model or any rate prefix of the supplied input. The
existing NRAM1 and NRAM2 formats remain unchanged. NRAM3 and NRAS3
carry the edited writer's fingerprint and the fingerprint of the
rates that produced the latest surviving encounters. At a new edit
the affected partners meet in their spatial contact regions.
Disabled channels retire, including an intermediate disable and
reenable without a step. An enabled encounter keeps its old
survival probability until the next committed physical step. Rate
changes draw no variates and preserve clock and bond ownership.

[335421](335421.log.txt) passed eight checks including direct
comparison with a serial checkpoint with live encounters. It uses
a four-rank initial change, two-rank immediate update and one-
and three-rank continuations. 335422 passed 765 serial tests and
335423 passed 660 functional checks with overlapping coverage.

[335425](335425.log.txt) using driver `f660a7b` passed [90 segments](rigid_rates.tsv)
on six models. Start with a slow encounter, existing bond, replayed
region, two competing partners and catalytic state switches in a
box and sphere. Hold reverse reactions at step 1, enable them at
step 4 and turn association off at step 7. Also apply two changes
directly at step 1 and compare with an immediate save after each
edit. All 30 paired segments match including transitions, site
poses, event order, counts, histogram, CIF and observables.
Twenty-four immediate saves preserve the active rate prefix.
Each step includes a manifest and per-rank identity check.
[335426](control.tsv) and [335427](replay.tsv) repeat [9ii](../9ii/README.md)
and [9ip](../9ip/README.md) exactly.

Check `python3 -B rust/reports/9iq/check.py`. For jobs, resources and
placement see [queue](queue.tsv), [receipts](receipts.tsv) and
[scheduling](scheduling/decisions.tsv). Adding new templates and
population turnover remain separate tasks.
