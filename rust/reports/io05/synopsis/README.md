# Preserve help across the two serial entry points

[Issue #670](https://github.com/LifeWorks/GROOVE/issues/670) · [Receipt](receipts.tsv)

The first three lines of help have historically been actionable commands
beginning with `groove `. The new workflow heading displaced the synopsis.
[CI run 52481037124](https://github.com/LifeWorks/GROOVE/actions/runs/52481037124)
at c56e92ab reports the [original assertion](52481037124.txt).
This differs from #659, an assertion about individual subcommands.

[60839e9a](https://github.com/LifeWorks/GROOVE/commit/60839e9a5afa2cc214221aaff4d68453112335ba)
inserts the index between the shared synopsis and the solver flag details.
[PBS 378393](378393.log.txt) passed 3 command UX checks, 12 workflow checks
and the original serial help assertion unchanged. It now checks `help`,
`-h` and `--help` byte for byte. Use the `help` stage of
[io05.pbs](../../../pbs/io05.pbs) for this targeted check.
