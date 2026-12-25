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

[All 320 returned probabilities](comparison.tsv) differ from the Rust
grid by less than 1.1 × 10⁻⁵. The largest error is 2.8723951 × 10⁻⁶ at
index 122. The 32 missing results remain open. [335805](queue.tsv)
started on craven n045 at 18:30:48 CST on December 24 using the
320-row prefix. See [the resource snapshot](scheduling/decisions.tsv)
and [recovery commands](../../TESTING.md#continuing-the-320-row-prefix).
Leave the four moderate-rate failures (#229 and #243), the 348 missing
k = 250,000 results and the original #222 trajectory timeouts visible.

```bash
python3 -B rust/reports/9hs/check.py
qsub -q "$QUEUE" -v REVISION=2420874212c8c63ad495fae54b7b2f7ee99bc733,GIT_ONLY=1 rust/pbs/plane_resume_review.pbs
```
