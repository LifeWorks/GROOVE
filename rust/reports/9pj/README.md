# Distinguish an imported origin from scheduled output

[348636](348636.log.txt) verified the corrected RX1 fields, then
looked for a new manifest at the initial frame. [#392](https://github.com/LifeWorks/GROOVE/issues/392)
records the incorrect observer expectation. The one-rank run from
step 1 to 8 has [eight frame records](events.tsv) and seven new
manifests, from [step 2](manifest-2.txt) through [step 8](manifest-8.txt).
An initial step that already equals the endpoint still writes a manifest.

For the [9pi protocol](../9pi/protocol.md), verify the imported
origin against its serial source or the earlier four-rank manifest.
Require a new manifest at each advance. Keep the original tables with
headers only, and repeat on `6b417b2c`.
