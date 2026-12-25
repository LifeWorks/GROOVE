# Serial exchange with multiple transfer pairs

The [six-species control](../9lg/README.md) lists molecules in a
different order from the transfer declarations. Per-template flags
in TX1 serial output separate the side from eligibility. In this
example A and B have transfer indices 0 and 1, C and D have 2 and 3,
and the residents have −1. Each pair contributes two absolute reaction
IDs at its position in the input, with the forward entry first.

At `9118bd66` [346875](346875.log.txt) stopped at the lint gate
([#337](https://github.com/LifeWorks/GROOVE/issues/337)). `7acc5acb`
uses fixed field groups after checking the declared and actual record
counts. [346877](346877.log.txt) passed ten integration tests and
two component tests. A missing extension for multiple pairs, an
extra or absent direction, a wrong site or a count of two in place
of four all fail to import. Contacts that predate a transfer use the
moved template's own opposite type, which can differ from the other
partner in a heterodimer.

[346878](346878.log.txt) passed 822 serial tests and
[346879](346879.log.txt) passed 712 functional tests. Their coverage
overlaps. See [9li](../9li/README.md) for the unmodified serial
executable and the [test commands](../../TESTING.md#multiple-compartment-transfers).
