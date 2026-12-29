# Installed typed columns and second round

[Scheduler](receipts.tsv) · [First round](../timing/) ·
[Full analysis](../../../IONERDSS_PERFORMANCE_REPORT.md) · [Raw nanoseconds](round2/raw.tsv)

All jobs use [6b8b1584](https://github.com/LifeWorks/GROOVE/commit/6b8b158453ed7159610f32268cef536d7a4a59d0).

* [378417](378417.log.txt) built the release library and wheel and used
  [the unchanged acceptance script](../schedules/check.body.sh) on the
  two long series and three short runs.
* [378418](378418.log.txt) rebuilt a separate wheel and installed the
  offline dependencies into a clean environment. The [analysis checks](../../../python/tests/pyanalysis.py)
  include signed and unsigned columns in one table, an exact count of
  18446744073709551615, timestamp dtypes, sparse and multi-type inputs,
  ensemble statistics, plotted values and missing data.
* [378419](378419.log.txt) checked the release inputs against 378417 and
  timed the [same six workloads](../performance/) in the [same environment](round2/hardware.txt).
  All four pairs per workload matched. See [summary](round2/summary.tsv),
  [all conversion documents](round2/) and [all 1,944 summary rows](round2/end_to_end.csv).
  That CSV is byte-identical to the [untimed comparison](../schedules/combined.csv).

Reproduce with [io05_performance.pbs](../../../pbs/io05_performance.pbs).
Use `BUILD_JOB=378417.bcm11` on the original checkout or point `STACK_ROOT`
and `BRIDGE_ROOT` at the prepared [reference and PyO3 environments](../environment/README.md).
The original PBS directories contain the private paths and full logs.
No further timing round is scheduled.
