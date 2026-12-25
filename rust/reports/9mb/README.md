# Implicit surface batches and the occupied carrier

A restart can add several two-site templates in one molecules block.
They retain declaration order. Their upper tips may bind to each
other or to existing rods. Each template requires its own downward
attachment and a soluble partner. The entire batch shares one
placement step. The original single-template fingerprint is unchanged.

## Why the first placement changed

Under [#348](https://github.com/LifeWorks/GROOVE/issues/348),
[347379](347379.log.txt) passed 35/36. With the serial neighbor search
the fresh coordinate generator reconsidered a saved spherical carrier
when an occupied A was supplied at restart. [347383](detail/347383.log.txt)
identified MT cursor 210 versus 217 at step ten. [347384](carrier/347384.log.txt)
showed a displaced carrier even on the first addition of B alone.
The correction in `5441023428e7bd88e8bb483e5332a86516f4c889` keeps
the parent carrier and separates the new rods from existing sites.

[347385, 347387 and 347388](review/receipts.tsv) passed 37 focused,
844 serial and 733 release checks, with overlap. [347389](review/surface_sequence.tsv)
verified 288 native continuations including delayed insertions. All
[24 fresh comparisons](review/surface_fresh.tsv) are unchanged.
[347390](review/surface_exchange.tsv) verified 216 imports, 72 returns
and 24 current-reader self-reloads. Both historical spherical reloads
still first differ at step four in all twelve cases under #9.

## Comparison with round six

[347402](replay/347402.log.txt) compared all three tables against
347080 and 347082 from [9lf](../9lf/README.md). Only the direct and
late digests of the occupied sphere at seed 832 changed in three rows.
The [archive](replay/changes.zip) includes both sets of tables and the
36 snapshots. [All 30 cuts](replay/changes.tsv) have their full digest,
carrier equality with the original parent and cursor.

After the first addition the ordinary cell search now has cursor 65
instead of 68. The first three saved prefixes have exactly the two
original carrier positions and unchanged A coordinates. In restored
placement mode both step-ten results differ only by the carrier and
the corresponding checksum. The diagnostic propagates the carrier
after placement. The direct state has an extra saved rod center in v42.
[347399](audit/347399.log.txt) stopped at that layout under
[#351](https://github.com/LifeWorks/GROOVE/issues/351). Its
[partial table](audit/partial.tsv) remains available. The corrected
audit compares both v41 and v42. See the [commands](../../TESTING.md#implicit-surface-batches).
