"""Two-panel vector plots for the PBS scaling series, using only the standard library."""
from html import escape
from math import ceil, floor, log2, log10

SERIES = [
    ("v031", "ompi5", "0.3.1 native", "#52627b", "7 5"),
    ("new", "ompi5", "0.4.0 native", "#006d66", ""),
    ("new", "rsmpi5", "0.4.0 rsmpi", "#b44b05", "3 4"),
]


def mark(x, y, index, color):
    if index == 0:
        return f'<rect x="{x - 4:.2f}" y="{y - 4:.2f}" width="8" height="8" fill="{color}"/>'
    if index == 1:
        return f'<circle cx="{x:.2f}" cy="{y:.2f}" r="5" fill="white" stroke="{color}" stroke-width="2.6"/>'
    return f'<path d="M{x:.2f} {y-5.5:.2f}l5.5 10h-11Z" fill="{color}"/>'


def scale(max_value):
    unit = 10 ** floor(log10(max_value / 5))
    gap = next(n * unit for n in (1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10) if n * unit >= max_value / 5)
    return gap, ceil(max_value / gap)


def figure(items, title, note, horizontal, ticks, fields, labels, unit, workers=False, logarithmic=False):
    lines = ['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="474" viewBox="0 0 1080 474"',
             '  role="img" aria-labelledby="chart-title chart-desc">',
             f'<title id="chart-title">{escape(title)}</title>',
             f'<desc id="chart-desc">{escape(note)} All values are three-sample medians. See scaling.tsv for data.</desc>',
             '<rect width="1080" height="474" rx="12" fill="#f8fafc"/>',
             '<g font-family="DejaVu Sans, sans-serif" fill="#182b43">']

    def text(x, y, label, size=14, weight=400, anchor="middle", ink="#263d56"):
        lines.append(f'<text x="{x:.2f}" y="{y:.2f}" font-size="{size}" font-weight="{weight}" '
                     f'text-anchor="{anchor}" fill="{ink}">{escape(str(label))}</text>')

    def line(x1, y1, x2, y2, color, dash="", thickness=1):
        style = f' stroke-dasharray="{dash}"' if dash else ""
        lines.append(f'<line x1="{x1:.2f}" x2="{x2:.2f}" y1="{y1:.2f}" y2="{y2:.2f}" '
                     f'stroke="{color}" stroke-width="{thickness}"{style}/>')

    text(28, 37, title, 22, 700, "start", "#132a45")
    text(28, 65, note, 15, 400, "start")
    for i, (_, _, label, color, dash) in enumerate(SERIES):
        x = 514 + i * 181
        line(x, 29, x + 32, 29, color, dash, 2.6)
        lines.append(mark(x + 16, 29, i, color))
        text(x + 40, 34, label, 14, 600, "start", color)
    maximum = max(row[key] for row in items for key in fields)
    gap, count = scale(max(maximum, 100 if unit == "%" else 0))
    if logarithmic:
        minimum = min(row[key] for row in items for key in fields)
        base = floor(log2(minimum))
        count = ceil(log2(maximum)) - base
    for j, (field, label) in enumerate(zip(fields, labels)):
        x0, top, width, height = 89 + j * 525, 135, 423, 223
        lines.append(f'<rect x="{x0-72}" y="86" width="520" height="345" rx="8" fill="white"/>')
        text(x0 - 46, 115, label, 17, 700, "start")

        def x(value):
            return x0 + width * ticks.index(value) / (len(ticks) - 1)

        def y(value):
            steps = log2(value) - base if logarithmic else value / gap
            return top + height * (1 - steps / count)

        for i in range(count + 1):
            v = 2 ** (i + base) if logarithmic else i * gap
            line(x0, y(v), x0 + width, y(v), "#93a7bb" if i == 0 else "#dce5ef")
            text(x0 - 11, y(v) + 5, f"{v:g}{unit}", 13, 400, "end")
        if unit == "%":
            line(x0, y(100), x0 + width, y(100), "#7d91a5", "2 5")
        for v in ticks:
            text(x(v), top + height + 24, v, 13)
        text(x0 + width / 2, top + height + 54, horizontal, 14, 600)
        for idx, (build, engine, _, color, dash) in enumerate(SERIES):
            rows = [r for r in items if r["build"] == build and r["engine"] == engine
                    and (not workers or int(r["hosts"]) == j + 1)]
            points = sorted((x(int(r["workers"] if workers else r["cores"])), y(r[field])) for r in rows)
            assert len({u for u, v in points}) == len(points) and points
            for (u, v), (u2, v2) in zip(points, points[1:]):
                line(u, v, u2, v2, color, dash, 2.5)
            for u, v in points:
                lines.append(mark(u, v, idx, color))
    text(28, 458, "GROOVE   /   D   ·   Open MPI 5.0.8 + UCX   ·   One warmup and three timed runs   ·   Median   ·   Points are measured layouts",
         13, 400, "start", "#415a73")
    return "\n".join(lines + ["</g>", "</svg>", ""])


def charts(rows):
    strong = [r for r in rows if r["series"] == "strong"]
    weak = [r for r in rows if r["series"] == "weak"]
    hybrid = [r for r in rows if r["series"] == "fixed32" and int(r["hosts"]) <= 2]
    ticks = [2**i for i in range(8)]
    labels = ["End to end", "Solver"]
    return {
        "elapsed.svg": figure(strong, "Strong scaling · elapsed time",
                              "32,768 particles. Each vertical interval doubles elapsed seconds. Lower is faster. The minimum moved to 32 ranks.",
                              "MPI ranks", ticks, ["wall_s", "solve_s"], labels, " s", logarithmic=True),
        "speedup.svg": figure(strong, "Strong scaling · speedup",
                              "32,768 particles. Each series uses its own one-rank reference. One host through 32 ranks, two at 64 and four at 128.",
                              "MPI ranks", ticks, ["wall_x", "solve_x"], labels, "×"),
        "efficiency.svg": figure(strong, "Strong scaling · efficiency",
                                 "Speedup divided by physical cores. A faster one-rank solver can lower relative efficiency at the same core count.",
                                 "MPI ranks", ticks, ["wall_eff_pct", "solve_eff_pct"], labels, "%"),
        "weak.svg": figure(weak, "Weak scaling · efficiency",
                           "1,024 particles per rank. Eight ranks per host. Each curve divides the one-host time by the time for the larger problem.",
                           "MPI ranks across 1, 2 and 4 hosts", [8, 16, 32],
                           ["wall_eff_pct", "solve_eff_pct"], labels, "%"),
        "workers.svg": figure(hybrid, "32 cores · elapsed time",
                              "32,768 particles. More workers means fewer ranks at equal total cores. Lower is faster. Squares mark the measured 0.3.1 layouts.",
                              "Workers per rank", [1, 2, 4, 8], ["wall_s", "wall_s"],
                              ["One host", "Two hosts"], " s", True),
    }


def adapter_plot(deltas):
    """Plot every native/portable comparison, including unfavorable and noisy timings."""
    rows = [r for r in deltas if r["change"] == "adapter"]
    fields = ("wall", "solve")
    series = ("delta", 1, 2, 3)
    values = [r[f"{f}_{s}_pct"] for r in rows for f in fields for s in series]
    left, right = min(-5, 5 * floor(min(values) / 5)), max(10, 5 * ceil(max(values) / 5))
    bottom = 146 + len(rows) * 28
    lines = [f'<svg xmlns="http://www.w3.org/2000/svg" width="1110" height="{bottom + 58}" '
             f'viewBox="0 0 1110 {bottom + 58}" role="img" aria-labelledby="title note">',
             '<title id="title">rsmpi elapsed time relative to native MPI</title>',
             '<desc id="note">Small points are matched passes. The main dot compares medians. '
             'A positive percentage means rsmpi used more time. The dashed line is five percent.</desc>',
             '<rect width="100%" height="100%" fill="white"/>',
             '<g font-family="DejaVu Sans, sans-serif" font-size="13" fill="#233951">']

    def label(x, y, data, align="start", size=13, bold=400):
        lines.append(f'<text text-anchor="{align}" x="{x:.1f}" y="{y}" font-size="{size}" '
                     f'font-weight="{bold}">{escape(data)}</text>')

    def bar(x1, y1, x2, y2, color, dashed=False):
        style = ' stroke-dasharray="4 4"' if dashed else ""
        lines.append(f'<line x1="{x1:.1f}" y1="{y1}" x2="{x2:.1f}" y2="{y2}" stroke="{color}"{style}/>')

    def point(x, y, big, color):
        radius = 5 if big else 2.7
        fill = color if big else "#8797ac"
        lines.append(f'<circle cx="{x:.1f}" cy="{y}" r="{radius}" fill="{fill}"/>')

    label(20, 32, "rsmpi vs native · elapsed time change", size=22, bold=700)
    label(20, 60, "Same MPI, network and CPU layout in each pair. Positive values mean rsmpi took longer.", size=15)
    for i, key in enumerate(["Model", "Particles", "MPI", "Path", "Hosts", "Ranks × W"]):
        label([20, 82, 162, 213, 273, 331][i], 119, key, size=13, bold=700)
    for i, row in enumerate(rows):
        y = 148 + i * 28
        if not i % 2:
            lines.append(f'<rect x="10" y="{y - 14}" width="1090" height="28" fill="#f2f6fa"/>')
        family, count, _, _, engine, path, hosts, ranks, workers = row["test"].split("-")
        for x, data in zip([38, 82, 171, 213, 289, 338], [family, f"{int(count):,}", engine[-1],
                           "TCP" if path == "ob1" else "UCX", hosts, f"{ranks} × {workers}"]):
            label(x, y + 5, data)

    for j, (field, title, color) in enumerate(zip(fields, ("End to end", "Solver"), ("#006d66", "#325592"))):
        start = 455 + j * 328

        def x(v):
            return start + (v - left) / (right - left) * 233

        label(start + 116, 88, title, "middle", 16, 700)
        ticks = range(left, right + 1, 5 * max(1, ceil((right - left) / 30)))
        for tick in sorted(set(ticks) | {0, 5}):
            if tick == 5 or (tick and min(abs(tick), abs(tick - 5)) * 233 / (right - left) > 36):
                label(x(tick), 117, f"{tick:+d}%", "middle", 12)
        label(x(0), 117, "0", "middle", 12)
        bar(x(0), 127, x(0), bottom - 14, "#758ba6")
        bar(x(5), 127, x(5), bottom - 14, "#b45309", True)
        for i, row in enumerate(rows):
            y = 148 + i * 28
            val, *passes = [row[f"{field}_{k}_pct"] for k in series]
            bar(x(min(passes)), y + 5, x(max(passes)), y + 5, "#8797ac")
            for sample in passes:
                point(x(sample), y + 5, False, color)
            point(x(val), y - 3, True, "#b45309" if val > 5 else color)
            label(start + 306, y + 5, f"{val:+.2f}%", "end")
    label(20, bottom + 8, "Large dot and number = change in medians. Small dots = three paired passes. Dashed line = +5% review threshold.")
    label(20, bottom + 33, "MPI 4 or 5 denotes the Open MPI major version. W is workers per rank. No native MPICH comparator is available.")
    return "\n".join(lines + ["</g>", "</svg>", ""])
