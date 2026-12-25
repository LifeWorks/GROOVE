# Order of newborns in a tagged rigid step

The [isolated change](directed/append.diff) at driver `96ed2d2` reserves
the retired slots for the end-of-step ID remap. New bodies are appended
during that step. The three builds used `57a03f8`, identical source
changes and the same standard and diagnostic flags as [9jv](../9jv/README.md).

| Source and sink | PBS | Standard before → after | Diagnostic before → after |
| --- | --- | ---: | ---: |
| Distinct | [337956](337956.log.txt) | 40 → 48 of 96 | 76 → 96 of 96 |
| Same with partners | [337965](337965.log.txt) | 50 → 72 of 96 | 51 → 96 of 96 |
| Single template | [337973](337973.log.txt) | 48 → 48 of 144 | 144 → 144 of 144 |

The [individual comparisons](summary.tsv) include 75 newly matching
returns and no losses over 672 cuts. Each standard and diagnostic
pair uses the same underlying Rust cases. The independent [338420](check/338420.log.txt)
two-site stateless control reproduced all [40 rows](check/stateless_turnover.tsv)
from 9jh.

[338301](338301.log.txt) used `c345ffe` for the 4,032 frame decisions.
The [step-zero tagged comparison](order.tsv) improves from 15 to 24
of 48 for standard and from 29 to 48 of 48 for diagnostic. All 19
diagnostic differences followed a retirement with same-step births.
All 2,112 tagged structures match their own restart, covering 184,854
centers and sites. The same starts without RX1 retain their original
results. The separate #105 and #106 diagnostic does not correct the
stock program's state treatment.

Check with `python3 -B rust/reports/9jw/check.py | diff -u rust/reports/9jw/summary.tsv -`.
Retain the original [#164](../9ee/README.md) comparison for untagged
fresh starts and [#303](../9jv/README.md) for output order.
