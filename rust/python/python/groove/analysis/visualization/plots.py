"""Matplotlib views. The caller owns all figures and controls the display backend."""
import numpy as np
from .config import PlotStyle


def _axes(ax, empty):
    if ax is None:
        from matplotlib import pyplot as plt
        _, ax = plt.subplots()
    if empty:
        ax.text(.5, .5, "No data available", ha="center", va="center", transform=ax.transAxes)
    return ax


def plot_free_energy(df, ax=None, label=None, **kwargs):
    ax = _axes(ax, df.empty)
    if not df.empty:
        opts = {"marker": "o", **PlotStyle.get_default_kwargs(), **kwargs}
        ax.plot(df["size"], df["free_energy"], label=label, **opts)
        ax.set(xlabel="Cluster Size", ylabel="Free Energy ($k_B T$)", title="Free Energy Profile")
        if label:
            ax.legend()
    return ax


def plot_size_distribution(df, ax=None, log_scale=True, label=None, **kwargs):
    ax = _axes(ax, df.empty)
    if not df.empty:
        kwargs.setdefault("alpha", .7)
        ax.bar(df["size"], df["probability"], label=label, **kwargs)
        ax.set(xlabel="Cluster Size", ylabel="Probability", title="Cluster Size Distribution")
        if log_scale:
            ax.set_yscale("log")
        if label:
            ax.legend()
    return ax


def plot_growth_probabilities(df, ax=None, **kwargs):
    ax = _axes(ax, df.empty)
    if not df.empty:
        for column, label, color, marker in (
            ("growth_prob", "Growth (Assoc)", "green", "^"),
            ("shrink_prob", "Shrinkage (Dissoc)", "red", "v"),
        ):
            opts = dict(PlotStyle.get_default_kwargs(), color=color, marker=marker)
            opts.update(kwargs)
            ax.plot(df["size"], df[column], label=label, **opts)
        ax.set(xlabel="Cluster Size", ylabel="Probability", ylim=(0, 1),
               title="Growth vs Shrinkage Probabilities")
        ax.legend()
    return ax


def plot_heatmap(matrix, ax=None, log_scale=True, cmap="viridis", title="Transition Matrix"):
    ax = _axes(ax, matrix.size == 0)
    if matrix.size:
        import seaborn as sns
        data = np.log1p(matrix) if log_scale else matrix
        label = "Log(Count + 1)" if log_scale else "Count"
        sns.heatmap(data, ax=ax, cmap=cmap, cbar_kws={"label": label})
        ax.set(xlabel="From Size (Index)", ylabel="To Size (Index)", title=title)
        ax.invert_yaxis()
    return ax
