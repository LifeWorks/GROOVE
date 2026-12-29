# Documenting the shared transition reader

[Original diagnostic](52483230937.txt) · [CI 52483230937](https://github.com/LifeWorks/GROOVE/actions/runs/52483230937) · [#671](https://github.com/LifeWorks/GROOVE/issues/671)

Making the parser available to the library exposed the matrix indexing
example to rustdoc. Formatting `[destination][source]` as code preserves
the orientation and lets the documentation build resolve links correctly.
[PBS 378396](378396.log.txt) at 5d455228 ran
`RUSTDOCFLAGS="-D warnings" cargo doc --locked --offline --no-deps`
and generated the library and binary documentation. See the [receipt](receipts.tsv).
The `rustdoc` stage in [io05.pbs](../../../pbs/io05.pbs) repeats this step.
