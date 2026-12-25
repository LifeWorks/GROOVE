# Exact turnover controls at the spherical release correction

The frozen [345376](../9kq/decisions.tsv) stopped on the direct serial
digest for `sphere-loss-123-released`. [346119](review/receipts.tsv)
used the same `0e94f674` solver and driver `7427bceb` with the separate
[345898 serial control](after/turnover_rates_sphere_all.tsv). All
432 worker rows passed. The [306 original rows](review/interrupted_control.tsv)
are an exact prefix. The driver still checks the original 9hd fields,
including every box digest. At the spherical endpoint exactly three
of the 12 selected hashes change at #308. Serial and tail checkpoints
must match the corrected digest exactly.

[The ten controls](check/controls.tsv) cover 1,464 rows. Both box
tables match directly. Comparing `7ede0da9` with `f58cdff2` reproduces
every affected spherical table in 9js and 9kq. The differing fields
are native or full-directory hashes. All other fields agree.

[346174](review/rate_history.tsv) ran 24 histories with five cuts at
each of five revisions. All 600 native states have matching generator,
count, observation, event and printed coordinate outputs across versions.
[The differences](check/effects.tsv) fall into two groups.

* #308 changes three spherical trajectories. Each starts with a
  10⁻⁹ nm displacement in x at release. Later changes propagate through
  motion. Across five cuts there are 15 changed native records.
* #309 adds one contact at step five in three cases in each volume.
  The two sites are the free pair complementary to the bound pair.
  These six changes disappear from the final checkpoints.

Preserve [346530](check/346530.log.txt). It assumed one direction of the
free pair (#326). [346614](check/346614.log.txt) derived it from each
bond and verified every file in [the archive](review/states.zip),
both worker tables and the original partial output. Of the 432 rows,
60 changed relative to 9js. This includes the separate engines and
the direct and returned paths. See [reproduction](../../TESTING.md#worker-checkpoints-and-mobility).
