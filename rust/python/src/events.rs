//! Discrete event histories for the optional count process. The adapter uses
//! the reference propensity calculation and NumPy random stream. This loop
//! has no connection to the particle engine's clock or generator.
use super::error;
use pyo3::prelude::*;

type History = (Vec<Vec<i64>>, Vec<f64>);

#[pyfunction]
fn event_history(
    horizon: f64,
    mut state: Vec<i64>,
    steps: Vec<Vec<i64>>,
    interval: usize,
    choice: &Bound<'_, PyAny>,
) -> PyResult<History> {
    if !horizon.is_finite() || horizon < 0. || interval == 0 {
        return Err(error(
            "expected a finite nonnegative horizon and a positive record interval",
        ));
    }
    if state.is_empty()
        || state.iter().any(|&n| n < 0)
        || steps.iter().any(|s| s.len() != state.len())
    {
        return Err(error(
            "expected nonnegative counts and one change per state component",
        ));
    }
    let mut values = vec![state.clone()];
    let mut times = vec![0.];
    let mut time = 0.;
    let mut event = 0usize;
    while time < horizon {
        let next: Option<(usize, f64)> = choice.call1((&state,))?.extract()?;
        let Some((index, wait)) = next else {
            // An absorbing state lasts indefinitely. Preserve its real arrival
            // time even if it fell between two recorded events.
            if times.last() != Some(&time) {
                values.push(state);
                times.push(time);
            }
            break;
        };
        if !wait.is_finite() || time + wait <= time || !(time + wait).is_finite() {
            return Err(error("event time must advance by a finite amount"));
        }
        let delta = steps
            .get(index)
            .ok_or_else(|| error("unknown event index"))?;
        for (x, d) in state.iter_mut().zip(delta) {
            *x = x
                .checked_add(*d)
                .filter(|&v| v >= 0)
                .ok_or_else(|| error("event would produce an invalid count"))?;
        }
        time += wait;
        // The upstream convention samples the first event and then every
        // interval, including the first event past the horizon if selected.
        if event.is_multiple_of(interval) {
            values.push(state.clone());
            times.push(time);
        }
        event += 1;
    }
    Ok((values, times))
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(event_history, m)?)?;
    Ok(())
}
