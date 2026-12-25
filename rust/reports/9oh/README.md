# Same-side partners at a distributed zero-duration restart

[348222](348222.log.txt) runs the [9og protocol](../9og/protocol.md)
on `f80e0e5e`. [#385](https://github.com/LifeWorks/GROOVE/issues/385)
is corrected in the Rust merger. [348224](ci/348224.log.txt) and
[348226](ci/348226.log.txt) pass 873 and 761 tests with overlapping
coverage. These include matching headers at zero, selecting a column,
disagreeing ranks and joining the first sampled segment.

Six starts give 72 measured segments, 192 frames including repeated
boundaries, plus two calibration steps per start. The one-rank path
matches the distributed path on all four pairs of segments per start.
[check.py](check.py) compares eight outputs for each pair, giving 192
matching [digests](batches.tsv). The [96 individual records](positions.tsv)
preserve both ends of each contact before and after binding.

All six CT and six DJ bonds formed at one, survived the hybrid
continuation and dissociated by four. With seed seven and the
residents added first, D (ID 4) started on rank two and J (ID 6)
on rank zero. Both belonged to complex four on rank two after
association. [The counted events](summary.tsv) also include 14
transfers after opening the two original passages. The third
passage remained paused in the three starts that included it.
