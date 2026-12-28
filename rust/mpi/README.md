# GROOVE MPI commands

For [0.4.1](../releases/v0.4.1.md), see [choosing a layout](../MPI_TUNING_GUIDE.md), [strong and weak scaling](../PARALLEL_SCALING_REPORT.md) and the [native and rsmpi comparison](../MPI_BACKEND_FEATURE_MATRIX.md). Both adapters use the same contact filtering, conflict searches, trial halos and [counters](../src/distributed/metrics.rs). The existing deterministic modes and the separate keyed spatial mode keep their own restart formats.

Set `NERDSS_MPI_STARTUP=1` for rank readiness, solve and finalize durations, `NERDSS_MPI_PROFILE=1` for collective counters, `NERDSS_MPI_BYTES=1` for submitted payload and length fields and `NERDSS_PHASE_PROFILE=1` for inclusive solver phases. These write rank records to stderr. Use `--profile-exchange` in spatial mode for per-step files. See [units and denominators](../PERFORMANCE_BASELINE.md#deriving-the-comparison).

`groove-mpi` distributes the motion of independent particles and fixed groups in reflecting boxes and spheres. It also supports the isolated planar and spherical surface models. It divides the main contact search for point pairs and rigid assemblies among the ranks. It supports sources, removal, internal state changes, supplied starting centers and native restarts. Each rank uses the shared solver. MPI dependencies live in the separate runner workspaces. The serial build remains independent.

The [compatibility guide](../MPI_COMPATIBILITY.md) covers matching `mpicc`, `mpirun`, `mpiexec` and `libmpi`, native and hybrid launchers, Bash, Fish and PBS. Use `GROOVE_OPENMPI=4` or `5` in a Kodiak job to select an installation. Use different Cargo target directories when switching MPI. The new default is Open MPI 5.0.8 when no installation has been selected. Use rsmpi via `rust/rsmpi` for `groove-mpi`. This directory's explicit Cargo workspace builds the direct fallback `groove-mpi-native`. The previous `nerdss-rs-mpi` command still uses that adapter.

See the [P5–P11 review](../reports/9gc/README.md) for the tested models,
remaining differences, processor placement and scaling. The
[replay instructions](../TESTING.md#priority-evidence) cover a change in
rank count, a cross-node restart and fixed four-core comparisons.
Use the [job index](../PRIORITIES.tsv) to distinguish the solver version
from the commit containing each test driver.

## Direct adapter regression on this cluster

For the 23 original validation models use [the full input smoke test](../TESTING.md#all-validation-inputs-at-original-population-sizes). The ten-step job exercises both local modes and switches rank counts at restart.

From the repository root on the login node, [choose Q](../TESTING.md#queue-selection), create `target/pbs-logs` and submit `qsub -o target/pbs-logs/ -q "$Q" -v GROOVE_OPENMPI=5 rust/pbs/mpi.pbs`. It requests a single host with four CPU slots. Inspect `target/pbs/JOB_ID/job.log` using the returned PBS job ID. A successful run ends with `exit=0`. It stores the exact inputs and source code in `source`, a SHA-256 manifest, the generated models in `models`, output directories under `results` and logs of five expected failures. Run MPI only inside the scheduler allocation.

For a custom rsmpi job, prepare the [offline dependencies](../RSMPI_INSTALLATION.md). The example below runs inside such an allocation with the checkout as the working directory and `run` pointing to the job directory. Both output directories must be new.

```bash
source rust/mpi/openmpi.sh
export CARGO_TARGET_DIR="$run/cargo-$GROOVE_OMPI_VERSION"
cargo build --manifest-path rust/rsmpi/Cargo.toml --offline --locked -j1 --bin groove-mpi
exe="$CARGO_TARGET_DIR/debug/groove-mpi"
input=rust/tests/fixtures/rigid/box.inp
mpiexec -np 2 "$exe" -f "$input" -s 123 --until 3 --out "$run/first"
mpiexec -np 4 "$exe" -f "$input" -r "$run/first/restart.rsdat" --out "$run/rest"
```

The example uses unlinked bodies. To constrain two pairs, pass `--links rust/tests/fixtures/rigid/pairs.links` on the first run. The native checkpoint preserves the links. A new link file on restart is an error. Cross-domain groups belong to the rank containing the center of their lowest-ID member. All members move together and the group is reassigned at the next step. An isolated particle's owner is determined by its own center. The MPI executable accepts the [serial command line](../README.md), including inspection, validation, seed and coordinate aliases, `--links`, `--template`, `--legacy-copies`, `--contacts`, `--until` and `--out`. For a continuation, use `-r SNAPSHOT` and optionally `-a FILE`. A new seed, coordinates or links would conflict with the saved state. The restrictions and warnings for `--serial-neighbors` and `--serial-add` also apply here. Reserve those switches for C++ comparisons.

The deterministic bridge accepts supported global models, including gathered 1.4 JSON checkpoints. With `-r RESTARTS/restart6.json`, the reader checks for `RESTARTS/rng_state6` next to the archive. Keep the original file with its companion. If only tagged states are available, explicitly select the rank-zero stream with `--cpp-rng RESTARTS/rng_state6_0_np2` for this two-rank example. Rust uses a single ordered stream and cannot reproduce the interleaved trajectory of the original MPI solver. An explicit seed starts a fresh stream. With no companion or seed a standalone archive starts from seed 1. See [a real transfer](../reports/9adh/README.md). Use native snapshots to move between Rust binaries and retain the same decisions.

For deterministic MPI, all processes must pass the same arguments in the same order and see the same model files. In the default mode each rank must also see the same starting state files. The runner compares length-prefixed arguments before entering any mode, including help. Only rank zero writes query results and simulation files.

## Ownership and communication

Ranks divide the x axis into equal slabs, with closed outer faces. Interior boundaries belong to the rank on the right. The general partition helper also supports uneven cell counts and one halo cell on either side. The independent solver requires no halo records. At the start of a step, the current center determines each particle's owner. A long jump can move it across several slabs before the next assignment.

In the default mode every rank retains the full population, evaluates the same population events in serial order and consumes the same Gaussian draws. For independent particles and fixed groups the owner alone computes the spatial transform. Every step uses an all-gather of message sizes followed by an all-gather of the owner records. All ranks validate and merge in serial slot order. A failure discards the incomplete step. In the default mode each segment starts and ends by comparing target iterations and snapshot checksums across ranks. Rank zero runs the usual output loop. The MPI adapter aborts the communicator on error so that other ranks cannot wait indefinitely for a failed writer.

Messages start with the eight bytes `NRSX 01 00 00 00`, where NRSX is ASCII and the four trailing bytes are hexadecimal. The remaining words are little-endian u64 values. The header holds the model fingerprint, starting iteration, number of ranks, sender and record count. Each record holds the particle ID, type index, site count, center and site offsets. Each coordinate is stored as the bit pattern of an f64. An FNV-1a checksum covers all preceding bytes. The receiver obtains the expected slots and sizes from its own model and checks all coordinates before committing. Checksums detect accidental corruption. Use trusted MPI peers.

For isolated surface motion the owner is chosen before release. Ranks repeat releases to keep the subsequent gap tests consistent, share the same capacity accounting and consume the same random draws. Only the owner projects a new capture or diffuses a free or attached body. The receiver validates the merged surface geometry before accepting the step.

## Contact searches

Use `--contacts 8` to print the initial or resumed contacts within 8 nm as CSV on rank zero and exit. This query consumes no random draws. The same partition is used during the main pair and assembly searches. Each rank indexes local sites and sites within the cutoff on both sides. In the default mode each search rebuilds the index from the replicated population. A site can be on a different rank from the particle center. The rank owning the later site in the traversal emits the pair. The halo can span several slabs.

Contact messages use `NRSC` in place of `NRSX` and population in place of record count. The next three words encode the cutoff bits, assembly flag and contact count. Each record contains two particle ID and site index pairs. The receiver checks ownership, identities, eligibility, distances, lengths and uniqueness, then sorts before selection. Ranks repeat the same event decisions, interaction transforms and overlap retries in serial order.

## Shared motion

Replicated, local and resident runs use the serial independent-particle
transforms. Replicated and resident ranks draw in global order, skipping
state changes and linked bodies before drawing. Only owners apply motion.
Resident ranks index the work by local position before migration, even
after a removal has reused a global slot. MPI calls stay on the main
thread. The MPI-only executable requires no Rayon dependencies.

## Contact searches with local worker data

For point-pair or assembly simulations, add `--local-contacts`. Run this example from the checkout inside a PBS allocation with four MPI slots and the MPI environment loaded.

```bash
model=rust/tests/fixtures/pair
mpiexec -np 4 "$exe" -f "$model/short.inp" -c "$model/contact.txt" -s 123 \
    --local-contacts --until 3 --out "$run/start"
mpiexec -np 2 "$exe" -f "$model/short.inp" -r "$run/start/restart.rsdat" \
    --local-contacts --rank-output --out "$run/last"
```

The [contact-change controls](../reports/9cx/README.md) include a
four-rank run with `--local-contacts` and `NERDSS_MPI_CONTACTS=4`,
resumed on two ranks with two Rayon threads each. The writer handles
a surviving encounter from a different direction using its original
kernel. These tests use deterministic decisions. The distributed
point model has its own [scope](#opt-in-distributed-point-runs).

Only rank zero loads the starting population. It retains the full graph, consumes random draws, applies events and handles overlap retries. At each main search it sends each rank only the site positions in its slab or within the cutoff. This includes the writer's own slab. Workers build a new index, return candidate endpoint pairs and discard their local points. The writer rechecks the pairs, filters assembly rules against current state and restores the same ordering as the serial run. A wide cutoff can send a site to every rank. The writer still needs memory for the full population and routed packets. No speed improvement is assumed.

An `NRSH` request uses the motion header with the destination rank, new step number and global population. It carries the cutoff as f64 bits, then six words per site (particle ID, site, component ID and three coordinates), a site count and the checksum. Assembly uses the particle ID as the component key so the search can find loop closures. Inactive searches send a header with zero population followed directly by its checksum. Active searches respond with `NRSC` records, including an explicit zero count on empty ranks. Workers receive requests with `MPI_Scatterv` and return replies with `MPI_Gatherv`. Each payload collective has a corresponding eight-byte length exchange using `MPI_Scatter` or `MPI_Gather`.

Use `--local-motion` for independent particles, fixed components and isolated implicit surfaces. The local worker options are mutually exclusive and require simulation output. A standalone `--contacts` query still uses the replicated search. Restart files remain portable between the modes and rank counts.

## Limits

The default path replicates memory and performs a global exchange every step. The combined payload must fit a signed 32-bit MPI byte count. No scaling benefit has been established. The C++ MPI restart and trajectory shards are unsupported. The default regression compares to native Rust serial trajectories. The separate C++ MPI comparison has known discrepancies.

The direct binding in this workspace targets Open MPI 4 and 5 on Linux. It uses that implementation's exported predefined handles, checks the wrapper version and obtains the linker search path from mpicc. MPICH uses a different handle ABI. Keep mpicc, libmpi and mpiexec from the same installation. The single-host job uses the selected Open MPI installation and limits communication to its allocated host. Use the [portable adapter](../rsmpi/README.md) with MPICH.

See the [C++ MPI comparison](../TESTING.md#c-mpi-reference) for the separate reference job. The original four-rank state-only example reports a growing population. The Rust runner preserves the original 108 particles through all 40 updates. The ownership diagnostic found 16 duplicated IDs across partitions at step 40. The underlying C++ exchange error remains under investigation.

## Local motion on workers

For independent particles with optional fixed links or a single implicit surface, pass `--local-motion` to the MPI executable. Use the same launch command and fixtures as in the example above. You can omit this option when resuming an existing native checkpoint and add it again after another restart. Queries, pair rules and dynamic assembly models reject this option.

All ranks compare the model fingerprint and target iteration. Only the writer reads coordinates, links or a restart and initializes the simulation. Its validated start iteration is sent to the workers. Rank zero applies population events and draws the translation and rotation for each active body in serial order. It partitions this work by the current center. Rank zero scatters variable-length work packets and gathers the ordered results. Workers receive a single buffer and submit a single reply. For P ranks the two length exchanges logically carry 2P records, down from 2P² in the all-to-all implementation. The actual interconnect traffic depends on MPI. Resident migration still uses all-to-all exchange. Other transports may use the existing `Exchange::route` fallback. A worker needs no persistent particle state between steps. Rank zero retains the full population, output and checkpoint state. It also temporarily holds both old and new states for rollback. This mode still has a central memory limit, and each worker still loads the model and template files.

An `NRSW` request uses the motion header with the destination rank and the number of active bodies. After each particle's site offsets are six f64 bit patterns for the translation and rotation. State labels stay with the writer. An idle rank gets a checked zero-record request. The reply is the usual `NRSX` record. Receivers validate packet checksums, header, record count, type, site count, owner and finite proposals. The writer verifies the expected ID sequence and container bounds before committing. MPI lengths and offsets have signed 32-bit limits in each direction.

When a population contains fixed links, the request starts with `NRSG`. Its count is the total number of particles in the packet. Each group starts with its member count, then all members in ascending ID order and one translation and rotation for the whole group. A free particle uses a group of length one. Free particles consume draws in physical slot order, followed by components in the same order as the serial engine. The owner is determined by the first member, so the other members can be across a slab boundary. Workers recalculate the mass center and use the serial box or sphere transform. Duplicate and unordered members, empty groups and wrong destinations are errors. The writer retains the links across steps and restarts.

For isolated implicit surfaces, rank zero processes release, capture, shared capacity, carrier motion and event logs in the serial order. A capture or release uses no additional motion task. An `NRSP` packet contains only active particles and their prescribed moves. Each pose is followed by one flag word (bit 0 for bound motion, bit 1 for a stored spherical or planar rod carrier) and the translation and angles. The carrier flag preserves the previous behavior when resuming an older v8 checkpoint. [9ez](../reports/9ez/README.md) compares both current formats and the older planar continuation across rank and thread counts. A rank can have no motion even when it owns particles. The writer checks all returned poses, the total occupancy and the updated surface geometry before committing the step.

## Partitioned output

Pass `--rank-output` for additional files beneath the output directory. This works with either motion mode. Ordinary files remain in place. The writer uses the committed frame to determine ownership. A whole component belongs to the slab of its lowest-ID particle. The unused implicit surface pool belongs to rank zero and occupied sites stay with their component. These conventions can differ from the original C++ MPI partition.

| Output | Contents |
| --- | --- |
| `DATA/copy_numbers_time_R.dat` | Rank R's contribution to each column at every reported time |
| `DATA/histogram_complexes_time_R.dat` | Counts of component compositions owned by rank R |
| `DATA/{bound_pair,mono_dimer,observables}_time_R.dat` | Optimized mode. Bonds, cluster sizes and labels on complete components |
| `DATA/{event_counters,transition_matrix}_time_R.dat` | Optimized mode. Cumulative counters and scheduled matrices with lifetime lists |
| `DATA/assoc_dissoc_time_R.dat` | Optimized mode, when enabled. A change belongs to the first endpoint still present at that step |
| `mergeOUT/*_time.dat` | Global versions of the enabled partitioned tables after successful completion |
| `PDB/R_I.cif` | Rank R's centers and sites at iteration I, including the initial frame and the PDB schedule when enabled |

The additional six families use `--nerdss-1.4 --rank-output` in the deterministic solver. The coordinator owns the decision history. Cumulative event counters, transitions, state-change history and lifetimes appear once on rank zero, with zeros or empty lists on other ranks. An event without a surviving endpoint belongs to the coordinator. Instantaneous counts add across ranks. Global files retain the serial order of same-step events. See the [split replay](../reports/9adg/README.md). The separate sharded output contract is described under distributed execution below.

The CIF rows follow the C++ MPI convention. Atom numbers start at one within each file, entity IDs are stable zero-based particle IDs, labels use the first three characters and positions are shifted by half the container width on each axis. Row order is physical slot order. Empty ranks still have headers. This output deliberately excludes ghosts. It is written centrally and may be expensive for large rank counts.

## Direct migration between output frames

For independent particles with optional creation and removal, or fixed populations with permanent links, use `--resident-motion` on all ranks. The flag is exclusive with `--local-motion` and `--local-contacts`. It accepts internal state changes, reflecting boxes, lower-plane diffusion, spheres and supported serial checkpoint exchange. A fixed population requires original template and particle order, with contiguous IDs beginning at zero. Dynamic contacts and implicit surfaces are excluded. Population changes require unlinked particles. Use `--links` on a fresh run to specify permanent connections. Restarts load the same connections from the checkpoint. Restart files remain independent of the MPI mode and rank count.

```bash
mpiexec -np 4 "$exe" -f rust/tests/fixtures/rigid/box.inp -s 123 --resident-motion --out "$run/resident"
```

Rank zero loads the initial state and writes each scheduled output. For fixed populations, the `NRST` version 9 start message carries the model identity, iteration, random stream, state labels in template order, and fixed group membership and mobility. Each rank keeps its own particle poses and replicates the state labels of stateful types and the random stream. For fixed populations the runner checks each template separately, in model order. With multiple ranks, at least 4,096 copies of that type, one site, at least two states and at most one outgoing transition per state, each rank decides a contiguous block of active IDs. Terminal states are omitted in template order and consume no random numbers. Other state changes retain replicated decisions.

For at least four ranks and 65,536 active copies of an eligible type, rank zero advances to each block start once and scatters checksummed `NRSP` v1 messages. Each 2,549-byte packet includes the step, template, destination, offset, cursor and 624 MT words. Smaller jobs advance through each prefix locally. Ranks share accepted IDs in `NRSW` v3 messages with template, model, step, sender and interval checks. The last block supplies the final random state. All ranks must run the same build. These wire changes do not change native checkpoints. In default spatial mode each rank still performs the polar rejection test to preserve serial stream order. Only the owner computes the Gaussian scale and transforms the pose. A particle crossing several slabs goes directly to the final owner via Open MPI all-to-all exchange. A particle staying with the same owner generates no migration record.

For changing populations, the start message includes the next ID, slot order, particle types, internal states and removal order. These data are replicated. In spatial mode each rank replays removal and placement. In resident block mode (`NERDSS_MPI_BLOCKS=1` on all ranks) without parent-dependent creation, worker `1 + step % (size - 1)` samples the entire ordered population update once, including rejected placements. Open MPI broadcasts the length and one checksummed `NRED` v1 message from that worker. It carries the ending MT state, vacant slots and newborn poses and labels. All ranks verify the step, sender, population and ID cursor, apply the changes and keep their own poses. State transitions and slot compaction still run on each rank. New particles remain stationary for their first step. A death removes the previous ID from spatial ownership even if a birth reuses its storage slot. On collection, the writer reorders the poses to the current serial slot order and includes the latest removal order and ID cursor in the checkpoint. This mode still needs memory proportional to the population on every rank.

For [independent parent creation](../reports/9cw/README.md) both resident
modes select the same parents in slot order on every rank. For each
birth, the rank owning that parent supplies its center in an NRPC v1
exchange. Each replica verifies the step, ID and unique owner, then
replays the same placement attempts before moving the remaining points.
This introduces one collective per birth. Use a native checkpoint.

Groups consume a single translation and rotation in serial group order after all free particles. Their membership and diffusion coefficients are replicated. Only the rank holding the lowest ID transforms the entire group. Every member follows the new owner of that ID regardless of individual slab crossings. Members can be interleaved with unrelated particles in a packet, but must arrive together and in order. A partial group, duplicate member or mismatched group mobility stops the run.

`NRSD` packets identify initialization, migration or frame collection and include fingerprint, iteration, group size, source, destination and checksum. Each sender uses increasing particle ID order. For scheduled outputs the writer checks the complete sorted population before serializing it, then releases the global coordinates before the next propagation. This still requires memory for a complete frame on the writer. Default motion still advances the full stream per rank. Rank zero still generates switch prefixes for the scatter. See the [two-host measurements](../reports/482cb62c75ac/README.md) for end-to-end costs. Contact searches using `--local-contacts` retain rank-zero event selection by default. The [four-core comparison](../reports/7a44d4797da7/README.md) includes short runs and a serial baseline. See the [benchmark](../TESTING.md#resident-motion) before selecting a mode.

## Resident motion profiling

Use a uniform executable version across ranks. The v7 startup packet
distributes three options from the writer. All default to off. They change
neither model fingerprints nor native checkpoints.

- `NERDSS_MPI_PROFILE=1` emits one `resident_profile` line per rank on
  stderr. The fields after the tag are rank, elapsed resident time,
  state decisions, polar masks, motion, migration and frame collection.
  Times are nanoseconds. The elapsed interval starts during resident
  decoding. It excludes earlier MPI startup, initial state generation
  and later finalization. Waiting inside a collective belongs to its
  calling phase. Use separate stderr files per rank.
- `NERDSS_MPI_POLAR=1` partitions the polar rejection tests for free
  particles in fixed populations. Each rank tests a contiguous block of
  uniform pairs and shares 64 acceptance flags per mask word using
  checksummed `NRPA` v1 messages. A short batch extends at the next
  untested pair. Each rank consumes the same accepted prefix, advancing
  over remote particle draws by word count. Owners still sample the
  exact motion with the shared serial routine. Group motion and variable
  populations retain the original path. Prefix advancement, local replay
  and the collective have measurable costs. This option is experimental.

- `NERDSS_MPI_BLOCKS=1` selects contiguous blocks with at least two
  ranks, taking precedence over polar masks. For fixed templates, count
  the active translation and rotation axes of free particles in ID order,
  skipping stationary particles and reacted IDs. Linked rigid groups follow
  in their own pass, ordered and owned by their first member. For a varying
  population, use current serial slots. Rebuild ownership after compaction,
  migrate new poses and skip newborn motion. Removals and placements still
  run on all ranks. These modes use `--resident-motion` with the existing
  independent solver eligibility checks.

  Worker `1 + step % (size - 1)` produces the motion stream prefixes
  with one MT pass and a rooted scatter. The state-switch scatter still
  uses rank zero. `NRBC` v1 shares acceptance counts. `NRBN` v1 routes
  Gaussian values across block boundaries and supplies the exact final
  MT cursor and words. The last worker completes a short batch. For an
  overshoot the worker with the last required acceptance advances from
  its starting state to the exact consumed word. The prefix pass and
  occasional replay remain part of motion time.

## Collective timing

Set `NERDSS_MPI_PROFILE=1` on all ranks. Each MPI process prints
`collective_profile RANK FAMILY CALLS NANOSECONDS` for scatter, gather,
all-to-all, all-gather and broadcast. Counts include both length and
payload collectives. Elapsed time inside a blocking call includes waiting
for other ranks. It can overlap work on those ranks, and it overlaps the
resident phase timers. Compare ranks separately. Never sum rank times
as an estimate of elapsed job time. With profiling off the transport
does not read the clock for these counters. All ranks must use matching
versions. The change from all-gather to broadcast is specific to shared
population edits and leaves native checkpoints unchanged.

## Independent point contacts

To test the experimental hand-off, export `NERDSS_MPI_CONTACTS=1` to
**every rank** and use `--local-contacts`. A startup tag disagreement is
rejected. The isolated startup uses `NRSI` v5. Use the same binary revision
on all ranks. For bulk pairs whose endpoints each have one candidate,
the writer partitions the ordered list into contiguous chunks. Each
nonempty step uses one scatter and one collection of `NRDC` v4 packets.
An empty step sends a marker. Workers evaluate encounter probabilities
and weights with the shared kernel and previous history. The writer
checks each reply against the request checksum, restores serial order
and interleaves acceptance draws with motion. Conflicts, planar reactions
and rigid selection stay local to the writer. Native checkpoint bytes
are independent of this setting.

Set `NERDSS_MPI_CONTACTS=2` on all ranks to distribute competing
candidates as well, including axial and planar point reactions and
rate-change restarts. This uses `NRSI` v6 and `NRDC` v4. Rank zero
consumes random draws and resolves conflicts in serial order. A
candidate that loses a partner before its turn is discarded. A deferred
kernel is reevaluated only if its turn arrives. The profile reports
`candidate_contacts` for this mode. See the [six model comparisons](../reports/9bo/README.md).

Set `NERDSS_MPI_CONTACTS=3` with `--local-contacts` to rotate the
population update among workers for point pairs with births or removals.
Each step sends live point IDs, types, states, positions, links and the
random stream to one worker. Counters, histories and output clocks stay
on the writer. The worker selects removals and parents, places new
particles and returns the changes and cursor. It sends random words
only after a refill. For observed edits NRPE version 3 adds signed deltas
in label order. Unobserved updates keep version 2. The writer applies
decrements from coupled releases after these updates. The
[9de comparisons](../reports/9de/README.md) exercise the returned counts
across a four-to-two rank continuation. See the [payload measurements](../reports/9cg/README.md). The other contact work follows mode 2.
Models without population channels use mode 2 directly. The profile line
`population_edits STEP OWNER BIRTHS DEATHS` uses absolute step numbers
across restarts. This experimental option adds one scatter and collection
per active step. See [9by](../reports/9by/README.md).

Set `NERDSS_MPI_CONTACTS=4` with `--local-contacts` to also distribute
competing point selections. Workers return their first accepted candidate
in list order. The writer advances the random stream through the global
winner. Each `contest STEP SLOT CONTACTS WORKERS WINNER` profile row uses
a one-based winner position, or zero when none wins. Forced selections
and deferred probabilities stay on the writer. Each contest introduces
another collective round. See [9cd](../reports/9cd/README.md).

[Repeated point edits](../reports/9fq/README.md) exercise mode 4 on
four ranks and two hybrid ranks. A serial prefix can pass to a
worker with a different thread count. Keep the same ordered list of
edits and the same neighbor and fiber options after each change.
[Rigid-body continuations](../reports/9fw/README.md) cover five
edits, two-site label counters and compartment transfers. They
compare serial, Rayon, MPI and hybrid results on each input path.

With `NERDSS_MPI_PROFILE=1`, sum `isolated_contacts`, `reweighted_contacts`
and `contact_batches` separately. For the 512-step case, 10,062 contacts
use 512 rounds. The [9bc timings](../reports/567d38852001/README.md)
show less overhead than individual sends. Serial remains faster on both
tested workloads. Keep the options disabled by default.

See [9bb reactive and block timings](../reports/9df5cf2ce0dd/README.md),
[9ba timings and constraints](../reports/ea5cc6e5f4f2/README.md)
and the [profile and restart evidence](../reports/16a045d51067/README.md)
and [PBS commands](../TESTING.md#cluster-guard-and-motion-profile).

## Legacy neighbor messages

For a capture of one C++ neighbor send at revision `8159fc9` on a
little-endian LP64 host, run the following offline from the repository root.

```bash
cargo build --locked --offline -j1 --bin nerdss-data
d=rust/tests/fixtures/mpi_wire
target/debug/nerdss-data mpi-wire "$d"/wire-*.bin
target/debug/nerdss-data mpi-wire --topology "$d/wire-1-Left-20.bin" "$d/wire-0-Right-20.bin"
```

Both modes decode and re-encode each message and compare all bytes.
The default prints counts even when the graph is inconsistent.
`--topology` also resolves global IDs within each file and stops on the
first inconsistency. It adds four columns before the filename.

| Column | Meaning |
|---|---|
| bonds | Reciprocal explicit site pairs with both endpoints present, counted once |
| external_members | IDs named by a complex but absent from the molecule list |
| external_sites | Transmitted sites bound to external members |
| lipid_sites | Sites with the implicit lipid marker −3 |

The [Rust API](../src/legacy_wire/topology.rs) preserves message order.
`complex_index` carries the current complex ID during transmission.
`complex_id` and sender-local indices can be stale. A member outside
the message keeps its ID. Each local fragment of a partial complex must
have a bond to an external member. The remote site's state and any links
among absent members remain unknown.

Default and topology modes process each send separately. None of these
modes can establish ownership, recover RNG or encounter history, or produce
a restart. The native Rust MPI transport uses its own protocol.

### Applying a sequence of sends

Use `--merge` with files in receive order. Start with a complete
neighborhood. In this example, the first message supplies molecule 0,
which is absent from the second message. The two directions here are
fixtures for receiver behavior, not a recorded run of a single rank.

```bash
d=rust/tests/fixtures/mpi_wire
target/debug/nerdss-data mpi-wire --merge "$d/wire-1-Left-20.bin" "$d/wire-0-Right-20.bin"
```

The last three numeric columns count resident molecules, complexes and
explicit bonds after each update. The example goes from 62 to 63
molecules while retaining one bond. An incomplete first send fails.

[Neighborhood](../src/legacy_wire/receiver.rs) resolves links before
committing the update. A failed update leaves the previous records and
topology intact. Molecule slots survive a join or split. New molecules
append in arrival order. An explicit `retain_complexes` call drops whole
groups and rebuilds the slots. The command has no ownership or departure
information, so its counts accumulate across messages. They do not
estimate the population on a live rank.

### Migrating legacy neighborhoods

Call `Neighborhood::redistribute(cells, width, world)` collectively on complete, disjoint authoritative records. Ranks must agree on the x grid and box width. The lowest molecule ID determines the owner of a group. A slab seeing any member in its one-cell halo or interior gets the entire group. Preserve only `RankNeighborhood::owned` as input for the next round. The ghosts are refreshed at each call. Legacy owner fields remain original sender metadata.

The [MPI example](examples/wire_migration.rs) replays captured C++ data and applies controlled translations among Rust ranks. [9bp](../reports/9bp/README.md) records the results. This path runs separately from simulation checkpoints and the native MPI solver.

For a round with selected joins or splits, call `RankNeighborhood::react_and_redistribute` on the previous result before moving its members. Use the same grid. The owner of the lowest molecule ID among the reactants submits a complete product message per event. Other ranks participate with an empty slice if they have no events. All input groups must be visible, and new group IDs must be globally unique. A split can reuse one old ID. Each old owner compares the claimed inputs with its authoritative records and rejects competing claims. The returned set includes all unaffected groups and refreshed ghosts. See [9bu](../reports/9bu/README.md) for the cross-rank test.

### Directed neighbor rounds

Every rank calls `Exchange::neighbors` once per round, including empty
owners. Send at most one payload per remote rank. An empty payload is
equivalent to omitting that edge. Receivers get nonempty messages in
ascending source order. Self, duplicate and invalid destinations fail the
round. Propagate any error out of the transport callback so the whole
team stops. The Open MPI implementation currently reuses routed length
and payload collectives. See the [P7 contract](../reports/9ch/README.md).

### Three-dimensional point domains

Build a `distributed::space::Grid` from box widths and rank counts along
x, y and z. Interior faces go to the positive cell. Rank numbers advance
along x first. Supply each `Domain` with only the groups whose lowest-ID
member is in its cell. Call `refresh` collectively before the first query.
`advance` applies the local motion callback once per owned group and then
routes complete bodies directly to their new owners. Each site supplies
its own search halo. A contact belongs to the spatial cell of its
lower-ID endpoint. [P8 snapshot checks](../reports/9ci/README.md)
cover empty owners and groups wider than a cell.

### Opt-in distributed rigid assemblies

For a supported rigid assembly, `--distributed 2x2x1` assigns bonded
components to the cell of their lowest particle ID. Initial placement
can use `-s 123 -c FILE`. The [region controls](../reports/9ih/README.md)
describe how neighboring components run the serial site kernel with
separate random streams. These trajectories depend on the seed, step
and region leader. They can differ from serial trajectories.

Keep each output directory separate. Use `--rank-output` to request
per-rank counts, observables, complex JSON and CIF according to the
input schedules. The last column of `particles-RANK.tsv` lists the
rotated offsets, state, partner ID and partner site at each site.
Check merged poses with `nerdss-data domains --ranks 4 DIR` and
changes with `nerdss-data changes --ranks 4 DIR`. Use
`-r DIR/restart-STEP/manifest` with the same model to resume on
another grid. The new grid must have one cell per MPI rank.
`--rebalance 2` moves the cuts every two steps. For populations
concentrated along a diagonal, use `--rebalance-hierarchical 2` to
[split each slab separately](#conditional-cuts). `--profile-exchange`
measures the solver exchanges separately from repartition and output.

When requested, rank zero writes `transition_matrix_time.dat` on the
serial schedule, including both segment edges. Each active template
uses a one-byte flag during an accepted step. Only at output times
are the contributions to the matrix and lifetime bins combined.
Samples within each size bin are sorted by duration for partition
invariance. Clocks migrate with members. Unedited models with
transition tables use NRAM2, other fixed assemblies retain NRAM1.

For [rate edits](../reports/9iq/README.md), supply the original input
and the complete ordered list of rate files when resuming, for example
`-f model.inp -r step/restart-4/manifest -a hold.inp -a fast.inp`.
The checkpoint can come from the original model or a previous prefix
of those edits. NRAM3 records the current input and the rates that
produced pending encounters. Saving again before a physical step
preserves that distinction. Disabling a contact removes its previous
probability even if a later file enables it again. Changing only the
release rate leaves each existing bond in place until its next visit.
One dense contact region can still concentrate work on one process.

#### Explicit membrane points

An explicit membrane point belongs to the lower face of the box. It
can own its soluble partners as a single connected component. Use
the grid and restart options above. This path covers localized dimers,
the three-template network and [one or several soluble catalysts](../reports/9lu/README.md).
The single catalyst's total follows from terminal plane states. For
several catalysts the regional decision increments the corresponding
label on that rank. A later migration can separate the count from
the original molecule. Merge all ranks with `nerdss-data observables`
to obtain the physical total, including any current bonds sharing a label.
You may [add more catalysts](../reports/9ma/README.md) between saves.
Repeat all addition and rate files in their original order on every
rank. A restart can change both the grid and the number of threads.
New labels start at zero. A previously declared transition period
survives each batch unless the parameters specify a new one.

[Three successive conversions](../reports/9nj/README.md) use separate
regional streams, including after a grid change at step five. Save
every owner's history and reuse the seed. The [same samples](../reports/9nl/README.md)
can also be compared to a serial reference using `--serial-neighbors`.
This flag applies to the serial comparison only. Matching regional
layouts do not imply a pathwise match to serial. Of 16,384 starts,
only 13 regional histories reached the final state in ten steps.

[Mixed starting states](../reports/9oo/README.md) follow the
original global particle IDs through owner changes. Preserve the
initial declaration and its order across all restarts. When a label
is shared by two conversions, count U lost and Q gained relative
to the initial mixture. The [deterministic layouts](../reports/9on/README.md)
also share one checkpoint between engines.

A [state-specific attachment](../reports/9nw/README.md) can cross a
domain boundary, move as one complex and release after repartition.
The [three edits](../pbs/anchor_release.py) address the U and P rules
separately. For a restart at three, give every rank the same edit
sequence, including the earlier U file. Observe the bond on the
owner of the whole component. A binding across a face and a later
migration are separate events.

Implicit surface resources require a separate population protocol.

#### Spherical compartments in a reflecting box

Give every template its inside or outside flag. A reversible passage
pairs one outside type with one inside type. Each participating type
has one partner. Several pairs can coexist with residents and with
same-side binding. Run with `--distributed` and the same `-c` coordinate
input as the [serial examples](../reports/9li/README.md). For
`-r restart-STEP/manifest`, repeat the full sequence of additions
and rate files in order. Both templates of a new passage must be
declared together. Place new particles on their declared sides and
use their appended IDs to follow [entry and exit](../reports/9oc/README.md)
after a [grid change](../reports/9nz/README.md). Check [new partners](../reports/9oh/README.md)
on both ranks before merging bonds. For a cut before observation sampling,
the [merged table](../DOWNSTREAM.md) contains just the labels.
A transfer preserves the particle ID. It changes the type and
moves the center to the other side of the compartment before migration.

The last two fields of the per-rank events table are specific to
compartments. Each `passages` item gives the outside and inside type
indices, site count and two activation flags for entry and exit. Each
`transfers` item gives a particle ID, old type and new type. Colons
separate the fields and commas separate items. A dash means no
transfers. Only the region leader publishes the final decision, even
when the next pose belongs to another process. Keep every events file
alongside the pose samples when using `nerdss-data domains` or
`nerdss-data changes` with a sparse trajectory.

#### Adding soluble rigid templates

Resume the same original model with all previously applied files,
followed by the new files in order. For example, pass
`-r parent/restart-1/manifest -a hold.inp -a D.inp -a E.inp -a fast.inp`.
A template addition declares fresh types with two to 64 sites and at
least one member each. The corresponding .mol files belong beside
that addition. Binding rules in this batch must include a new type.
A separate reactions-only file can add a new binding product between
existing partners, including during creation and removal. Include its geometry,
rates and conditions. See [9uw](../reports/9uw/README.md) and
[9uy](../reports/9uy/README.md) for continuations from one to four ranks.
During turnover the [surviving IDs](../reports/9vc/README.md) can
have gaps. A new product on existing templates does not start another
ID range. [Later bindings](../reports/9ve/README.md) can still join
particles across owners.
A new one-way
state change can also refer to a [previously declared site](../reports/9la/README.md).
The combined rules must remain unambiguous. Template batches support
soluble assemblies in a reflecting box or sphere without a compartment.
A fixed parent without transition
tables can acquire sources and losses through an addition. After this
change save NRAM4 and keep the full input sequence on restart. The
[distributed controls](../reports/9kg/protocol.md) cover both a bound
and a free parent.

New IDs follow input order. The random placement stream uses the saved
seed, absolute step, particle ID and trial number. If sites clash the
later new ID moves. Old bodies keep their poses, site order and bonds.
Only new transition tables start at the insertion step. Use the same
ordered input prefix even after an immediate save. The NRAM3 manifest
identifies the writer and any earlier rates used for pending encounters.
The [four continuation cases](../reports/9iv/README.md) also show how
to add E several steps after D.

A parent already using sources or losses may receive further templates.
Keep all earlier files, including the original declarations if their rates
were subsequently set to zero. For each such batch, the NRAM5 manifest
appends its first ID after the live count. The same sequence follows the
history writer in each NRAS v5 header. Rank reassignment checks the
declared copy ranges and the source types active between consecutive
batches. The [two-addition tests](../reports/9ki/README.md) cover
independent schedules on the same saved state.

A [conditional release](../reports/9jb/README.md) can have multiple
association rates selected by an auxiliary site. Give the product one
consistent release action even if a rate entry names the partners in
reverse order. Switching the auxiliary site of a bonded member does
not release its other site. The archived example changes the auxiliary
rate at step 1 and the catalytic rate at step 3. Load both ordered rate
files with the two-rank step-3 manifest to continue on four ranks.

#### Sources and removal of soluble rigid bodies

Use at most one zero-order source and one free-body sink per
template. The source and sink may select [different soluble templates](../reports/9jr/README.md).
Each [fixed partner](../reports/9ji/README.md) can
have a different site count and can bind or dissociate. Use at least
two sites per template and disable transition tables on all of them.
The sink type can disappear while other types remain. For different
types, event records give `source_kind`, `source_sites`, `sink_kind`
and `sink_sites` separately. Each added ID belongs to the source.
A removed ID must belong to a sink. With [multiple sinks](../reports/9ka/protocol.md),
the two sink columns become one `sinks` field. It lists comma-separated
`kind:sites` pairs in declaration order. If there is no source, both
source columns contain `-`. Keep the same order and site counts on all
ranks when merging sparse output. Use the same input syntax as in
serial bulk turnover.
The [distributed tests](../reports/9iw/README.md) include three through
seven sites in a reflecting box and a sphere. Use a template without
transition tables. A sink only acts on unbound bodies whose sites
match its state pattern at the start of the step.

For [multiple sources](../reports/9kd/protocol.md), each event row gives
`sources` and `sinks` as ordered `kind:sites` pairs. An empty sink list
is `-`. The `birth_counts` column repeats the same global count for each
source on every rank. Its first row is all zeros. Process new IDs in
ascending order using these counts. The owner reports its local
`created_ids` only. This also identifies short-lived members between
trajectory frames.

The absolute step, seed and declaration position determine each source
count. Position zero uses the original stream. The retirement
draw also uses the old particle ID. New IDs increase monotonically,
including after a step with no surviving members. For placement, ID
modulo rank count selects the process that draws the trial pose. The
seed, step, ID and trial number determine the pose. A newborn can
participate in reactions and diffusion starting with the next update.
Repartitioning a committed component preserves all of its IDs.

A [catalytic release](../reports/9jd/README.md) may switch either
endpoint to P. Specify a matching free change with `rxnLabel`, and
refer to it with `coupledRxnLabel` and `kcat` on the binding rule.
A free change rate of zero restricts activation to the catalytic
path. A P-specific sink can act on the newly released body starting
with the following step if all sites are free.

NRAM4 saves the live count alongside the next ID and the rate history.
Keep the manifest and every shard together, including empty owners.
Supply the original model and resume with `-r DIR/restart-7/manifest`.
The new layout can have a different number of ranks. For event and
trajectory files see [merging variable populations](../DOWNSTREAM.md#merging-bond-changes).

For [changes of several rates](../reports/9ix/README.md), repeat the
original reaction expression. Supply `rate` for each source, removal
or free switch. Supply both association and dissociation rates for
a pair. Order the files chronologically after `-r`, including the
prefix already present in the checkpoint. An immediate save records
the new input identity. A subsequent file can turn a contact back on
without restoring its discarded survival probability.

### Opt-in distributed point runs

Use `--distributed 2x2x1` on four ranks. The three positive numbers
specify the x, y and z grid dimensions. This mode accepts centered
single-site points in a reflecting box or spherical container, with free diffusion,
[population edits](#distributed-population),
[independent state changes](../reports/9dp/README.md), multiple
reversible bulk pair rules and [release-coupled changes](../reports/9dr/README.md). Bulk pairs accept isotropic
[rotational diffusion](../reports/9fa/README.md), one rule per unordered
pair of type and site state, and no transition tables. A zero rotational
diffusion coefficient on one partner locks the direction of the bond.
The two centers determine its direction after migration or restart.
The [P11 comparison](../reports/9fb/README.md) covers translation and
rotation against the serial solver and theoretical means. See [state-dependent pair selection](../reports/9dq/README.md). The maximum cutoff sets the halo extent. Each
type pair uses its own rate, contact radius and release probability.
See [three competing rules](../reports/9dj/README.md) and the
[four-point ensemble](../reports/9dk/README.md). The [contact ensemble](../reports/9dt/README.md)
covers both initial states and a one-way change followed by binding.
Use the deterministic
modes for comparisons requiring the serial draw order.

[Explicit lower-face points](../reports/9fc/README.md) support planar
and mixed pairs in a reflecting box. Use centered sites, intrinsic
rates and zero rotation for each planar partner. In mixed models
every pair rule has one soluble and one surface participant. With
constant counts, the [stateful checks](../reports/9ic/README.md)
cover free and release-triggered transitions, both directions of
the mixed constraint and changes of grid and rates at restart.
The owner preserves the exact lower z coordinate and rounds only bound
surface mobility. Rank output and changed-grid restarts use the existing
[point formats](../reports/9fe/README.md). The [9fd comparison](../reports/9fd/README.md)
passed 27 of 28 intervals. The mixed free R paired displacement
comparison remains unresolved under #208. A [separate 65,536-seed
experiment](../reports/9ff/README.md) passed 21/21 intervals.

The [reactive scaling example](../reports/9if/README.md) runs a bulk
pair with 1,024–4,096 particles. It compares merged trajectories, global
dimer counts and events across one and two nodes, including the hybrid
executable. See [the commands](../TESTING.md#reactive-strong-and-weak-scaling)
for the timing and communication measurements.

[Axial points](../reports/9fg/README.md) can react along the same x
track or bind a soluble point in 3D. Use the [serial model
settings](../README.md#reversible-axial-points). Supply
`--independent-fibers` both at launch and on resume for closely spaced
independent lines with axial pair rules. The distributed owner checks
both fixed coordinates for axial partners. A soluble point can bind on
another line after release. A bound pair keeps both transverse coordinates.
Distributed release leaves the points at contact.
[One-way bonds, explicit state guards and fixed x offsets](../reports/9zp/README.md)
use the same point inputs. Ownership follows the center. An axial offset
is read from the template on every owner, including after a rank change.
The particle table reports centers. Use the template offsets for sites.
The [axial comparison](../reports/9fh/README.md) passed all 28
intervals for free and bound motion and reaction counts with 32,768
seeds per model. The [sparse trajectory checks](../reports/9fi/README.md)
also cover event logs between samples.

Inside a reflecting sphere the grid partitions the enclosing cube.
[Free points and dimers](../reports/9fj/README.md) reflect at the curved
wall. Bulk reactions use the same encounter kernel as in the box.
See [near-wall intervals](../reports/9fk/README.md). New independent
points use [uniform volume sampling](../reports/9fl/README.md) with the
new ID’s stream. This mode covers bulk motion inside the sphere.

Initialization uses the serial input and placement routines once on rank
zero. The resulting groups are scattered. Each ordinary step evaluates
the corresponding encounter kernel on the lower-ID endpoint's owner. Each
successful proposal has a random priority. Endpoints vote for the lowest
priority, breaking ties by partner ID. Only mutual votes produce a bond or a contact change.
For a [state change on contact](../reports/9ds/README.md), both sites
stay free and move to contact while conserving the pair's mass center.
The target owner applies the new state. A conflict at either end
cancels both moves and the state change, including across domains.
The event contributes to proposals and signed observables, with no
entry in the bond log. A dimer's
owner samples release and moves retained dimers as rigid bodies. New
bonds and released endpoints skip motion. Overlapping free sites retry
motion up to ten times, then revert if needed. A conflicting release
is canceled. A free site selected for a state change skips diffusion
and a second state change. It can bind immediately with its new state.
The owner and its neighbors reproduce that decision from the
step and particle ID on channel 3. The original owner counts the change
once even when its partner takes the dimer. Release-coupled changes draw from
channel 4 using both IDs. Reverted changes keep their original states
and contribute zero to cumulative observations. Each rejection round shares a one-byte convergence flag.

The distributed SplitMix64 stream starts from the unsigned seed and folds
in the absolute step, first ID, second ID and channel using one SplitMix64
output XOR each field. Channel 0 samples capture and priority, 1 samples
release and 2 samples motion with the retry index replacing the second ID.
Channel 3 samples independent state changes using zero for the second
ID. A body's first ID
is its smallest member ID. Stream keys follow the IDs.
Previous encounter distances and weights travel with the smaller ID.
Initial ID ranges identify each original type. NRDS v2 adds
the peer state at encounter time, so the previous kernel can be
reconstructed when the partner has left the halo.

Each rank writes particles-R.tsv with positions and reciprocal partner IDs
and events-R.tsv with local counts. Sum association and release columns
across ranks. A cross-domain capture contributes one association. See the
[P9 checks](../reports/9cj/README.md) for the exact fixture and limitations.

### Distributed population

For [independent point models](../reports/9du/README.md), a rank draws
removals first, then at most one child per remaining parent. A successful
parent and its child skip motion and switching in that step. A free
source adds its own points after parent placement. Observations include
the model's initial contribution once, then the signed events on each
rank. The initial IDs follow template order. Never reuse a removed ID.

[Pair removal](../reports/9dv/README.md) also draws the free sink first.
All ranks refresh their halos after free removals. A coupled removal
uses the release draw on channel 4. It becomes final only after both
endpoints pass conflict resolution. A restored dimer keeps both members.
An accepted break can still name a point removed at the same instant.

For [births with binding](../reports/9dw/README.md), sample the child
around its free parent or the lower-ID member of the intact dimer
before movement. The dimer can release or move later in that update.
Keep new particles and their free parents fixed for that step. The
deciding owner exchanges trial positions. A trial within the reaction
radius of a free partner with a lower ID must retry, even if that
partner is also retrying. A failed round after 1,024 attempts cancels
the batch. Repartitioned v4 restarts query the distributed ID index for
the kind of each remote encounter partner.

[P11 population samples](../reports/9dx/README.md) cover ten updates
with one parent on three layouts and a changed-grid continuation.
All 32 paired intervals passed the prespecified comparison. Multiple
parents have separate deterministic placement tests.

Channels 5 and 6 use the particle ID and zero-based rule index within
the removal or parent list. Channel 9 uses those parent keys to place
the child at creationRadius and retry outside the box. To assign IDs
in ascending parent order, ranks exchange selected IDs by contiguous ID
range. A two-way prefix scan exchanges one birth count and one removal
count in each direction, doubling the stride each round. The resulting
IDs return to the deciding owners. A failed first placement propagates
in the same [allocation scan](../reports/9dy/README.md), before any rank
commits its edits. Channels 7 and 8 respectively draw
a Poisson count using zero and a source index, then coordinates using
the new ID and the source index. Every rank computes the same count.
Only one rank draws each position. Migration follows the usual rule.

Population models use NRDS v4 and NRDM4. The manifest and shards store
the next ID and current live count. They also preserve signed local
counters for models without named site states. The resume operation
redistributes live IDs for duplicate detection and checks the total
before constructing the new domain. A fully empty population may resume.
See [sparse output](../DOWNSTREAM.md#files-from-spatial-owners).

### Distributed checkpoints, output and load balancing

With `--distributed`, use `-r DIR/restart-STEP/manifest` to continue a
segment. Give a fresh output directory and the original input. Omit seed
and initial coordinates. Grid dimensions and worker counts may change.
Supply schedule and rate changes as ordered `-a FILE` options. Preserve
the previous rate files in order when resuming an edited run. A schedule
by itself keeps the model identity. A reversible bulk point rate edit
writes NRDM5 and NRDS v5. These carry the identity of the table used by
the last completed update. Repeated edits without motion preserve its
survival probabilities. Turning off a reverse contact direction retires
its free encounters, even if another file re-enables it before the
next step. New contacts formed afterward use the re-enabled rule. See
[ordered edits](../reports/9dz/README.md) and [reactivation](../reports/9ec/README.md).

For [point additions](../reports/9ea/README.md), give the complete ordered
list of earlier additions and rate edits before any new files. The
checkpoint must match a prefix of that list. NRDM6 and NRDS v6 include
the history rate identity, the batch count and the first ID of each
batch. A batch is placed at the saved step, in stable ID order for
conflicts. The owners check simultaneous proposals and prior particles,
including bound sites. Later births may leave gaps between batches. The
new owner receives the final position, and new observation labels start
at zero. A larger interaction range also changes the halo.

A [binding edit](../reports/9vg/README.md) on two resident point types
uses its own reactions-only file. The owners update their halos at
the new interaction range and reject overlapping free partners before
advancing. A binding edit alone leaves the template batch count
unchanged. [Two template insertions and three binding edits](../reports/9vi/README.md)
produce only two new ID ranges, even with intervening births and losses.

In a [spherical container](../reports/9fm/README.md), every trial is
inside the sphere before conflict resolution. A rejected proposal
continues with the next draws for that ID. For [planar additions](../reports/9fn/README.md)
the new owner retains the lower-face coordinate on every retry. A
mixed model draws three coordinates for each new soluble point. The
previous rates stay with surviving encounters across edits.
[Axial batches](../reports/9fo/README.md) keep each old line fixed
while new axial points draw only x. Even if search regions intersect,
points on distinct axial lines skip each other.

Each scheduled checkpoint and final frame writes shards, including
empty partitions. For fixed populations, stateless models retain NRDS
v1 and NRDM1. A fixed population declaring site states uses NRDS v2 and
NRDM2 unless it includes a contact switch. Contact switches use v3 with signed cumulative counters. If a
switch preserves a compatible encounter, the lower endpoint carries the
previous rule for the next survival calculation. A second zero before
the group size marks histories carrying one-based source rule indices.
Zero in that field uses the current rule. Rank zero publishes the
manifest last. Keep all shards with it. Ranks read distinct subsets, verify IDs and rebuild halos.

```bash
nerdss-data domains --ranks 4 DIR > merged.tsv
```

For stateful inputs, the per-rank trajectory and merged output include
a final `state` column. It contains the zero-based index in the template,
or zero for a type with no state list. States travel with particles.
Cumulative labels instead count events at their deciding rank, plus the
serial initial value on rank zero. On resume each old shard contributes
its counters once on the rank that reads it. Sum the simultaneous files
with `nerdss-data observables` to compare histories across layouts.

The merge command checks per-rank counts and reciprocal partner IDs,
then orders by absolute step and particle ID. Continuation files include
the saved frame with zero new events. Drop one copy of that frame when
joining segments. To repartition every N steps use `--rebalance N`.
Each rank contributes three 512-bin histograms of member-weighted anchor
coordinates. New cuts approximate marginal quantiles. Empty owners remain
valid. The grid starts uniform on every resume.

#### Conditional cuts

Use `--rebalance-hierarchical N` in place of `--rebalance N` for
spatial point or rigid assembly runs. Choose one option and a positive
interval. Each x slab gets its own y boundaries, and each resulting
column gets its own z boundaries. With only one split axis both
options use the marginal method. At each split level one owner per
parent combines sparse, member-weighted 512-bin histograms. In total
the team publishes one fewer cut than the number of ranks. Halos
intersect every neighboring partial face in reach. Component members
stay together on migration. A single large component or a concentration
within a histogram bin can still leave uneven populations.

The [diagonal test](../reports/9iu/README.md) puts 512 particles in
one corner. The four-rank peak at step 2 falls from 512 with fixed
cells and 256 with marginal cuts to 128 with conditional cuts. Extra
exchanges at repartition can cost more than the saved work. Compare
`partition_ns` and total `step_ns` for the intended workload.

Use `--rank-output` to write `DATA/copy_numbers_time_R.dat` and
`DATA/histogram_complexes_time_R.dat` at the segment boundaries and
every timeWrite steps. Each rank writes its own `PDB/R_STEP.cif` at the
start. With pdbWrite enabled, it also writes scheduled and final frames.
Only owned particles contribute. Requested labels automatically enable
`DATA/observables_time_R.dat` even without this flag. Labels are sorted,
and multiple distinct labels omit step zero. See the [merge and join
commands](../DOWNSTREAM.md#files-from-spatial-owners).

Set `assocDissocWrite = true` for `DATA/assoc_dissoc_time_R.dat`.
Each deciding owner records the [committed changes](../reports/9dm/README.md)
at every step, including unsampled steps. The owner was the rank holding
the lower ID at the start of the step. Its output uses reactant order.
Empty logs are valid. A restarted segment begins without changes.
Use [nerdss-data changes](../DOWNSTREAM.md#merging-bond-changes) to merge
these logs even with a sparse trajectory.

With `bondedComplexWrite = N`, each owner writes `COMPLEXES/R_STEP.json`
for bonded groups at positive multiples of N after the starting step and
at the final step. A rank with no bonds writes an empty array. This works
independently of `--rank-output`. The [serial format](../README.md#bonded-complex-json)
defines group membership and coordinate conventions.

With `--nerdss-1.4 --distributed XxYxZ`, rank zero also writes
`COMPLEXES/STEP.json` at these same steps. Each bonded component occurs
once, ordered by its lowest stable member ID. Positions use the full box.
Read either the global file or the per-owner files for a step to avoid
double counting. Only the scheduled frames collect the bonded payloads.
See the [whole-box and restart checks](../reports/9acq/README.md).

For `RNGwrite = true`, the distributed stream state is saved in complete
native checkpoints. This can generate additional shards. The default
archive period is `max(1, nItr / 10)` with integer division. Set
`checkPoint` to select an explicit period. Restart, archive and final
writes at the same step share one manifest. Resume from the manifest
as above. See the [schedule tests](../reports/9dn/README.md).

`traffic-R.tsv` reports step time, total exchange time, outgoing neighbor
payload bytes, messages, rounds, one-byte convergence calls, before and
after load and repartition time. Repartition and file I/O are outside
step time. Set `NERDSS_MPI_PROFILE=1` to include per-family backend
call counts and nanoseconds for the entire invocation in each rank's
stderr. [P10 evidence](../reports/9ck/README.md) includes a migration split.

### Exchange timing

Add `--profile-exchange` to `--distributed` on every MPI or hybrid
rank. Each rank writes `exchange-R.tsv` with one row per completed step.
Join it to `traffic-R.tsv` on step. The counters exclude initialization,
checkpoint operations, repartitioning and output. The option can be
changed on restart and is independent of `NERDSS_MPI_PROFILE`.

| Column | Measurement |
| --- | --- |
| alltoall_calls, allgather_calls | Count and payload calls for neighbor routes and convergence flags, respectively. |
| idle_routes | Neighbor rounds in which this rank neither sent nor received any payload. |
| pack_ns | Transport layout preparation, send packing and receive preparation. |
| post_ns | Time issuing nonblocking collectives. |
| wait_ns | Time in the immediately following MPI_Wait, including MPI progress. |
| unpack_ns | Time splitting received payloads into messages by source. |

The default path uses blocking collectives. The timing option keeps the
same schedule and completes each request on the initiating thread before
starting another. MPI may select different algorithms in these modes.
Use the ordinary mode for scaling. Waiting includes data movement and
does not measure peer idleness in isolation. The four intervals are
subsets of `communication_ns`, which also includes neighbor routing and
adapter work. Encoding solver records before entering the exchange falls
outside these intervals. Durations use the local clock on each rank.

### Mixed MPI peer test

[The peer example](examples/legacy_peer.rs) runs alongside the original
C++ record methods in a dedicated MPI test. For a message merged from
different senders, call `Message::apply_cpp_class_fields` on a copy to
predict the class-wide counters on reserialization. Normal neighborhood
application retains the sender fields. The test uses the Rust transport
schedule on both sides. It does not provide a shared time loop with the
C++ executable. See [the 24 replies](../reports/9co/README.md).

### One motion peer per slab

[PairedSlabs](../src/legacy_wire/peers.rs) uses the first n ranks as
owners and the next n ranks as C++ pose peers. Construct it only on
the Rust owners. The same view implements `Exchange` for
`Neighborhood::redistribute` and `RankNeighborhood::react_and_redistribute`.
Each route or gather on this view requires one team route with idle
contributions from the C++ ranks. A call to `exchange_poses` dispatches
the primary records and receives the replies in two further routes.
Keep this schedule synchronized on both sides.

Only the local primary records go to a motion peer. An empty slab sends
an encoded empty record set. A pose reply carries the sender tag and
class-wide counters. The Rust owner checks membership and reaction
fields, then redistributes the returned records and builds new halos.
Commit joins and splits separately on the affected owners. The
[mixed MPI example](examples/legacy_domains.rs) and [9lm](../reports/9lm/README.md)
demonstrate this sequence for a controlled path. A C++ motion peer
requires the paired test protocol. The stock executable cannot join
this communication group directly.

#### Alternating free translations

Use one [SlabDiffusion](../src/legacy_wire/diffusion.rs) per Rust
owner. `translate` advances the primary groups in global ID order.
The stream stays with the slab. For a C++ turn use
`PairedSlabs::exchange_translations`. All ranks first dispatch the
owner records, then the time step in microseconds as a little-endian
double followed by the LP64 GSL state. Receive the updated records
and state in that order. Idle owners participate with empty record
sets and keep their generator. Redistribute the updated primaries
after either kind of turn.

For a fixed-grid continuation of this substep, retain each slab's
primary records and `gsl_state()`. Restore with
`SlabDiffusion::from_gsl` and rebuild the halo. The [test peer](../tests/legacy_diffusion.cpp)
uses original class methods and GaussV. [9oj](../reports/9oj/README.md)
and [9ok](../reports/9ok/README.md) cover both restart directions.
Full solver recovery also requires the model, rotation and reaction
history.

#### Free rigid steps on a slab

For a complete group in box coordinates use
`SlabDiffusion::rigid_motion` or `PairedSlabs::exchange_rigid_motion`.
The peer receives the same two requests, with a one-byte value of
1 before the dt and GSL block. Draw the nonzero translation axes
in xyz order and then the nonzero angular axes. Apply the rotation
around the old group center. Rebuild the mass center from member
positions in stored member order. Supply the original coefficients
for the next step. This free proposal leaves boundary handling,
reaction decisions, temporary coordinates and status changes to
the owner. Redistribute after committing each step.

The [62-group](../reports/9os/README.md) and [dimer-only](../reports/9ot/README.md)
tests use 8159fc9 Complex::propagate for the C++ poses. Their
fixed-grid cuts store the primary records and GSL stream for each
owner, including empty slabs.

### Original rank restart files

See [the legacy entry point comparison](LEGACY_ENTRY.md) for historical file selection, coordinate handling, active outputs and exact commands. Add `--mpi-inclusive` to run or resume through the original MPI final iteration `nItr`. Without that flag the deterministic MPI program uses the same `nItr - 1` endpoint as serial Rust. Neither option reproduces the original duplicate state trials.

At `8159fc9`, src/io_mpi/write_output.cpp disables periodic rank
restart output with `if (0)`. EXEs/nerdss_mpi.cpp writes the rank file
during startup when loading an existing restart. The 320 neighbor messages
from PBS 316182 exercise ownership exchange. They do not contain a complete
periodic checkpoint for every rank. Use a Rust native checkpoint for
deterministic MPI or the manifest and its complete shard set for
`--distributed`. No conversion from a collection of original rank
restart files has been validated.

### One-owner original MPI checkpoints

The [9ou archive](../reports/9ou/README.md) contains both original
single-owner inputs and the paired files through step 12. For an
extracted stock directory, import a worker cut as follows on PBS.

```bash
mpiexec -np 4 "$exe" -f model.inp --import-cpp frame_5.dat --cpp-rng state_5.gsl --resident-motion --until 11 --export-cpp --out workers
```

Pair both files from the same run and step. [9oy](../reports/9oy/README.md)
compares full deterministic trees across layouts. The original MPI
schedule tries free state changes twice ([#389](../reports/9ox/README.md)).
Expect a different random cursor after advancing. This test does not
combine records from multiple original owners.

### Start independent domains from a serial point checkpoint

For centered single-site points with or without dynamic pairs, choose
one serial source and a new seed on PBS. The first two commands below
are alternative starts. The third resumes the first on fewer ranks.

```bash
mpiexec -np 4 "$exe" -f model.inp --distributed 2x1x2 --import-native saved/restart.rsdat -s 19 --until 8 --out first
mpiexec -np 4 "$exe" -f model.inp --distributed 2x1x2 --import-cpp frame_5.dat -s 19 --until 8 --out text
mpiexec -np 2 "$exe" -f model.inp --distributed 1x2x1 -r first/restart-8/manifest --until 11 --out tail
```

Rank zero reads the serial file. Workers agree on the model, grid,
seed and source before scattering. Absolute step, point IDs, positions,
states and named counters carry over. The new distributed random stream
uses the seed, step and identity. Omit `--cpp-rng` and initial placement
flags on conversion. See below for pending `-a` batches. Manifest restarts restore the distributed
seed directly. [9pc](../reports/9pc/README.md) covers both files from
the same origin and three manifest layouts. Use a deterministic worker
mode when the serial sequence must continue.

[9pk](../reports/9pk/README.md) includes point sources, sinks and
parent-driven births. At a positive step after possible removals, use
native or serial text with RX1. Both preserve surviving IDs and the
next unused ID, even with no surviving particles. Repartitioning
keeps the cumulative counts from the serial prefix. A new manifest
appears at each scheduled advance and at the endpoint.

[9pm](../reports/9pm/README.md) extends this conversion to dynamic
point dimers. The lower particle ID owns the complete dimer. Every
free encounter travels with its lower endpoint, including the
partner state and the previous reaction channel for a contact switch.
Use the same unedited input on all workers. A fixed link has no
dynamic pair rule and cannot be imported here. Keep deterministic
workers for the serial random sequence and its release order.

[9pn](../reports/9pn/README.md) covers eight original network files,
six reflecting-sphere files, four planar and mixed files, and a
labeled homodimer. Use `--until` equal to the stored step to publish
a distributed manifest immediately. Continuing it on a new layout
retains the old contacts and the new distributed seed.

### Contact states and turnover at a serial cut

[9pr](../reports/9pr/README.md) covers 153 imports with contact-state
changes, switches on release and changing populations. The first
frame and the state of the encounters come from the serial save.
Later comparisons use the same new seed and absolute step on each
layout. Repartitioning must preserve the signed labels, encounter
sources, bonds and population cursor. [9ps](../reports/9ps/protocol.md)
includes an additional check for obsolete free encounters when
another pair wins the vote.

The [9pt comparisons](../reports/9pt/README.md) retire 218 obsolete
encounters. [9pv](../reports/9pv/README.md) compares 10,098 rank
steps. A selected endpoint is reported to its former neighbors in the
first trial halo. The final conflict decision precedes pruning, so a
retry cannot reintroduce the old records. A contact change may retain
the history with its own selected peer.

[9py](../reports/9py/README.md) verifies a return to a plane point's
starting state before a change of worker count. The cumulative
observations survive even when the initial and final populations
are identical. See [9pz](../reports/9pz/README.md) for the separate
deterministic worker comparisons.

[9qg](../reports/9qg/README.md) accepts two paths from one explicit
plane state to a common endpoint. The test covers a single acyclic
split and rejoin. It replays both the direct and delayed conversion
through a different grid, two rate edits and a step-five restart.
Check labels against the path as well as the current occupancy.
All 144 pairs of equivalent layouts match.

[9qh](../reports/9qh/README.md) verifies deterministic execution.
[9qi](../reports/9qi/README.md) compares independent streams with
serial compatibility mode. All 17 intervals pass with both routes
active. [9qj](../reports/9qj/README.md) confirms the first 128
serial paths against stock.

### Start independent domains from serial rigid bodies

Use a matching input accepted by the spatial assembly solver and
supply one serial origin and a new seed. For example, on PBS use
a step-one native cut, or substitute `--import-cpp cut/restart.dat`
for `--import-native cut/restart.rsdat`. If the run writes a step-five
manifest, it can then be resumed on another grid.

```bash
mpiexec -np 4 "$exe" -f model.inp --distributed 2x2x1 --import-native cut/restart.rsdat -s 5489 --until 5 --rank-output --out first
mpiexec -np 2 "$exe" -f model.inp --distributed 1x2x1 -r first/restart-5/manifest --until 10 --rank-output --out tail
```

The root reads the single serial file. Rank agreement on model,
seed, grid and source precedes component distribution. The imported
absolute step and pose determine the first frame. Subsequent steps
use distributed streams. A native file must match the model identity,
including its neighbor mode. Do not combine the import with a GSL
state, coordinates or another restart. Rigid origins accept the
ordered edit list described below. [9qm](../reports/9qm/README.md)
checks both formats at steps one and four. Text records contain
absolute sites and can differ from native offsets at the last digits
([9qn](../reports/9qn/README.md)).

### Apply pending edits on import

For a rigid origin, supply the same ordered list of `-a` declarations
that you would supply to a manifest restart. If the source was
already written after the first rate change and batch, include
both files again. Only the remaining changes run. For example
on PBS, with a serial text writer at stage two, run

```bash
mpiexec -np 4 "$exe" -f model.inp --distributed 2x2x1 --import-cpp cut/restart.dat --cpp-stage 2 -s 123 -a hold.inp -a D.inp -a E.inp -a fast.inp --until 10 --rank-output --out updated
```

Native input identifies its writer directly. For unmarked text
with ambiguous history, count rate files and batches from zero
for the base input when specifying `--cpp-stage`. Schedule-only
files do not count. New owners place the pending members after
distribution. [9qr](../reports/9qr/README.md) compares that path
with edits at a manifest. Point imports use the same convention
for a single serial source with edits.

[9qs](../reports/9qs/README.md) also covers the empty population,
persistent IDs and signed cumulative counters from a native or RX1
origin. For resident partners supply the original compartment file.
[9qt](../reports/9qt/README.md) checks native and TX1 inputs with
both channels paused or reopened on the receiving domains.

### Point imports with pending edits

Pass the same ordered list used by the writer followed by any
new edits. For example, a text origin written after one rate
file and one new batch can take a second batch on four owners.

```bash
mpiexec -np 4 "$exe" -f model.inp --distributed 2x2x1 --import-cpp cut/restart.dat --cpp-stage 2 -s 17 -a first-rate.inp -a batch1.inp -a batch2.inp --until 10 --out continued
```

For point text with a PC1 marker, leave out `--cpp-stage`.
Rank zero identifies the writer before reconstructing the prefix.
An explicit stage must agree. Unmarked point text defaults to
stage zero. Supply the index for later unmarked stages. A file
that only changes the schedule does not advance this index.
See [9vz](../reports/9vz/README.md). For native input use
`--import-native cut/restart.rsdat` and leave writer selection to
the reader. Rank zero restores the applied rates and first IDs.
Owners place the remaining members using the distributed seed.
[9qv](../reports/9qv/README.md) compares this with adding at an
unedited manifest and restarting on a new decomposition.

The [9rc comparison](../reports/9rc/README.md) reconstructs the
stale entries removed from the dynamic addition histories under #396.
Each of the 5,571 old entries points at a bound partner. Event and
frame digests are unchanged in these two cases.

[9rd](../reports/9rd/README.md) verifies all 1,680 step rows against
84 rank totals, all 21 shard rows and 620 raw monitor rows on both
revisions. Consult [9rj](../reports/9rj/README.md) for the corresponding
system holds and replacements in the live regression.

### Plane launch and history comparisons

[9ro](../reports/9ro/README.md) keeps the Open MPI local directory
control separate from the 704-row production comparison. In
[9rp](../reports/9rp/README.md), the 27 changed trajectory tables
have differences in five overlapping encounter counts and two kinds
of digest. Compare rank files before assigning those digest changes
to the contact-history update.

### Contact history comparisons

The 9pa and 9qa common revisions agree on the saved physical trajectories
in [11 fixed](../reports/9ru/README.md) and [18 dynamic tables](../reports/9rv/README.md).
Of the 15,206 entries retired after partners acquired a bond, 6,056
crossed owners. Keep the [communication totals](../reports/9rd/README.md)
separate from saved encounters. Five [paired session runs](../reports/9rz/README.md)
gave identical tables. This does not establish why earlier MPI jobs
stopped (#246).

### Edited point origins and tenth scaling comparison

[9sd](../reports/9sd/README.md) retains 220 distributed segments after
#412. [9qa](../reports/9qa/README.md#statistics-and-scaling) records
all scaling measurements, including a single-thread four-rank speedup
below one on the rigid case. The conditional cuts reached ideal peak
load on that correlated input. Use the full placement and timing files
for comparisons with other allocations.

## Point transition output

For centered single-site pairs, a tracked template has one clock per
component, including components in which the template is absent. The
clock moves with the group and travels with the larger endpoint's vote.
Only committed reactions update cumulative matrices and lifetime bins.
An ordinary step exchanges one byte of agreement for each required
pair of tracked templates. A step without an event needs one byte.
Rank zero collects counters at the first and final observations and at
the requested `transitionWrite` interval. Lifetime bins in
`transition_matrix_time.dat` are sorted by duration.

Tracked pairs use NRDM7. The manifest extends the rate and addition
metadata with the last observed change of each tracked type. Each
shard holds local matrix and lifetime contributions followed by the
groups and their clocks. On repartition each previous shard is read
once. An imported serial origin contributes its accumulated tables
on rank zero only. Untracked pairs retain the earlier formats.

### Point transition statistics during additions

In distributed point runs the owner records sizes, last transition steps
and lifetime samples. Shards retain clocks for moved groups and the
output merge sums integer matrices and sorts samples. A new type starts
its clocks at the addition step for existing groups. New singletons
start at their birth step. Enabling tracking leaves poses and counts
unchanged in [9sp](../reports/9sp/README.md). For a single shared
contact and free observable the first printed row is zero. Independent
population-only runs keep their original initial value
([9sn](../reports/9sn/README.md)).

Use [independent counts](../README.md#independent-free-counts-for-shared-point-observables)
only on the original distributed `--import-cpp` command. The root reads
`--cpp-free-counts FILE` before distributing point groups. The distributed
manifest and shards contain the resumed counters, so omit this file
when reading `-r`. [9ss](../reports/9ss/README.md) records the original
three orders across both geometries.

### Planar point changes

[9sx](../reports/9sx/README.md) exercises all three assignments of
a centered planar catalyst or substrate. The 60 Rust inputs include
swapped participant order. For stock step-one cuts, use only the 32
completed mixed parents. The direct four-rank reader agrees with a
native one-rank start using the same new distributed seed. All 424
segments also check planar height and contact histories.

### Independent rates and new stateful types

Use the original input and supply all `-a` files in declaration order.
A one-way contact accepts its own on-rate. See [9tf](../reports/9tf/README.md)
for two-rank hybrid cuts continued on four ranks. A fixed-population
addition can declare free changes on its new type. The original owner
of the shared baseline contributes it once, including when a label
begins at the added copy count. Transition clocks for new types start
at the addition. To retain that frame as a checkpoint run to the
addition step before continuing. See [9tm](../reports/9tm/README.md)
for examples with changed layouts.

### Startup timing

Add `--profile-startup observe` or `--profile-startup sync` alongside
`--profile-exchange` and `--distributed` on every rank. Both modes
write `startup-R.tsv` after the run. Each row gives rank, starting step,
mode and four nanosecond fields for the wait before opening files,
opening and headers, the initial frame, and the wait before stepping.
The first frame can include an immediate checkpoint on a pause.
Observe introduces no synchronization. Sync adds two empty exchanges
before step timing and works on empty owners. Compare [9tp](../reports/9tp/README.md)
and [9ts](../reports/9ts/README.md) for the latency of these operations.
Neither mode changes the step numbering or the P11 acceptance window.

### Point dimers in more than one class

When a fixed point model can form bonds in at least two dimensions,
the rank event file records six additional counts after `migrated_dimers`.
The three `formed_` fields (3d, mixed, 2d) precede the three `broken_`
fields in the same order. They count successful changes on the
responsible owner. Moving a complete dimer between owners produces
neither event. The first frame reports the actual population and zero
changes, even when starting from a bound state.

Run `nerdss-data dimer-events --ranks N DIR` to sum the counts in a
segment. Its columns give the step, live dimers, total formations,
total releases and the six class counts. Use `domains` for coordinates
and `changes` for the optional bond log. [9tx](../reports/9tx/README.md)
compares the three views across checkpoints and changed rank counts.

The [two lower-face additions](../reports/9tz/README.md) start
from a soluble pair on step one. Imports from serial text and native
checkpoints use the same distributed seed. On a manifest restart
repeat every prior `-a` in the same order. Changing grids between
batches or to resume immediately after a rate change retains all
old particles, states and bond classes.

A [rejected release](../reports/9ub/README.md) leaves each rank's
bond count, release class and event log unchanged. Only the owner
of the original dimer records a committed split. The `dimer-events`
reader checks the class totals against the per-owner counts.

### Resident passages and coupled rate changes

A complete new passage can connect previously unpaired residents
at a restart. Preserve the order of the original types and supply
all prior additions when changing grids. [9ul](../reports/9ul/README.md)
reconstructs every wall crossing by particle ID and verifies all
six identities in the merged regions. [9ui](../reports/9ui/README.md)
checks the free, catalytic and contact rate histories across owner
changes, including the case with a bond before the first edit.

A restart can also add same-side bindings between two existing
compartment types. [9up](../reports/9up/README.md) covers a full
addition or two separate additions, before any step and with
occupied sites at step one. [9ta](../reports/9ta/README.md) gives
the P7–P11 profiles for the preceding common solver. The three
changed worker digests concern serial absolute reaction numbers.
[9ut](../reports/9ut/README.md) replays their independent check.

### Axial edits on existing tracks

A restart addition can introduce an axial channel. Before the first
step owners exchange the distinct transverse coordinates needed for
each new axial rule. This check includes compatible partners outside
the x halo. Nearby tracks need `--independent-fibers` on all ranks.
Keep a native or sharded checkpoint for these runs. After activation
the usual halo and ownership rules apply. [9vk](../reports/9vk/README.md)
checks 560 frames through capture, suspension, release and resumption
on one, two and four owners including hybrid transitions.

### Conversions on resident points

A new catalyst can convert an existing point. Add the geometry
and both states to the reaction declaration. Free recovery is a
separate declaration. Keep at most one free change per input
state, and apply a later rate edit in its own file. All owners
take part in the edit, including empty ones. The copy baseline
for recovery is counted once. A free change can precede a bond
or a contact conversion on the same site during one owner step.
When motion cancels that proposal the two changes roll back together.
The previous contact kernel can supply the survival factor after a rate
edit. See [the owner restart comparison](../reports/9wd/README.md)
and [the decision replay](../reports/9wf/README.md).
