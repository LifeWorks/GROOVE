# Verify point-worker serial numbering in 9ta

Keep the three changed results in the complete comparison and its
Git replay. Compare 9ra with 9ta on the two population suites and
the sphere suite. Check all six worker table digests against the
reviewed inventories. Require equality of all fields except the
full directory digest, including the native restart digest.

For each affected directory verify all file signatures. Read the
original model and the second addition (D) to locate both bindings
and every population declaration. A reversible binding takes two
absolute slots. A population declaration takes one. Require that
the old C++ text uses bindings first, the new text uses input order,
and the relative IDs and every other byte agree. Preserve both
versions of each directory plus all tables and the relevant inputs
for a separate replay from Git. Report an error on any other change.
