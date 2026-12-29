# Scenario F · browse saved results

[Inputs and origin](../../io05/performance/README.md) · [XTest events](events.txt) ·
[Verifier](../../../pbs/native_explore.py) · [PBS 378766](../jobs/378766.log.txt)

The archived 1,944 segments from PBS 374447 are a directory workload.
They are not interchangeable replicas. After [cancelling](cancel-read.png)
a first scan the user reopened [the collection](collection.png), selected
a second run with the pointer and refreshed. PBS 378765 built the program
at ef3702a1 and passed six core and six desktop tests. Its first Ctrl+O
did not register [during this trial](../jobs/378765.log.txt). See
[#695](https://github.com/LifeWorks/GROOVE/issues/695). PBS 378766 reused
the identical executable after checking its source, with time for the
initial paint and an additional capture of the chosen file.

The next selection used PBS 376183. The driver captured the [initial
series](series.png), [wheel zoom](zoom.png), [drag](pan.png) and [reset
button](reset.png). Centering zoom on the grid put the nearly constant
trace outside the magnified area. The selection remained intact.
Changed RGB components inside the same chart rectangle numbered 272104,
234604 and 288082 respectively. Exactly zero differed after reset compared
with the initial plot. A [positive log view](log-positive.png), [two
traces](style.png) and [a scrolled grid](scrolled.png) followed.
The [CSV](counts.csv) contains all 1,001 observations in three fields,
including the field hidden in the [display settings](counts.json).
The verifier compared every row against the archived input.

The [large table](large-matrix.png) came from PBS 377049. All 500 destination
sizes and 250,000 integer entries in the [export](transitions.csv.gz) for
[type s](transitions.json) matched the CLI. The table only paints cells
visible in the viewport. The checker decodes observations and screenshots
outside the application. No solver ran for this scenario.
