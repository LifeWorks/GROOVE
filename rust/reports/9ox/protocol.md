# Distinguish the two first-order state checks in stock MPI

Use only fresh runs with the two 9ou inputs. Start 108 independent
particles at seed 123 on one rank, record twelve steps, and compare
to the direct stock records in Git. Observe each free state before
both calls, after the general first-order check and after the dedicated
state check. Count the separate U to P and P to U outcomes and
establish whether the second check changes any particles already
changed by the first.

Compile a second diagnostic copy with the state flag disabled only
during the general call. Keep the dedicated call and all other
actions. Compare one- and two-pass copies to the Rust serial path from
the same fresh input. Include absolute time, copies and GSL records
on the first eleven steps. Preserve nonmatching paths and any effects
of local traversal order. Run only in the PBS source directory,
without altering the original source tree. The protocol does not
repeat any original checkpoint returns.
