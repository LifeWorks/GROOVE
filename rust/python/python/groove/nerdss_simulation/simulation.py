"""Project API, distinct from the read-only analysis Simulation record."""
from .workspace import Workspace


class Simulation(Workspace):
    """Manage one NERDSS input project."""
