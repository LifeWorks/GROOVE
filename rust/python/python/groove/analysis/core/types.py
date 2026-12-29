"""Data containers exposed to notebooks and other analysis consumers."""
from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from typing import Any, TypedDict
import numpy as np
import pandas as pd
from scipy.sparse import csc_array


@dataclass
class SimulationMetadata:
    id: str
    path: Path
    box_size: list[float] | None = None
    volume: float | None = None
    params: dict[str, Any] | None = None


class TransitionData(TypedDict):
    matrix: np.ndarray
    time: float


class LifetimeData(TypedDict):
    lifetimes: dict[int, list[float]]
    time: float


@dataclass
class SimulationData:
    transitions: list[TransitionData]
    lifetimes: list[LifetimeData]
    copy_numbers: pd.DataFrame | None = None
    complex_histograms: list[dict] | None = None
    hist_times: np.ndarray | None = None
    hist_comps: list[dict[str, int]] | None = None
    hist_matrix: csc_array | None = None
    df_free_energy: pd.DataFrame | None = None
    df_size_dist: pd.DataFrame | None = None
    free_energy_temperature: float | None = None


class PlotConfig(TypedDict, total=False):
    title: str
    xlabel: str
    ylabel: str
    figsize: list[float]
    style: str
    cmap: str
    normalize: bool
    log_scale: bool
