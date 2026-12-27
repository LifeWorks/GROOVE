# Standalone serial continuation against C++

[366120](366120.log.txt) used the unmodified serial `8159fc9` executable
from 311146 and Rust at `777b3728` on the same node. It passed all four
standalone tests, the [paired comparison](comparison.tsv) and clippy
with warnings denied. This comparison is about function, not speed.
See the [receipt](receipts.tsv), [options](queue.tsv), [driver](../../pbs/standalone.py)
and [hashes](evidence.tsv).

For [#457](https://github.com/LifeWorks/GROOVE/issues/457), both programs
received only the existing labeled bound pair and its generator. One
continuation also received the file changing the off rate. In each case
the ten count rows agreed after accounting for one duplicate final C++
record. All nine emitted C++ trajectory steps agreed with Rust, with one
duplicate final C++ frame. Rust also emitted the initial frame. All nine
scheduled streams and the final generator matched. Resuming the native
cut reproduced the restart, generator and final coordinates byte for byte.
See the original [plain log](binding.cpp.txt.gz) and [edited log](edited.cpp.txt.gz).
The uncompressed copies trim trailing whitespace only.

For [#459](https://github.com/LifeWorks/GROOVE/issues/459), each of the
[three older archives](historical.tsv) in the fourth sample stage has five
geometry fields, seven template flags and no association, generator or
bond-output schedules. Both `8159fc9` and the current
[reader](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io/read_restart.cpp) require seven fields, eleven flags
and those three schedules. The isolated control removes fields from a
copy of a supported archive and checks for the diagnostic before output.
These are not successful executions of the historical sample. Preserve
the 66/68 secondary result.
