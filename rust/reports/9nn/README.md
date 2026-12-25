# State-dependent binding to a membrane point

[348020](348020.log.txt) and [348022](check/348022.log.txt) preserve
the compile failures under #374 and #375. On `2fa07d7e`
[348023](review/348023.log.txt) passed 33 plane tests, including
the new inactive product, both declaration orders and independent
reverse-rate edits. [348024 and 348025](ci/receipts.tsv) passed
868 serial and 756 functional tests. The suites overlap.

The active state of the point now selects the binding product. Several
products can use the same adapter site with distinct source states.
The conversion-angle path remains limited to a catalyst. Duplicated
states or changing the adapter site fail to compile as input models.
The [first physical control](../9np/README.md) exposed an original
orientation difference. Keep that limitation with the feature.
