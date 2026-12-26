# Two changed catalyst paths in the distributed comparison

The [fresh and imported runs](374312.tsv) changed in 8 of 152 segments.
The [rate-edited runs](374316.tsv) changed in 24 of 352. Only the
`box-catalystbefore-4` and `box-catalystafter-4` cases changed.
The original [9sx](../9sx/catalyst.tsv) and [9tf](../9tf/catalyst.tsv)
tables remain the references. Both tables agree through the first four
steps in the [paired trace](compare.py).

[374465](374465.log.txt) built the parent `913cea55` and [374466](374466.log.txt)
built [the correction](https://github.com/LifeWorks/GROOVE/commit/492160ad9ab6338730ddf15579a64c9ccc2841e7).
Each replayed the same two inputs with the fresh, imported and three edited
paths at one rank. All ten [earlier summaries](before.tsv) and ten
[corrected summaries](after.tsv) reproduce their respective full segment
digests, including poses, counts, labels and transitions. The original
candidate jobs additionally compare the balanced, text and hybrid paths at
every step. The short continuation starting at 6 inherits a changed state
but has no change in the number of subsequent switches.

The [old trace](before_steps.tsv) records a free return at step 5 and a contact
only at step 6. Previously a selected free change suppressed contact on
the same site for the rest of the step. The [corrected trace](after_steps.tsv)
shows both events together for the fresh and imported runs. The population
of P remains one when the net contact count increases to two and the return
count becomes one. The edited routes use an earlier rate history. They end
with one net contact, one return and zero P. All 200 observed states satisfy
`P = net - returns` and the surface constraint. The `switches` column counts
changes between successive **sampled** states, so it can omit two opposing
events that occur in a single step.

The [decision rule](../../src/distributed/space/dynamics.rs) applies the free
pass before contact selection. [9wb](../9wb/README.md) documents the joint
commit and cancellation test, also passed at the candidate in 373355 and
373356. [9wf](../9wf/README.md) independently reconstructs the recovery
rule, including failed contact retries. See the [rank comparison](../../pbs/rank_surface_rates.py)
and [candidate plan](../9va/plan.tsv). No new configuration or seed was added.

```sh
python3 -B rust/reports/9abw/compare.py
```
