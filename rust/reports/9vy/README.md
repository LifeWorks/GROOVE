# Automatic point writer selection on rank zero

Solver `b108030a04fcd9b61429ead8efc37ff2090ca3ca` addresses #447.
Before reconstructing the writer's model, rank zero reads PC1
from the cutoff field using the serial decoder. A user-supplied
stage must agree. Keep the original unmarked default and reject
undeclared writers. The later full import still validates channels
and history before distributing any groups.

[364476](364476.log.txt) passed 960 tests and
[364485](364485.log.txt) passed 839. The new two-owner test
`point_contact_text_selects_its_writer_before_scatter` includes
base, disabled and restored rates. A schedule between the edits
does not advance the index. At each cut the native, inferred text
and explicit text paths produced identical files at step three.
Both participants rejected a wrong stage and rank zero reported
the conflict. See [the real MPI runs](../9vz/README.md).
