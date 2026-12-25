# External site tests in the spatial solver

The first comparison uses `1d80ef3`. Retain the [earlier turnover](../9iw/README.md),
[two-site](../9jh/README.md) and [coupled release](../9jd/README.md)
data. [336360](turnover.tsv), [336364](two/turnover.tsv) and
[336362](catalytic_population.tsv) cover 312 segments. 336366 and
336368 reproduce the four [mixed](../9ji/README.md) and [rate](../9ix/README.md)
tables. The temporary diagnostic in 336370, 336373 and 336371 preserves
all seven segment, component and decision tables byte for byte.

[Six cases](first.tsv) changed. Each first difference has a measured
site contact in the proposed pose. See the [protocol](protocol.md).

* At step 4 of both [ordinary](single_contacts.tsv) and [two-site](two/contacts.tsv)
  creation, the two centers are 2.537117 nm apart. The second
  component has a free reactive site 0.625427 nm from another
  particle, below the 0.729108 nm binding radius. The proposal
  is rejected. Both histories have zero bonds on this step.
* At step 8 of the four [ordinary controls in the release suite](catalytic_contacts.tsv)
  the centers are 2.344098 nm apart. Site 3 of the moving member is
  0.872078 nm from site 0 of the third particle. The first component's
  1 nm test rejects that proposal. One bond still forms with another
  partner. The component records distinguish these histories even
  when the bond count is unchanged. Duplicate diagnostic evaluations
  of one pose count as one physical decision.
* The two sphere histories affected by the intermediate wall change
  in [9jl](../9jl/README.md) now agree with the original 9jd data.

## Restarts

[336375](review/336375.log.txt) and [336376](review/336376.log.txt)
replay 30 and 18 segments from three-rank step-7 cuts. Only the two
`birth_box` cuts need new shards. [336378](review/336378.log.txt)
reuses all 36 original two-rank step-1 cuts, reproducing 72 later
segments, 324 component records and 504 output digests. The historical
step-7 cuts in 336379 and 336380 still reproduce all 48 original
continuations. See the [review receipts](review/receipts.tsv),
[producer receipts](receipts.tsv) and [commands](../../TESTING.md#soluble-joins-and-third-particles).
