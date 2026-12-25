# Simultaneous competition on parallel tracks

Extend [9jg](../9jg/README.md) to two mobile promoters on each
track and two soluble B partners. Use the same A/R and A/R/S track
geometries, both declaration orders, axial spacings 4 and 16 nm and
alternate the y and diagonal axes by seed. Place a soluble molecule
at each axial midpoint between A and R. Keep 32 steps for each
trajectory. Use the three dissociation rates 0, 1e7, 1e9 and the
eight seeds from 9jg, giving 192 histories. Compare 316507 to the
serial-neighbor Rust solver on the fifth common revision.

Compare the whole trajectories, counts, partner IDs, radial separation
and generator records. Check the fixed transverse coordinates, changes
of partner, time spent free, concurrent binding, release and the
identity of newly free pairs. Keep the original [9jf](../9jf/protocol.md)
two free-pair thresholds. Classify the first difference separately for
each stream. A free separation below the cutoff in C++ cannot convert a
failed strict comparison into a pass.

At step 3 or 8, check native Rust continuation at every subsequent step,
the stock C++ handoff to Rust and a Rust export resumed in C++. Count
all three against uninterrupted Rust. Preserve rejected handoffs and
compare a successful import also against its own C++ parent. Record
diagnostics separately from strict matches. Keep #80 open and preserve
all earlier rates and verdicts.
