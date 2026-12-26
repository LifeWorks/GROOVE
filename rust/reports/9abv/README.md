# Shared-label witness after one-way encounter recovery

The [original assertion](../9va/attempts/374427.log.txt) compared the entire
row to an earlier solver. Both interrupted tables ([281 exchanges](failed-exchange.tsv)
and [281 subtotals](failed-free.tsv)) are exact prefixes of the replacement.
The first historical difference is `box-oneway-1` at step 1.
In these rows `live` counts PC1 history channels. PS1 records a separate
signed free subtotal.

[374456](374456.log.txt) used [the archived C++ text and random states](../9rw/archive.tsv).
The A-to-B encounter in the input has survival 0.4998168157608993 at a distance of 2.
When B is in P, the model can return it to U. Discarding that surviving contact
would lose information. The [probe](check.py) checks the encounter, model, state and random
bytes separately from the observer. It exports the same cut with the parent
`2061b2aa`, [#448](https://github.com/LifeWorks/GROOVE/issues/448) fix `5137d8e6`
and the candidate `7a1c86ea`. The two later solvers add channel 0 in all five
P cases. Their other channels and all three U controls match the parent.
See the [channel list](channels.tsv).

[374423](shared.tsv) and [374458](supplemented.tsv) agree across **all 400**
unambiguous records, including the final native digests. The 240 ambiguous
entries still require PS1 by default. With the independent [free totals](free.tsv),
392 earlier successes and 231 additional successes satisfy the cut, native and
second text return checks. The 17 [overlap refusals](../9rs/refused.tsv) remain.
Both historical [default](../9ry/exchange.tsv) and [supplemented](../9sr/exchange.tsv)
comparisons differ only on the five PC1 counts. Each count increases by exactly
one. The entire subtotal table is unchanged. Direct comparison against future C++
frames is a separate question, with the original [breakdown](../9sr/README.md) retained.

[374459](374459.log.txt) checked the review rules and rejected an unrelated
slot, script, driver or missing observer digest. The [correction](../9va/driver_corrections.tsv)
changes only the observer for this slot. See [#570](https://github.com/LifeWorks/GROOVE/issues/570),
the [candidate receipts](../9va/receipts.tsv) and the [failed attempts](../9va/attempts/receipts.tsv).

```sh
python3 -B rust/reports/9abv/compare.py
```
