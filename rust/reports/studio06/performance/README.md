# Paired deployment and Studio timings

[Scope](../../../STUDIO_PERFORMANCE_REPORT.md) · [Sizes](../../../DEPLOYMENT_COMPARISON.md) · [Raw trials](raw.tsv) · [Statistics](summary.tsv) · [Receipts](receipts.tsv)

* [PBS 378576](scheduling/) was held after 21 scheduler attempts on n049.
  The job never reached the script. Its held request was withdrawn.
* [378581](378581.log.txt) built the binaries but stopped at inventory.
  The partial release export omitted the linked editor source. No timer
  observations were produced. See [#683](https://github.com/LifeWorks/GROOVE/issues/683).
* [378582](378582.log.txt) checked both Tk sources and ran the entire
  [comparison](../../../tools/studio_perf.py) on gpu015. The
  [driver](../../../pbs/studio_perf.pbs), [parameters](jobs.tsv),
  [build identifiers](builds.sha256), [processor](hardware.txt),
  [old dependencies](0.5.0.tsv) and [new dependencies](0.6.0.tsv) reproduce
  the conditions. Trial 0 is the warm-up in each of 28 configurations.
  Keep all 112 rows. The single comparison satisfies S09.

The complete job trees remain in `target/pbs/<job>.bcm11` in the Studio
checkout. The successful one contains 64 pip logs, 64 installer logs,
64 installed lists and four static migration reports under `logs/`.
The two versions reuse the [archived dataset](../../io05/performance/)
and [accepted directory CSV](../../io05/optimized/round2/end_to_end.csv).
The logs here normalize home paths and terminal formatting. Recorded
Compose warnings belong to the host as in the [native exercise](../native/).

[Original TSV bytes](raw.tsv.gz) preserve empty cells. The readable TSV
uses `-` for empty fields. All observation values are identical.
