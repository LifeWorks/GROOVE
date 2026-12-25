# Independent conversions on a shared planar state

The [explicit network compiler](../../src/site_rules/explicit.rs) now
accepts several soluble catalysts after the plane, adapter and six-site
partner. Each catalyst has two opposed sites. One site converts a free
point from its first to second state. The other can bind the adapter.
Catalysts may use distinct labels, share a label or omit it.
The conversion cannot make a bond. The prior four-template format
derives its conversion count from the final state of the plane points.

When more than one catalyst contributes, a label can no longer be
inferred from the final state alone. For labeled conversions the v44
envelope saves cumulative counts in label order with rigid layout
19 or 49. If all conversions are labeled, the sum must equal the
converted population. With silent rules the sum can be smaller.
For a label also used by a binding rule, the serial reader separates
the current bond count before restoring the cumulative contribution.

The [first pass](receipts.tsv) at `4b79270d` passed seven focused checks
in 347092. Jobs 347097 and 347098 failed the same four-template
diagnostic check. [#340](https://github.com/LifeWorks/GROOVE/issues/340)
restores the original message for that case and reports the template
name when a larger model omits one catalyst bond. [347111, 347113
and 347115](ci/receipts.tsv) at `d77cebfe` passed 8 focused, 830 serial
and 719 functional tests with overlap. See [9lo](../9lo/README.md)
for the C++ import comparison that exposed #341.
