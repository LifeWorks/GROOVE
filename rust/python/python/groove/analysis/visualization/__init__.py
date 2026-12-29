"""Opt-in plotting, movie and viewer helpers."""
from importlib import import_module

from .config import PlotStyle

_MOVIE = {
    "TrajectoryRenderer": "trajectory_movie",
    "render_trajectory_movie": "trajectory_movie",
    "add_timestamp_overlay_to_frame": "pymol_movie",
    "export_pymol_pdb_movie": "pymol_movie",
    "resolve_chain_type_mapping": "pymol_movie",
}

__all__ = ["PlotStyle", "plots", *_MOVIE]


def __getattr__(name: str):
    if name == "plots":
        return import_module(".plots", __name__)
    if name not in _MOVIE:
        raise AttributeError(name)
    module = import_module("." + _MOVIE[name], __name__)
    return getattr(module, name)
