# Regional transfers through a spherical compartment

Solver [097ec2e8](https://github.com/LifeWorks/GROOVE/commit/097ec2e85ae7e3193e0ef98e564248023fcbb8ed)
extends rigid spatial partitions to the 9li geometry. A regional trial
reports transfers only after it commits. Repartitioning moves the new
template and the original ID together. A checkpoint reader permits
only that ID's two declared types after the initial step. The reader
also verifies the side of the wall for every loaded center. See the
[usage notes](../../mpi/README.md#spherical-compartments-in-a-reflecting-box).

The [queue](queue.tsv) and [receipts](receipts.tsv) include five
zero exits. Test scopes overlap.

| Job | Tests | Coverage |
|---|---:|---|
| [346929](346929.log.txt) | 3 | Shard identity, sparse event merger, wrong direction and disabled rates |
| [346934](346934.log.txt) | 51 | Spatial ownership, migration and reuse of shards |
| [346935](346935.log.txt) | 14 | Rigid regions including the new 2 to 4 to 1 to 3 rank continuation |
| [346937](346937.log.txt) | 825 | Serial CI |
| [346939](346939.log.txt) | 714 | Functional suite |

The simulated transport compares canonical body records with one and
four owners. See [9lk](../9lk/README.md) for Open MPI and hybrid results.
The serial TX1 reader and the live NRAM shard reader remain distinct.
