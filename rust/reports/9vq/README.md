# Multiple point catalysts and a resident recovery

Use the [protocol](protocol.md) with solver `2cd6812b`.
[363903](stage/bulk.tsv) and [363911](stage/plane.tsv) each cover
16 histories with 11 owner segments per history, 176 segments and
720 frames per job. Each geometry has 16 initial C and 16 D
conversions on the one-owner control. The free recovery contributes
48 above baseline on the corresponding paused intervals.
One, two and four owners agree over matching windows. The `cross`
event column counts associations. These conversions leave sites
free. Each serial path compares six native and serial-format cuts
plus an unsplit activation and an initially complete model.

| Initial jobs | Observation | Follow-up |
|---|---|---|
| [363723, 363725](receipts.tsv) | Multi-label zero cut has a header only (#445) | Compare the full initial population and start label sampling at step one. |
| [363783, 363791](fixed/receipts.tsv) | PC1 identities differ for fresh and edited input (#446) | Verify both identities against their own native writer before comparing physical records. |
| [363838, 363840](recheck/receipts.tsv) | Intermediate text origin used the base writer (#447) | Select `--cpp-stage 1` for the first edit. |
| [363903, 363911](stage/receipts.tsv) | All checks passed | Keep [launches](stage/queue.tsv) and [repeat on the fixed solver](../9vv/README.md). |

Use [9vs/check.py](../9vs/check.py) from the repository root.
