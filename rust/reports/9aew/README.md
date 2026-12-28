# Assembly costs after the first catalyst changes

PBS [376811](376811.log.txt) instrumented an export of [d9d617fb](https://github.com/LifeWorks/GROOVE/commit/d9d617fb8c992ce424a3c7ce5719beea11ce0128) on CPU 0 of [n049](376811.hardware.txt). The three fixed models matched all [42 reference files](376811.agreement.tsv). The pilot field names the directory used to recover the original outputs. Timings used for comparison come from ordinary release builds only.

| Model | Candidate generation | Probability | Selection and motion | Overlap sweep | All assembly searches |
|---|---:|---:|---:|---:|---:|
| Catalyst | 32.34% | 37.53% | 19.08% | 6.94% | 23.53% |
| Sphere | 35.25% | 18.06% | 28.78% | 14.45% | 36.21% |

The [profile](376811.profile.tsv) reports inclusive fractions of step time. The final column overlaps candidate and overlap work. Planar input takes a separate point path and serves as a control. Compare changes against [376516](../9aeu/README.md) on the same inputs and seed.

```bash
diff -u rust/reports/9adr/376254.agreement.tsv <(cut -f1,3,4 rust/reports/9aew/376811.agreement.tsv)
(cd rust/reports/9aew && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
