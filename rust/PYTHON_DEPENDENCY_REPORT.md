# Python dependency accounting

[0.5.0 resolutions](reports/studio06/audit/profiles.tsv) · [S04 resolutions](reports/studio06/profiles/profiles.tsv) · [Direct extras](reports/studio06/profiles/direct.txt) · [Resolver and import inventory](tools/studio_dependencies.py)

## Isolated Linux x86-64 installations

PBS 378506 and 378516 used CPython 3.12.8 with the same offline wheelhouse.
Count each selected third-party distribution once, excluding pip, GROOVE
and post-install test tools. Sizes cover the selected dependency wheels
in bytes. Download caches, unpacked files and the extension itself are
separate. The development extension used debug settings. Only paired
release builds may be compared for artifact size or speed.

| Profile | 0.5.0 count | S04 count | 0.5.0 bytes | S04 bytes |
|---|---:|---:|---:|---:|
| base | 0 | 0 | 0 | 0 |
| analysis | 6 | 6 | 68,946,897 | 68,946,897 |
| plots | 15 | 15 | 93,841,502 | 93,841,502 |
| notebook | 49 | 49 | 108,931,455 | 108,931,455 |
| compat | 51 | 51 | 151,975,878 | 151,975,878 |
| movie | 52 | 2 | 181,474,115 | 36,642,779 |
| simularium | 64 | 31 | 179,274,511 | 121,286,152 |
| desktop after S07 | 55 | 16 | 274,335,828 | 168,445,873 |
| full | 84 | 84 | 337,522,121 | 337,522,121 |

The [desktop resolution](reports/studio06/desktop/profiles.tsv) in PBS 378572
uses 39 fewer packages and 38.6% fewer dependency bytes.
Movie needs 50 fewer packages and 79.8% fewer wheel bytes. Interchange
saves 33 packages and 32.3% of bytes. A single full extra now expresses the
installer union directly in wheel metadata. It retains the reference
package. A separate OVITO environment remains necessary where scientific
dependency versions conflict. Test-only pytest, build-only maturin and the
compiler are outside the runtime count. The [detailed lists](reports/studio06/profiles/profiles.tsv)
identify indirect dependencies by subtracting the selected direct extras
from each resolution. Extras overlap. Do not sum rows.

## What changed at runtime

At [the tag](reports/studio06/audit/edges.tsv) and
[the S04 checkpoint](reports/studio06/profiles/edges.tsv) the shipped Python
modules still have 18 literal provider import statements, one dynamic
root loader and five explicit calls to provider operations through the
adapter. Loader calls rise from six to seven, plus three distribution
presence checks. Retained compatibility paths account for the explicit
provider calls. The independent profiles never load that package. This
distinction prevents counting deferred imports as removed dependencies.
The [installed profiles](reports/studio06/profiles/) and [paired media
outputs](reports/studio06/media/) exercise the paths that actually changed.

Following S07, [the inventory](reports/studio06/desktop/edges.tsv) still
contains the same 18 provider imports and five operation calls. Seven loader
calls and four presence checks select the appropriate preserved controls.
There are no provider imports executed in the tested standalone desktop.
