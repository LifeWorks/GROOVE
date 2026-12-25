# Isolate changes in the order of rigid members after turnover

Use the 48 directed starts and both C++ controls from [9jt](../9jt/protocol.md)
and the corresponding Rust run. Keep the original C++ fresh start
and returns from steps 2 and 6. Export a step-zero restart from Rust,
then rerun each C++ control twice, once with RX1 and once after
removing exactly that optional record. Require identical generators
and starting coordinates in these two runs. Check each frame against
Rust as an ordered sequence of all molecular sites and as a multiset of
whole molecules. Record the first reordered frame, first difference
beyond permutation, first different count, generator, and RX1 identity
list where supplied. Compare printed output at six decimals, retaining
any disagreement. Record the first sink retirement and whether
creation occurred during that step. Preserve historical #7 header
issues separately from motion. Check subsequent frames through step 10.

The 96 control runs provide 480 comparisons and 4,032 steps.
A layout-only difference at one step cannot establish agreement on
later motion. Preserve both variants of the state rule (#105 and #106),
the #164 diagnostic and individual directions of the RX1 exchange.
