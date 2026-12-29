# Deployment cost on the matched desktop host

[Performance](NATIVE_STUDIO_PERFORMANCE_REPORT.md) · [Raw measurements](reports/studio07/performance/raw.tsv) · [Archive hashes](reports/studio07/performance/inputs.sha256) · [Runtime boundary](NATIVE_STUDIO_DEPENDENCY_REPORT.md)

All three installations used fresh prefixes on local storage on the
[AMD EPYC 9655 host](reports/studio07/performance/hardware.txt) and
already staged files. A MiB is 1,048,576 bytes. The rows are medians
of trials 1–3 from [PBS 378814](reports/studio07/jobs/378814.log.txt).
[PBS 378820](reports/studio07/jobs/378820.log.txt) verified the summary.
The release manifest gives the precise size of each final package.

| Installation measured | Local payload, bytes | Installed files, bytes | Blocks used, bytes | Install time, ms | Third-party Python distributions |
|---|---:|---:|---:|---:|---:|
| 0.6.0 read-only native explorer | 5,456,318 | 14,096,473 | 14,766,080 | 69.730 | 0 |
| 0.6.0 Qt desktop and serial solver | 177,703,699 | 449,342,495 | 479,485,952 | 3,832.623 | 16 |
| 0.7.0 native workbench rehearsal | 10,373,140 | 23,753,338 | 24,551,424 | 115.151 | 0 |

The native suite reduced the local installation payload by **94.16%**
and allocated file blocks by **94.88%** relative to the measured Qt
environment. Installation fell from 3.83 seconds to 0.115 seconds.
The standalone archive includes three programs, licensed resources,
guides and the example. The older native archive contains a viewer.
Growing that package by 4.69 MiB delivered an editor, solver, data tool
and the analysis and figure workflows.

### What was counted

* Both Rust packages were decompressed into empty directories. The Qt
  case extracted the matching serial package and ran the published
  offline installer with the desktop profile. Its inputs were the 0.6.0
  wheel and the 16 pinned third-party wheels resolved in PBS 378582.
  The serial archive also includes conventional command-line tools.
  The Qt path requires an installed interpreter. Its system interpreter
  and the machine's graphics stack are outside these numbers.
* Count regular files without following links. Omit the pip log and
  installed-package inventory. Logical length and filesystem allocation
  can differ. The latter uses 512-byte blocks. No network time or initial
  wheel staging is charged. Internal archive checksum verification runs
  separately. The Python installer includes its own integrity, dependency
  and import checks.
* The [observer](tools/native_perf.py) counted 147 and 160 notice rows
  in the old and new Rust archives. They identify compiled components.
  Users install zero third-party Python packages for either native tool.
  Both require a compatible Linux display and runtime. Qt offers playback
  and optional integrations outside this native scope.

The rehearsal used the archive built in [378791 and installed in 378794](reports/studio07/placement/).
The [frozen desktop](reports/studio07/delivery/artifacts.tsv) is
10,373,368 bytes, 228 bytes larger than that rehearsal. The only
application source difference between b4a17fb9 and 9a1c17c7 is
[the tight-turn drawing correction](reports/studio07/reversals/).
The table retains the original same-machine observations. The
[delivery records](NATIVE_STUDIO_RELEASE_CHECKLIST.md) take precedence
for download sizes and digests.
