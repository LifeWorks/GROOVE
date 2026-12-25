# Recheck spatial turnover after the external-site correction

At 2a85d18, 336347 and 336350 change one original creation-only
case and six original catalytic controls. Keep the full [9iw](../9iw/README.md)
and [9jd](../9jd/README.md) records. Verify each altered decision
against the external site criterion in #296. Compare the separately
corrected serial-mode revision on all ten ordinary and 36 catalytic
cases, including every segment, component and event row. Recheck
the six two-site cases and the mixed-template and rate controls.
Keep original restart archives and check new ones independently.

Replay the same solver with a diagnostic in a temporary copy. For
a system rejection with centers outside the separation limit,
record the two types, side, particle and site IDs, center separation,
radius sum, site separation, threshold and the step. Record only
distances used by the original serial test. Reproduce the same
physics output with and without the diagnostic. For each changed
case, relate the first different physical decision to the
corresponding pre-join pose. No relaxation of the comparison fields.
