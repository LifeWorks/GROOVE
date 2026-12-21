# C++ neighbor sends

These unmodified files come from the two-rank portion of PBS job
`316188.bcm11`, using the instrumented C++ `8159fc9` binary from
`316182.bcm11` and the short rev_3D input with seed 123. The run did
not finish. These are individual protocol examples only. The last
number in each filename is a per-direction send counter.

| File | Expected result with `mpi-wire --topology` |
|---|---|
| wire-1-Left-20.bin | Molecules 0 and 203 form one reciprocal pair in complex 0. |
| wire-0-Right-20.bin | Molecule 203 names external member 0 in complex 0. |
| wire-0-Right-21.bin | Two complex memberships name molecule 227. |
| wire-0-Right-22.bin | The partner of molecule 203 at site 0 is inconsistent. |

All four round-trip byte for byte. See the [reader guide](../../../mpi/README.md#legacy-neighbor-messages).
