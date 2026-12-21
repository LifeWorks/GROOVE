# State-dependent selection among two competing partners

At `85853e2` PBS 316568 agrees on all 96 fresh trajectories, 96 native
splits at step three and 192 serial exchanges. Each run compares product
labels, counts, every six-decimal center and site coordinate and the active
MT state at each step. State changes occurred in 42 runs. Thirteen had
capture on the activation step. PBS 316566 matched 83 of 96 before
[#96](https://github.com/LifeWorks/GROOVE/issues/96). A switch now consumes
the molecule's motion proposal while allowing binding to the new state.

A(a1) competes for C(c1) and B(b2). Gate letters give the required states
in that order. All A start in U. Held and cycle keep the initial state.
Early and delayed allow U to P at rates 1e10 and 1e6 respectively. Seeds
17 and 123 exercise a box, a sphere of radius 100 nm and a translation
of the same starting centers by 94 nm along x in that sphere. A near-wall
start alone does not establish that a wall collision occurred.

316562 omitted the per-step RNG output. In 316564 the box cases passed
but the general C++ reference stopped after initialization in soluble
spheres. As in the earlier sphere comparisons, 316565 onward use C++
311745 for both directions of spherical exchange and 316507 for boxes.
316565 matched 48 fixed-state cases. At the final revision 316569 and
316571 reproduce the two 9bt tables exactly. 316570 passed 455 tests.
