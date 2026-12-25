# Two encounters on consecutive steps

[347566 and 347568](receipts.tsv) use solver `ef7446d9` and driver
`6cf939b3`. All 72 cases reach the intermediate state on step one.
48 reach the second product by step ten. The [table](summary.tsv) and
[offline check](check.py) cover all 720 steps, 288 native and 288 serial
cuts, 144 returns and imports from steps one and two.

The return checks pass. 96 of 144 imports agree byte for byte. The 24
short-gap starts at seeds 17 and 832 give a trajectory difference for
both cuts. [#359](https://github.com/LifeWorks/GROOVE/issues/359)
tracks these original outcomes. Retain the [reference protocol](protocol.md)
and [separate measurement](../9mp/protocol.md).
