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

For the 16 combined cases, repeat the 335854 comparison and add a
step-zero RX1 start on the same binary (#164). Compare each frame as
a sequence of whole bodies, as an unordered set, and by the declared
row count (#7). Retain the first permutation separately from the first
physical change. Check each tagged RNG stream and all issued and live IDs.
