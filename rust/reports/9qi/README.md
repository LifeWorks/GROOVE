# Competing pathways on three layouts

[349178](receipts.tsv) at `1c8e468d` passed all
[17 prespecified intervals](intervals.tsv). Every layout produced
the [same 16,384 paired rows](metrics.tsv.gz). The four-rank run
changed grids at step five, and the two-rank run used two Rayon
workers per rank. Each seed counts once. [9qj](../9qj/README.md)
checks the serial reference directly against stock on the
predeclared 128-seed prefix.

| Event by step ten | Serial | Regional |
|---|---:|---:|
| Left U | 67.16% | 67.39% |
| Visited P | 43.23% | 43.00% |
| Direct arrival in Q | 23.93% | 24.39% |
| Arrival in Q through P | 5.15% | 5.39% |

The direct and indirect arrivals are disjoint. A visit to P includes
both a subsequent arrival in Q and a trajectory ending at P. Each
row stores the seed followed by six fields per method, serial first.
The first field contains ten four-bit values of 1 for U, 2 for P or
3 for Q, earliest step first in the least significant bits. The other
five are the squared displacements of pip2, ap2, clat, syn and alt
as binary64 bit patterns in decimal. See [protocol](protocol.md)
and [input digests](inputs.sha256). This family is independent of
the retained #208 decision.

On a PBS worker, replay the archived intervals with

```bash
python3 -B rust/reports/9qi/compare.py rust/reports/9qi/metrics.tsv.gz | diff -u rust/reports/9qi/intervals.tsv -
```
