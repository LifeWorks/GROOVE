# Contact history when the substrate changes the rate

Use the single-catalyst 9mz input with the first rate at 1e7, second
at 10 or 10000 and third at 1e7 if present. Keep path lengths two
and three, distinct and shared labels, both declaration orders and
seeds 123, 17 and 832. Use 316507 as the original. No rate edit is
applied after step one. This separates a change in substrate from a
change of the parameter file. Run site_switch.pbs with SUITE=series_rates,
PLANE_EDIT=slow (unused edit files), and SECOND_RATE=10 or 10000.
Keep all 48 starts and report each unsuccessful continuation separately.

Save a parent at step one. Compare uninterrupted native step-ten
state including the final generator and full checkpoint with the native
continuation. Compare two serial imports at step one against the native
continuation on counts, labels, XYZ, last XYZ and generator. Record the
return to C++ and compare all subsequent generator states. Record the
stock trajectory independently with end-state and physical file checks.
Keep both the original and corrected receipts for any discrepancy.
