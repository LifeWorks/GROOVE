# Saved-output comparison

[Methods and interpretation](../../../IONERDSS_PERFORMANCE_REPORT.md) ·
[Inputs](../performance/) · [Round 1 receipts](receipts.tsv)

## Round 1

[378413](378413.log.txt) ran at 88074ca2 using the installed build from
378408. Its [raw log](first-partial.tsv) contains all completed tasks and
the interrupted converter warm-up. The harness gave the two converters
different filenames. The converter stores that string in the JSON title.
The original temporary files from the failed warm-up were removed by the
old driver on exit. No timed converter measurement from that job counts.

[378415](378415.log.txt) used df50ec0c on the same host and CPU with the
same build inputs. Its [first](round1/control-ioNERDSS.simularium) and
[second](round1/control-GROOVE.simularium) control outputs differ only in
the title. Both timed paths now have identical output names, and the
driver keeps a copy of every file outside the timer. All documents matched
exactly, including their titles. See [#675](https://github.com/LifeWorks/GROOVE/issues/675).

[Round 1](round1/) combines the four verified tasks, excluding the failed
warm-up, with conversion and full-directory analysis. It includes [raw
nanoseconds](round1/raw.tsv), [medians and ranges](round1/summary.tsv),
[CPU](round1/hardware.txt) and the [complete CSV](round1/end_to_end.csv)
which matches [378412](../schedules/combined.csv) byte for byte.
