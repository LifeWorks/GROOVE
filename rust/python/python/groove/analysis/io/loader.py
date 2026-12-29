from pathlib import Path

from groove import _native
from ..core.simulation import Simulation


class DataLoader:
    def __init__(self, root_dir: str | Path, *, kind: str | None = None):
        self.root_dir = Path(root_dir)
        self.kind = kind

    def discover_simulations(self, max_depth: int = 3) -> list[Simulation]:
        return [Simulation(path, name, kind=self.kind)
                for path, name, _ in _native.discover(self.root_dir, max_depth)]
