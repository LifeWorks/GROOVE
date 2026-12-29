"""Movie export with a separate opt-in upstream renderer class."""
from groove import render_trajectory_movie
from groove.compat import reference

__all__ = ["TrajectoryRenderer", "render_trajectory_movie"]


def __getattr__(name):
    if name != "TrajectoryRenderer":
        raise AttributeError(name)
    reference()
    from ionerdss.analysis.visualization.trajectory_movie import TrajectoryRenderer
    return TrajectoryRenderer
