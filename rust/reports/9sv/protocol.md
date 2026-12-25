# Lower-face point conversion exchange

Use all 400 [9st](../9st/README.md) mixed contact cuts. Distinguish
the 320 records from successful original runs and the 80 records with
a nonzero writer status. Preserve the 20 fully planar limits.

Run the Rust solver with serial neighbors. Require each reacting lipid
to remain in the plane at height −50 nm and every contact to leave both
participants free. Compare each fresh frame with the original. Check
the immediate import and export of the original text and GSL pair, a
direct tail, a native restart and a second text import. Require byte
identity across the three Rust paths and each Rust-origin restart.
Report differences in subsequent C++ frames separately, including
states, geometry, labels, event counts and streams.
