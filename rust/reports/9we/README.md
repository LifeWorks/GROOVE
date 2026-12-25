# Original recovery replay attempt

[364803](364803.log.txt) at AB seed 17 step 1 and [364827](364827.log.txt)
at BA seed 61 step 3 both exited 1. Both replayed contact draws
were above threshold. The original driver `6081ff58` omitted motion
and cancellation after a missed contact. Preserve both partial steps
tables, both segment tables and the particles and events from each
first disagreement. [#454](https://github.com/LifeWorks/GROOVE/issues/454)
tracks this checker. The AB launch label was normalized to lowercase
after submission. Its host and five queue observations were recovered
from the launch record. Its per-host idle count is unavailable.
See [9wf](../9wf/README.md) for the corrected independent control.
