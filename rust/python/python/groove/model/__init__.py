"""Native file projects and independent records, with optional provider classes."""
from groove import ModelProject, compat
from .system import SystemRecords
from .records import load_system, system_from_dict

__all__ = ["ModelProject", "SystemRecords", "load_system", "system_from_dict",
           "PlatonicSolidsModel", "System", "build_system_from_plat", "platonic_solid_generator"]


def __getattr__(name):
    if name == "System" and not compat.installed():
        return SystemRecords
    if name in {"System", "build_system_from_plat", "platonic_solid_generator", "PlatonicSolidsModel"}:
        return getattr(compat, "platonic_solid_generator" if name == "PlatonicSolidsModel" else name)
    raise AttributeError(name)
