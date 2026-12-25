# Single-label baseline after the two origin formats

[354897](354897.log.txt) and [354906](354906.log.txt) at `b51bae39`
used the `085d3dc0` observer. In the first separate-label case,
all six paths in the [box](box.partial.tsv) and [sphere](sphere.partial.tsv)
succeeded, including native, text and hybrid continuation. This
addresses [#417](https://github.com/LifeWorks/GROOVE/issues/417).

In the first shared-label case, the observer still expected a
multi-label schedule. A single label includes a literal zero at
time zero in both the [box serial series](box.serial.dat) and the
[sphere serial series](sphere.serial.dat), as in original C++ 351811.
Both the [box owner](box.owner.dat) and the [sphere owner](sphere.owner.dat)
instead show the internal value 1. Keep the exits 1 for
[#418](https://github.com/LifeWorks/GROOVE/issues/418).
The rigid rank writer already handles this case.
The [next comparison](../9sm/protocol.md) tests both schedules.
