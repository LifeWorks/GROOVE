# All internal cut points in the wall histories

Split the 192 [9ko](../9ko/protocol.md) histories into four blocks
of 48 by the frozen seed order. Reuse the original step 3 output.
From the same initial placement run to each of steps 1–2 and 4–9.
Compare all nine cuts with the original uninterrupted Rust parent.
Match final native checkpoints and the complete resumed trajectory,
times, species counts, site labels and 4,996 bytes of each generator
state. For a C++ return the resumed trajectory starts one step after
the cut. Include the initial count record. Ignore a replicated final
frame or count record only if it is identical to its predecessor.

Require all native comparisons, counts, types and generator states.
Preserve the final XYZ flags separately from coordinate comparisons
over the entire suffix. Record the first differing printed frame and
maximum absolute deviation in nm for each leg. Require at most one
unit in the last printed decimal (0.000001 nm, plus 1e-12 for parsing)
for serial exchange and zero difference for Rust native continuations.
Keep all original verdicts, including any failed continuation.
Identify cuts on crossing and binding steps using the 9ko side and
bond history. No result may be discarded on account of its seed.
