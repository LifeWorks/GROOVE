# Flat additions with archived C++ histories

[9fp](../9fp/README.md) obtained the moderate-rate controls and retained
the missing parts of the original-rate exercise. This stage checks the
current Rust executable directly on each stored input. The receiver
uses the original split timestamp, including the first matching count row
([#233](https://github.com/LifeWorks/GROOVE/issues/233), 318516).
The [replay](replay.tsv) ran on `b6cc89878de0af253af332a2c93d6ada6566725a`
in 318517. Job 318525 checked the archive.

| Input rates | Native staged and split | RX1 readback | Independent imports | Archived serial returns |
|---|---:|---:|---:|---:|
| Original | 16/16 | 16/16 | 8/16 available, all match | None available |
| Moderate | 16/16 | 16/16 | 16/16 | 16/16 |

All four fixed-step snapshots and the final native snapshot agree with
the previous digests for each case. The moderate leg checks 59 files per
case before using the reference. The freshly exported serial checkpoint
and RNG file have to match the old return inputs byte for byte. Counts
match from step 3 through 10, final positions and every subsequent
generator record agree. No new reference integration is needed for this
comparison. The high-rate return is still missing under
[#222](https://github.com/LifeWorks/GROOVE/issues/222).

## Independent integral check

[318490](../../pbs/plane_sample.pbs) evaluated only radii requested by
the interpolation routine. It reproduced 25 moderate-rate files and all
[100 observed values](moderate.tsv). At the original rate the first four
[requested results](high.tsv) took about 158, 176, 295 and 101 seconds
respectively. The process reached the 840-second limit on the next
request. Its exit 124 is retained.

On `9554c21cc267f9b54f50810b28b44dc664914b08`, job 318531 compared
these four values at k = 250,000 with the Rust planar solver. The maximum
absolute difference was 1.293e−8 or less. It also used four completed
rows from 318478 at k = 2,500,000. Rows 0, 5, 40 and 80 together gave a
maximum absolute difference of 7.608e−8 or less. The same 1.1e−5
tolerance as the original serial integral tests applies. These isolated
samples leave the full-rate trajectory decision open.

See the [commands](../../TESTING.md#replaying-archived-planar-histories)
and the [offline and PBS checks](check.py).
