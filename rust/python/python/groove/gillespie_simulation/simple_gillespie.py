"""Sample the optional count process using the original NumPy stream.

Semantics of the frozen single-trajectory full update are preserved for every
positive-rate event. Independent repeats consume one seeded stream in order.
The Rust history loop stops when no event has positive weight.
"""
import operator

import numpy as np

from groove import _native
from .helpers import align_gillespie_simulations
from ionerdss.gillespie_simulation.simple_gillespie import (
    calculate_propensity, convert_to_microscopic_rate_constants,
    rate_constants_volume_correction, update_rates,
)

__all__ = [
    "run_Gillespie", "run_Gillespie_repeats", "convert_to_microscopic_rate_constants",
    "rate_constants_volume_correction", "calculate_propensity", "update_rates",
    "gillespie_simulation", "align_gillespie_simulations",
]


def _counts(name, values, ndim):
    data = np.asarray(values)
    if (data.ndim != ndim or np.any(data < 0) or not np.all(np.isfinite(data))
            or not np.all(data == np.floor(data))):
        raise ValueError(f"{name} requires nonnegative integer entries in {ndim} dimensions")
    return data.astype(np.int64, copy=False)


def run_Gillespie(max_time, y_init, reactant_matrix, product_matrix, rate_constants,
                  volume=None, macroscopic=None, volume_corrected=None, record_interval=1,
                  full_update_scheme=False, rate_update_rules=None, avogadro=6.02214e23,
                  seed=None, excluded_volume=None, excluded_species_id=None):
    """Return recorded states and times. Both update flags use the full update."""
    start = _counts("initial state", y_init, 1)
    lhs = _counts("reactant matrix", reactant_matrix, 2)
    rhs = _counts("product matrix", product_matrix, 2)
    constants = np.asarray(rate_constants, dtype=float)
    if lhs.shape != rhs.shape or lhs.shape[1] != start.size or constants.shape != (len(lhs),):
        raise ValueError("expected one column per state and one rate per event")
    if np.any(constants < 0) or not np.isfinite(constants).all():
        raise ValueError("rates must be finite and nonnegative")
    if macroscopic is not None or volume_corrected is not None:
        if bool(macroscopic) == bool(volume_corrected):
            raise ValueError("choose either macroscopic or volume corrected rates")
    if rate_update_rules is not None and not macroscopic:
        raise ValueError("adaptive rates require macroscopic rates")
    if macroscopic and (volume is None or volume <= 0):
        raise ValueError("macroscopic rates require a positive volume")
    if excluded_volume is not None and (excluded_species_id is None or volume is None):
        raise ValueError("specify volume and excluded_species_id for excluded_volume")
    interval = int(record_interval)
    if interval <= 0 or interval != record_interval:
        raise ValueError("record_interval must be a positive integer")

    indices = np.arange(len(lhs))
    if seed is not None:
        np.random.seed(seed)

    def choice(counts):
        state = np.asarray(counts, dtype=np.int64)
        effective = volume
        if excluded_volume is not None:
            effective -= (start[excluded_species_id] + 1) * excluded_volume
            if effective == 0:
                effective = excluded_volume / 1000
        if rate_update_rules is not None:
            rates = update_rates(constants, state, effective, rate_update_rules, lhs, avogadro)
        elif macroscopic or excluded_volume is not None:
            rates = rate_constants_volume_correction(constants, lhs, effective, avogadro)
        else:
            rates = constants
        weights = calculate_propensity(state, lhs, rates)
        total = np.sum(weights)
        if not np.isfinite(total) or np.any(weights < 0):
            raise ValueError("invalid event weights")
        if total == 0:
            return None
        wait = -(1.0 / total) * np.log(np.random.rand())
        return int(np.random.choice(indices, p=weights / total)), float(wait)

    values, times = _native.event_history(
        float(max_time), start.tolist(), (rhs - lhs).tolist(), interval, choice)
    return np.asarray(values, dtype=np.int64), np.asarray(times)


def gillespie_simulation(max_time, y_init, reactant_matrix, product_matrix,
                         microscopic_rate_constants, record_interval=1, full_update_scheme=False):
    return run_Gillespie(max_time, y_init, reactant_matrix, product_matrix,
                         microscopic_rate_constants, volume_corrected=True,
                         record_interval=record_interval, full_update_scheme=full_update_scheme)


def run_Gillespie_repeats(N_repeats=1, show_progress=False, target_time_points=None, *args, **kwargs):
    """Draw one stream per group and align histories on the requested time grid."""
    count = operator.index(N_repeats)
    if count < 0:
        raise ValueError("N_repeats must be nonnegative")
    seed = kwargs.pop("seed", None)
    if seed is not None:
        np.random.seed(seed)
    indices = range(count)
    if show_progress:
        from tqdm.auto import tqdm
        indices = tqdm(indices)
    values, times = [], []
    for _ in indices:
        y, t = run_Gillespie(*args, **kwargs)
        values.append(y)
        times.append(t)
    if target_time_points is None:
        if not times:
            return np.array([]), []
        target_time_points = times[0]
    return target_time_points, align_gillespie_simulations(times, values, target_time_points)
