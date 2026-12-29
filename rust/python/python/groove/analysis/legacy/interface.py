import warnings


class LegacyPlotInterface:
    """Dispatch the supported ioNERDSS plot_figure selectors."""

    def __init__(self, analyzer):
        self.analyzer = analyzer

    def plot_figure(self, figure_type: str, **kwargs):
        selected = kwargs.pop("simulations", [0])
        x = kwargs.pop("x", "time")
        y = kwargs.pop("y", "species")
        plot = self.analyzer.plot
        if figure_type == "heatmap":
            action = plot.heatmap
        elif x == "size" and figure_type == "line" and y == "free_energy":
            action = plot.free_energy
        elif x == "size" and figure_type == "line" and "probability" in y:
            action = plot.transitions
        elif x == "size" and figure_type == "hist" and "count" in y:
            action = plot.size_distribution
        else:
            warnings.warn(f"Unsupported legacy plot {figure_type}, x={x}, y={y}", stacklevel=2)
            return None
        return action(simulation_index=selected[0], **kwargs)
