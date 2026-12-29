"""Object-model interchange, preserving upstream class identity."""
from groove.compat import System, build_system_from_plat, platonic_solid_generator

PlatonicSolidsModel = platonic_solid_generator
__all__ = ["PlatonicSolidsModel", "System", "build_system_from_plat"]
