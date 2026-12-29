# Six desktop workloads on one host

[Deployment sizes](NATIVE_STUDIO_DEPLOYMENT_COMPARISON.md) · [180 observations](reports/studio07/performance/raw.tsv) · [45 medians and ranges](reports/studio07/performance/summary.tsv) · [Calculation and failures](reports/studio07/performance/) · [Corrected chart](reports/studio07/reversals/)

**A usable native window appeared earlier and the installation took
less space. Individual interactions did not all become faster.** The new
workbench appeared in 45.7 ms and responded to a resize from launch in
73.6 ms, against 1,166.4 ms and 1,170.1 ms in the previous Qt installation.
This gives 25.54× and 15.89× ratios for those two observations. Once the
windows were visible, Qt redrew the added area more quickly. Its measured
stop response was shorter too. These measurements do not compare solver
speed, physical displays, GPUs or the speed of a complete research project.

## Design

The [driver](pbs/native_perf.pbs) and [measurement program](tools/native_perf.py)
ran on gpu015, [AMD EPYC 9655, CPUs 0–3](reports/studio07/performance/hardware.txt).
Xvfb used 1440 × 920 × 24, Mesa software rendering, one rendering thread,
a common local filesystem, a fixed display and identical CPU affinity.
The [payloads](reports/studio07/performance/inputs.sha256) were the 0.6.0
viewer and Qt application from PBS 378663 with the 378582 desktop
dependencies, plus the 0.7.0 release-mode rehearsal from 378791 (b4a17fb9).
These are independent installs. The timing driver at 0515ffa8 checked the
rehearsal source and used [one shared input archive](reports/io05/performance/).
Fresh prefixes and rotating client order limited order effects. Trial zero
was a warm-up. The next three trials determine each median. The range
in the linked summary shows the spread at this small sample size.

The [X11 observer](studio/examples/map_time.rs) detected a viewable titled
window at 2 ms polls, requested 64 more pixels of width and timed the first
patterned paint in the new strip at 1 ms polls. This measures one successful
event-loop response. Response to every possible action cannot be inferred.
The observer requested a window close 300 ms later.

## Observed medians in milliseconds

A dash denotes an operation outside the corresponding timed path.
The viewer had a narrower job. Qt supports other workflows such as
trajectory playback. The original results below include the data
that exposed a display issue. See the correction immediately below.

| Group | Operation | Native viewer 0.6 | Qt 0.6 | Native Studio 0.7 |
|---|---|---:|---:|---:|
| A | Offline installation | 69.730 | 3832.623 | 115.151 |
| A | Launch to mapped window | 43.746 | 1166.365 | 45.665 |
| A | Launch to observed response | 66.990 | 1170.053 | 73.625 |
| A | Map to resize response | 22.621 | 2.929 | 28.003 |
| A | Close to process exit | 17.274 | 112.554 | 19.997 |
| B | Open editor | — | 0.913 | 43.454 |
| B | Change final iteration | — | 1.600 | 6.135 |
| B | Check edited deck | — | 0.215 | 24.197 |
| C | Start to running record | — | 2.328 | 6.122 |
| C | Switch page during run | — | 0.808 | 21.976 |
| C | Return to run page to first 0.01 s sample | — | 1075.710 | 1032.582 |
| C | Stop to observed cancellation | — | 31.982 | 56.907 |
| D | Open collection with 1,944 saved runs | 63.692 | — | 60.159 |
| D | Open and plot 1,001 samples | 22.059 | 69.577 | 51.696 |
| D | Open 500 × 500 matrix | — | — | 48.502 |
| E | Select A(a) | 19.917 | 31.643 | 34.694 |
| E | Add another trace | — | 35.029 | 38.931 |
| F | Export CSV | — | 0.691 | 6.122 |
| F | Export CSV and SVG | 6.156 | — | — |
| F | Export CSV, SVG, PNG and metadata | — | — | 22.956 |
| F | Export PNG | — | 78.874 | — |

### What changed after the comparison

Inspection of the actual frame in 378814 revealed [issue 705](https://github.com/LifeWorks/GROOVE/issues/705).
The corrected drawing path at eccc236d removes spikes at very tight turns.
[378825](reports/studio07/jobs/378825.log.txt) confirmed the correction.
[378828](reports/studio07/reversals/chart.tsv) repeated only those chart
actions on the same host and display. All 12 exported files matched the
original set byte for byte.

| Operation in the affected chart | Earlier median, ms | Corrected median, ms | Corrected observed range, ms |
|---|---:|---:|---:|
| Open series | 51.696 | 50.634 | 49.536–54.873 |
| Change field | 34.694 | 39.992 | 39.984–41.045 |
| Add trace | 38.931 | 49.534 | 46.404–50.666 |

The corrected desktop sources including the display code and lockfiles
are identical between eccc236d and the frozen candidate 9a1c17c7.
The [deployment table](NATIVE_STUDIO_DEPLOYMENT_COMPARISON.md) separates
the actual distributed size from the package used in the matched trial.

The extra 5.3 and 10.6 ms for curve changes are a measured tradeoff for
preserving visible extrema. The ranges for loading the series overlap.
The same correction leaves the large table and data transformations intact.

## Interpreting a desktop action

* The two Rust applications used [external keystrokes](pbs/native_perf_desktop.events).
  Timings include the key pulse (about 6 ms), application scheduling
  and polling for titles, receipts or completed output. The [Qt probe](tools/native_perf_qt.py)
  invoked real widget actions with the chooser preselected, processed events
  and waited for results. Qt open times begin with its project selected.
  Avoid a speed ratio across these different event paths. In particular,
  a 6 ms result can include a very short write.
* The model edit changes nItr from 5 to 7, then checks the content and
  the unmodified source. The same seed 123 in the longer run produced an
  [identical 201-sample prefix](reports/studio07/performance/progress.dat.txt)
  before cancellation. Elapsed time to that sample includes ongoing
  simulation. Switching away and back worked in both applications.
* The directory probe includes discovery and the initial selected table.
  The 500 × 500 case uses the existing history dataset. [Separate tests](reports/studio07/explore/)
  observed load cancellation, resumption, zoom, pan and exact reset.
  The application can still spend time on unusually long individual
  files or large exports. Only the measured sizes are characterized.
* Every client exported the same 1,001 time and value pairs across all
  12 launches. The figure sets and their metadata differ. The native
  window renders time in microseconds for this series. CSV keeps seconds.
  The complete timing files, hashes and interaction records remain in
  [the evidence directory](reports/studio07/performance/).

## Limit accounting

One complete round, six workloads, zero dedicated performance
optimizations. Earlier 378811 stopped during warm-up on a legend
verification issue [703](https://github.com/LifeWorks/GROOVE/issues/703).
378814 collected all records and failed at aggregation [704](https://github.com/LifeWorks/GROOVE/issues/704).
378819 and 378820 processed the same rows, with an independent numeric
sort checking every median. The targeted display correction used no
further full comparison. There is no case for another tuning cycle here.
