# Installing Studio 0.6.0 compared with 0.5.0

[PBS 378582](reports/studio06/performance/) · [Resolved 0.5.0 set](reports/studio06/performance/0.5.0.tsv) · [Resolved 0.6.0 set](reports/studio06/performance/0.6.0.tsv) · [All sizes and trial ranges](reports/studio06/performance/summary.tsv)

## Choose a profile

| Profile | External Python packages | Offline MB | Installed disk MB | Local install seconds | Cold staging and install seconds |
|---|---:|---:|---:|---:|---:|
| Base | 0 → 0 | 1.253 → 1.304 | 16.27 → 16.44 | 1.980 → 1.982 | 1.979 → 1.978 |
| Desktop | 55 → 16 | 275.59 → 169.75 | 781.32 → 451.24 | 5.708 → 3.852 | 5.724 → 3.862 |
| Movie | 52 → 2 | 182.73 → 37.95 | 594.39 → 117.06 | 4.953 → 2.380 | 4.981 → 2.377 |
| Full | 84 → 84 | 338.78 → 338.83 | 975.52 → 975.69 | 6.609 → 6.618 | 6.662 → 6.663 |

Values go from 0.5.0 to 0.6.0. A megabyte here is 1,000,000 bytes.
Local installation time decreased 32.51% for desktop and 51.94% for
movie. Disk use decreased 42.25% and 80.31% respectively. The local
wheel sets shrank by 38.40% and 79.23%. Simularium installation now
resolves 31 packages instead of 64. Their compressed dependency wheels
alone total 121.29 MB compared with 179.27 MB. No separate timed
Simularium installation was added.

The release-mode wheel grew by 50,471 bytes from 1,253,126 to 1,303,597
bytes (+4.03%) with the extra adapters and migration tool. Base disk use
grew 1.06%. The full environment still uses the pinned original provider,
so it retains its 84 packages and near-identical install time. For the
smallest independent viewer, the optional optimized Rust executable in
this measurement was 12,521,712 bytes. It requires a graphical system and
is separate from all profiles.

## Method

[The paired experiment](STUDIO_PERFORMANCE_REPORT.md) used 64 fresh
virtual environments. Profiles and the complete dependency closure came
from the same local 91-wheel pool with both projects' exact metadata.
The full 0.5.0 environment used the union of its original extras. The
0.6.0 full profile supplies the equivalent set. The installer verifies
requirements and versions on every run. Each measured operation includes
environment creation, offline pip installation and validation. There are
no network timings.

Cold staging starts with an empty wheel directory and includes copying
all selected wheels there before the install. For local trials the files
are already present in a local directory. Both disable pip caching.
Neither procedure clears kernel disk caches or estimates first internet
download latency. Allocated file blocks include the virtual environment
and pip. Symlinks, logs and installed lists are excluded. The raw table
also supplies logical file sizes and per-trial staging times. A candidate
rebuilt at a later source revision has its own checksums and sizes.
