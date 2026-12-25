# Isolate nonpositive survival on a reused pair

Run the 9nc cases with SECOND_RATE=10 and solver d2ab6ba9. Capture
the original step 1, 2 and 3 site states, weights, stored survival
and separation from all 24 C++ parents. Confirm the original table
against 347917. Repeat on a separate copy of 316507, changing only
the recording of the 3D contact when the live threshold reaches one.
Preserve the selection, suppress only the six history fields in that
case, and leave all other contacts unchanged. Compare the stock
table, the diagnostic table and all 72 contact rows per writer.
Keep the original #369 difference regardless of the diagnostic outcome.

Use site_switch.pbs with SUITE=series_rates, PLANE_EDIT=slow and
SERIES_TRACE=1. Set SATURATED_REFERENCE=1 only for the diagnostic
job. Distinguish the two executables in the logs. Check all Rust
output digests and both serial imports, not just final counts.
