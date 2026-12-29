"""Finite, import-level routes for the frozen 2.2.5 surface."""
from ..compat import PUBLIC

ROOT = "ionerdss"
PROFILES = {name: "compat" for name in PUBLIC}
PROFILES.update(Analyzer="analysis", Simulation="base", render_trajectory_movie="movie",
                convert_simularium="simularium", visualize_trajectory_ovito="ovito")

# Pairs preserve the module suffix. An empty suffix denotes top-level names.
ROUTES = {
    "": PROFILES,
    ".analysis": dict.fromkeys(("Analyzer", "SimulationMetadata", "SimulationData"), "analysis")
                 | {"LegacyPlotInterface": "plots"},
    ".analysis.api": {"Analyzer": "analysis", "Plotter": "plots"},
    ".analysis.io.loader": {"DataLoader": "analysis"},
    ".analysis.core.types": {"SimulationMetadata": "analysis", "SimulationData": "analysis"},
    ".analysis.core.simulation": {"Simulation": "analysis"},
    ".analysis.legacy.interface": {"LegacyPlotInterface": "plots"},
    ".analysis.processing.transitions": dict.fromkeys((
        "compute_size_distribution_transition_matrix", "compute_free_energy",
        "compute_transition_probabilities"), "analysis"),
    ".analysis.visualization.config": {"PlotStyle": "plots"},
    ".analysis.visualization.plots": dict.fromkeys((
        "plot_free_energy", "plot_size_distribution", "plot_growth_probabilities",
        "plot_heatmap"), "plots"),
    ".nerdss_simulation": {"Simulation": "base", "resolve_nerdss_executable": "base"},
    ".nerdss_simulation.simulation": {"Simulation": "base"},
}

WARNINGS = {
    "types": "Check returned types, paths and exceptions, including ambiguous or missing run IDs.",
    "seeds": "Check the recorded stream for each repeat. The historical launcher could omit the seed.",
    "restart": "Use native restart or review legacy=True and its paired historical state.",
    "transition": "Select kind per tracked label. Compare the original multi-type matrix and schedules.",
    "clock": "Compare time axes, sample intervals, units and the treatment of missing samples.",
    "json": "Review registry identity and round-trip data. Consider groove.load_system for restoration.",
    "labels": "Check the time units, frame selection, palette and labels on saved or displayed plots.",
    "path": "Select a verified local executable. Review deprecated nerdss_dir and explicit nerdss_path.",
    "provider": "Keep the pinned compatibility profile and check required external programs.",
    "media": "Check optional arguments, file paths and output. Select the original adapter if needed.",
    "solver": "Check solver initialization and zero-rate behavior before comparing stochastic runs.",
}


def cautions(names, profiles):
    """Review guidance only. Never edit keyword arguments or calls."""
    selected = {"types"}
    lower = {name.lower() for name in names}
    if "simulation" in lower and "base" in profiles or lower & {
            "run_new_simulations", "run_simulations", "run_restart_simulations"}:
        selected.update(("seeds", "restart", "path"))
    if lower & {"resolve_nerdss_executable", "nerdss_dir", "install_nerdss"}:
        selected.add("path")
    if any("restart" in n for n in lower):
        selected.add("restart")
    if "analysis" in profiles or lower & {"analyzer", "get_simulation"}:
        selected.update(("transition", "clock"))
    if any("transition" in n for n in lower):
        selected.add("transition")
    if any("time_series" in n for n in lower):
        selected.add("clock")
    if lower & {"system", "load", "from_dict", "load_system"} or any("json" in n for n in lower):
        selected.add("json")
    if profiles & {"plots", "movie", "ovito", "simularium", "desktop"} or any(
            "plot" in n or "gui" in n for n in lower):
        selected.add("labels")
    if profiles & {"compat", "ovito"}:
        selected.add("provider")
    if profiles & {"movie", "simularium"}:
        selected.add("media")
    if any("gillespie" in n or "ode_pipeline" in n for n in lower):
        selected.add("solver")
    return sorted(selected)


def mapping():
    yield "source", "replacement", "disposition", "profile", "review"
    for suffix, table in ROUTES.items():
        for name, profile in sorted(table.items()):
            yield (f"from {ROOT}{suffix} import {name}", f"from groove{suffix} import {name}",
                   "compat" if profile in {"compat", "ovito"} else "auto", profile,
                   ",".join(cautions([name], {profile})))
    yield "import ionerdss", "import groove as ionerdss", "inspect attributes", "inferred", "types"
    yield "import ionerdss as X", "import groove as X", "inspect attributes", "inferred", "types"
    yield "from ionerdss import *", "unchanged", "manual", "compat", "provider"
    yield "unmapped / dynamic / private", "unchanged", "unsupported", "compat", "provider"
    yield "nerdss_dir", "review nerdss_path", "manual", "base", "path"
    yield "System JSON loaders", "review groove.load_system", "manual", "compat", "json"
    yield "run_restart_simulations", "review legacy and segment", "manual", "base", "restart,seeds"
