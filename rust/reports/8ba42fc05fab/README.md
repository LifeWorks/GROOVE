# Two-site assembly diagnostics at 8ba42fc05fab

This intermediate build added serial exchange for chains and rings.
Use the [corrected build](../b42a5d7a2e1c/README.md) for subsequent tests.
The PBS suffix is `.bcm11`.

| Job | Result |
| --- | --- |
| 313531 | Stock C++ ran 50 three-particle controls. Six grew and closed a ring. |
| 313544, 313545 | MPI checks passed. The 480 assembly imports and 48 paired serial reloads passed. |
| 313546, 313547 | All 23 primary inputs and 66 of 68 secondary inputs ran. Two expected diagnostics. |
| 313548 | The single-rule implicit surface controls passed 200 imports and 60 paired reload comparisons. C++ itself changes its RNG on those reloads. |
| 313549 | 481 release tests passed. The one-job debug run passed 424 tests. |
| 313550, 313551 | Serial and MPI packages include the step 4 chain and test the exported ring. |
| 313552, 313553 | 92 paired continuations and data reader checks passed. |
| 313554 | All 92 step 97 checkpoints from cb130a4ac782 reached this revision's full step 200 checkpoint. |
| 313555 | C++ independently confirmed all 14 changed contact weights at steps 97 and 200. |
| 313556 | The expanded test failed when comparing every saved encounter at step 200 for seed 123 in both trimer models. |

In 313556, contacts between particles 172 and 441, and between 445
and 841, still had the same weights as the earlier Rust version.
Both contacts join two dimers. The largest absolute difference from
C++ was 0.0014240793933502083. The file `reference.tsv` only contains
contacts that changed between the two Rust versions. The file
`contacts.tsv` summarizes the broader comparison that exposed the issue.
Keep this report for diagnosis. No release was published.
