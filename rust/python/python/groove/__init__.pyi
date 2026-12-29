"""Static view of the imported and lazy public API."""
from collections.abc import Sequence
from os import PathLike
from pathlib import Path

from .analysis import (
    Analyzer as Analyzer, DataLoader as DataLoader, LegacyPlotInterface as LegacyPlotInterface,
    SimulationData as SimulationData, SimulationMetadata as SimulationMetadata,
    ensemble as ensemble,
)
from .model.records import load_system as load_system, system_from_dict as system_from_dict
from .nerdss_simulation import Simulation as Simulation
from .media import convert_simularium as convert_simularium
from .media import render_trajectory_movie as render_trajectory_movie
from .trajectory import Trajectory as Trajectory

# These objects have exactly the types of their optional provider.
from ionerdss import (
    System as System, platonic_solid_generator as platonic_solid_generator,
    build_system_from_plat as build_system_from_plat,
    ODEPipelineConfig as ODEPipelineConfig, run_ode_pipeline as run_ode_pipeline,
    build_system_from_pdb as build_system_from_pdb,
    prepare_structure_validation_for_system as prepare_structure_validation_for_system,
    compare_structure_to_design as compare_structure_to_design,
    StructureValidationConfig as StructureValidationConfig,
    StructureValidationArtifacts as StructureValidationArtifacts,
    StructureAlignmentResult as StructureAlignmentResult,
    visualize_trajectory_ovito as visualize_trajectory_ovito,
)

__version__: str
def analyze(args: Sequence[str]) -> str: ...
def check_model(path: str | PathLike[str], *, optimized: bool = False) -> int: ...
def discover(root: str | PathLike[str], max_depth: int = 3) -> list[tuple[Path, str, str]]: ...
