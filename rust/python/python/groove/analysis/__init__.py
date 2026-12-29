"""Interactive analysis with typed numerical results from GROOVE."""
try:
    from .api import Analyzer, Plotter, ensemble
    from .core.types import SimulationData, SimulationMetadata
    from .core.simulation import Simulation
    from .io.loader import DataLoader
    from .legacy.interface import LegacyPlotInterface
except ModuleNotFoundError as error:
    raise ImportError(f"GROOVE analysis needs NumPy, pandas and SciPy. Missing {error.name!r}. "
                      "Install the analysis extra for the local GROOVE wheel.") from error

__all__ = ["Analyzer", "Plotter", "Simulation", "SimulationData", "SimulationMetadata",
           "DataLoader", "LegacyPlotInterface", "ensemble"]
