# Seven changed carrier placements in the prefix regression

The [before](before.tsv) and [after](after.tsv) runs 347927 and 347929
straddle `54410234`. They reproduce the entire 347220 and 347833
tables of the previous and present rounds. Each has 32 starts.
[347958](audit/receipts.tsv) checked all six [archived tables](audit/changes.zip)
including the two stock returns 347216 and 347830. In each pair the
same seven starts and eight snapshot digests changed. All original
verdicts and count tables remain unchanged. This explains
[#367](https://github.com/LifeWorks/GROOVE/issues/367) through the
[occupied carrier correction](../9mb/README.md).

The [98 paired checkpoints](audit/changes.tsv) keep the same parent,
first four edits, waiting, released and reopened states. The three
affected spherical starts first differ at the first addition, p5.
Their original A particle is unchanged at p5 through p7. The later
placement affects four box starts and sphere seed 832. In all eight
changed final states the old carrier differs from the parent while
the corrected carrier equals it. All eight final XYZ files and five
generator files differ. The [check](check.py) verifies all 98 restored
carriers. Keep the changed comparisons in 9mg. Use the [corrected
stock table](audit/stock.tsv) and [reference](after.tsv) in the next
common regression.
