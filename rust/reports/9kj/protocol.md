# Binding near the inner surface with simultaneous transfers

Move the three interior competitors from [9je](../9je/README.md)
towards the compartment wall. Use the original calibrated site
orientations and relative offsets, with the nearest center 1, 3 or 8 nm
from the radius of 400 nm before rounding the coordinates to 0.001 nm.
Keep three exterior candidates at radius 401 nm on separate negative
axes. Test entry only and simultaneous entry and exit. Retain held
and cycling reactions, both 1.05 and 2 nm tip separations, and seeds
1, 17, 123, 832, 7, 11, 29 and 83. Run 192 histories in total.

Use 316507 as the stock reference. Check all 11 frames, six bodies
and their seven sites, the copy counts and generator state. At step 3
test the native restart and both directions of serial exchange. Preserve
the first unequal count, trajectory and RNG step, the maximum printed
coordinate deviation and any rejected continuation. Record each
center's declared side and distance from the wall independently. A site
can protrude through the surface while its center remains on the correct
side. Count violations by center. Report crossings, bonds and side changes
and separate the existing #87 and #167 effects from new differences.
Retain every scheduled case, including any failures.
