# Free targets and pair births in a box

[368683](368683.log.txt) at [4dc7a18f](queue.tsv) ran the three [point inputs](../../pbs/point_titration.py) on the original executable from 316507 and the same Rust build. They reuse the existing clock A and R files, the parent binding declaration and the two contact positions. The box is 96 nm wide, the step is 0.1 µs and the seed is 123. The [original archive](reference.zip) retains all 126 files. The [table](free.tsv) includes the repeated final counts and all three Rust rejections.

- Ordinary creation together with a pair binds A and R on step 1 and finishes with ten free A and one pair. Rust requires a parent for this source (#494).
- A free A target with a disabled A sink binds the initial A and R on step 1. The original supplies one A on step 2. Unlike #483, the original maintains the free list here.
- Without a pair, a near-certain A sink is followed by a target source and a target R sink precedes ordinary R creation. Both original target inputs execute without a compartment. The Rust parser currently rejects the sentinel in both (#482).

These paths use the original [source](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/check_for_zeroth_order_creation.cpp) and [sink](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/check_for_unimolecular_reactions_population.cpp) before a contact trial. Each performs its ordinary draw before overriding the number of target events.
