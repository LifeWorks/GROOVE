# Workflow entry points and a headless figure

[Commands](../../../../docs/examples/workflow.sh) · [Driver](../../../pbs/io05_cli.sh) · [PBS receipts](receipts.tsv)
· [Source](https://github.com/LifeWorks/GROOVE/commit/8f6b59234bef264c6300aa7078baba0909f6d6f5)

[378367](378367.log.txt) exposed [#659](https://github.com/LifeWorks/GROOVE/issues/659)
at `ad579359`. The new help test expected a literal space after a subcommand
even if no argument followed. The revised test checks the complete first two
tokens of a syntax line. It retains every command and all historical assertions.

[378370](378370.log.txt) passed the three existing command tests, twelve
workflow tests and both shell runs on n048. Rust formatting and Clippy
with warnings denied passed. The temporary archives still use the engine
manifest version 0.4.1. This is development evidence.

| Check | Evidence |
|---|---|
| Legacy flags and native restart | A direct run, `nerdss-rs`, the first batch index and the native continuation produced identical checkpoints. Joined counts equalled the direct file byte for byte. |
| Independent runs | [Launch](started.json), [status](status.json), [summary](ensemble.json). At 0.3 µs the independent samples 2 and 3 give mean 2.5, sample deviation √0.5 and standard error 0.5. |
| Plot | Each of the five [CSV](counts.csv) observations in [the SVG](counts.svg) retains both coordinates. An independent XML reader checked the title, axis bound, a linear vertical transform and pipe output. Separate fixtures verify explicit gaps, selected columns, escaping and invalid data. |
| Bash and Fish | Matched checkpoints, SVG files, [sizes](sizes.csv), [transitions](transitions.csv), [lifetimes](lifetimes.csv) and ensemble JSON exactly. |

![Five samples of A(c) from the replay fixture](counts.svg)

Originals stay under `target/pbs/{378367,378370}.bcm11`, including the
separate `bash` and `fish` working directories for 378370. Paths to the
checkout in portable records use `<checkout>`.
