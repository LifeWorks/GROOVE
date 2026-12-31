"""GROOVE. Scientific data frames, notebooks and visual tools are optional."""
from importlib import import_module
from . import compat
from .compat import PUBLIC as _EXTERNAL
from ._native import ModelProject, __version__, analyze, check_model, discover

_API = {
    **dict.fromkeys(_EXTERNAL, ".compat"),
    "Experiment": ".experiments",
    "System": ".model",
    "SystemRecords": ".model.system",
    "Simulation": ".nerdss_simulation",
    "load_system": ".model.records",
    "system_from_dict": ".model.records",
    "Trajectory": ".trajectory",
    "Analyzer": ".analysis",
    "DataLoader": ".analysis",
    "SimulationData": ".analysis",
    "SimulationMetadata": ".analysis",
    "LegacyPlotInterface": ".analysis",
    "ensemble": ".analysis",
}

__all__ = ["ModelProject", "__version__", "analyze", "check_model", "discover", *_API]


def __getattr__(name: str):
    if name not in _API:
        raise AttributeError(f"module 'groove' has no attribute {name!r}")
    route = _API[name]
    if name in {"render_trajectory_movie", "convert_simularium"} and not compat.installed():
        route = ".media"
    module = import_module(route, __name__)
    value = getattr(module, name)
    globals()[name] = value
    return value


def __dir__() -> list[str]:
    return sorted(__all__)
