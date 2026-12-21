# Observed point population changes

The [replay commands](../../TESTING.md#dynamic-population-labels) use
`dc40815d1b60cffeeadacda87a55337be0fd3800`. The serialized counters are
independent of the order in which the sampler visits parents or resolves
a release. PBS 317223 passed 596 serial workflow tests and 317224 passed
507 release functional tests. The suites overlap.

## Reference behavior

PBS 317210 ran [96 controls](original.tsv) on the unmodified executable.
Four seeds and three label choices cover free and bound parents, a sink,
two replacement models and three release probabilities. The
[960 samples](original_samples.tsv) include a distinct removal count
that reaches −9. A label shared by a pair and a removal accumulates the
bond and removal terms, starting at zero if the pair is declared first.

For a two-point parent, the original reader initializes the new type's
counter from the second parent. This introduces a +1 offset for two
label choices on four seeds in the bound-only model. See
[#143](https://github.com/LifeWorks/GROOVE/issues/143). Job 317216
changed only that initializer in a private build to use the last product.
[Adjusted cases](reference.tsv) and [samples](samples.tsv) retain the
same particle counts, coordinates and random streams. The table checker
derives each label from state counts, active bonds and completed edits.
The observed counter for a new type in Rust uses that type's initial
copy count.

## Exchanges and identity

The [first comparison](before.tsv) in 317217 on 2bdef77 failed on
93 imports after removal. With [#144](https://github.com/LifeWorks/GROOVE/issues/144)
fixed in a6eae1b, PBS 317219 recovered [all 93](initial.tsv). The
reader recognizes single-copy survivors in original order, including a
first step in which no child survived because creation had yet to start.
It remaps both bonds and encounter history. 9865921 preserves the first
declaration of a label when a later pair addition moves ahead of the
edit in the serial rule table ([#145](https://github.com/LifeWorks/GROOVE/issues/145)).
dc40815 uses distinct birth counters to recover the last replacement of
a nonbinding product when every earlier copy must have been removed.

317222 compares [fresh runs](population.tsv) and [288 splits](exchange.tsv)
at steps 1, 4 and 9. Rust always recovers its own exported state exactly.
All 288 returns to C++ and all 288 adjusted C++ inputs agree in labels,
copy numbers and the final random state. Of the original inputs, 264
agree and the 24 with the incompatible #143 starting count fail the
population total check. With the adjusted input, 236 final snapshots
are byte-identical. In 40 the missing RX1 and a shared label prevent
recovery of the full allocation history. In 12 the coordinates differ
in the last digits. PBS 317231 checked 16e8f4f against the raw files,
including every MPI directory. The maximum coordinate delta was
2.842170943040401e-14. Keep RX1 for an exact record of retirements.

PBS 317227 checks [288 deterministic MPI segments](parallel.tsv)
with the same solver. A four-rank run, four-rank local contact run
through step 4 and two-rank two-thread continuation agree with serial
in all 5,952 files. The contact mode rotates the owner of the population
pass. The worker returns signed changes alongside its edits.
