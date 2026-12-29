# Native and Qt comparison · Kodiak

[Measurements](raw.tsv) · [Summary](summary.tsv) · [Sorted central values in ns](ordered) · [Observer hashes](observers.sha256) · [Inputs](inputs.sha256) · [Hardware](hardware.txt) · [All event logs](traces/)

[378797](../jobs/378797.log.txt) and [378798](../jobs/378798.log.txt)
stopped at formatting and Clippy, respectively. [378799](../jobs/378799.log.txt)
calibrated the external observer. [378811](../preflight/) stopped during
initial warm-up. [378813](../jobs/378813.log.txt) checked that output.

[PBS 378814](../jobs/378814.log.txt) at 0515ffa8 exercised all three
applications four times each, a warm-up and three observations. Each of
the 12 sessions passed complete numeric checks, including all 1,001 times
and observations. The [common progress prefix](progress.dat.txt)
contains 201 samples through 0.01 seconds. The two full workbenches
agree exactly. See [Qt](qt.png), [native](desktop.png), [the previous
viewer](explorer.png) and [the large matrix](matrix.png) in trial 3.

The final aggregation in 378814 indexed the list of observations instead
of the operation name. [378819](../jobs/378819.log.txt) recovered the
rows but the independent text output had literal backslash-n separators.
[378820](../jobs/378820.log.txt) read the original 180-row TSV,
required each expected operation once in trials 0, 1, 2 and 3 and
compared the medians to the middle nanosecond observations from an
independent numeric sort. All 45 matched. No extra runs entered the
calculation. [Issue 704](https://github.com/LifeWorks/GROOVE/issues/704)
records these corrections.

The source archives, installation logs, full screens, simulator receipts,
datasets and original verifier results remain under
`target/pbs/378814.bcm11/trials` and the respective job directories.
Local trial folders on the compute node were temporary. Each trial
used new application prefixes. Shared input archives are identified by
digest. Read the [performance interpretation](../../../NATIVE_STUDIO_PERFORMANCE_REPORT.md)
and [deployment definitions](../../../NATIVE_STUDIO_DEPLOYMENT_COMPARISON.md)
before drawing comparisons.
