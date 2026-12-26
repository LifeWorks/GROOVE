# Fixed soluble two-site text exchange and symmetric events

Scope is W11 O01c, #540 through #544. [Submissions](queue.tsv) pin each solver and driver, [receipts](receipts.tsv) retain all five exits. Use `rust/pbs/rigid_text.pbs` with the original serial program from 316507 and `rust/pbs/parity_focus.pbs` for the Rust test.

## Source and correction

The original reader and writer preserve the type list and cluster flag, and the association uses two separate molecule identities even when both participating sites have the same name. In 371608 the original completed all three ten-step inputs. See [inputs, first two cuts, outcomes and initial rejection logs](original.zip) and [initial table](initial.tsv). At 08093f0f Rust rejected even a fresh symmetric run. The initial report of #540 missed a second rejection in `Product::compile` before serial preflight. Cluster mode and an unused template ran natively but each lost export and both stock imports.

94a79baf removes those duplicate symmetric restrictions in `src/site_rules.rs` and `src/legacy_assembly.rs` and admits cluster mode and zero-copy templates for the fixed two-site soluble family. It retains the model flag and template count checks. No other family is inferred from these controls.

## Checks

* 371635 verifies byte-identical input reuse from 371608. The [first table](first.tsv) has 24/24 passing comparisons across the three inputs. Each includes direct and exported runs plus original import, tagged import and original return at each cut. Headers, all counts after removing the repeated identical terminal row, final coordinates and all remaining random streams agree.
* The same job ended with exit 1. The eight additional comparisons matched but the [nearby centers](separated.zip) produced no bond. Center distance alone did not place the rotated sites close together (#543). At the same solver and seed, driver 91653dca moves only the second center using the initial poses. 371664 shows a bond at step 1 and release at step 2 in the [original counts and cuts](bound.zip). All [eight comparisons](contact.tsv) match, including the bound and released returns.
* 371677 at 07010be0 exposed an overstrict text comparison (#544). One relative coordinate was -0.10616699291276671 before writing and -0.10616699291276666 after recovery. The file carries absolute coordinates and the reader subtracts the center. At 35c73ddb the test computes this exact operation for every site, including formatting, with no tolerance. Native snapshots remain byte-identical. The other payload fields, next-step counts, poses, trajectory, events and generator state match and altered declarations are rejected. 371714 passed the [targeted test](case.txt) and [all 36 module tests](module.txt).

[Original log copies](original-logs.zip) retain terminal spaces and final blank lines stripped from the displayed text logs.
