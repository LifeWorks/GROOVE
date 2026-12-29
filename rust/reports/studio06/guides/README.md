# Installation links and archive checks

[PBS 378584](378584.log.txt) · [Receipt](receipts.tsv) · [Inputs](jobs.tsv) · [Preflight](../../../pbs/studio_guides.pbs) · [Check](../../../tools/package_guides.py) · [#678](https://github.com/LifeWorks/GROOVE/issues/678)

The driver independently verified and unpacked the preserved GROOVE
0.5.0 serial archive from PBS 378445. Its enclosed README sent users to
0.4.1. The new check rejected that archive and four synthetic controls
covering floating links, old wheel versions, fixed build IDs and stale
install directories. No reference file was modified. Both assembly and
readback accepted the 0.6.0 guides. Retain the issue until actual final
serial, MPI and source archives also pass.
