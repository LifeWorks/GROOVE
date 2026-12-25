# Open MPI launch directory comparison

After one [system hold](../9rj/README.md) and three [launcher
interruptions](../9qa/attempts/queue.tsv) on `point_workers_plane`,
the next normal launch was [350409](../9qa/queue.tsv). Its control
[350406](queue.tsv) selected the same revision, script, CPUs, memory,
time limit and plane inputs. The control supplied
`OMPI_MCA_orte_tmpdir_base=/tmp`. Both used the normal job directory
for `TMPDIR`. Neither required a change to the simulation.

| Job | Host | Queue | Duration | Result |
| --- | --- | --- | ---: | --- |
| 350406 | n051 | capybara | 355 s | 704 rows |
| 350409 | n098 | maggard | 346 s | 704 rows |

Both [350406](workers.tsv) and 350409 reproduced the
[348878 hash](../9pa/comparison.tsv) byte for byte. The hosts and
queue loads differ, and both runs finished. This pair cannot identify
the cause of [#246](https://github.com/LifeWorks/GROOVE/issues/246).
Only 350409 participates in the common round.

```bash
sha256sum rust/reports/9ro/workers.tsv
awk -F '\t' '$2=="point_workers_plane" {print $5}' rust/reports/9pa/comparison.tsv
```
