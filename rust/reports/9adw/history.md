# PBS history for the 0.2.0 review

The 41 report directories from [9acl](../9acl/README.md) through
[9adz](../9adz/README.md) contain 95 distinct finished jobs. Of these,
61 exited zero, 24 exited 1 and ten exited 101. The table records all
34 nonzero exits, including development builds and original reproductions.
The first column links the original explanation, logs and `receipts.tsv`.
The final column links the successful follow-up checks. The [issue ledger](../../ISSUE_RESOLUTION_AUDIT.tsv)
identifies the associated commits and decisions.

¹ marks exit 101. All other jobs in the second column exited 1.

| Original report | Nonzero PBS jobs | Cause and treatment | Successful follow-up |
|---|---|---|---|
| [Coordinate input](../9acm/README.md) | 376078, 376079 | The first driver passed multiple filters to Cargo. The second looked for a serial output name on MPI (#591, #592). | [376086](../9acm/README.md) |
| [Schedules and state changes](../9acn/README.md) | 376092, 376093 | The mixed model used an incompatible radius and the supplied reversible input could not load. The history driver also loaded an unrelated fixture (#593–#595). | [376094](../9acn/README.md), [376095](../9acn/README.md), [376096](../9acn/README.md) |
| [Numerical settings](../9acp/README.md) | 376106¹, 376107¹ | Compilation stopped first on a radial solver type and then on a helper lifetime. Both the settings and quadrature checks ran after correction. | [376108](../9acp/README.md), [376109](../9acp/README.md) |
| [Import paths](../9act/README.md) | 376119, 376126, 376129, 376134, 376137¹ | Three model families exposed population, geometry and state reconstruction errors. The last attempt passed all 33 imports and stopped at lint. The repeat passed both. | [376140](../9act/README.md) |
| [Archive exchange](../9acu/README.md) | 376131, 376132, 376135¹ | Output lookup and an integer path argument hid two surface errors. The subsequent lint failure was corrected separately (#600, #601). | [376138](../9acu/README.md) |
| [Placement](../9acw/README.md) | 376154, 376157 | Orientation at a valid fixed center needed another draw. Two supplied centers were outside the domain. The original upstream observations are retained (#607, #608). | [376159](../9acw/README.md) |
| [Reversible contact records](../9acy/README.md) | 376168 | The centered component reader and restored encounter history needed corrections (#609–#611). | [376169](../9acy/README.md) |
| [Implicit lipid controls](../9adb/README.md) | 376174, 376181, 376182 | Restarted populations, planar density and the lateral bounds of the validation model were corrected. The printed-coordinate tolerance was retained. | [376183](../9adb/README.md) |
| [Stateful checkpoint](../9adc/README.md) | 376188¹ | The assertion expected a newline at the layout marker and omitted the digest (#618). | [376191](../9adc/README.md) |
| [Lipid exchange](../9add/README.md) | 376192, 376194¹, 376195 | The readers needed the bound species, state labels and inherited geometry. Keep the intervening compile failure and the rejected reaction record (#619, #620). | [376196](../9add/README.md), [376198](../9add/README.md) |
| [Transition matrix](../9ade/README.md) | 376199 | A merged component received a second diagonal stay (#622). | [376200](../9ade/README.md) |
| [Add-file motion](../9adf/README.md) | 376205, 376206 | The displacement diagnostic assumed one Gaussian sampler and overlooked earlier rejected draws (#624). | [376208](../9adf/README.md), [376209](../9adf/README.md) |
| [Rank tables](../9adg/README.md) | 376212 | The Python environment did not support the new keyword in the comparison helper (#625). | [376213](../9adg/README.md) |
| [Same-step loops](../9adj/README.md) | 376216¹ | A bridge changed an eligible contact into an out-of-range loop before selection (#626). | [376217](../9adj/README.md) |
| [Cluster visits](../9adk/README.md) | 376219¹ | Opposing visits counted the same physical contact twice (#627). | [376220](../9adk/README.md) |
| [Compartment passage](../9adl/README.md) | 376226¹ | Visits to the former source remained eligible after transfer (#628). | [376227](../9adl/README.md) |
| [Numerical limits](../9adn/README.md) | 376234¹ | The absorbing limit and both integration endpoints required corrections (#629, #630). The independent release calculation resolves the upstream discrepancy (#631). | [376237](../9adn/README.md), [376238](../9ado/README.md), [376269](../9adw/README.md) |
| [Timing input](../9adp/README.md) | 376243 | The upstream output repeated its scheduled last count. Compare both copies field by field (#632). Use the later timer for elapsed time (#635). | [376250](../9adp/README.md), [376277](../9adz/README.md) |
| [First candidate](../9adt/README.md) | 376255 | The inactive center lost its 1 nm default. The schedule check assumed positional output after the switch to JSON. Both focused repeats and the 13-group rerun passed (#633, #634). | [376263](../9adv/README.md), [376264](../9adv/README.md), [376267](../9adw/README.md) |

A zero exit alone cannot establish acceptance. For instance, the
[376172 inventory](../9ada/README.md) recorded unsupported inputs.
[376274](../9ady/README.md) preserved correct output checks but used
the earlier timer. The [final verdict](../../FINAL_ACCEPTANCE_REPORT.md)
uses the [combined and numerical controls](README.md), [distribution checks](../9adx/README.md)
and [corrected measurements](../9adz/README.md). The three upstream
differences remain open. Original failures retain their original exit codes.
