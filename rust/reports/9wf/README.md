# Independent recovery and retry counts

[364895](364895.log.txt) and [364903](364903.log.txt) passed using
the same `492160ad` solver as [9we](../9we/README.md). Driver
`9f9adbc5` replays the two displacements and collision retries.
Both #454 failures reproduce one canceled free switch after a missed
contact and a redrawn partner displacement.

| ID order | Decisions | Canceled changes | Committed returns | Accepted contacts | Different draws if survival omitted after contact |
|---|---:|---:|---:|---:|---:|
| [AB](ab-steps.tsv) | 384 | 6 | 42 | 18 | 8 |
| [BA](ba-steps.tsv) | 384 | 8 | 36 | 12 | 4 |

These are repeated paths including a rate edit and its control.
Of 30 decisions immediately after a successful contact, 12 depend
on the saved survival factor. All 144 [AB](ab-segments.tsv) and
[BA](ba-segments.tsv) segments together agree under the matching
rate schedule across rank changes. No simulation parameters were
changed in correcting the replay.
