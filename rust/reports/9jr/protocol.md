# Separate creation and removal templates

Select ordered source and sink templates from A, B and C in the
9jp box and sphere. Both selected templates have the full set of
three, four or five sites. The unselected partner has two sites.
Place the sink in the same position as before. Use all six directed
combinations. Start either with unconditional removal or with a switch
restricted to the sink. In the latter case new source molecules start
in P, the original source stays in U, and only P sink molecules can
retire. Source members must never enter the sink pool.

Run the 18 segments from 9jp for all 24 cases, including immediate
replacements of all four rate files and new rank layouts. Independently
verify every edit, state, allocation, surviving ID, partner site, count
and observation. All new IDs belong to the source. Only the original
sink ID can disappear. Require 432 segments and 960 physical
checkpoints, with matching digests across layouts. Check sparse rank
output with separate source and sink widths. Keep the original 216
segments and 480 checkpoints for the same-template control and replay
those archived cuts on the updated solver.

Test native and RX1 exchange through step 7 under both declaration
orders. Include a sink that never switches and a shared observable.
Repeat serial and functional tests on PBS. Preserve old event schemas,
original single-template and mixed-template results and unsupported
combinations of several independent sources or sinks.
