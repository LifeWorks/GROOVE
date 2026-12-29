"""Translate typed Rust results to the v2.2.5 notebook containers."""
from pathlib import Path

import numpy as np
import pandas as pd
from scipy.sparse import csc_array
from groove import _native
from ..core.types import LifetimeData, TransitionData


def parse_transition_file(file_path: Path, *, kind: str | None = None
                          ) -> tuple[list[TransitionData], list[LifetimeData]]:
    transitions, lifetimes = [], []
    if Path(file_path).exists():
        for time, matrix, records in _native.history(str(file_path), kind):
            transitions.append({"time": time, "matrix": np.asarray(matrix, dtype=int)})
            nonempty = {i: events for i, events in enumerate(records, 1) if events}
            if nonempty:
                lifetimes.append({"time": time, "lifetimes": nonempty})
    return transitions, lifetimes


def parse_copy_numbers(file_path: Path) -> pd.DataFrame:
    if not Path(file_path).exists():
        return pd.DataFrame()
    fields, times, values = _native.counts(str(file_path))
    if not fields:
        return pd.DataFrame()
    if not times:
        return pd.DataFrame(columns=["Time (s)", *fields])
    # A list of columns avoids losing a repeated label through dictionary insertion.
    frame = pd.DataFrame(dict(enumerate([times, *values])))
    frame.columns = ["Time (s)", *fields]
    return frame


def _sparse(file_path: Path):
    hist = _native.Histogram(str(file_path)) if Path(file_path).exists() else None
    times, labels, rows, cols, data = hist.data() if hist is not None else ([], [], [], [], [])
    matrix = csc_array((np.asarray(data, dtype=float), (rows, cols)), shape=(len(times), len(labels)))
    return hist, np.asarray(times, dtype=float), labels, matrix


def parse_complex_histogram(file_path: Path) -> tuple[np.ndarray, list[dict], csc_array]:
    return _sparse(file_path)[1:]
