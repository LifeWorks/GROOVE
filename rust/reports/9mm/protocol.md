# Original plane-first records

Capture the exact 9ml input files for all 288 cases. Retain the original
step-one restart and RNG only where the 9ml reference run finished
(48 rows). Read the signed outcomes from the frozen 9ml tables.
Keep the 240 unavailable originals as unavailable during replay.
Run all native, serial and both C++ return checks on each case.
Require the 9ml histories, coordinates, counts, random states and step
tables to remain identical and all 48 archived imports to match.
Commit the archives so the next common solver can replay the same
inputs without regenerating missing originals.
