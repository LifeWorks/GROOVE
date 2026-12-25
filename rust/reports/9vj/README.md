# Axial activation between previously declared species

Commit `4f27666d` supports a new axial or bulk-to-track point
binding on existing templates. The initial checkpoint carries the
original writer, including when an addition first enables the
independent-track option. The ordinary mode checks separation
across every pair of compatible tracks regardless of x distance.
On multiple owners, each sends the distinct transverse coordinates
of its second-reactant tracks to one peer per round on activation.
Empty owners take part. No track exchange is added to ordinary steps.

[Serial CI](362982.log.txt) passed 955 tests and the
[release suite](362993.log.txt) passed 834. See [launches](queue.tsv)
and [receipts](receipts.tsv). The [activation tests](../../tests/fiber.rs)
include two nearby tracks separated by 200 nm along x.
The initial rate suspension check is separate in [9vk](../9vk/README.md).
