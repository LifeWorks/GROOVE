"""Explicit identity-preserving access to the frozen optional ioNERDSS API."""
from importlib import import_module
from importlib.metadata import PackageNotFoundError, version
from types import ModuleType

VERSION = "2.2.5"
PUBLIC = (
    "System", "platonic_solid_generator", "build_system_from_plat",
    "convert_simularium", "ODEPipelineConfig", "run_ode_pipeline",
    "build_system_from_pdb", "prepare_structure_validation_for_system",
    "compare_structure_to_design", "StructureValidationConfig",
    "StructureValidationArtifacts", "StructureAlignmentResult",
    "visualize_trajectory_ovito", "render_trajectory_movie",
)


def installed() -> bool:
    """Choose optional original identities only for the explicitly supported version."""
    try:
        return version("ioNERDSS") == VERSION
    except PackageNotFoundError:
        return False


def reference() -> ModuleType:
    """Load the pinned package only when a compatibility feature is used."""
    try:
        actual = version("ioNERDSS")
    except PackageNotFoundError as error:
        raise ImportError(f"This feature requires the optional compat extra "
                          f"(ioNERDSS=={VERSION}).") from error
    if actual != VERSION:
        raise ImportError(f"Expected ioNERDSS=={VERSION} for compatibility, found {actual}. "
                          "Use a separate environment for different versions.")
    return import_module("ionerdss")


def __getattr__(name: str):
    if name not in PUBLIC:
        raise AttributeError(f"module 'groove.compat' has no attribute {name!r}")
    try:
        value = getattr(reference(), name)
    except ModuleNotFoundError as error:
        raise ImportError(f"{name} also needs {error.name!r}. "
                          "See the optional components in the Python installation guide.") from error
    globals()[name] = value
    return value


__all__ = ["VERSION", "reference", *PUBLIC]


def __dir__() -> list[str]:
    return sorted(__all__)
