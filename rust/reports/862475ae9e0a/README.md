# P0 serial chain validation

The tested source is `862475ae9e0a2175391fc69a2571fdcd6212d76d`.
Run `bash rust/reports/862475ae9e0a/verify.sh` from the repository root.
On the cluster, append `--local` to check the original job results, source
trees and package contents as well. See the [reproduction instructions](../../TESTING.md#p0-serial-chain-controls).
All job numbers below have suffix `.bcm11`.

## Growth, release and exchange

Stock C++ from 311340 and the previous serial package from 313584 ran
the controlled 48-particle input in 313596. Seeds 1, 17 and 123 each
ran 200 updates. With the previous Rust build only 70/600 RNG states,
72 sets of counters and 70 coordinate frames matched. Checkpoints around
the first divergent step isolated three issues.

* A release could consume another draw on a particle that had already
  dissociated. A successful join stopped motion of the entire group but
  left the opposite end eligible for a second join.
* Surviving free ends may have been carried by smaller rigid groups on
  the previous step. The native v5 format already stores their relative
  mobility. Walking backwards through the bond order recovers candidate
  groups when validating a serial re-export.
* At seed 123, update 165, the proposed pose brought one site within
  0.539 nm of an external site. Instrumented private copies in 313604
  agreed on the first ten draws. Checking the proposed external site
  positions explained the rejection.

The final replay in 313627 and independent package run in 313640 agree.
All 600 XYZ frames, RNG files and event counters match the C++ reference.
The largest component had six members. Final event bins summed over seeds
recorded 78 joins between groups of at least two members and 275 splits.
The step-97 native splits were byte-identical to full runs. The 600
three-way comparisons in 313629 include 597 one-step continuations and
three final-state round trips. These are Rust reads of stock and
re-exported C++ files. They do not test a C++ process resuming each file.

## Numerical limits

All 42,856 retained contacts have a corresponding reference entry. Of
these, 79 weights differ by more than 1e-12, with a maximum absolute
difference of 1.021e-10. Near contact, sub-1e-14 nm changes in distance
can be amplified when conditioning on a small survival probability.
Subsequent steps carry the previous weight forward. At seed 17, step 7,
the original and Rust distances were 1.000000000859678 and
1.000000000859675 nm. The survival probability was about 8.22e-5.

The independent Decimal calculation in 313623 measured a maximum local
error of 4.404e-12 in the earlier Rust solver `de5ba2f`. Complementing the
association factors separately reduced it to 5.254e-16 or less in 313628.
The precision table evaluates the current update on the Rust inputs for
each outlier. The C++ trajectory still has the 79 differences above.
No tolerance was changed. The 1,000-particle controls in 313634 retained
65,613 contacts, two more than in the previous report. They passed at
1e-12 with maximum error 1.358e-13 over 60 sampled frames.

## Regression jobs

| PBS | Check |
| --- | --- |
| 313630 | 489 release tests including the PBS-only tests |
| 313631, 313636 | Extracted serial and MPI packages, matching serial binaries |
| 313632, 313633 | Existing MPI suite and clean-cache locked serial build |
| 313635 | 480 serial imports and 48 three-way reloads |
| 313637, 313638 | 23 primary runs and 66 of 68 secondary inputs, two expected rejections |
| 313639, 313641 | 92 full and split runs, upgrades from the previous 313592 snapshots |
| 313642 | Joined downstream files and 253,028 PDB atoms |

This establishes a serial reference for the tested configurations.
Multiple-product serial exchange, additional geometries, long-run
distributions and the original MPI restart limitations remain open.
