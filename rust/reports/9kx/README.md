# New rigid partners sharing a parent's catalytic state change

At `38b8db15`, a new rigid product can name an existing state change
with `coupledRxnLabel`. Each new product sets its own `kcat` and
ordinary off rate. Both endpoint orders and distinct conditions can
refer to the same change. The free reaction retains its position and
single observation counter. See [the protocol](protocol.md).

The [summary](summary.tsv) counts each physical input once per
declaration order. The complete and abbreviated tables agree byte
for byte. Each spelling covers 120 starts with five native and four
serial-file continuations each. The parent and the step-five cut use
the recorded random state. Incoming C++ starts pass 96/120 and
returns pass 192/240. The same 24 small-volume cases account for
every missing parent and both missing returns.

| Group | Cases | New D or E bond | D to P | E to P | Original parent | Both returns |
|---|---:|---:|---:|---:|---:|---:|
| Existing partner | 24 | 0 | 0 | 0 | 24 | 24 |
| Small volume | 24 | 21 | 9 | 12 | 0 | 0 |
| Large volume | 24 | 0 | 0 | 0 | 24 | 24 |
| Intermediate volume | 48 | 39 | 21 | 12 | 48 | 48 |

In the first group the old partner releases to P in all 24 cases.
In the last group six bonds form on the last step. Their later release
is outside the recorded interval. Both D and E have independently
triggered the shared switch in the sphere.

[346759 and 346764](bridge/receipts.tsv) stopped after 12 successful
rows at the narrow box (#327). [346775 and 346776](review/receipts.tsv)
keep the 24 nm box and 15 nm sphere, with the reference cell length
of 37.5804 nm (#214, #255). The [intermediate group](active/receipts.tsv)
uses the original executables at 42 nm and radius 24 nm.
[The tests](receipts.tsv) passed 22 rigid rate, 811 serial and 701
functional tests, with overlapping coverage. See [reproduction](../../TESTING.md#shared-catalysts-on-rigid-additions).
