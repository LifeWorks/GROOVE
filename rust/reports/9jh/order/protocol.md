# Two-site sampling order

Preserve the [9jh](../protocol.md) comparisons. Repeat them after
two independent failing checks from PBS 336077. For a source at
seed 832 require one bond and three bodies at step 1, six free
bodies after the step-2 release. For removal at seed 123 and rate
2e5 require the same surviving molecule after three releases in
an uninterrupted run and after a step-6 native cut.

Use 316507, 317429 and 311745 under the original conditions.
Compare the same starts to the unmodified standard executable from
[335854](../../9iz/335854.log.txt) for the two-site RX1 change.
Require fresh trajectories to keep their original classification
between the two standard C++ executables. Report the two return
directions separately. Keep missing RX1 separate from computed
differences. Retain the original wide stateless, catalytic and
spatial controls. Replay saved NRAM4 segments with another layout.
