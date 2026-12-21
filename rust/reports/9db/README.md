# 9db · Contact observables

Solver `fc2723ea1b7c86478d9a9ebc4ccbf4afe1bec646` and driver
`6dcbcc83fd351c0eea8d78945e8242dbb1e09753` ran on capybara.
PBS 317161 passed 584 serial workflow tests, including the exact
replays from [9da](../9da/README.md). PBS 317165 passed 495 release
tests. The two sets overlap. See [commands](../../TESTING.md#signed-contact-observations).

PBS 317163 applied observer labels to 80 [previous inputs](../9cx/README.md)
from 317103. The 64 pure motion cases do not participate. An accepted
forward change adds one and an accepted reverse change subtracts one.
In these single-target examples the net equals the change from the
initial value of the last state. The separate irreversible channels count
each direction up from zero. [Results](results.tsv) include all seeds.

| Geometry | Runs | Forward | Reverse | Runs with a negative sample | Net matches on the original serial path | Separate-channel matches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Box | 40 | 18 | 5 | 4 | 35 | 40 |
| Sphere | 40 | 24 | 7 | 5 | 34 | 40 |

All 11 original serial differences occur when the control executes a
reverse change (#130). The separate-channel comparison keeps the #126
counter correction and the #131 sphere geometry control where applicable.
The Rust result matches both the difference of the two channel counts
and the independent state changes. Labeling leaves ordinary outputs
unchanged for each producer. Neither case establishes general serial
restart exchange for contact changes. Native files use v30 without
transition tables and v31 with tables. Unlabeled files stay v28 and v29.

PBS 317164 checked [240 parallel segments](parallel.tsv). A four-rank
continuous run and the four-rank contact segment through step four each
match their serial directories. Two ranks with two threads each resumed
the latter through step ten. All 3,360 files matched byte for byte,
including the observables and final checkpoint. PBS 317167 independently
verified those files and the archived observations. This uses deterministic
MPI, separate from distributed ownership tests.
