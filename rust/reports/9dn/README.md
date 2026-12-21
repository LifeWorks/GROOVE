# Bonded snapshots and stream archives on spatial owners

The spatial runner previously accepted two output requests without
honoring them. [#152](https://github.com/LifeWorks/GROOVE/issues/152)
now uses the shared serial archive cadence. A native NRDM1 manifest
and NRDS shards contain the seed, absolute step, IDs, encounter history
and positions for keyed streams. The serial GSL format describes a
different generator. Only one archive is written when periods coincide.
The default cadence is active when RNGwrite is enabled. An explicit
checkPoint works with either setting.

For [#151](https://github.com/LifeWorks/GROOVE/issues/151) the spatial
writer shares the JSON formatter and sampling schedule with the serial
writer. The first test on `757b64c` counted all five groups at step 3.
The serial empty-frame control exposed [#153](https://github.com/LifeWorks/GROOVE/issues/153).
Only three groups had bonds. The corrected test also requires empty
arrays for free diffusion. PBS 317281 and 317282 passed the first tests,
illustrating why the independent membership check matters.

PBS 317283 ran solver and driver `86b8c35` on capybara. Six models,
two seeds and eight layouts yield 96 segments with 2,328 trajectory
frames. The driver independently reconstructs the full expected JSON
objects from reciprocal partners, particle types and positions. It checks
the half-box shift, identity rotations, exact sigma, unconstrained angles,
local indices in reactant order and the absence of free particles.
[Snapshots](snapshots.tsv) cover 1,320 arrays with 849 dimers. 670 arrays
are empty. The 762 manifests and 2,238 shards include explicit periods
of six, default periods of three and restart periods of eight.

A four-rank step-6 archive resumes on two hybrid ranks with repartitioning,
and separately on a four-rank grid ending immediately. A step-7 restart
still checks an extra endpoint between scheduled outputs. [All frames](output.tsv)
match the single-rank trajectory. The original [event rows](events.tsv)
and [join hashes](joined.tsv) match 9dm. See [commands](../../TESTING.md#spatial-snapshots-and-streams).

The corrected revision passed 606 serial checks in 317284 and 517
overlapping functional checks in 317286. PBS 317287 at `8fbfb61` verified
the original files against the archived digests and both pairs of
test logs.
