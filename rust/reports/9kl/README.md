# Reflect the merged body after testing both partners

[342710](wall.tsv) used `7b05a1d6`. 184 of 192 fresh paths agree in
all printed coordinates, counts and generator states. Two others have
a maximum absolute difference of 0.000001 nm and identical counts
and generator states. Preserve their exact failures. The remaining
six involve seeds 17 and 832. There are 192 successful native splits,
186 matching imports and 192 matching returns. [342717](groups.tsv)
reproduces the 96 centered paths.

[342721](342721.log.txt) and [342725](342725.log.txt) exit 101 on
the new seed 17 regression for [#313](https://github.com/LifeWorks/GROOVE/issues/313).
The predicted cd2–cd3 bond differs from the reference cd2–cd2 bond.
Trace both engines on [twelve held histories](../9km/protocol.md).
Keep the intermediate solver and its failures for comparison.
