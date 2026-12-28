"""Two-panel vector plots for the PBS scaling series, using only the standard library."""
from html import escape
from math import ceil, floor, log10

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


def figure(items, title, note, horizontal, ticks, fields, labels, unit, workers=False):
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
    for j, (field, label) in enumerate(zip(fields, labels)):
        x0, top, width, height = 89 + j * 525, 135, 423, 223
        lines.append(f'<rect x="{x0-72}" y="86" width="520" height="345" rx="8" fill="white"/>')
        text(x0 - 46, 115, label, 17, 700, "start")

        def x(value):
            return x0 + width * ticks.index(value) / (len(ticks) - 1)

        def y(value):
            return top + height * (1 - value / (count * gap))

        for i in range(count + 1):
            v = i * gap
            line(x0, y(v), x0 + width, y(v), "#93a7bb" if i == 0 else "#dce5ef")
            text(x0 - 11, y(v) + 5, f"{v:g}{unit}", 13, 400, "end")
        if unit == "%":
            line(x0, y(100), x0 + width, y(100), "#7d91a5", "2 5")
        for v in ticks:
            text(x(v), y(0) + 24, v, 13)
        text(x0 + width / 2, y(0) + 54, horizontal, 14, 600)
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
                              "32,768 particles. More workers per rank means fewer ranks at equal total cores. Lower is faster. The 0.3.1 control uses four workers.",
                              "Workers per rank", [1, 2, 4, 8], ["wall_s", "wall_s"],
                              ["One host", "Two hosts"], " s", True),
    }
