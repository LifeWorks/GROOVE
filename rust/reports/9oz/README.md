# Initialize independent point domains from a serial state

Solver `de7a4dcc` introduces `Dynamics::from_simulation` for fixed
populations of independent single-site points. Only rank zero supplies
the original simulation. Each rank exchanges 32 bytes of settings and
source information at initialization. Preserve the absolute step and
the origin's observable contributions once, then advance with an
explicit new seed. Ordinary transfers and saved manifests use the
existing implementation.

All [three jobs](receipts.tsv) passed. [348616](348616.log.txt)
checked 56 tests and [93 rank frames](space.tsv), identical to
348081 from the eighth common revision. The [four new tests](../../tests/common/point_origins.rs)
include seed sensitivity, initial poses and states, missing sources,
mismatched settings and a changed-rank manifest at step seven.
[348617](348617.log.txt) passed 885 serial checks and
[348618](348618.log.txt) passed 773 functional checks. Selections overlap.

Use the same [PBS scripts](queue.tsv) at the full revision below.
Choose queues separately using current capacity, allowing 16 MPI
cores in one allocation for the spatial comparison.

```bash
rev=de7a4dcc2667924d825f2eafcafc827ab5bed972
qsub -q "$Q1" -v REVISION="$rev" rust/pbs/space.pbs
qsub -q "$Q2" -v REVISION="$rev" rust/pbs/serial_ci.pbs
qsub -q "$Q3" -v REVISION="$rev" rust/pbs/functional.pbs
```

The next check uses original single-owner records on real MPI under
the [9pb protocol](../9pb/protocol.md).
