"""Start a GROOVE simulation with an explicit executable or an installed driver."""
from .executable import resolve_nerdss_executable
from .simulation import Simulation

__all__ = ["Simulation", "resolve_nerdss_executable"]
