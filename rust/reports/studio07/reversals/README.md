# Rapid changes in a binary count series

[Original frame](../performance/desktop.png) · [Corrected frame](fast-counts.png) · [Issue 705](https://github.com/LifeWorks/GROOVE/issues/705) · [Pixel check](../../../pbs/native_reversals.py)

Both displayed series contain exactly 1,001 samples. Their only value
pairs are (0, 1) and (1, 0). On the 1250 × 810 X11 window, the first
40 µs include repeated near-vertical turns. The library's optional
dense-line band approximation was stretching their joins beyond both
plateaus. Commit eccc236d disabled that extra approximation. The existing
long-series display selection and statistical bands remain available.

| Frame | y levels | Colored pixels above | Below | Midline colored pixels |
|---|---|---:|---:|---:|
| 378814 before | 282 and 644 | 256 | 253 | 90 |
| 378825 after | 282 and 644 | 0 | 0 | 142 |
| 378828 each of four launches | 282 and 644 | 0 | 0 | 142 |

The [redraw test](../jobs/378825.log.txt) derives both levels from
the flat last third and allows four pixels for the stroke and its
antialiasing edge. Counting across the middle also detects a missing
line. Zoom and pan changed the frame and reset restored it exactly.
The same job checked 1,944 directories, all exported rows and the
500 × 500 transition matrix against the CLI.

[378828](../jobs/378828.log.txt) used [the original chart operations](events)
on gpu015 after the correction. It checked that every CSV, SVG and PNG
was byte-identical to the earlier export from trial 3 of 378814. Every
binary digest is in the log. The [timings](chart.tsv) record a warm-up
and three observations for the affected controls only. The medians were
50.634 ms to open the series, 39.992 ms to change the field and
49.534 ms to add a curve. The [main comparison](../../../NATIVE_STUDIO_PERFORMANCE_REPORT.md)
retains the earlier measurements.

![Two rapidly changing counts between zero and one](fast-counts.png)
