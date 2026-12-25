# Compartment cases agree after the visitor-first retry

[342915](wall.tsv) at `7489dc4a` agrees on all 192 count and RNG
histories. All three step-3 paths reproduce their parent by the
registered criteria. 189 fresh XYZ histories agree exactly. Preserve
the three last-place differences at steps 3, 8 and 6.
[342926](groups.tsv) repeats the 96 centered controls.
[342982](review/trace.tsv) verifies that both engines now retry
4→3 for seeds 17 and 832.

[342933](342933.log.txt) and [342937](342937.log.txt) exit 101 on
the default sphere rejection. See
[#315](https://github.com/LifeWorks/GROOVE/issues/315) and the
[scope correction](../9ko/protocol.md). The new compartment assertion
for [#313](https://github.com/LifeWorks/GROOVE/issues/313) passes
in 342937.
