# Correct the two first-candidate failures

The [original log](../9adt/376255.log.txt) and [failed import](../9adt/376255.imports.tsv) are retained. Neither input nor the upstream reference was changed. The replacement revision is eccdb633ed0b7a7b124c8da425595e59d02984ee.

## [#633](https://github.com/LifeWorks/GROOVE/issues/633) · Model-based compartment import

The optimized centered encounter path in fd77d46f bypassed the earlier defaults for an inactive symmetric center pair. The supplied `clath_compartment.inp` line 105 only declares the kinetic rates. The original [376111 archive](../9acr/README.md) stores a 1 nm radius, normals [0,0,1], five unconstrained angles and two copies of interface 13. Both direct reads passed on the first candidate. Loading the model with the archive failed.

[92f29ad8](https://github.com/LifeWorks/GROOVE/commit/92f29ad8f7a3cd49761814ba6ea9f72d538dccf1) identifies zero-rate exclusions independently of the active 1.4 center rule. Explicit values still win. The new [unit test](../../src/site_rules.rs) verifies the original input in both profiles, including the position, geometry and inactive rate. [376263](376263.log.txt) passed [33/33 import paths](376263.imports.tsv), three next-step native restarts, the side-height comparison and its negative control. 36 focused tests passed and two separate ensemble checks remained ignored. Reproduce with the first row in [queue.tsv](queue.tsv) and the [pinned fixtures](../9acr/README.md).

## [#634](https://github.com/LifeWorks/GROOVE/issues/634) · Export schedule test

The validation driver still expected `restart.dat` after 4edf7dc9 made JSON the optimized default. The original successful solver execution had written `restart.json`, `rng_state`, `RESTARTS/restart6.json` and `RESTARTS/rng_state6`. [eccdb633](https://github.com/LifeWorks/GROOVE/commit/eccdb633ed0b7a7b124c8da425595e59d02984ee) checks both writers. It sets `legacyRestartFormat = true` for the positional control. [376264](376264.log.txt) verified the final files, no unexpected secondary format, the step-6 archive and its matching stream only with the periodic schedule enabled, and both JSON iteration fields. The original equilibrium and all eleven implicit histogram frames passed with the original criteria.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=eccdb633ed0b7a7b124c8da425595e59d02984ee,CASE=chemistry,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adv && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376264.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/chemistry.py) writes individual commands, outputs and diagnostics under each job directory.
