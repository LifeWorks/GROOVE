"""Static view of the imported and lazy public API."""
from collections.abc import Sequence
from os import PathLike
from pathlib import Path

from .analysis import (
    Analyzer as Analyzer, DataLoader as DataLoader, LegacyPlotInterface as LegacyPlotInterface,
    SimulationData as SimulationData, SimulationMetadata as SimulationMetadata,
    ensemble as ensemble,
)
from .model.system import SystemRecords as SystemRecords
from .model.records import load_system as load_system, system_from_dict as system_from_dict
from .nerdss_simulation import Simulation as Simulation
from .media import convert_simularium as convert_simularium
from .media import render_trajectory_movie as render_trajectory_movie
from .experiments import Experiment as Experiment
from .trajectory import Trajectory as Trajectory

# With the optional provider the actual System class retains its identity.
from .model import System as System

# These objects have exactly the types of their optional provider.
from ionerdss import (
    platonic_solid_generator as platonic_solid_generator,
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

_Path = str | PathLike[str]

class ModelProject:
    def __init__(self, path: _Path, *, coordinates: _Path | None = None, optimized: bool = False) -> None: ...
    @staticmethod
    def open(path: _Path) -> ModelProject: ...
    @staticmethod
    def from_json(text: str) -> ModelProject: ...
    def to_json(self) -> str: ...
    def save(self, path: _Path) -> None: ...
    def export(self, directory: _Path) -> Path: ...
    @property
    def files(self) -> dict[str, str]: ...
    @property
    def input(self) -> str: ...
    @property
    def coordinates(self) -> str | None: ...
    @property
    def optimized(self) -> bool: ...
    @property
    def last_iteration(self) -> int: ...
    @property
    def step_us(self) -> float: ...
    @property
    def reaction_count(self) -> int: ...
    @property
    def geometry(self) -> list[dict]: ...
    def inventory(self, file: str | None = None) -> tuple[list[str], list[tuple[int, str, str | None, str, str]]]: ...
    def edit(self, name: str, value: str, *, file: str | None = None, section: str | None = None, reaction: str | None = None) -> ModelProject: ...
    def with_text(self, file: str, text: str) -> ModelProject: ...

__version__: str
def analyze(args: Sequence[str]) -> str: ...
def check_model(path: str | PathLike[str], *, optimized: bool = False) -> int: ...
def discover(root: str | PathLike[str], max_depth: int = 3) -> list[tuple[Path, str, str]]: ...
