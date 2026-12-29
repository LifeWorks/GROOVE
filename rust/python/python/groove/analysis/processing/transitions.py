"""Size and transition statistics for matrices with rows indexed by destination."""
import numpy as np
import pandas as pd
from groove import _native


def _summary(matrix, symmetric=True) -> pd.DataFrame:
    values = np.asarray(matrix)
    columns = ["size", "count", "probability", "growth_prob", "shrink_prob"]
    if not values.size:
        return pd.DataFrame(columns=columns)
    if values.ndim != 2 or values.shape[0] != values.shape[1]:
        raise ValueError("expected a square transition matrix")
    if not np.issubdtype(values.dtype, np.integer):
        if not np.isfinite(values).all() or not np.equal(values, np.floor(values)).all():
            raise ValueError("expected finite integer transition counts")
        values = values.astype(np.int64)
    if (values < 0).any():
        raise ValueError("transition counts must be nonnegative")
    result = pd.DataFrame(_native.stats(values.tolist(), symmetric), columns=columns)
    if not result["count"].any():
        result["probability"] = np.zeros(len(values), dtype=values.dtype)
    return result


def compute_size_distribution_transition_matrix(transition_matrix: np.ndarray) -> pd.DataFrame:
    return _summary(transition_matrix)[["size", "count", "probability"]]


def compute_free_energy(size_dist: pd.DataFrame, temperature: float = 1.0) -> pd.DataFrame:
    frame = size_dist.copy()
    p = frame["probability"].astype(float).tolist()
    frame["free_energy"] = np.asarray(_native.energies(p, temperature), dtype=float)
    return frame


def compute_transition_probabilities(transition_matrix: np.ndarray,
                                     symmetric: bool = True) -> pd.DataFrame:
    return _summary(transition_matrix, symmetric)[["size", "growth_prob", "shrink_prob"]]
