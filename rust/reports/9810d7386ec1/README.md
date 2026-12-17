# Single-rule surface verification for 9810d7386ec1

The release tests and long runs use solver
`10a507d2ef95b8f9e3f3354516aa8a5b7f3a235d`. The packages at
`9810d7386ec15906f464eab80d86eb484b71e995` add documentation, test
drivers and an example. The Rust source is identical. All PBS job IDs
below have suffix `.bcm11`. See the [test procedures](../../TESTING.md#single-rule-implicit-surface-restarts)
to regenerate the comparisons on a different installation.

## What the runs checked

- 313507 ran 475 release tests from a Git archive. The separate MPI
  suite 313504 matched serial output when reading bound box and spherical
  rod files with four replicated ranks and two local motion ranks.
- 313505 and the final rerun 313514 tested 20 short C++ controls. Rust resumed all 200 saved
  updates with exact remaining counts, final XYZ and GSL bytes. All 60
  three-way C++ continuations agreed using original, translated and
  freshly generated Rust files. C++ restarting its own files diverged
  from uninterrupted C++ in the final GSL stream in 60 of 60 tests.
- 313510 checked six 5,000-step prefixes at original population sizes.
  313511 added [all saved frames and 60 imports](prefix.txt). The six
  uninterrupted comparisons matched final XYZ, RNG and counts. Two
  intermediate coordinates in sphere seed 2 differed by one unit in
  the sixth decimal place. This tolerance applies only to the intermediate
  XYZ comparison. The two differences are also reported on some suffixes.
- [The six complete Rust runs](samples.tsv) in 313508 and 313509
  used the original box and
  sphere validation inputs. Each started fresh with the listed seed.
  A separate split run at 50% used seed 123 in each geometry. Every
  seed was also resumed in Rust from its exported serial file at 90%.
  [Output digests](outputs.sha256) identify the uninterrupted runs.
  The seeds exercise conservation and restart across many events. They
  are insufficient to estimate distributional agreement with C++.
- The [local archives](archives.sha256) are 313513 for serial and
  313512 for Open MPI. Both include the example in `example/implicit`.
  No program was installed or published.

## Recheck

From the repository root, run the first command to verify the retained
data. The second also needs the original cluster job directories.

```bash
bash rust/reports/9810d7386ec1/verify.sh
bash rust/reports/9810d7386ec1/verify.sh --local
```

For other models see the [previous report](../01f1bfa170a1/README.md).
The remaining limitations are tracked in the [compatibility guide](../../COMPATIBILITY.md).
