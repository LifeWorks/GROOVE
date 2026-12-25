# Original planar returns using only requested C++ integrals

Read the 16 archived step-3 inputs from 9jo. Give the C++ reference
the original restart and generator only. Load the 708 completed
GSL rows and calculate additional k = 250,000 rows only if requested
by the unchanged C++ interpolation. Verify the reference source,
integrator, survival and propagator objects. Keep the 9hb calculation
with one radius per call, using the original tolerances. Save the
job-local per-index files, requests and timings. Share completed
values among four serial processes on one node. The four-hour limit
can be followed by a separate continuation with identical sources
and initial grid, retaining the previous job and all finished rows.

Compare the time and species counts from step 3 through 10, the
final XYZ digest and each of the seven generator states with the
saved Rust results after each run. Only ignore the duplicate last
row when identical and the last four padding bytes in each generator.
Check all new integrals against the existing Rust and independent
references, preserve the first missing request pair from each 9jo
case and report observed differences separately. The original 16
one-hour failures and full-grid verdicts remain unchanged.
