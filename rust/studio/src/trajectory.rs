//! Native inspection of recorded simulation frames.
mod export;
mod links;
mod raster;
mod scene;
mod study;
#[cfg(test)]
mod tests;

/// Human-readable label only. Exports retain the original f64 values.
fn time_string(v: f64) -> String {
    if v != 0. && !(0.0001..1e6).contains(&v.abs()) {
        format!("{v:.5e}")
    } else {
        format!("{v:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}
