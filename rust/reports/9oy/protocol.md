# Changing worker layouts at the observed single-owner origins

For each of the 22 usable cuts in 9ov, check the original record and
GSL digests before import. Compare complete serial output trees with
Rayon, two replicated ranks, one resident rank, four local and four
resident ranks and two hybrid ranks using spatial and block ownership.
Use all 108 particles, both rates and the original step-11 serial end.
Require exact counts, times, generator, native file and full output
identity for each common start.

Pause again at floor((k+11)/2) on serial and two hybrid ranks.
Send that checkpoint to four resident ranks. Send its serial export
with the generator to two hybrid ranks with block ownership. Compare
each suffix with the same import in serial. Compare every count,
timestamp and final generator with the uninterrupted Rust continuation.
Also check the native suffix against the original native terminus.
Report the serial format's native and final coordinate digests separately
to retain any rounding from text conversion. Keep all zero-length
segments. These controls use the original rank files as inputs only.
Compare the historical double state trial separately in 9ox.
