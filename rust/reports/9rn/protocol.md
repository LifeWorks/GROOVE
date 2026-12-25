# Return mixed declaration saves to the original reader

Keep the same 64 cases and original binaries as [9rg](../9rg/README.md).
At cuts 1 through 9 compare three paths to step 10. First, use the
unmodified reader on its own text and RNG. Second, use the same reader
on a separate Rust run with the same input and seed. Third, import the
original file into Rust at the cut and write it back without advancing.
Compare every available rewritten continuation against the first path,
including labels, associations, discrete states, positions and streams.
Preserve the six [original overlap refusals](../9ri/exchange.tsv) and
report them separately. These are excluded only from the rewritten
comparison because they have no matching Rust save.

Require both unmodified readers to complete and produce every requested
frame, including PB1 cuts. Require the translated controls to match the
unmodified reader's own restart, within 1e-10 nm for positions and
exactly for the remaining fields. Separately report the agreement of
each restart with its writer's uninterrupted trajectory. These are
original readers with known state and label differences.
