# Resident additions with creation and removal

Use `SUITE=rigid_existing,RESIDENT_TURNOVER=1` and each `BODY_VOLUME`.
Start the conditional trimer with AB only. C has both a source and
a removal acting on the complete free molecule. Keep observed totals.
Add AC and CB together or in either order at step zero or two. Set all
on rates to zero with rapid release at step three and enable them
at step six. Compare three seeds and two, mixed and stateful site sets.
Repeat with `DELAY_AB=1` to introduce AB after AC.

At every prefix read the native file and the tagged serial file with
its RNG and explicit stage. Compare copy numbers, label histories,
trajectory, final coordinates and RNG to the corresponding staged
continuation. Native files must match byte for byte. At step zero
also compare to a full input. Require unchanged live and issued
counts across an edit, no batch boundaries and exact conservation
using the cumulative source and removal counters. Record whether AB
forms after it is introduced. This test covers the Rust serial reader.
C++ continuation requires separate comparisons with an RX1 reader.
