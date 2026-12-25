# Continuing the stock high-rate plane integrals

The [first 220 results](../9hq/progress.tsv) from 318478 remain
unchanged. Each job uses input 10000000, which gives k = 2,500,000,
the original two objects from 316507, and revision `8cb8205`.
The PBS wrapper from `6d68039` has SHA-256
`cb5976493f4e55d0e355e90d614fd130c67ccb473778988eada0b0788b1dda53`.

[330296](330296.log.txt) ran on maggard n100 for 04:00:18 and
reached walltime. PBS reported −29 and the wrapper reported 143.
The [progress file](330296-progress.tsv) contains the original prefix
and 100 additional observations, all in completion order. [335804](review/335804.log.txt)
checked the original artifacts and [335806](review/335806.log.txt)
replayed the committed copies. The [chain](chain.tsv) has one entry
per finished continuation. Match each radius by index, counting it
once across all jobs.

[335805](335805.log.txt) ran on craven n045 from 18:30:48 to
20:58:06 CST on December 24. It completed all 32 remaining radii
in 02:27:13 of PBS wall time. Its [progress](335805-progress.tsv)
preserves the 320-row prefix. The [sorted table](335805-rows.tsv)
contains all 352 distinct radii. [All 352 differences](comparison.tsv)
are below 1.1 × 10⁻⁵ with a maximum of 2.8723951 × 10⁻⁶ at index 122.

[336377](review/336377.log.txt) exposed #300. The second continuation
inherits two rate markers in addition to its own. The revised review
checks the chain, rates and prefix. [336381](review/336381.log.txt)
checked both PBS directories and [336382](review/336382.log.txt)
repeated the result using Git alone. See [the resource snapshot](scheduling/decisions.tsv)
and [recovery commands](../../TESTING.md#continuing-the-320-row-prefix).
Leave the four moderate-rate failures (#229 and #243), the 348 missing
k = 250,000 results and the original #222 trajectory timeouts visible.

```bash
python3 -B rust/reports/9hs/check.py
qsub -q "$QUEUE" -v REVISION=c24f88e1c905fd5f8f3fcb9249f0aaa1c0cb0db3,GIT_ONLY=1 rust/pbs/plane_resume_review.pbs
```
