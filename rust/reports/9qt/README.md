# Compartment origins with two paused and reopened channels

[349279](receipts.tsv) used `bddea2cb` with `7819e46c` to compare
six serial cuts in both native and TX1 format. [108 segments](passage_origins.tsv)
cover 768 frames, including unedited, directly edited, staged and
repartitioned inputs. Transfer edits preserve all original poses
within `5.01e-7` nm of the six-decimal output.

Every stopped run has zero [transfers](origin_transfers.tsv).
Counting the six reopened, unbroken native paths once yields
13 transfers and eight releases. The two alternative grids, the
manifest edits and the two-thread tails reproduce each path.
Across formats all 12 edit pairs differ in pose text, and the
four paused close or seam pairs differ in complex JSON.
All nine fields agree between layouts within each format.

```bash
python3 -B rust/reports/9qt/check.py | diff -u rust/reports/9qt/summary.tsv -
```
