"""Explicit, opt-in notebook style settings."""


class PlotStyle:
    @staticmethod
    def set_style(style: str = "whitegrid", context: str = "paper") -> None:
        import matplotlib.pyplot as plt
        import seaborn as sns
        sns.set_style(style)
        sns.set_context(context)
        plt.rcParams.update({"figure.figsize": (10, 6), "font.size": 12})

    @staticmethod
    def get_default_kwargs() -> dict:
        return {"linewidth": 2, "markersize": 8}
