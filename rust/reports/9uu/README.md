# Existing partners gain a new conditional binding product

On `366f9aad` a reaction-only edit can introduce a new reversible
product between existing rigid types in a fixed box or sphere.
The first declaration provides the contact geometry. Further
conditions on the same product can share it. The number of products
in the combined model must equal the two independent counts added
together. This prevents a condition from changing an old contact
with a pending encounter.

[Serial CI](361833.log.txt) passed 949 tests and [the release suite](361836.log.txt)
passed 828. The tests compare a single file and both products added
in series with a complete fresh model. They also retain a preexisting
bond across a rate edit and a second product. See [launches](queue.tsv),
[receipts](receipts.tsv) and the [serial series](../9uv/README.md).
