# Spherical release displacement for #308

Reproduce the 24 creation-only sphere histories in 9kc on both
source orders. Use the same C++ executable from 311745. For each
of the 240 steps re-run Rust from the same initial coordinates and
seed up to that step and read all native centers and site positions.
Compare to that step's full C++ restart. Require matching types,
widths, connections, counts and generator results. Record the
maximum absolute coordinate difference per step and the full
coordinates of A0 and C13 in the seed 1 case with B then C.

In the serial comparison mode only, test the C++ displacement of the
first soluble daughter on bond release. Apply the displacement to
the entire daughter only if the center and every site of every
member still fit. Preserve the physical boundary at the wall and
the previous default behavior. Accept the change only if it restores
the strict final XYZ and both returns in the target case, preserves
the other 23 histories and the earlier sphere controls, and explains
the difference at full precision. Keep #232 and #296 separate.
