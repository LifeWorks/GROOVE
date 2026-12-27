# Parent template and restart identity

For [#529](https://github.com/LifeWorks/GROOVE/issues/529), the [sample README](../../../sample_inputs/clathrin_pioneer/README.md)
identifies [p.mol](../../../sample_inputs/clathrin_pioneer/p.mol) as the local implicit
lipid. All five subdirectory files named `pip2.mol` agree byte for byte.
Their only parameter difference from `p.mol` is the species name required by
the two parent inputs. The [restored sibling](../../../sample_inputs/clathrin_pioneer/pip2.mol)
matches those five files, including the space at the end of the name line.
The [release candidate](../9acf/README.md) predates this correction and
uses the explicit mapping in its [input register](../9va/inputs.tsv).

- [375876](375876.log.txt), `1a4dcdae`, detected [#576](https://github.com/LifeWorks/GROOVE/issues/576).
  Both runs passed two-step continuation in isolation. The local file lacked
  the original trailing space. At step 1 the v14 model identifiers were
  `1c125557e6363099` (local) and `48d49b1a9974612f` (mapped). Only the first
  two lines differed. The SHA-256 of lines 3–1000 in each file was
  `6d076f3ec38f7db3f45085aeea415a9e3ec6b06517faf487f6976901f8888dc4`.
- [375877](375877.log.txt), `ed00cdc9`, used the original bytes. The
  [test](../../tests/serial.rs) checks both parents. In the
  [comparison](../../pbs/parent_sample.pbs) the mapped and local intrinsic
  inputs produced identical output trees through step 100. A mapped
  restart at 50 resumed via local lookup to the same final checkpoint.
  The archived C++ executable from [375854](../9ace/375854.log.txt) accepted
  the restored sibling. Its [counts](cpp.csv) match [Rust](rust.csv)
  including the endpoint after accounting for the duplicate C++ final row.
  No binding occurred during these first 100 steps.
- [375879](375879.log.txt), `6856b344`, ran the [original intrinsic input](../../../sample_inputs/clathrin_pioneer/parms.inp)
  with seed 123 until the first observed release. Binding at step 207
  produced a mapped checkpoint. The [replay](../../pbs/parent_events.rs)
  loaded that file with the new sibling and matched the full native file
  at step 17,486 when particle 15 released. The input, templates and simulation
  parameters came from the committed sample, with no rate edits.

The [macro diagnostic](macro.txt) is identical under both lookups. The two
converted release rates for a shared product still disagree at line 184.
[#530](https://github.com/LifeWorks/GROOVE/issues/530) remains open for the
author's decision. This report makes no claim that the macro case can run.

See [jobs](queue.tsv), [receipts](receipts.tsv), [queues](scheduling/decisions.tsv)
and [nodes](scheduling/hosts.tsv).
