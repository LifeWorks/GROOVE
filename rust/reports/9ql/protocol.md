# Rigid origins at the distributed command line

Route native and text assembly snapshots to the existing rigid
component splitter after one rank loads the matching serial model.
Use an explicit new seed and preserve the absolute cut step, member
IDs, site ordering, orientations, partner links, encounters, clocks
and named counters. Do not advance the serial generator. Keep all
existing point rules, including RX1 identity requirements. Use
ordinary manifest continuation for subsequent distributed restarts.

In the test transport start four ranks from a bound trimer fixture
at step one and two ranks from its step-five manifest. Compare
complete component records at steps five and ten against a one-rank
reference for each input format. Verify an actual release. Include
missing coordinate, native and serial sources for #398. Run serial,
release and spatial suites on PBS. Exercise real MPI origins including
contacts, state labels, turnover and repartition separately.
