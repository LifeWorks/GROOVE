"""Compatibility entry points for the optional object-model interface."""
from .compat import (
    build_system_from_pdb, compare_structure_to_design,
    prepare_structure_validation_for_system,
)

__all__ = [
    "build_system_from_pdb", "compare_structure_to_design",
    "prepare_structure_validation_for_system",
]
