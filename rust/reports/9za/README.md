# First point trajectory comparison

[368865](368865.log.txt) at [d77913ec](queue.tsv) exited 1. The [table](points.tsv) keeps all seven runs and all 71 frame comparisons against [the original](../9yw/reference.zip). Input-paired returns start on step 1. Standalone returns start on step 2. The independent sink case uses a fresh run only because the unmarked original does not identify the survivors (#163).

The ordinary case agrees through the first contact. On step 2 the generator cursor reaches 40 in C++ and 45 in Rust and one extra A is present. In the target case the count and active generator state agree but the placement is displaced by a draw. The original [main loop](../../../EXEs/nerdss.cpp) draws dissociation before free creation. The pair implementation initially ran both parent and free creation before release (#496). Steps 3 and 8 of independent creation also differ in the live record order (#497). See the [next run](../9zc/README.md).
