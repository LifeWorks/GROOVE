# First free CD conflicts on return to C++

[363454](363454.log.txt) used the [original solver and jobs](queue.tsv)
and retained all [input digests](inputs.tsv) and the [six cases](sources.zip).
The [protocol](protocol.md) compares each step with its own incoming
checkpoint. Each row below holds for both orders of the rate edit.

| Issue | Track | History and seed | First differing XYZ | Closest free CD IDs | Stock nm | Replayed Rust nm | First count / MT difference |
|---|---|---|---:|---|---:|---:|---|
| #442 | C | history 11 | 6 | 11, 21 | 1.311769 | 2.067905 | 7 / 7 |
| #442 | C | release 11 | 7 | 11, 22 | 1.652188 | 3.648598 | none / 8 |
| #443 | D | release 19 | 10 | 13, 16 | 1.987460 | 6.021085 | none / none |

In [frames](frames.tsv), `same` records agreement of counts, XYZ,
and MT state in that order. The first differing frame in each case
has `101`. The C++ free distance drops below the 2 nm binding radius.
Rust retains the previous free positions when the completed move
still has a conflict, as in [binding.rs](../../src/binding.rs).

In [one-step controls](replay.tsv), 22 earlier frames match both
paths. All six first differences reproduce the continuous Rust result
after reading the preceding serial checkpoint. Four next steps reject
the conflicting C++ parents. The other two conflicts are at the final
frame. All ten later steps from nonconflicting C++ parents match
the stock path. This preserves the strict [9vl](../9vl/README.md)
failures. CD has no release rate here. Keep #80 separate.
See the [Git replay](../9vo/README.md).
