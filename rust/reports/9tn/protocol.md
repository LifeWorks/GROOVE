# First-step timing in two-node P11 runs

Use every reported 20-step window and all three repeats of both
models in 9oa, 9pa, 9qa and 9ra. Reconstruct the published strong
and weak medians by taking the maximum rank time per repeat before
taking the median. Keep every original sample and the same reference
rank count. Check all local sums against the timing files.

For diagnosis, also report first-step and remaining 19-step maxima
independently, along with first-step rank spread, wait costs and the
largest time outside measured communication. The rank with the
maximum may vary. Do not add separate maxima together or change the
original performance verdict. Report per-step waits greater than
20 ms separately, preserving their step and rank. Check whether
repetitions within a cell keep the same physical digests and counts.
These are retrospective diagnostics and cannot identify a causal
source of the delays on their own.
