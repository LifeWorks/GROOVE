# Original selection and the pre-fix Rust rejection

[366749](receipts.tsv) runs [f621c8d5, driver 634f21f4](queue.tsv).
The [three cases](selection.tsv) reuse the four-site 9eh trimer model,
seed 17 and the original binary 316507. The first declares a zero
default and a faster x and y guard. The second gives two matching
single-site guards with the faster one first. The third leaves
only the zero default eligible. In order, the stock bond counts
are 01010101010, 01010101010 and 00000000000. Rust rejects each
before simulation. Exit zero means this baseline reproduced the three
rejections. [#460](https://github.com/LifeWorks/GROOVE/issues/460)
is verified separately in [9xb](../9xb/README.md).
