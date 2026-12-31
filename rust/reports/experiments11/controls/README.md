# Independent reference paths for experiment 4143365cf4542701

All files concern the three-file [replay example](../../../tests/fixtures/sites/replay/). The frozen [plan](plan.json) uses distinct streams for nine logical tasks. This directory holds selected evidence from development builds. The [packaged result](../qualification/review/) carries final 1.1.0 command and version records.

## Check a row

[Direct solver outputs](direct/) came from the nine CLI controls in [PBS 382175](../382175.log.txt). For each seed N, `N.csv` and `N.xyz.txt` are unmodified copies of `control-N/copy_numbers_time.dat` and `control-N/final_coords.xyz`. The names distinguish inputs from generated solver files. The original native checkpoints remain beside the originals on Kodiak. The [test driver](../../../pbs/experiments_identity.py) compares all three files as bytes for each installed execution.

For instance, at 0.3 µs open [123](direct/123.csv), [124](direct/124.csv) and [125](direct/125.csv). Read the second sample in the A(c) column. Counts 2, 3 and 3 give mean 8/3, sample variance 1/3 and SEM 1/3. The two higher rates both have mean 3. See the unmodified `nerdss-data ensemble` responses for [low](ensemble/low.json), [baseline](ensemble/baseline.json) and [high](ensemble/high.json). Check the same row in the [long table](observations.csv), [grouped estimates](summary.csv), [local slopes](sensitivity.csv) and [figure](comparison.svg). [PBS 382171](../382171.log.txt) checked the mathematical boundaries in [fixed tables](../../../src/experiment/compare.rs).

## Recover without increasing n

1. [PBS 382137](../382137.log.txt) stopped c001-r001 at step 2. A [missing program](recovery/failed.txt) caused [one failure](recovery/after-failure.json). A live writer [refused a second one](recovery/duplicate-writer.txt). A controlled stop left [one cancelled task](recovery/after-stop.json).
2. [Resume](recovery/resume.json) started the six pending tasks. [A second resume](recovery/resume-again.json) returned the identical state. An [invalid target](recovery/invalid-continuation.txt) did not restart from scratch.
3. Continue to absolute step 4, retry c002-r002 and c003-r003, then replay c001-r001. The [last status](recovery/resume-final.json) retains every attempt. The [group report](comparison.json) reads both segments of c001-r001. A fresh uninterrupted copy of the same identity has only one source.
4. In a separate transported copy, a missing terminal record causes [a partial report](recovery/partial.json) and an [explicit review requirement](recovery/review-required.txt). [PBS 382179](../382179.log.txt) captured [lost state](recovery/lost.json) and [state while another task was active](recovery/during.json). A [reviewed retry](recovery/reviewed.json) retained the original evidence and [restored the statistics](recovery/recovered.json).

The validation builds preceded the version bump. Their version fields and staging paths remain as recorded. A missing installed revision in a development receipt is null. For exact job provenance use the [job register](../jobs.tsv).
