# Studio 0.6.0 · installed Linux candidate

Frozen [7297914a8bfac894e67f688dfe9dbdd3e2a4751e](https://github.com/LifeWorks/GROOVE/commit/7297914a8bfac894e67f688dfe9dbdd3e2a4751e)
is the product input to all ten [local jobs](jobs.tsv).
[Scheduler receipts](receipts.tsv) give the actual hosts and exit statuses.
[The eight Linux and source files](artifacts.tsv) and [their digests](local-SHA256SUMS)
form the local staging set before native wheels from other hosts are added.

| PBS and logs | Installed or rebuilt check |
|---|---|
| [378593](378593.log.txt), [378594](378594.log.txt) | Open MPI 5.0.8 and 4.1.8 respectively. Each included rsmpi, direct MPI and both hybrid options. Both 2-to-1 rank adapter changes matched the continuous serial file. Rank histograms, counts, CIF and the 1.4 continuation passed. |
| [378595](378595.log.txt) | Offline vendored source rebuilt in a fresh directory. Serial, Rayon, MPI and hybrid checks passed with Open MPI 5. |
| [378596](378596.log.txt) | Isolated serial binary, version, input, replay, 1.4 continuation and restart. No MPI required. |
| [378597](378597.log.txt) | Locked Python source, manylinux wheel and [five independent offline installations](linux-wheel.tsv), base and full, plus a real kernel. |
| [378598](378598.log.txt) | Rust viewer and source with 147 dependency and font records. X11 events changed the selected data, followed by verified CSV and SVG exports. |
| [378599](378599.log.txt) | Exported checkout, exact source comparison to 0.5.0, historical evidence reference check, wrapper tests, default tests, formatting, lint, documentation and installed restart. |
| [378600](378600.log.txt) | Verified each builder archive and manifest. Staged eight files from one product commit. |
| [378602](378602.log.txt) | Installed [guide commands](readback/guides.log.txt), [isolated profiles](readback/studio.log.txt), [12 compatibility checks](cases.tsv), old checkpoint, exact table and viewer hosts. |
| [378603](378603.log.txt) | Python 3.9 study driver, six driver tests and four deterministic resumes with identical files. Includes Serial, Rayon 2, Open MPI 4 with two ranks and Open MPI 5 hybrid 2 × 2. |

## Coverage and provenance

[All 44 earlier contracts](contracts.tsv) retain their criteria, original
classes, source commits and 173 points. Paths in the evidence column are
relative to this folder. Jobs include historical controls where indicated.
The Studio dependency class describes the implementation route, not a
pass or failure. Listed changes are the intersection of the dependency
matrix source list and the diff from the 0.5.0 tag to the frozen product.
A minus sign means those listed files have no diff. The workflow tests
also cover changes in shared dispatch or packaging. For the two newer
movie and interchange routes we retain both the original and independent
comparisons. P08 includes the [issue check](../issue-check/). Final staging
is a separate delivery condition.

The [16 compatibility names](readback/pyapi.log.txt) retain the original
14 object identities in a provider installation. The standalone checks
in [the separate profiles](readback/studio.log.txt) cover the four
independent names. A successful compatibility test alone cannot establish
that the provider is absent.

[The exact test list](serial-checks.tsv) compares target and name with
[the 0.5.0 run](../../io05/delivery/default-suite.tsv). All 1,111 default
cases passed. The same 63 opt-in cases remain excluded in both runs.
Their [separate pass](../../9aea/376427.results.tsv) and original thresholds
are preserved. No old measurement is counted as a new test invocation.
No core solver, parallel algorithm or 0.5.0 contract changed. The five
touched Rust paths under `rust/src` are the workflow dispatcher, its
diagnostics and three data reader files. The [release driver](../../../pbs/release_check.pbs)
checks the rest against the tag.

The [0.5.0 archive control](../guides/) demonstrated issue
[#678](https://github.com/LifeWorks/GROOVE/issues/678). All five 0.6.0
general guide layouts passed version checks and installed link checks.
The three CPU archives had 301 local links each, parallel source 302 and
Python source 249. The two dedicated native viewer archives have their
own build, license and use records. The [study driver check](../study-driver/)
distinguishes the optional Python path from standalone native batch.

The [installed table](table.csv) from the step-10 control matched the
joined 0.5.0-to-0.6.0 series. Both final checkpoints have digest
`1d36be8b4fad0b09dbd43aaf9f3417e41abbe1c09690d22e7bfd071987234ea4`.
[Script and notebook outputs](comparison.json) match across two kernels.
The [Bash](guides/bash.txt) and [Fish](guides/fish.txt) submissions in
[the cluster guide](../../../../docs/kodiak.md) used separate temporary
home directories and the same installed Open MPI 5 package. [Both jobs](guides/receipts.tsv)
started in serial, continued on two ranks and matched the direct files.

Original PBS directories remain under `target/pbs/<job>.bcm11`. For
the two literal submission examples, start under
`target/verify06/docs-{bash,fish}/groove-runs/first-pair` instead.
The copies here remove trailing whitespace and normalize local checkout
prefixes and terminal formatting. The complete original files remain on
Kodiak. [Recovery](../../../MAINTENANCE_RECOVERY.md) records the roots.

## Desktop output from the installed packages

[Ten display comparisons](display.tsv) use the original file bytes from
the two PBS pairs. The Rust screenshot and both exports, the Qt copy and
sum images, the playback image and all three Qt CSVs reproduce the
respective pilot assets exactly. The [installed launch window](installed-qt.png)
shows the package executable path for 378602 in place of the
[pilot debug executable](../desktop/window.png). The report uses both
screenshots for review. CSV copies committed with the earlier desktop
report use repository line endings. The file digests here cover the
original outputs before that conversion.
