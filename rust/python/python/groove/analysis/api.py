"""Analysis facade with ioNERDSS-compatible method names."""
from __future__ import annotations

from pathlib import Path
from typing import Iterable

import pandas as pd
from groove import _native
from .core.simulation import Simulation
from .io.loader import DataLoader
from .processing import transitions


def ensemble(files: Iterable[str | Path], columns: Iterable[str] | None = None) -> pd.DataFrame:
    """Estimate sample moments across independent copy tables with a common time grid."""
    selected = [columns] if isinstance(columns, str) else list(columns or ())
    rows = _native.ensemble([str(f) for f in files], selected)
    return pd.DataFrame(rows, columns=["time_s", "column", "n", "mean", "sample_sd", "sem"])


class Analyzer:
    def __init__(self, root_dir: str | Path, *, kind: str | None = None, max_depth: int = 3):
        self.root_dir = Path(root_dir)
        self.loader = DataLoader(self.root_dir, kind=kind)
        self.simulations = self.loader.discover_simulations(max_depth)
        self.plot = Plotter(self)

    def get_simulation(self, index_or_id: int | str) -> Simulation:
        if isinstance(index_or_id, int):
            if 0 <= index_or_id < len(self.simulations):
                return self.simulations[index_or_id]
            raise IndexError(f"simulation index {index_or_id} out of range")
        if index_or_id == "." or "/" in index_or_id:
            key = Path(index_or_id)
            matches = [s for s in self.simulations if s.path.relative_to(self.root_dir) == key]
        else:
            matches = [s for s in self.simulations if s.id == index_or_id]
        if not matches:
            raise KeyError(f"no such simulation {index_or_id!r}")
        if len(matches) > 1:
            choices = [f"./{s.path.relative_to(self.root_dir)}" for s in matches]
            raise KeyError(f"ambiguous simulation {index_or_id!r}, choose one of {choices}")
        return matches[0]

    def load_simulations(self, simulations=None, time_frame=None) -> list[Simulation]:
        """Select runs. time_frame is accepted for compatibility, as in ioNERDSS."""
        if simulations is None:
            return self.simulations
        result = []
        for item in simulations:
            try:
                result.append(self.get_simulation(item))
            except (IndexError, KeyError):
                continue
        return result

    def compute_size_distribution(self, sim: Simulation) -> pd.DataFrame:
        return transitions.compute_size_distribution_transition_matrix(sim.get_transition_matrix())

    def compute_free_energy(self, sim: Simulation, temperature: float = 1.0) -> pd.DataFrame:
        data = sim.data
        if data.df_free_energy is None or data.free_energy_temperature != temperature:
            data.df_free_energy = transitions.compute_free_energy(
                self.compute_size_distribution(sim), temperature)
            data.free_energy_temperature = temperature
        return data.df_free_energy

    def ensemble(self, simulations=None, columns=None) -> pd.DataFrame:
        # Statistical processing must never silently drop an unknown or ambiguous run.
        selected = self.simulations if simulations is None else [
            self.get_simulation(key) for key in simulations]
        return ensemble((s.path / "DATA" / "copy_numbers_time.dat" for s in selected), columns)


class Plotter:
    def __init__(self, analyzer: Analyzer):
        self.analyzer = analyzer

    def free_energy(self, simulation_index=0, ax=None, *, temperature=1.0, **kwargs):
        from .visualization.plots import plot_free_energy
        sim = self.analyzer.get_simulation(simulation_index)
        kwargs.setdefault("label", sim.id)
        return plot_free_energy(self.analyzer.compute_free_energy(sim, temperature), ax=ax, **kwargs)

    def size_distribution(self, simulation_index=0, ax=None, **kwargs):
        from .visualization.plots import plot_size_distribution
        sim = self.analyzer.get_simulation(simulation_index)
        kwargs.setdefault("label", sim.id)
        return plot_size_distribution(self.analyzer.compute_size_distribution(sim), ax=ax, **kwargs)

    def transitions(self, simulation_index=0, ax=None, **kwargs):
        from .visualization.plots import plot_growth_probabilities
        matrix = self.analyzer.get_simulation(simulation_index).get_transition_matrix()
        return plot_growth_probabilities(transitions.compute_transition_probabilities(matrix),
                                         ax=ax, **kwargs)

    def heatmap(self, simulation_index=0, ax=None, **kwargs):
        from .visualization.plots import plot_heatmap
        return plot_heatmap(self.analyzer.get_simulation(simulation_index).get_transition_matrix(),
                            ax=ax, **kwargs)
