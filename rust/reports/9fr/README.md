# Compartment transfer without binding and in different reaction orders

`38934f907b695309af145d036b7cacf06eb98d53` accepts one reversible
transfer anywhere in the list of reactions, including by itself.
For a missing overlapSepLimit it uses the C++ default of 0.1 nm.
The fixture uses matching templates with seven sites. Tests 318088–318089
passed 707 and 610 checks with overlap. 318090 and 318093–318095
reproduced the exterior, crossing, competing and concurrent tables
from [9ef](../9ef/README.md), including the three #87 differences.

## Absolute IDs

The C++ file places transmission records at the end of the reaction
block. Their absolute IDs depend on the declaration order. In 318084
and 318085 the first ordinary reaction had ID 0 in C++ and 2 in Rust.
All 64 C++ imports failed at record 2. 318082–318083 and 318086–318087
passed the original and transfer-only controls. [#217](https://github.com/LifeWorks/GROOVE/issues/217)
is corrected in `429a0cd34a1214e6ec4f5b2b388a8b67aa73dc16`.

| Transfer position | IDs | Stock C++ | C++ with #167 diagnostic |
| --- | --- | --- | --- |
| After seven site rules | 14, 15 | 318098 | 318099 |
| After two site rules | 4, 5 | 318100 | 318101 |
| Before all site rules | 0, 1 | 318102 | 318103 |
| No site products | 0, 1 | 318104 | 318105 |
| After seven site rules and one switch | 15, 16 | — | 318106 |

The [ID table](positions.tsv) includes the initial failures.
Each corrected run checked 32 traces, eight entries and two exits.
Of 288 traces, 128 use the original C++ binary. For the other 160 the
destination has a follow-up switch requiring [#167](https://github.com/LifeWorks/GROOVE/issues/167).
That diagnostic keeps explicit default labels in the reference copy.
The original C++ behavior remains documented in 9ef.

318107 and 318109 repeated 707 and 610 checks. 318111 at
`e0df520be7394541b771e316d24034ecfc4854d7` read both writers'
step 3 IDs, poses, states and 864 continuations. See the
[commands](../../TESTING.md#compartment-transfer-position).
