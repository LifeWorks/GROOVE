# R11c · Connected planar point encounters

The [input](../9zv/reference.zip) completed with the stock executable in PBS 369584 after two shorter attempts reached their limits. At `dd3626e3` a free point on the membrane visits its connected encounter graph. The first overlap redraws the mobile prefix in encounter order with one proposal per body. Earlier bulk proposals and newly bound partners are fixed. Independent displacements and all following global separation checks remain active.

- [369704](369704.log.txt) directly stages the second edge of a three-point encounter in collision. The clear first neighbor is redrawn unless committed. Positions, remaining separations and the full generator agree with independently ordered ordinary point retries.
- [369705](369705.log.txt) checks the switch and a native cut. The carrier-only box and sphere retain their off/on equivalence.
- [369716](369716.log.txt) at `3a02fe14` uses the unchanged solver and completed plane original. The [five paths](surface.tsv) match on 50 count vectors including labels, 49 ordered XYZ frames at printed precision and 45 subsequent active GSL states. These include standalone and paired C++ imports, native restore, fresh initialization and an original C++ return.

The physical control forms a dimer and releases it. The direct prefix test is required in addition to its two-particle trajectory. Original code dispatch is in `EXEs/nerdss.cpp` and `src/reactions/check_overlap.cpp`. Cluster connectivity and redrawing follow `src/classes/class_Cluster.cpp`.
