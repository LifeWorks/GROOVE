# From the released 0.6.0 serial engine to the native workbench

[378780 output](../jobs/378780.log.txt) · [scheduler](../jobs/378780.pbs.txt)
· [actions](interaction.log.txt) · [test](../../../pbs/native_upgrade.sh)

The test verified the serial archive against the published [0.6.0 inventory](../../studio06/handoff/SHA256SUMS)
from PBS 378663, extracted it and checked the internal file manifest.
The [0.6.0 run](first-060.json) ended at step 2 with seed 123 and the
original replay coordinates. The Rust window [opened the run](previous-run.png),
[prepared the continuation](previous-restart.png), [ran to 4](previous-continued.png)
and [joined the history](previous-joined.png). Open the [new record](run.json)
and [segment history](studio-history.json) to inspect the stream and input paths.

The original [receipt and restart](parent.sha256) passed the same digests
afterwards. The staged checkpoint matched the parent exactly. The final
[three checkpoint digests](restart.sha256) cover the resumed state and
uninterrupted 0.6.0 and 0.7.0 runs. The job also compared three full
histories byte for byte, including both standalone outputs and the GUI join.
PBS 378782 exercised the same upgrade in a separate installation.
