# Directed check of default and compatibility serial observations

Use all 128 original prefix seeds and the union of any R arrivals in
either serial control or in the regional solver. Include every serial
state-path change in the 9nl modes table. Do not use this selection to
estimate a rate. Keep the 9nj and 9nl decisions and inputs unchanged.

Load with and without --serial-neighbors on the same supplied input.
Check both against their own archived column. Compare the compatibility
run with C++ at step five in both directions and from time zero with the
same outputs and duplicate-frame check as 9nk. Report missing C++
outcomes or discrepancies for every seed. Compare the RNG records and
all printed site positions at each step between Rust modes.

Instrument only the PBS copy of assembly.rs. Record the available pair
draw, measured distance, threshold, acceptance, site state before and
after the selected proposal and any rejection for each update. Do not
draw additional random numbers. Require the original 128 export digests
and histories to repeat under the same solver. Use site_switch.pbs with
SUITE=series_modes, PLANE_EDIT=stop and REFERENCE_JOB=316507.bcm11.
