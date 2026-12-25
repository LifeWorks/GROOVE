# Checking the serial comparison mode explicitly

[348018](348018.log.txt) used `9540c5d1`. The original
[9nj control](../9nj/README.md) and this experiment share their
16,384 regional observations. All three layouts reproduced them byte
for byte. Only the serial solver selected `--serial-neighbors`.
Every one of the first 128 paths now agrees with the corresponding
[original run](../9nk/README.md), including seed 58082.

All [14 comparisons](intervals.tsv) passed under the same limits.
Do not count the shared sample as two independent replications.
The serial probability of reaching P within ten steps changed from
0.48425 to 0.48474. Of the [82 selected rows](modes.tsv), 65 have
different conversion paths, and 17 contain the rare last transition
in at least one mode. See the [209 directed controls](../9nm/README.md)
and [motion diagnostic](../9no/README.md) for #373.

[metrics.tsv.gz](metrics.tsv.gz) uses the same format as 9nj. Each
row contains one seed, then the path and four squared displacement
values per method. The first four displacements changed in 8,081,
470, 470 and 6,194 serial rows respectively when compared as f64 bits.
