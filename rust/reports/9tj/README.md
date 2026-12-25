# Point worker artifacts after the PB1 change

PBS 358100 read all 4,686 files in the [9th archive](../9th/proof.zip).
The four tables contain 3,168 rows from 9ig and the same number from 9ra.
The output names, numbers of files, execution settings and counters match.

Of 136 changed rows, 62 serial splits and 62 local cuts have two changed
files each. Both copies are byte identical to their original text with
the addition of PB1 derived from the native bond sequence. The 6 serial
imports and 6 hybrid returns change only `restart.rsdat`. Each has the
order of the native continuation. Both file headers agree with their
original bodies and all bytes except the order and its checksum agree.
The full comparison retains every other file, including the GSL stream.

Use [edits.tsv](edits.tsv) for the per-directory evidence and the
[queue](queue.tsv) to repeat this Git-only PBS check. Use the four
verified worker tables for the next regression. Keep the initial
[9th diagnostic](../9th/README.md) and the 9ra strict comparison (#429).
