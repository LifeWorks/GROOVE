//! Direct timing control for the two copy-number paths of the Python comparison.
//! Time the parser in this process. Materialize the same number of complete
//! tables as both Python APIs. Validate and print totals after stopping the clock.
use nerdss_rs::analysis;
use std::{env, hint::black_box, time::Instant};

fn main() {
    let mut args = env::args().skip(1);
    let rounds: usize = args.next().unwrap().parse().unwrap();
    let paths: Vec<_> = args.collect();
    assert!(!paths.is_empty() && rounds > 0);
    let start = Instant::now();
    let tables: Vec<_> = (0..rounds)
        .flat_map(|_| paths.iter())
        .map(|p| analysis::copy_numbers(black_box(p)).unwrap())
        .collect();
    let nanos = start.elapsed().as_nanos();
    let rows: usize = tables.iter().map(|t| t.times.len()).sum();
    let total: u64 = tables.iter().flat_map(|t| t.columns.iter().flatten()).sum();
    println!("{nanos} {rows} {total}");
}
