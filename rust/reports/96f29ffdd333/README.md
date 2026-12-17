# Assembly verification for 96f29ffdd333

The serial and Open MPI archives use commit
`96f29ffdd333513918333e0e52114acbbc19c0e7`. All PBS jobs
below have suffix `.bcm11`. For detailed reproduction steps, see
[the two-site tests](../../TESTING.md#original-two-site-populations-through-1000-steps).
From the repository root, use the first command for saved results or
the second to include the cluster files.

```bash
bash rust/reports/96f29ffdd333/verify.sh
bash rust/reports/96f29ffdd333/verify.sh --local
```

## Longer two-site trajectories

Jobs 313572 and 313590 compared the unmodified C++ build from 311340
with Rust at 100-step intervals. They used 1,000 particles per model,
seeds 1, 17 and 123 and a stop after 1,000 updates. Only the observation
schedule and stop time changed in the original C++ inputs. Rust used
default search for homoTrimer and `--serial-neighbors` for hexamer.
For both models, a native restart at step 500 reproduced the uninterrupted
final coordinates and checkpoint.

| Measurement | homoTrimer | hexamer |
| --- | ---: | ---: |
| Exact XYZ frames at steps 100, 200, …, 1,000 | 30/30 | 30/30 |
| Exact random states | 30/30 | 30/30 |
| Matching largest component size and event counters | 30/30 | 30/30 |
| Retained encounter weights checked | 60,523 | 5,088 |
| Largest sampled component | 3 | 2 |

All [65,611 saved weights](comparison.tsv) agree within an absolute
tolerance of 1e-12. Maximum absolute error was 1.36e-13. C++ can keep
extra records for consumed contacts. The comparison checks each Rust
survivor against C++.

The [initial result](baseline.tsv) had 38 matching RNG states. The
[second comparison](release-fix.tsv) reached 57 after correcting
the release draws and selecting serial placement for hexamer. The
final comparison reached 60 after the box-wall fix. Jobs 313580 and
313590 produced identical comparison tables.

## Why the paths changed

- In job 313574, trimer seed 1 opened a ring at step 295. A just-released
  pair skips a same-component closure trial on that step. A diffusive
  visit still consumes the original draw. C++ can list the bound sites
  and partners in different orders. The reader validates both lists and
  uses per-site references to reconstruct the graph. Job 313590 reloaded
  C++ steps 294, 295 and 296 and compared each subsequent RNG state and
  final XYZ through step 300.
- In job 313575, hexamer seed 17 started with two nearby sites of the
  same name. C++ relocated particle 776 during placement. Serial neighbor
  mode reproduces that test for randomly placed two-site bodies. Keep
  the selected mode when resuming. The default continues to check
  potential reaction partners. Supplied coordinates have their own checks.
- Jobs 313577 and 313579 isolated a failed association in trimer seed 123
  at step 767. Reflecting both partners together at the lower y wall
  preserves the join between particles 206 and 686. Job 313591 continued
  C++ step 700 in both neighbor modes and matched all 101 frames, the
  100 subsequent event rows and ten scheduled RNG files for each.
- Job 313595 ran three dense traces from the extracted package. The
  301 and 801 trimer frames and 101 hexamer frames contained [one
  printed coordinate difference](rounding.tsv). At step 674, trimer
  seed 123 printed 97.845281 nm for one site on particle 958. C++
  printed 97.845282 nm. All copy and bound-pair rows and all 480
  scheduled RNG files matched.

## Regression checks

| PBS job | Scope |
| --- | --- |
| 313583 | 486 release tests passed on an isolated Git archive. The separate debug run passed 429 tests. |
| 313584, 313585 | [Local serial and MPI archives](archives.sha256) with extraction, reader, native and serial restart checks. |
| 313586 | MPI replication and local motion and contact comparisons. |
| 313587 | 480 serial assembly imports and [48 three-way reloads](paired.txt). |
| 313588, 313589 | [23 primary](validation.tsv) short runs and [66 secondary](other.tsv) runs. Two secondary inputs retain their diagnostics. |
| 313592 | [92 native continuations](continuation.tsv), four seeds per primary model. |
| 313593 | [Upgrade](upgrades.tsv) from step 97 of the [previous candidate](../b42a5d7a2e1c/README.md) through 200. |
| 313594 | [Reader checks](downstream.tsv) including 276 joins and 253,028 PDB atom records. |

These results are specific to the tested models, schedules and search
modes. The original full input schedules are much longer. General
multi-product checkpoint exchange, distributed reaction decisions and
end-to-end compatibility with external readers remain open. The default
C++ build and installation are unchanged.
