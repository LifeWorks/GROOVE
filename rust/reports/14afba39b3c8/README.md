# One body with three carrier sites

Rust `14afba39b3c83e316536d0873c1da97b1709c6d1` passed the short
serial exchange tests for `#pucadyil#` and `pucadyil`. Use the
[one-step CLI example](../../README.md#multi-anchor-serial-restarts)
to resume a raw C++ pair. For exact replay in Rust keep the native v15
checkpoint, matching model, flags and solver revision.

## What the files mean

Each model starts with one seven-site body and a reservoir of 9,000 or
7,000 carriers. It has ten binary products, three of which use the
same implicit carrier slot 0. Each occupied site has its own product,
partner and release rate. The bound list preserves attachment order
independently of the free list. For example, `legacy_held10` goes from
sites 3, 5 to sites 3, 5, 4 at update 5. Sorting changes which site
receives each draw. A zero release rate still consumes a draw.

The importer checks the ordered lists, partner and product records,
bound count, component mobility, carrier balance, sampling pools and
reaction history. Both creation and destruction remain declared with
their seven sites and reaction IDs 20 and 21. Only the unbound body
belongs in the template removal pool. All tested trajectories retain
the original body. The Rust writer rejects changes in population or
retired IDs, including replacement at equal count. An external text
record alone cannot prove that a slot was never reused.

## How the release discrepancy was found

The first 22 controls passed on `f7ded36`. Of 900 extended case and
start combinations, 30 failed across `small_partial1`, `small_partial2`
and `small_partial11`. A case checks its fresh trajectory and generated
records as well as imported runs. This count includes failures upstream
of the reader.

Job 315405 inserted a print immediately after the C++ release draw in
a private copy of one translation unit. All 48 partial trajectories and
480 GSL states matched the unmodified executable byte for byte. The
[366 decisions](releases.tsv) include the site, attachment count,
complex mobility, relative diffusion, off rate, probability and draw.
[Occupancy](occupancy.tsv) records the three bits in td1, td2, td3
order at updates 0 through 10. Across 990 frames there are 342 free,
397 singly attached, 191 doubly attached and 60 triply attached states.
Of 35 detachments, 18 lost the last anchor, 16 went from two to one
and one went from three to two.

For a single-body component with multiple possible anchors, the serial
algorithm first removes one carrier's drag from the **rounded** bound
mobility. With body mobility B, carrier L and bound mobility C, the
tested cases use

```text
remaining = 1 / (1/C - 1/L)
lateral  = remaining + L
D        = (2*lateral + B)/3   for the last link
D        = lateral             for a partial release
```

No second rounding is applied. When C and L coincide within 1e-10
or C exceeds L, the helper uses B for the last link and L otherwise
as the remaining mobility. The unit test covers equal mobilities.
The change is confined to release in a one-body component of a
multi-anchor model. The native checkpoint layout and capture logic
are unchanged.

For the small body, B = 10, L = 0.5 and C = 0.48. The old last-link
calculation gave D = 10.333333 and a probability of 0.08739465.
The corrected D = 11.666667 gives 0.09737316. All three draws below
fall between the two probabilities.

| Case | Update | Draw |
|---|---:|---:|
| small_partial1 | 5 | 0.09617226 |
| small_partial2 | 4 | 0.09653092 |
| small_partial11 | 10 | 0.08958476 |

The independent verifier recomputes the relative diffusion and the
three-dimensional or planar release probability from each trace row.
It checks every accepted draw against the actual site lost. For example,
`legacy_partial9` loses site 3 on step 9 after testing 4 and 5.

## Results after correction

| Comparison | Coverage | Result |
|---|---:|---|
| Fresh Rust against uninterrupted C++ | 112 starts | 1,232 frames and 1,120 post-update RNG states matched |
| [Rust imports](imports.tsv) | 112 × steps 1–10 | All 1,120 passed via direct import, native resume and text reimport |
| [Three-way C++ reloads](paired.tsv) | 22 × steps 1, 2, 5 and 90 × steps 1–9 | All 876 agreed across writers |
| [Cross-mode recovery](parallel.tsv) | 112 × 5 modes | All 560 final native files matched unsplit serial execution byte for byte |

The 22 original cases comprise random, far and wall controls and held
and escape cases at seeds 1, 2, 3 and 123 for each family. The extension
adds held seeds 4–24 and partial seeds 1–24 per family. Forced capture
uses an intrinsic rate of 1000. Partial runs set the two outer off rates
to 500000 and the middle one to zero.

Each Rust import path covers 6,160 frames and 5,040 subsequent RNG states.
Step 10 tests the endpoint. The driver checks printed coordinates,
copy numbers, bound pairs, events, observables and transition data,
accounting for the C++ duplicate shutdown records. No coordinate
exceptions were used. The direct and native paths also compare final
native bytes. Text exchange checks the ordered records at each start.

Stock C++ reads its own files, Rust re-exports and independently generated
Rust files. These continuations agree with one another over 4,534
post-start RNG states per path, the output tables and printed coordinates.
With no observable labels, the stock restart omits the empty observables
file. The driver checks its absence in all three reloads.
**Only 43 of 876** C++ restarts reached the uninterrupted C++ final RNG.
The last column of the paired table measures this separate comparison.
The GSL file has no step number. Keep it with its matching text file.

The mode test imports step 1, saves at 8 and finishes at 10. Serial,
Rayon with 1 and 4 workers, four MPI ranks and two ranks with two Rayon
workers each consume the preceding mode's midpoint in sequence. Serial
also resumes the hybrid midpoint. The driver compares both output trees
against serial and the endpoint checkpoint against the unsplit run.

## Reproduction and provenance

Run `bash rust/reports/14afba39b3c8/verify.sh` from the repository root.
Add `--local` on the original server to compare retained logs, source
hashes, tables and regenerated fixtures. See [PBS commands](../../TESTING.md#multi-anchor-serial-restarts)
for full reruns. This stage used the kevlishvili queue. The C++ binary
from job 311340 at baseline `8159fc9` has SHA-256
`293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b`.

| PBS jobs | Purpose |
|---|---|
| 312144, 315393 | Original controls and 90 added C++ references |
| 315392, 315394 | First 22 passed, extended run exposed the three seeds |
| 315395–315399 | Initial release, MPI, Rayon, hybrid and offline regression |
| 315400–315403 | Initial five-type, thin-box, 22-case mode and point population regressions |
| 315405 | Isolated release probe |
| 315406, 315407 | Corrected extended and original serial comparisons |
| 315408–315412 | 519 release tests including PBS-only tests, MPI, Rayon, hybrid and empty-cache offline checks |
| 315413, 315414 | Original and extended cross-mode comparisons |

Jobs 315392 and 315394 copied the working tree before the first commit.
Jobs 315406 and 315407 copied the correction before its commit. Their
logged HEAD therefore predates the code tested. The 63 source hashes
in [initial.sha256](initial.sha256) and [core.sha256](core.sha256)
match the respective release snapshots. Only `reservoir.rs` differs
between these core manifests.

The short controls exclude cluster overlap checks, population turnover
and long-time statistics. The independent high-rate planar capture
difference in 312139 and 312140 remains open.
