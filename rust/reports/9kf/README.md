# Adding turnover to a fixed assembly

At `7e9a2ced`, [341112](341112.log.txt) failed one of 16 rigid
tests. A survivor from the contact evaluation before an A–B join
could not be restored once the new model allowed births and losses.
The model was still soluble. The check for a previous join was
restricted to fixed populations. [#309](https://github.com/LifeWorks/GROOVE/issues/309)
tracks the original failure.

At `3822f901672272ba80b310f2129b07de9c40e0df` the previous mobility
and conditional rate can also be recovered after the change of model.
The first list of eligible monomers contains only unbound members of
the recognized removal types. Subsequent rate changes preserve its
order. Restrict new source and loss rules to soluble rigid templates
without transition tables and retain one source and one loss per type.

The [test](../../tests/rigid_rates.rs) uses both a free and a bound
parent in a box and a sphere. It applies an A–C rate edit, adds D,
edits A–D, then adds E with two sources and three losses, followed by
a C–B edit. All four cases have the initial three IDs followed by six new
IDs after placement. At the next step free B, C and unmodified E disappear.
Bound B survives. Both sources produce stateful children. Each of
six prefixes per case recovers the direct native state. Its RX1 return
matches counts, labels, trajectory, final coordinates and generator
state. A sixth file stops both sources after step 4. The same IDs
persist through step 9 after both native and RX1 restarts.

[341200](341200.log.txt) passed all 16 cases, including duplicate
declaration and transition table controls. The [other suites](summary.tsv)
cover 801 serial, 691 functional and 12 rigid region tests. The groups
overlap. Run the following from the repository root.

```sh
python3 -B rust/reports/9kf/check.py | diff -u rust/reports/9kf/summary.tsv -
```

See the [protocol](protocol.md), [queue](queue.tsv), [receipts](receipts.tsv)
and [distributed continuation plan](../9kg/protocol.md).
