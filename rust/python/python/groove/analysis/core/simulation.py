"""A lazy, consistent view of a simulation directory."""
from __future__ import annotations

from pathlib import Path
import re
import numpy as np

from groove import _native
from .types import SimulationData, SimulationMetadata
from ..io.parser import _sparse, parse_copy_numbers, parse_transition_file


def _as_list(value):
    if value is None:
        return []
    return [value] if isinstance(value, str) else list(value)


def _key(item: str | dict) -> dict:
    if isinstance(item, dict):
        return item
    if not isinstance(item, str):
        raise TypeError("use a composition dictionary or a string such as 'A: 2. B: 1.'")
    # Keep state labels and underscores intact. Never accept a partial match.
    fields = re.findall(r"([^\s:]+):\s*(\d+)\.?", item)
    if not fields or re.sub(r"([^\s:]+):\s*(\d+)\.?", "", item).strip():
        raise ValueError(f"invalid composition {item!r}")
    result = {key: int(value) for key, value in fields}
    if len(result) != len(fields):
        raise ValueError(f"repeated type in {item!r}")
    return result


class Simulation:
    """Access DATA tables on first use. Call load() to refresh a running study."""

    def __init__(self, path: str | Path, sim_id: str | None = None, *, kind: str | None = None):
        self.path = Path(path)
        self.id = sim_id or self.path.name
        self.kind = kind
        self._metadata = SimulationMetadata(self.id, self.path)
        self._data: SimulationData | None = None
        self._hist = None

    @property
    def data(self) -> SimulationData:
        if self._data is None:
            self.load()
        assert self._data is not None
        return self._data

    def load(self) -> None:
        directory = self.path / "DATA"
        transitions, lifetimes = parse_transition_file(
            directory / "transition_matrix_time.dat", kind=self.kind)
        counts = parse_copy_numbers(directory / "copy_numbers_time.dat")
        hist, times, comps, matrix = _sparse(directory / "histogram_complexes_time.dat")
        self._data = SimulationData(transitions, lifetimes, counts, hist_times=times,
                                    hist_comps=comps, hist_matrix=matrix)
        self._hist = hist

    def get_transition_matrix(self, time_range: tuple[float, float] | None = None) -> np.ndarray:
        history = self.data.transitions
        if not history:
            return np.array([])
        if time_range is None:
            return history[-1]["matrix"].copy()
        start, end = time_range
        window = [t["matrix"] for t in history if start <= t["time"] <= end]
        if len(window) < 2:
            return np.array([])
        return np.asarray(_native.difference(window[0].tolist(), window[-1].tolist()), dtype=int)

    def get_lifetimes(self, cluster_size: int) -> list[float]:
        values = self.data.lifetimes
        return list(values[-1]["lifetimes"].get(cluster_size, [])) if values else []

    def get_time_series(self, complex_name: str | dict | list) -> tuple[np.ndarray, np.ndarray]:
        times = self.data.hist_times
        queries = [_key(q) for q in (complex_name if isinstance(complex_name, list) else [complex_name])]
        shape = len(queries), len(times)
        if self._hist is None:
            values = np.zeros(shape)
        else:
            values = np.asarray(self._hist.series(queries), dtype=float).reshape(shape)
        return times, values.squeeze()

    def _sizes(self, include, exclude, only_count_these, index):
        times = self.data.hist_times
        if self._hist is None:
            return times, np.zeros(len(times))
        count = None if only_count_these is None else _as_list(only_count_these)
        values = self._hist.sizes(_as_list(include), _as_list(exclude), count)
        return times, np.asarray(values[index], dtype=float)

    def get_largest_size_time_series(self, include=None, exclude=None, only_count_these=None):
        return self._sizes(include, exclude, only_count_these, 0)

    def get_average_size_time_series(self, include=None, exclude=None, only_count_these=None):
        return self._sizes(include, exclude, only_count_these, 1)

    def __repr__(self) -> str:
        return f"<Simulation id={self.id} path={self.path}>"
