# Joint acceptance at 9a1c17c7

The installed Linux candidate passed the single integrated regression.
The [build object](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9)
is the common input to the [distribution jobs](reports/studio07/delivery/)
and the [installed tests](reports/studio07/jobs/378853.log.txt).
The [platform matrix](NATIVE_STUDIO_PLATFORM_MATRIX.md) distinguishes
available hosts, graphics probes and actual distribution support.

## What was retained

* The [scientific contract record](reports/studio07/delivery/contracts.tsv)
  preserves **44/44 required workflows, 173/173 original points**,
  with their original acceptance rules, input reference commits,
  historical job IDs and linked candidate checks. There are 11 analysis,
  eight model, seven execution, three numerical, seven visualization
  and eight packaging or workflow entries. M09 and M10 remain outside
  the required set and unverified. The [new desktop activities](NATIVE_STUDIO_FEATURE_MATRIX.tsv)
  are tracked independently.
* [378845](reports/studio07/jobs/378845.log.txt) checked the earlier
  reference inventory and P0–P11, Python integration and core changes
  against the [reviewed objects](reports/studio07/preflight/).
  [The source check](pbs/native_sources.sh) keeps the earlier invariant
  and requires the same solver and parallel sources after review.
  No runner, random draw, time step or precision change was needed to
  make a desktop test pass. Physics, checkpoint coding and rank
  algorithms retain their earlier acceptance. The model compatibility
  notices still apply.
* [Default cases](reports/studio07/delivery/serial-checks.tsv) give
  **1,115 passed, 0 failed and 63 opt-in cases skipped**. All 1,174
  earlier test identities retain their status. The four additions cover
  the GUI selector, interrupted discovery, recoverable drafts and typed
  batch previews. Skipped cases have no new result. Separate suites,
  including seven native window tests and six study tests, are not
  added to the default count. The same job checked formatting, Clippy,
  generated API documentation, a fresh offline install and identical
  states for a 108-particle direct run and a step 17 → 39 continuation.

## External input and installed clients

| Gate | Result and evidence |
|---|---|
| A–E | [378837 installed run](reports/studio07/delivery/desktop/) used an empty executable path. File checks, a repeated start, deliberate error and stop, continuation and independently replayable automatic streams passed. |
| F | [378766](reports/studio07/explore/) verified the selected 1,944 historical runs. [378825 and 378828](reports/studio07/reversals/) repeated the affected graphics checks, including every matrix and CSV entry in the corresponding large-data probe. The final package reran the ordinary exports. |
| G | [378837](reports/studio07/jobs/378837.log.txt) rebuilt three binaries from the offline sources and exercised the freshly extracted tarball. The shipped guides, fonts, notices and system graphics were checked. [Isolation limits](NATIVE_STUDIO_DEPENDENCY_REPORT.md) remain explicit. |
| H | [378853 outcomes](reports/studio07/delivery/cases.tsv) cover all twelve compatibility groups. [Qt](reports/studio07/delivery/readback/desktop-qt.log.txt), [Tk](reports/studio07/delivery/readback/desktop-tk.log.txt), [native, Python and notebook routes](reports/studio07/delivery/readback/studio.log.txt), [provider objects](reports/studio07/delivery/readback/pyapi.log.txt), [PyMOL](reports/studio07/delivery/readback/pymol.log.txt) and [OVITO](reports/studio07/delivery/readback/ovito.log.txt) passed on the installed clients. |
| Scientific comparisons | [378853](reports/studio07/delivery/readback/crosscheck.log.txt) matches five step-4 states and the PDB frame, three complete time histories, ten analytical exports and the public ensemble DataFrame. A [separate 2 → 6 comparison](reports/studio07/delivery/desktop/checkpoints.sha256) uses the edited model. See [scientific validation](NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md). |
| Installation and languages | [378840](reports/studio07/jobs/378840.log.txt) built the Linux wheel and offline sources. Five separate interpreters passed. [378853](reports/studio07/delivery/readback/guides.log.txt) covered the prior version, full environment, literal guides, Jupyter and independent installs. [Notebook and script comparison](reports/studio07/delivery/comparison.json) preserves original timestamps and counts. |
| CLI and parallel | [378843](reports/studio07/jobs/378843.log.txt) checked serial and NERDSS 1.4. [378841](reports/studio07/jobs/378841.log.txt) rebuilt the offline parallel sources. Open MPI [4.1.8](reports/studio07/jobs/378844.log.txt) and [5.0.8](reports/studio07/jobs/378838.log.txt) each exercised two ranks to one, rsmpi to direct and direct to rsmpi hybrid, restart, counts, histogram and CIF. |
| Studies | [378854](reports/studio07/jobs/378854.log.txt) verified the installed study manager and deterministic resume to step 10 using serial, Rayon, MPI and hybrid layouts. The literal [Bash 378856](reports/studio07/delivery/guides/bash.txt) and [Fish 378857](reports/studio07/delivery/guides/fish.txt) submissions matched the same continuous control. |
| Issue references | [378863](reports/studio07/jobs/378863.log.txt) checked 705 issues and 2,848 distinct pinned paths. All 21 issues filed during this work are closed with evidence. No open issue in the ledger blocks this delivery. |

## Exceptions and interpretation

On n050 jobs [378839](reports/studio07/delivery/launch-378839.txt)
and [378842](reports/studio07/delivery/launch-378842.txt) were held before
their scripts executed. After the scheduler exhausted 21 starts each,
the two held allocations were retired. Only their two tasks were sent
to other hosts, the Open MPI 4 job to n051 and the default checks to
n100. No executed product test was repeated because of those holds.
The [failure register](reports/studio07/exceptions.md) distinguishes
earlier development failures, controls, graphics and runner limitations.

The broader historical research matrix was kept under its original
criteria. Newly exercised paths use the same stored data and input
profiles. An API comparison, an observed GUI action, and a count of
tests have different scopes. None by itself establishes scientific
validity for an arbitrary model.
