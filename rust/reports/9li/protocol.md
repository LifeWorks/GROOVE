# Two transfer channels, two sides, two residents

Run with seeds 1, 2, 7, 17, 123 and 832. Two pairs of two-site bodies
have distinct translational diffusion constants, transfer sites x and
q, and respective contact radii of 1 and 0.7 nm. No trial can exchange
one pair's identity with that of the other. Record each slot's type and
verify its radial position. Keep the original two-type regression.

* Four templates in the order BCDA or ADCB, in both cases with A/B
  declared before C/D in the reaction block. Check fresh C++ through
  step one and import that cut. Also return the Rust writers to C++.
* Six templates in the order IBCODA. O and I are residents. They can
  participate in AO and BI respectively but cannot cross. Test both
  simultaneous near contacts and four isolated mobile partners at the
  wall. Do not start a fresh stock model with resident declarations
  (#335). Keep a separate denominator for TX1 returns on these inputs.
* Stop both channels at step one. Preserve all slots until step three.
  Resume both at step three, or enable only A to B and D to C.
  In the third six-type branch release both resident bonds and prevent
  their reformation while the two transfer channels reopen.

Run through step ten. Compare the edited step-three restart with
applying the same edits on resume, then split again at step six. Check
each native tail byte for byte. For serial continuations check the
count and observation tables, trajectory, final coordinates and GSL
state. Check each returned post-cut state, including the first. Retain
all outcomes, including any missing C++ samples or changed coordinate.
Record the earlier Rust and C++ parent verdicts separately. Use
`REFERENCE_JOB=316507.bcm11` and `SUITE=compartment_partners`.
