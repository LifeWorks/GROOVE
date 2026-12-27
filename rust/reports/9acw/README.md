# Single-arm contacts and optimized initial placement

PBS 376159 at `ba388627` passed on capybara. Compare the [initial rejections](../9acv/README.md) with [the final log](376159.log.txt). The original [376154](376154.log.txt) identified a valid Q center with a protruding arm. [376157](376157.log.txt) fixed that case and exposed the next invalid center. Preserve both outcomes.

* #604 covers displaced single arms and a single reactive interface on a wider body. The original 600-body model ran five seeds. An uninterrupted trajectory and the native split have identical final snapshots. The JSON cut reloads.
* #605 covers `generate_coordinates.cpp` pair matching, vicinity, initial states and rechecking moved partners. Stock per_pair, starting_states and vicinity_gate passed. No forbidden p-q pair survived and 68 p-r pairs remained within the cutoff. Rechecking 20 Q particles preserved the 20 supplied P centers and 100 unaffected P particles. Minimum p-q distance was 2.325596547 nm for sigma 2. Crowded starts hit the finite pass limit, a spacious control ran and conflicting fixed centers were refused.
* #607 covers conditional rigid orientation sampling at a valid supplied bulk center. The center stays fixed. The seed 1 Q test preserves all six internal distances within 0.000003 nm from the six-decimal XYZ rows. PDB and CSV give identical frames. Four targeted Rust tests and Clippy passed.

## Direction and domain

[All 18 PDBs](centers.tsv) come from the original file_direction generator. The script passed all three seeds on the upstream binary. The unchanged script ran seeds 2 and 3 on Rust. The driver replayed all six original PDBs from seed 1 directly and asserted the pair decision for the four valid centers plus explicit errors for the two invalid centers. All 16 valid cases retained the supplied center, correct movement and in-box geometry.

[#608](https://github.com/LifeWorks/GROOVE/issues/608) records the exception. The original script tests only the random partner decision. In a box with half width 50 nm, upstream writes an initial Q site at y = 50.007247 nm for a valid center and accepts two centers at y = 50.274 and 50.409 nm. Its first trajectory can still have an external site after clamping the center. Rust requires the entire body to fit. This is an explicit physical difference, and the stock Rust seed 1 script does **not** pass unchanged. No archived source or reference data was edited.

The scope is startup and initial overlap handling. Creation and real-time changes of state have separate acceptance criteria.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=ba3886272ea623d88fbc27422cef6094d832e111,CASE=placement,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acw && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376159.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/placement.py) writes individual commands, outputs and diagnostics under each job directory.
