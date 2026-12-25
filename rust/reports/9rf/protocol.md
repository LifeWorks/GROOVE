# Select a contact writer through several rate files

Start with both geometries, all four reversible conversion inputs,
seeds 1–4 and cuts 1 and 4 in the [original archive](../9qw/README.md).
Use the same files to produce independent Rust cuts. Each of the
128 origins is compared only with its own native continuation.

Change both rates, stop the reverse reaction, or bring the two rates
close together. Insert a schedule-only file before the first edit
and restore the original rates with a second edit. Check the
ambiguous unmarked text with and without the explicit stage, the
marked file with and without the correct stage, and three later
cuts (immediate, one step and three steps after the first edit).
Restart as native and serial after restoring the original rates.
Compare the new immediate save and step ten, including the entire
native state, pending encounters, signed count and random stream.
Keep raw and expanded event counts separate. Do not infer a C++
trajectory match from the Rust continuations.
