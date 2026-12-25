# Reject a bad rigid origin before distribution

For #398 check two ranks with no source, duplicate sources, unequal
seeds, unequal shapes of the same size, a shape with the wrong rank
count, inconsistent rule sets and a source compiled against different
rules. Every participant must return an origin error after the same
startup collective. Restrict the collective to settings and initial
clock data. Keep component ownership local and preserve the original
valid migration, transition, binding and release cases.

Run the space integration, serial and release suites on PBS.
Use a real multi-rank test with matching input as the follow-up
and exercise the command-line source diagnostics.
