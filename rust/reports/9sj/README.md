# Matching fresh frames before the serial-origin check

[354761](354761.log.txt) and [354763](354763.log.txt) at `b51bae39`
with observer `bcc455dc` matched the [box](box.partial.tsv) and
[sphere](sphere.partial.tsv) fresh trajectories, counts, multi-label
observations and matrices with one and four owners for the first case.
Both finite probes stopped at the first native origin. The parent
requested serial neighbor enumeration, which changes the model ID.
Keep both mismatches under [#417](https://github.com/LifeWorks/GROOVE/issues/417).
The [next run](../9sk/README.md) uses the same mode on both sides.
