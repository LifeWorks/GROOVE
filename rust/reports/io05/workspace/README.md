# Editing and inspecting an existing workspace

[Scheduler receipts](receipts.tsv) · [Rust integration tests](../../../tests/workflow.rs) · [Installed Python integration test](../../../python/tests/pymodel.py)

[378356](378356.log.txt) at `17d6a475` passed all four workspace tests,
three command checks, format and Clippy. This covers both directions
of the [#655 geometry change](../geometry-ref/README.md), updated radii,
the solver's independent readback and exact file contents after a
round trip. A second deck has two different reactions with a `rate`
field. Only the selected one changes. Comments, original CRLF, sites,
the remaining fields and the original file after invalid edits are checked.

[378357](378357.log.txt) built and installed `0e4c9adb`. Its first direct
reference comparison exposed [#657](https://github.com/LifeWorks/GROOVE/issues/657)
in the [upstream template reader](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/nerdss_simulation/simulation.py#L803-L824).
The original code drops commas before splitting, concatenating the
[compact components](../../../tests/fixtures/sites/replay/A.mol).
[378359](378359.log.txt) at `05b329a9` verified source identity with
that installation. The test requires the original exception and then
compares all six numeric components against the actual file, including
three zeroes for Dr. A [second existing template](../../../tests/fixtures/rigid/A.mol)
with spaced vectors matches the upstream dictionary directly. The same
test checks parameter and reaction keys, comments and text views,
parameter and species edits, copy output, invalid changes, extra states
and both directions of the boundary replacement through `groove.Simulation`.

For a clean replay use [io05.pbs](../../../pbs/io05.pbs) with `STAGE=model`
or `STAGE=pymodel`. New file destinations are exclusive. Every committed
edit passes the matching template or complete input check. Structural
inventory is available without resolving other files. The project API
exposes all source locations, while the older template dictionary ends
at the COM block. Geometry edits keep the model physics as explicitly
requested by the caller. Neither upstream package was modified.
