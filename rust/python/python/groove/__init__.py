"""GROOVE. Scientific data frames, notebooks and visual tools are optional."""
from importlib import import_module
from .compat import PUBLIC as _EXTERNAL
from ._native import __version__, analyze, discover

_API = {
    **dict.fromkeys(_EXTERNAL, ".compat"),
    "Simulation": ".nerdss_simulation",
    "Analyzer": ".analysis",
    "DataLoader": ".analysis",
    "SimulationData": ".analysis",
    "SimulationMetadata": ".analysis",
    "LegacyPlotInterface": ".analysis",
    "ensemble": ".analysis",
}

__all__ = ["__version__", "analyze", "discover", *_API]


def __getattr__(name: str):
    if name not in _API:
        raise AttributeError(f"module 'groove' has no attribute {name!r}")
    module = import_module(_API[name], __name__)
    value = getattr(module, name)
    globals()[name] = value
    return value


def __dir__() -> list[str]:
    return sorted(__all__)
