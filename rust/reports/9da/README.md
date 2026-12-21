# 9da · Cross-platform one-step replay

[Serial checks on GitHub](https://github.com/LifeWorks/GROOVE/actions/runs/50864748485)
passed on `07f9a567c5532431fe7f584a3a12527054501231` after the [style
diagnostics](https://github.com/LifeWorks/GROOVE/issues/137) and
[step 37792 failure](https://github.com/LifeWorks/GROOVE/issues/138).
On Kodiak, PBS 317160 passed the serial workflow with exact replay enabled
and 582 tests passing. The 59 ignored tests retain their own PBS coverage
requirements. Earlier 317152 reported a remaining test call style issue
and 317155 passed after the correction in f541269.

PBS 317158 used the original `3bda2f2` CLI on n048 with Rust 1.100.0
and glibc 2.34 to generate [the next state for each fixture](../../tests/fixtures/long_anchor/replayed).
The job used 5dd6e24, now available under [its own filename](../../pbs/anchor_replay_reference.pbs)
at 390a858 to keep the original C++ job intact. The output matched all
15 existing v15 digests and establishes a digest for the rejected
capture at 72929. The assertion for the rejected capture stays in place.

[The Ubuntu log](replay.tsv) records 12 exact matches. The other four
one-step results differ at seven floating fields by at most 7.11 × 10⁻¹⁵.
The test compares center coordinates, site offsets and encounter records
individually. After accounting for those fields, the entire serialized
state must match, including IDs, topology, integer counts, ordered sites,
clock data and RNG. Each runner also verifies exact native round trips.
The original checks used an absolute threshold of 1e-11 with exact
comparison on Kodiak. Subsequent checks tighten the portable threshold
to 1e-13. This evidence concerns the 16 individual steps only.
See [reproduction](../../TESTING.md#anchor-replay-and-serial-ci).
