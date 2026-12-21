// Compile the pinned implementation directly, including its crate-private helpers.
mod input {
    pub type Vec3 = [f64; 3];
}
#[allow(dead_code)]
#[path = "../src/math.rs"]
mod math;

fn main() {
    let mut count = 0;
    let mut max = 0.0_f64;
    for line in std::io::stdin().lines() {
        let values: Vec<f64> = line
            .unwrap()
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let [x, y, z, a, b, c, u, v, w] = values[..] else {
            panic!("invalid rotation row")
        };
        let out = math::rotate(math::euler([x, y, z]), [a, b, c]);
        for (actual, reference) in out.into_iter().zip([u, v, w]) {
            let error = (actual - reference).abs();
            assert!(error < 1e-12, "{actual} vs {reference}");
            max = max.max(error);
        }
        count += 1;
    }
    assert_eq!(count, 375);
    println!("vectors\tmax_absolute_error\n{count}\t{max:.12e}");
}
