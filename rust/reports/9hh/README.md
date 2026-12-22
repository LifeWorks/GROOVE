# Repeated release inside a compartment

[9hf](../9hf/README.md) and 318706 in [9gb](../9gb/queue.tsv) showed
one difference in a printed site coordinate. The first disagreement
large enough to affect the last frame starts at the step 3 release in
`pair2-retune-17`. C++ `break_interaction` moves the first daughter by
10⁻⁹ nm along x. The previous Rust solver skipped this displacement
for all compartments. Commit `3bb953ac281d9c388709046b3db796500ab0fd4e`
applies the same shift if the entire daughter fits. The exterior
centers stay outside the wall and all centers and sites stay inside
the box. An interior daughter must fit inside the compartment.
The checks cover both the feasibility of a whole-group move and the
effect of four successive releases.

| Job | Check | Result |
|---|---|---|
| 318838 and 318839 | Serial and release checks with overlapping coverage | 729 and 629 passed |
| 318840 | Transmission | 120/120, same table as 318572 |
| 318836 | Same-side binding and release | 48/48, all returned counts, coordinates and RNG states agree |
| 318842 | 4d9c319 replay of the old and corrected binaries | 1,272 exact frames, 36 pairs of unrounded poses |
| 318843 and 318846 | Pair and transfer workers using driver 240f6cd | 648 segments from 36 histories |

The [native digest](rates.tsv) changed in four histories. The two
preformed pairs with seed 123, pair2 retune seed 7 and pair2 retune
seed 17 have seven releases in total. All 168 state histories and
count and RNG verdicts are unchanged. [Position comparisons](motion.tsv)
cover each center and all seven sites in each molecule from step 2
through step 10. The maximum absolute coordinate difference from the
C++ return fell from 3.85 × 10⁻⁹ to 4.80 × 10⁻¹⁴ nm. The last x of
site 2 on particle 1 now equals 1.3270704999857381 nm in both runs.
The exact output comparison still uses six decimal places.

[Pair](pair.tsv) and [transfer](transfer.tsv) worker results match the
new direct serial checkpoints. Three changed histories occur in the
worker subset, which uses seeds 17 and 123 for pairs. See
[#237](https://github.com/LifeWorks/GROOVE/issues/237) and
[replay commands](../../TESTING.md#compartment-release-displacement).
This result leaves the separate wall and spectator cases #87 and #167 open.
