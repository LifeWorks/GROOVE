# Original Studio viewer contract

The expanded analysis page retains the 0.6.0 XTest client and the
[F6, F7 and F5 test](../../../studio/examples/x11_smoke.rs).
[378756](../jobs/378756.log.txt) failed because ff3ba9e9 moved the
trace name away from the end of the title. In 4703d8d8, [378757](../jobs/378757.log.txt)
observed all three requested fields and a return to the first after
refresh. The driver and [exact checks](../../../pbs/studio_native.sh)
are unchanged. [378754](../jobs/378754.log.txt) also checked a
logarithmic selection and an unsampled 50,000-row export.

[Window](view.png) · [data](counts.csv) · [SVG](counts.svg) · [PNG](counts.png) · [metadata](provenance.json)
