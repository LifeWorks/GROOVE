# Compatibility with NERDSS after the original rewrite

The [original acceptance](FINAL_ACCEPTANCE_REPORT.md) and [maintained CPU
packages](reports/9ack/README.md) predate this increment. The [new reference](reports/9acl/README.md)
is a development snapshot. Use the [tracking register](UPSTREAM_TRACKING.tsv)
to distinguish completed and pending work.

## Reference behavior

The optimized solver changes orientation sampling, Gaussian draws, pair
ordering, loop acceptance and the spherical search. A matching seed alone
does not imply identical time histories across these implementations.
Use the legacy-stream binary only for its declared controls. Ordinary
reference output and the Rust deterministic stream remain separate.
The established Rust corrections and original checkpoint formats remain
part of the compatibility contract.

## Incremental checks

The new coordinate reader, model-directory options, schedule controls,
state histograms, numerical settings, reaction changes, JSON continuation
and MPI output are tracked separately. Each completed item needs its own
revision and evidence. Earlier PBS results only count for their recorded
scope. The [original distributed contract](mpi/README.md) distinguishes
deterministic workers from independently advancing ranks.

## Initial positions, model directories and steps

[9acm](reports/9acm/README.md) covers #581, #584 and #585 in the shared
Rust CLI. Examples assume the model declares the named types.

```bash
nerdss-rs -f case.inp -c centers.xyz -M library -s 123
nerdss-rs --parmfile case.inp --coordinate centers.csv --mol-dir flat -s 123
```

* Use one centered position per molecule in nm. Assignment follows file
  order within each type. Unspecified copies keep their seeded positions.
  PDB uses fixed ATOM columns and COM only. XYZ has a decimal row count, one
  comment line (possibly blank) and `name x y z` rows. Extra XYZ rows after
  the count are ignored with a warning. CSV uses four comma-separated
  fields and an optional header identified by nonnumeric x or y.
  Extensions ignore case. With other names, ATOM/HETATM selects PDB, then
  the first nonblank line selects XYZ by count or CSV by comma.
  Rust continues to reject a missing file, an empty assignment, unknown
  types, implicit surfaces, excess copies, invalid centers and nonfinite
  values. The upstream fallback in some of those cases can leave a
  generated position in place. A trajectory also has site rows and uses
  a different schema.
* Without an option, look beside the declaring file. `-m` selects one flat
  directory. `-M` or `--mol-dir-recursive` traverses visible subdirectories,
  skipping directory links and accepting links to regular files. File
  names are case sensitive. Duplicate matches for a requested name require
  a mapping. Use `start molFiles`, one `A = ../other/first type.mol` per line
  and `end molFiles` in the input or add file. Each path is relative to that
  file unless absolute. Mappings override both options. Unused mappings
  warn. Rust rejects invalid identifiers and unreadable directories and
  keeps underscores in names. The existing `--template` and
  `--template-dir` modes retain their own restrictions.
* An integral decimal such as `2.5e6` is interpreted exactly. The original
  native unsigned range remains available. Fractional counts and malformed
  options are errors even where an upstream optional field falls back.
