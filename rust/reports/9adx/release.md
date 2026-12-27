# GROOVE Rust 0.2.0 candidate

The tested source is [eccdb633](https://github.com/LifeWorks/GROOVE/commit/eccdb633ed0b7a7b124c8da425595e59d02984ee).
This candidate adds an optional profile for the [reviewed NERDSS 1.4 snapshot](https://github.com/JohnsonBiophysicsLab/NERDSS/tree/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41).
It includes coordinate input, molecule directory options, output intervals,
state histograms, reaction and geometry changes, JSON exchange and MPI
output. Existing simulations can continue using their original options.

## Select a distribution

| File | Contents |
|---|---|
| `nerdss-rs-eccdb633ed0b-x86_64-unknown-linux-gnu.tar.gz` | Linux x86-64 GNU serial simulator, analysis tool, API documentation and examples |
| `nerdss-rs-eccdb633ed0b-x86_64-unknown-linux-gnu-mpi.tar.gz` | Serial distribution plus the MPI runner, tested with Open MPI 4.1.8 |
| `nerdss-parallel-eccdb633ed0b.tar.gz` | Offline source for serial, Rayon, MPI and hybrid builds, including vendored dependencies and `REBUILD.md` |

The [optional rsmpi adapter](https://github.com/LifeWorks/GROOVE/blob/eccdb633ed0b7a7b124c8da425595e59d02984ee/rust/rsmpi/README.md) requires the full checkout.
See the [package results](https://github.com/LifeWorks/GROOVE/blob/fb985a5e9a69681275497b104e63ba7cac72a089/rust/reports/9adx/README.md)
for build and installation details.

Place [SHA256SUMS](https://github.com/LifeWorks/GROOVE/blob/fb985a5e9a69681275497b104e63ba7cac72a089/rust/reports/9adx/SHA256SUMS)
in the same directory as the chosen file. In a fresh directory, verify and
unpack the serial distribution as follows.

```bash
file=nerdss-rs-eccdb633ed0b-x86_64-unknown-linux-gnu.tar.gz
grep -F "  $file" SHA256SUMS | sha256sum --check --strict - &&
  tar -xzf "$file" &&
  cd "${file%.tar.gz}" &&
  sha256sum --check --strict --quiet SHA256SUMS
```

## Start a new 1.4 run

Run the example from the unpacked serial directory. On Kodiak use a PBS
compute job. Use the same model, flags and output schedule on continuation.

```bash
out=$(mktemp -d ../groove-example.XXXXXX)
bin/nerdss-rs --nerdss-1.4 -f example/short.inp -s 123 --until 4 --export-cpp --out "$out/first"
bin/nerdss-rs --nerdss-1.4 -f example/short.inp -r "$out/first/restart.rsdat" --out "$out/last"
bin/nerdss-data counts "$out/last/copy_numbers_time.dat"
```

Keep the native `restart.rsdat` for exact continuation. On supported
serial exports the JSON file and its `rng_state` belong together. A
shared seed can produce different trajectories in different engines.
See [compatibility](https://github.com/LifeWorks/GROOVE/blob/rust-rewrite/rust/UPSTREAM_COMPATIBILITY.md)
and the [13 validation groups](https://github.com/LifeWorks/GROOVE/blob/fb985a5e9a69681275497b104e63ba7cac72a089/rust/reports/9adw/README.md).
GROOVE retains its documented behavior for external coordinates (#608),
the state-change search radius (#615) and small release probabilities (#631).
The [three single-core workloads](https://github.com/LifeWorks/GROOVE/blob/fb985a5e9a69681275497b104e63ba7cac72a089/rust/reports/9adz/README.md)
took 1.64, 1.57 and 3.15 times the corresponding optimized C++ time.
