# Add contacts and free transitions on previously declared point types

Solver `2cd6812b` admits a new contact on a fixed population when
the reaction batch supplies geometry. It can declare a free change
on a resident site in the same batch or while introducing a new
template. Compilation rejects a second change from the same state.
Keep rate replacements in a separate file. The existing counters
survive. A new transition returning to the first state gets the
template copy baseline when it declares the label first.

A contact without a bond adds no species. The serial reader also
checks the forward declaration count for same-size prefixes. This
count stays fixed when a rate edit disables or restores an implicit
reverse channel. See the [multiple writer and counter tests](../../tests/gui_pairs.rs),
[launches](queue.tsv) and [receipts](receipts.tsv).

[363645](363645.log.txt) passed 958 tests and [363647](363647.log.txt)
passed 837. Continue with [owner comparisons](../9vq/README.md)
and [original returns](../9vr/README.md).
