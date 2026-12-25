# Independent counters in Rust shared point saves

PBS 351873 passed 923 serial checks and 351881 passed 803 release
checks on `985d8a14`. The suites overlap. 351966 reached a missing
comparison directory in the driver ([#411](https://github.com/LifeWorks/GROOVE/issues/411)).
352021 used the driver fix `444e38f0` with unchanged solver and inputs.

Both label sets gave identical positions, states, partners, associations
and RNG streams at all 640 cuts. Each saved PS1 counter equals the
initial free contribution plus the two free event counts. Adding live
bonds and the signed contact balance gives the exact shared observable.
All 640 numbered Rust saves reproduced the final native bytes. The
strict exchange job exited 1 because all 640 unmarked C++ saves still
lacked an explicit split at this revision. See [9ry](../9ry/README.md)
for inference and the residuals.

```bash
python3 -B rust/reports/9rx/check.py | diff -u rust/reports/9rx/summary.tsv -
```

See [queue.tsv](queue.tsv) for exact PBS submissions.
