# Transmission during binding competition

PBS 316577 at `a0d0a57` uses six seven-site bodies. A destination
monomer has two partners at 1.05 or 2 nm from one site. On the other
side a monomer starts one nm from the interface. Two further bodies
stay remote. The seed-specific orientations come from an isolated run.

Fifteen of 32 trajectories have a transfer. In eight inward and six
outward trajectories the transfer and the first destination bond occur
in the same iteration. The crossing molecule is separate from the three
competitors. [9bq](../9bq/README.md) covers subsequent binding by the
transferred molecule.

All 32 native splits, step counts and RNG streams agree. Thirty fresh
trajectories agree at printed precision. Two differ by at most 0.000001 nm.
All 64 serial continuations meet that tolerance. The raw comparison flags
include one unequal final coordinate on return to C++. The 316578
and 316579 tables match [9bq](../9bq/README.md) and [9bv](../9bv/README.md)
exactly, including the three previously reported #87 wall discrepancies.
