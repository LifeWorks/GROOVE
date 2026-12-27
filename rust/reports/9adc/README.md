# Implicit lipid lookup and native continuation

[PBS 376191](376191.log.txt) passed at `cba13fb0` on capybara. It closes the lookup and native continuation questions from [the original rejection](../9ada/README.md), [#614](https://github.com/LifeWorks/GROOVE/issues/614). Archive exchange is assessed separately.

The upstream source is [lipid_lookup_check.cpp](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/run_code_tests/lipid_lookup_check.cpp). The driver extracts the unmodified input and all five molecule definitions from that object. Both solvers ran the same seed. All 20 species columns, initial and final times and counts matched. The native split at step 4 produced the same final checkpoint bytes as uninterrupted execution. Neither short natural run had a reaction.

For active evidence the Rust [lookup test](../../src/site_rules/lipids.rs) uses the same parsed input, controlled bonds and initial populations. It checks the selected rate before event selection. The binding and conversion controls then force selection through the ordinary scan.

| Partner | Evidence |
|---|---|
| A(m) | U at 1/1. P at 1/1 or 2/0.5 depending on A(a). Q at 3/0.5 only if A(a) is occupied. |
| B(m), C(m) | B selects 1/1 or 2/0.5 for U. C has no applicable rate until C(a) is occupied and only recognizes P. |
| K(k) | K(k~X,c!*) converts U to P and P to U. Both use intrinsic 1. Free c and k~Y are inactive. Neither direction binds the catalyst. |
| Pools | The free and bound totals agree across conversion, capture, native v56 resume and release. A transfer to the disconnected Q pool is rejected. The native checkpoint carries the selected product and remaining populations. |

[376188](376188.log.txt) reached the active checkpoint but its original assertion expected a newline after the layout token. [#618](https://github.com/LifeWorks/GROOVE/issues/618) accounts for the digest and exercises actual decoding. The existing one-way lipid test and Clippy also passed on the corrected revision.

Scope is the optimized boxed model with a centered implicit carrier, unconstrained lipid angles and one membrane-facing arm per soluble template. The conversion test checks direction and conservation at controlled encounters. It makes no claim of general long-time equilibrium or matching random paths between solvers.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=cba13fb0ce1f05455c9348ea006ca4c780db5c6e,CASE=lipid_matrix,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adc && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376191.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/lipid_matrix.py) writes individual commands, outputs and diagnostics under each job directory.
