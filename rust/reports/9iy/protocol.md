# I04 and R07 catalytic release during whole-body turnover

Use the two soluble trimer centers in a box of side 321.47 nm and a
sphere of radius 160 nm. Each site has states U and P. Include 2, 4
and 7 sites. Start two bodies in U. Test a catalytic change of either
the c or q endpoint on a c–q release. Only a free molecule with P on
that endpoint and U elsewhere is eligible for removal. Births are all
U. Test source only, sink only and both. Include seed 123 with distinct
labels and seed 17 with a shared label, and two rate schedules.
Use the original ten updates, including cuts at steps 2 and 3.

Require every Rust restart and Rust reimport of an RX1 export to
recover the particle IDs, species, signed counters, printed final
coordinates and remaining random stream. Validate the site counts
against the population at each sample. At the last sample, count
switches as P survivors plus retired members. In the shared counter
the losses cancel their previous switches.

Keep C++ comparisons separate. Run the 316507 box reference and
the 317429 diagnostic from 9ee with the same starts. Use 311745 for
spherical births and keep loss and replacement as native and RX1
controls because of #232. Compare headers, counts, printed coordinates
and per-step random states. Score both directions at both cuts, keeping
rejections for missing RX1 distinct from suffix mismatches. Never
substitute an amended reference for an original decision.
