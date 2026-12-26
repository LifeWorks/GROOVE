# Immediate resident-only additions and edits

[367161](receipts.tsv) passed [31/31 rigid rate tests](367161.log.txt)
on [c449ea9c](queue.tsv). The [declaration router](../../src/input.rs)
distinguishes a new free transition on an existing rigid type from a
replacement rate on the same expression. [Restoration](../../src/checkpoint.rs)
initializes new labels once before the same-template return.

The two focused tests start with an unbound pair and a labeled
forward transition respectively. The first introduces a guarded free
switch without adding a template or a binding. The cut does not change
the saved generator. The inactive continuation stays in U. On activation
both x sites change to P, and the counter increases from zero to two.
The direct and staged snapshots agree. The second test keeps the negative
rate, duplicate, label replacement and incompatible-field guards. A new
reverse expression creates an independent channel. Retuning it returns
both y sites to U without changing the recorded forward count of two.

Each continuation compares native and serial origins including
observables, XYZ, counts, paired generators and exact immediate native
reloads. [367117](../9xh/README.md) preserves both failures. The separate
distributed evidence is tracked in W03.
