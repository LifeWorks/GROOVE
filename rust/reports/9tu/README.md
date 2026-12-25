# Original dimer histories across encounter classes

PBS 359399, 359401, 359402 and 359405 used the original 317103 serial
executable with the [pinned inputs and order](protocol.md) in 313ed74d.
All 16 controls reached step ten and produced all five reports. Each
group directory (`bm`, `bp`, `mp`, `bmp`) keeps a compressed stock archive,
its 132 SHA-256 records in `archive.tsv` and four `status.tsv` rows.
There are 528 indexed files including all 160 restart and generator pairs.
Use [queue.tsv](queue.tsv) for the exact original launches. Results and
control inputs are pinned through cb895366. No instrumented executable
was required. [9tv](../9tv/README.md) consumes these archives directly.
