# P11 reversible localization and mixed-dimensional diffusion

Register before simulation. Use the 9lv fast-memcycle model and
A, B, M templates. Keep A's x and y, raise the initial A center to
z = −374.850 nm so every initial orientation clears the capture
radius. Leave B and the membrane point M at their original positions.
Use A–M intrinsic association 800 nm³/µs and dissociation 2,000,000/s.
These rates allow binding and release during the ten steps of 0.1 µs.
Keep the original B rates and all diffusion constants. This comparison
uses serial Rust and the same three molecular templates in the spatial
solver. The fast 9lv trajectories remain separate controls.

Use all 16,384 consecutive seeds 41001 through 57384 inclusive.
Run one MPI rank, two ranks with two workers each, and four ranks with
one worker each. With four ranks, save after step five on a 2 by 2 by 1
grid and restore on a 1 by 2 by 2 grid. Require bit-identical control
and distributed sample files across all three layouts. Each seed counts
once. Check one owner per particle at every step and the height of the
membrane center within 1e−8 nm of the floor. Require that only A's
second site and M's first site form a bond. Reconcile successful joins
and releases with the change in bond state for each step. Report any
unexpected contact or inconsistent record. Keep failed samples and
the original protocol if a correction is needed.

Use ten paired endpoints. For a system with one possible bond, a
dimer and one singleton are present exactly when the bond is occupied.
Otherwise all three components are singletons.

* Compare dimer probability after steps one, five and ten, probability
  of ever forming a dimer and fraction of ten frames occupied. Use
  absolute margin 0.05 for each of the five probabilities or fractions.
* Compare mean cumulative associations and releases per trajectory,
  with absolute margin 0.08 events for each.
* For A, B and M separately compare squared displacement from the
  initial position at step ten. Divide by 6Dt for A and B, using
  D = 50 µm²/s, and by 4Dt for M using D = 0.5 µm²/s. Use t = 1 µs
  and margin 0.08 for each normalized mean. The denominators set the
  scale for the comparison without assuming free motion at the wall.

For each endpoint use the paired mean difference (distributed minus
serial) plus or minus 2.81 times its sample standard deviation divided
by sqrt(16384). This is a two-sided Bonferroni normal approximation
with family level 0.05 over ten endpoints. All ten intervals must lie
strictly inside their margins. Keep every verdict, seed count and margin
fixed. Preserve the independent historical #208 result.
