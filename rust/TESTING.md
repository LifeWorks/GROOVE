# Verification guide

Run commands from the repository root. The default suite needs Rust, the repository's sample inputs and the small reference text files under rust/tests/fixtures. It runs without GSL, Python, network access, a C++ build or retained PBS output.

## Quick checks

```bash
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -j 1 -- -D warnings
cargo test --locked --offline -j 1 -- --test-threads=1
RUSTDOCFLAGS="-D warnings" cargo doc --locked --offline --no-deps -j 1
```

The Rust workflow also runs these checks. The two multi-seed tests are ignored by default on the login node. The full release suite runs through `qsub rust/pbs/validation.pbs`. See [the PBS instructions](README.md#pbs-on-this-cluster) for output paths and status checks.

## What the tests establish

| Scope | Acceptance |
| --- | --- |
| Random stream and math | MT19937 reference words including draw 10,000, GSL zero-seed convention, zero diffusion preserving RNG cursor, rotation and inverse, signed wall crossings. |
| Distribution smoke tests | Fixed seed, 4,096 displacement samples, mean squared displacement within 0.4 of 6. Poisson means 3 and 70 over 4,096 draws and binomial means for 40 trials over 2,048 draws within six standard errors. |
| Model | Mixed case, scientific notation, CRLF, default and explicit states, duplicates, invalid numbers, bad references, missing templates, unsupported rules. Read all 23 non-backup validation inputs structurally. |
| Dynamics | Frozen axes, rigid length within 0.000002 nm after XYZ rounding and confinement over 40 frames. Saturating state change, zero rates, empty populations and one-frame segments. |
| CLI and files | Invalid flags fail before output, existing segments survive, centered COM input and shifted PDB output, sampling intervals and native restart via executable. |
| Restart | Same input and seed. Split at 17, restore, compare final state at 39 byte for byte and compare the output suffix from 20. Reject truncation, changed templates and foreign formats. Test a separate C++ import and continuation. |
| Golden outputs | For each of two cases, compare all CSV bytes, five trajectory frames including every coordinate, initial XYZ, PSF, complex histogram and monomer table. |
| Fixed links | Check every subset of a four-member ring against transitive closure. Test reciprocal edges, parallel links, splits, invalid edits, slot reuse, compaction, histogram, PDB and PSF membership, CLI and byte-exact segmented continuation. |
| Geometry | Compare 27 values to the serial C++ functions within 1e-13. Verify that a rejected rotation moves no member. Check all intra-group distances within 0.000004 nm after XYZ rounding in 24 frames. |
| Spatial index | Compare full pair sets to exhaustive search on 128 seeded positions in both traversal orders, five cutoffs, negative cells, duplicate sites, extreme coordinates and exact boundaries. Check strict overlap versus inclusive contacts and exclude internal pairs. |
| Snapshot migration | Load a frozen v1 file made before the v2 change. Compare continued output with a fresh seed-123 run. Reject invalid IDs, graph counts and endpoints even when the body checksum is recomputed. |
| Ensemble | In PBS only, 128 seeds from 1 through 128, 200 steps per case. Both analytical means must be within six standard errors. |

### Reference provenance

The serial executable comes from 8159fc9 with GCC 11.5.0, GSL 2.6 and `make -j2 serial CFLAGS=-O0`. The PBS script builds in a separate directory with read-only use of repository sources. It copies templates from sample_inputs/VALIDATE_SUITE and shortens the two inputs to nItr 40, timeWrite 5, trajWrite 10. Seed 123 produces iterations 0 through 39. A separate one-particle variant of unimolecular_reverse supplies the textual C++ import fixture. The first reference job predates the addition of that variant to the script. It was generated separately with the same executable, seed and settings.

To deliberately refresh fixtures, submit `qsub rust/pbs/reference.pbs`. Wait for exit=0, inspect the compiler log and each reference.log for warnings, then run `python3 rust/pbs/extract.py target/pbs/JOBID` with the actual job ID. This rewrites the fixture files. Review every change against the source revision before accepting it. Never regenerate fixtures from Rust output. The extractor normalizes trailing whitespace in inputs and the C++ import fixture. It leaves count data and hashed output bytes unchanged.

- Each frames.txt row stores iteration, declared C++ row count, actual row count and the 64-bit FNV-1a digest of coordinate rows including newlines. The Python extractor and Rust tests compute the hash separately. outputs.txt contains filename and digest for each additional reference output.
- In create_destroy at 39 the C++ header says 274 while the file contains 270 rows for 135 live particles. Rust emits 270. The extractor allows only that specific discrepancy. The tests also check the header Rust actually writes.
- Numeric equality on other architectures and compilers is unverified. For a hash failure compare the specific raw C++ and Rust frames at the same iteration. Check ordering, rounding, units and RNG consumption before changing a tolerance. The short unimolecular reference happens to contain no transitions. Separate deterministic and ensemble tests exercise real state changes.

### Fixed-group references

The probe in `rust/pbs/rigid_reference.cpp` links the original serial object files. It calls `Complex::update_properties` and `Complex::propagate` for two particles with different masses, anisotropic diffusion and a prescribed translation and rotation. The final two rows exercise the C++ threshold that sets values below 1e-50 to zero. The probe checks a single unconstrained move away from walls. The tests for reflection and graph editing use separate geometric and structural invariants.

New reference jobs run this probe automatically. For an existing serial reference build at the same source revision, run the following from the repository root after substituting the job ID. This only compiles the small test driver and links existing object files.

```bash
root=$PWD
(cd target/pbs/JOBID && bash "$root/rust/pbs/rigid_reference.sh")
cmp target/pbs/JOBID/rigid.txt rust/tests/fixtures/rigid/cpp-motion.txt
```

The v1 checkpoint is the original output of the prior Rust executable for the whitespace-normalized create_destroy short.inp, iteration 0 and seed 123. Keep its exact bytes, including the space at the end of the RNG line. The C++ extractor does not regenerate it.

### Ensemble calculations

The ensemble test changes the two state-change rates to 200000 and 100000 per second so both directions are sampled. With step probabilities a and b and all particles starting in the first state, the expected second-state fraction after k steps is `p = a/(a+b) * (1-(1-a-b)^k)`. The standard error is `sqrt(p*(1-p)/(128*108))`. Each run must retain exactly 108 particles.

The source and removal test starts with zero particles of the counted type. Per-step survival is `s = exp(-0.0005)` and mean arrivals are 3.011. Removal precedes arrival. The expected count is `m = 3.011 * (1-s^200)/(1-s)`. The standard error is `sqrt(m/128)`. The fixed spectator particle is excluded. This verifies the native distributions, without testing long-run C++ agreement. No production-scale benchmark or MPI validation is implied.

The second PBS test checks rigid translation across seeds 1 through 8,192. Two equal particles with D = 2 nm²/µs, no rotation and 0.25 µs steps give D = 1 nm²/µs for their component. Starting at the box center, its expected squared displacement after one step is 1.5 nm². The acceptance interval is six standard errors on each side, with standard error `sqrt(1.5 / 8192)`. Each trial also verifies that the relative displacement is unchanged within 1e-12 nm.
