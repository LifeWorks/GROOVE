# Current C++ reader on historical carrier and source checkpoints

[374394](receipts.tsv) compiled the complete serial C++ tree from `7a1c86ea24b90a72f7442249af3c839e76d18c6e` in a private PBS directory. The [driver](../../pbs/restart_issues.pbs) and [checks](../../pbs/restart_issues.py) are pinned at `7a610eab`. The [log](374394.log.txt) includes the compiler, GSL and binary checksum. All 67 returns and 490 subsequent states passed. Each [row](returns.tsv) gives the number of steps and the counts of equal random states, ordered XYZ records, copy counts and current bond counts. The final column hashes the concatenation of the complete returned RNG files in step order. Every final coordinate file matched byte for byte.

## Carrier initialization

For [#9](https://github.com/LifeWorks/GROOVE/issues/9) the original [20 model controls](../../pbs/implicit_restart.pbs) supply five box cases from 311620, five sphere cases from 311622 and ten rod cases from 311667. The reader starts from the archived C++ checkpoint and its original paired RNG file, without substituting a new writer. The 1, 2 and 5 cuts yield 60 returns, 440 random states and 440 coordinate frames, all equal to the uninterrupted references. This checks the C++ fix at `4836a921` directly. The Rust writer comparisons are independent, including the [two dual binders](../9df5cf2ce0dd/README.md) and [spherical rods](../9em/README.md).

The free-body initialization control stopped immediately after initialization. Its restart file shows iteration zero. Only the declared end was changed from one to eleven iterations before reading it. All ten subsequent updates agreed. A second reload at step two from the step-one continuation agreed for the remaining eight steps. The carrier remains distinct from a newly introduced species on an add-on run.

## Box source and reuse

For [#4](https://github.com/LifeWorks/GROOVE/issues/4), `a4b71da0` restores the two centered x limits in the serial entry point. The original 312144 `cluster_growth` control was resumed at 1, 2 and 3. All 24 subsequent states matched. The step-3 coordinate in both the original and returned text after the step-2 cut is exactly `(193.40323936194181442261, 444.16002137586474418640, 11.76337618380784988403)` nm.

The non-cubic control takes the existing 311750 deletion and replacement input and changes only the box from 1000³ to 1000 × 900 × 1100 nm. Seeds 17 and 123 each resume at step 3. All eight suffixes at steps 4–7 match the continuous run. [Live A centers](reuse.tsv) occupy both sides of the box and no sampled center is on x = 0. These runs also exercise ordinary reloads without a virtual carrier. Compare the independent [growth and reuse splits](../567d38852001/turnover.tsv).

The C++ MPI entry retains its [separate rank-local intervals](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/mpi/prepare.cpp). The serial change does not override them. Distributed Rust placement is checked independently in [317347](../9dw/README.md) and 374260 in [the frozen ledger](../9va/receipts.tsv). The latter ran 270 birth and restart segments. The old C++ ownership discrepancy remains open as [#14](https://github.com/LifeWorks/GROOVE/issues/14).

## Reproduction

From the repository root on Kodiak, select an available queue after checking the configured five queues. Use `qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=7a610eabb928e7387da6af11d0fe934f00666a46 rust/pbs/restart_issues.pbs` with the original retained source jobs. This is a targeted issue check outside the frozen 594 slots.
