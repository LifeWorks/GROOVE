# Studio build and version checks

[Job inputs](jobs.tsv) · [PBS receipts](receipts.tsv) · [Driver](../../../pbs/studio.pbs)

[378510](378510.log.txt) compiled the two serial commands. Formatting the
extension visited `rust/tests/inventory.rs` and failed because the exported
source omitted its example. The new job's export is separate from #653.
[Correction a9764433](https://github.com/LifeWorks/GROOVE/commit/a97644331dab4ad1ad7be7a41c0522734b864345)
adds the examples and verifies the inventory is present.

[378511](378511.log.txt) repeated the interrupted stage on the same node.
Both commands reported 0.6.0. Formatting and Clippy passed. Maturin's
manylinux 2.34 compatibility check produced an actual CPython 3.10 ABI3
x86-64 development wheel. A new offline CPython 3.12.8 environment
verified the version, GPL text, typed names, Tk source, independence
from optional packages, discovery and counts. This wheel verifies the
build path for [#679](https://github.com/LifeWorks/GROOVE/issues/679).
The release requires a separate optimized wheel on the frozen revision.
