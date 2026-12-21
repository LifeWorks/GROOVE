# Three successive additions to a finite surface

PBS 317558 and 317559 on a9a1e629ae1dc7b9a11499bfc77134ed3919f7ea
passed 657 serial and 568 release tests, with overlap. The six new
focused tests cover retained bonds and site occupancy, changed schedules,
a fresh v10 parent, different copy counts per type, incompatible rods,
wrong prefixes and repeated CLI flags.

PBS 317560 on e73b2c8a39a42f13ac9d9543c216cdfea15bd9da generated
the two grids. PBS 317562 on 479580e checked the original files.

* [Native continuations](sequence.tsv) cover 72 cases across two
  geometries, three preparations, four seeds and three modes.
  Append B, C and D to A. The soluble pairs are A+B, B+C, A+D and C+D.
  Each rod has a second site competing for a finite common pool.
  At step 3, three prefix saves reproduce the direct step-10 result.
  A second schedule appends at steps 3, 5 and 7 with a cut at step 8.
  All 288 continuations agree byte for byte with their own controls.
  In the near-surface preparation, six of eight parents are already
  attached, giving 18 occupied boundaries across the three modes.
* [Fresh C++ runs](fresh.tsv) start from the combined input. All 24
  agree on the copy-number header and values, 11 XYZ frames and ten
  MT states per case. All eight close-tip cases form soluble bonds.
  At seed 123 in the sphere the largest simultaneous count is two.
  The fresh runs use the standard box and spherical references
  from 316507 and 311745 respectively.

Native and serial-neighbor searches give matching output for this grid.
The reuse mode separately checks repeatability of the diagnostic
placement and draw order. Fresh C++ agreement does not prove that an
intermediate serial restart preserves the addition step. That exchange
is the next test.

[Reproduction commands](../../TESTING.md#repeated-surface-additions)
cover the pinned driver, the offline tables and the PBS raw audit.
