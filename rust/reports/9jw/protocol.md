# Isolate same-step retirement and birth under RX1

Keep [9jv](../9jv/README.md) as the control. Inspect the 19 step-zero
tagged diagnostic disagreements reported by [9ju](../9ju/README.md).
Each has a retirement with at least one birth. Reuse #164 for the
ordering question. Do not change the tracked serial program in this
trial.

In an isolated C++ build only, save the retired indices in the
existing RX1 record as usual and suppress reuse of those indices for
rigid bodies when creating new members in that update. Append the
births and keep the same end-of-step remapping. All untagged and
independent point paths must be unchanged. Rebuild both standard and
diagnostic programs and archive the single source difference.

Repeat all 48 directed starts, two cuts and the tagged and untagged
step-zero checks. Use the same seeds, state controls, starting
coordinates, Rust executable sources and output formats. Compare
each fresh and untagged decision with 9jv and every tagged structure
against its own restart. Count improved and lost trajectories using
the original count, generator and final XYZ criteria, as well as
first motion changes. Keep the prior output and the trial separate.
Test the shared source and sink population and single-template
controls as well. Only consider changing the serial handoff if there
is a reproducible explanation and no regression on the controls.
