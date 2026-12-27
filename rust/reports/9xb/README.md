# Selecting rates for one rigid product

[366783](receipts.tsv) uses the identical [9xa driver](../9xa/README.md)
with [ce718109](queue.tsv). All [three selections](selection.tsv)
agree with stock on label order, 33 count rows and 33 XYZ frames,
30 generator states and all nine continuation checks. Each case
includes a native split, original import and C++ return from a Rust
export. A [distinct ancillary list](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/classes/class_bngl_parser_functions.cpp#L734)
adds a rate to one product. [The serial forward selector](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/find_which_reaction.cpp#L103)
uses the most required ancillary sites and takes the first tie. A
symmetric product tries reversed participants only after no direct match.
[The live and pre-join selectors](../../src/site_rules.rs) now share that
ordering. Rate rows retain their original order in the serial table.
The [single reverse pool](../9eh/README.md) criterion in #170 remains.

[366786](366786.log.txt) exits 101 on the additional rate-edit assertion.
Keep its [output](case.txt). [9xc](../9xc/README.md) records every differing
field, and [9xd](../9xd/README.md) verifies the coordinate conversion.
