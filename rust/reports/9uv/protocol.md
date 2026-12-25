# Existing rigid partners with conditional association

Use the three chains A, B and C from the conditional-join fixture.
Retain all three AB declarations. Introduce the AC and CB products
with their full conditions, together or separately in both orders.
Test the initial cut and the first physical step, in a box and a
sphere, with two-site bodies, mixed widths and four-site bodies
with states. Run seeds 1, 17 and 123.

At the initial cut compare with a fresh model listing the products
in exactly the same order. Compare seven native continuations and
seven exported serial continuations per path. Disable all association
at step three, set dissociation to 1e9 per second and require zero
bonds at step six. At step six restore association and disable
release. Test three independent C++ returns using 317103 for a box
and 311745 for a sphere. Report each file or failing step separately
and retain all strict exits.
