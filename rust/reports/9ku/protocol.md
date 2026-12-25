# Trace the first additional retained contacts in 9kq

Keep 344262 and 344427, the unchanged 9jn two-site inputs and 338069.
Compare both sides of the #309 mobility change with the same 9kq driver
on the same 186 checkpoints. Record all fields and every discrepant
row. Test the ordinary wide-site controls, the fixed parent additions
and both sides of a split on newly attached dimers. At step 1 inspect
the contact endpoints, their mobility before and after joining, their
free or bound status and eligibility for future draws. A birth in the
current step cannot be a prior contact. Preserve the registered fifth
verdict even when a change proves necessary. See #320.

Use both archived birth inputs and the unmodified serial C++ programs
for boxes and spheres. Run seeds 1, 2, 7, 17, 29, 83, 123 and 832.
Compare the weight, survival and original distance for the still-free
reverse pair on the first join. A no-join seed is a separate control.
For a newly formed dimer the reverse channel is internal at the next
draw. Also identify contacts between distinct components. Require
free sites and no member born on the step that produced a record.

344709 stopped in the original 24 nm box before the first step
(#214, Rmaxlimit 29.7082 nm). Retain that case. For the independent
serial control multiply each linear dimension by four and divide
the volume source rate by 64. Keep its expected count of 2.5 per
step, starting poses, association, release, diffusion and step length.
The distributed experiment keeps the original dimensions throughout.
