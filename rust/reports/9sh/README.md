# Complete plane split comparison after adding PB1

[9ra](../9ra/protocol.md) retained 353833, the original
[#415](https://github.com/LifeWorks/GROOVE/issues/415) exit. The
[separate replay](protocol.md) used the same solver `fb8cc61c` with
the revised observer `6a85ba37`. [354150](354150.log.txt) produced the
same [32 control rows](plane_replay.tsv) as 351076. [354143](354143.log.txt)
ran all 32 parent and return cases, including the unmodified Rust
export read by the reference program. The 16 matched-rate returns
passed. All 16 original-rate returns still lack a required reference
radius and exit 75. Keep [#222](https://github.com/LifeWorks/GROOVE/issues/222)
open. The original log undercounts the headerless grid by one
([#432](https://github.com/LifeWorks/GROOVE/issues/432)).
All 708 [reference rows](rows.tsv) and 2,036 [lookup requests](requests.tsv)
match [9jo](../9jo/README.md) byte for byte.

[354632](354632.log.txt) archived and replayed the [96 files](splits.zip).
For all 32 [parent rows](parents.tsv), the only differences were the
eight restart digests for the two orders of four release inputs.
Matched-rate seed 7 and original-rate seeds 2, 7 and 123 have their
binding pools interleaved. The exact new bytes are determined by the
native endpoint IDs and their order. The other 24 serial files and
all generator digests are unchanged.

```bash
python3 -B rust/reports/9sh/check.py
```
