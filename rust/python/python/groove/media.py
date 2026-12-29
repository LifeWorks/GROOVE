"""Standalone saved-frame controls. The optional reference classes live in groove.compat."""
from __future__ import annotations

from collections import deque
from collections.abc import Mapping
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal
import itertools
import math
import os
from pathlib import Path
import shutil
import subprocess

from . import _native
from .trajectory import Trajectory


def _numbers(value):
    return tuple(float(x) for x in value.strip("[]").replace(",", " ").split())


def _parameter_file(path):
    _, fields = _native.inventory(path)
    values = {name.lower(): value for _, section, _, name, value in fields
              if section.lower() in ("parameters", "boundaries")}
    box = _numbers(values.get("waterbox", ""))
    if len(box) != 3 or not all(math.isfinite(d) and d > 0 for d in box):
        raise ValueError(f"Expected a positive three-dimensional WaterBox in {path}")
    step = Decimal(values["timestep"]) if "timestep" in values else None
    if step is not None and (not step.is_finite() or step <= 0):
        raise ValueError(f"Invalid timeStep in {path}")
    labels = [name for _, section, _, name, _ in fields if section == "molecules"]
    return box, step, labels


def _radius(fields, sites):
    # The legacy movie uses the translational radius when both estimates
    # agree within 5 percent. These are display sizes in nm, never solver input.
    def mean(key):
        values = _numbers(fields.get(key, "0"))
        return sum(values) / len(values)

    d, dr = mean("d"), mean("dr")
    factor = 1.380649e-23 * 298.15 * 1e21 / (math.pi * 8.9e-4)
    trans = factor / (6 * d) if d > 0 else None
    rot = (factor / (8 * dr)) ** (1 / 3) if dr > 0 else None
    if trans and rot and abs(trans - rot) <= .05 * max(trans, rot):
        return trans
    return max(sites, default=0.) or trans or rot or 1.


def _templates(model, names):
    paths = {p.stem: p for p in model.parent.glob("*.mol")}
    for name in dict.fromkeys(names or sorted(paths)):
        if name not in paths:
            yield name, None, 1.
            continue
        _, rows = _native.inventory(paths[name])
        fields = {k.lower(): v for _, group, _, k, v in rows if group == "template"}
        coords = [(k, _numbers(v)) for _, group, _, k, v in rows if group == "sites"]
        origin = next((v for k, v in coords if k.upper() == "COM"), (0., 0., 0.))
        sites = [math.dist(origin, v) for k, v in coords if k.upper() != "COM"]
        yield fields.get("name", name), len(sites), _radius(fields, sites)


def _pdb_files(folder):
    saved = sorted((int(p.stem), p) for p in folder.glob("*.pdb") if p.stem.isdecimal())
    if len({n for n, _ in saved}) != len(saved):
        raise ValueError(f"Duplicate numeric iterations in {folder}")
    return saved


def _centers(run, source, box, sizes, stride):
    if source not in {"auto", "pdb", "xyz"}:
        raise ValueError("source must be auto, pdb or xyz")
    saved = [] if source == "xyz" else _pdb_files(run.pdb)
    if source == "pdb" and not saved:
        raise FileNotFoundError(f"No numbered PDB frames in {run.pdb}")
    width = 3 if saved else 4
    names = {key[:width]: key for key in sizes}
    if len(names) != len(sizes):
        raise ValueError(f"Ambiguous {width}-character labels in saved coordinates")
    if saved:
        for step, path in saved[::stride]:
            points = []
            for name, site, pos in _native.pdb_atoms(path):
                if site == "COM":
                    points.append((names.get(name, name), tuple(x - d / 2 for x, d in zip(pos, box))))
            yield step, points
        return
    path = run.data / "trajectory.xyz"
    if not path.is_file():
        raise FileNotFoundError(f"No XYZ trajectory at {path}")
    if not names or None in sizes.values():
        raise FileNotFoundError("XYZ center extraction requires a .mol file for each label")
    raw = _native.XyzCenters(str(path), {key: sizes[name] for key, name in names.items()})
    for step, points in itertools.islice(raw, 0, None, stride):
        yield step, [(names[name], pos) for name, pos in points]


def _color(value):
    if isinstance(value, str):
        from PIL.ImageColor import getrgb
        return getrgb(value)[:3]
    if len(value) != 3 or not all(math.isfinite(v) and 0 <= v <= 255 for v in value):
        raise ValueError("Use an RGB triple or a CSS color")
    multiplier = 255 if max(value) <= 1 else 1
    return tuple(round(v * multiplier) for v in value)


def _label(step, dt, unit):
    if dt is None:
        return f"Step {step}"
    scale = {"s": 1_000_000, "ms": 1000, "us": 1, "μs": 1, "µs": 1}
    if unit not in scale:
        raise ValueError("time_unit must be s, ms or us")
    number = (dt * step / scale[unit]).normalize()
    return f"{number:f} {'µs' if scale[unit] == 1 else unit}"


def _projector(box, width, height, view, margin):
    az, el = map(math.radians, view)
    ca, sa, ce, se = math.cos(az), math.sin(az), math.cos(el), math.sin(el)

    def rotate(point):
        x, y, z = point
        along = x * ca + y * sa
        return y * ca - x * sa, along * se - z * ce, along * ce + z * se

    corners = {key: rotate([s * d / 2 for s, d in zip(key, box)])
               for key in itertools.product((-1, 1), repeat=3)}
    span = [max(abs(p[i]) for p in corners.values()) for i in (0, 1)]
    scale = .46 * min(width / span[0], (height - margin) / span[1])

    def pixel(point):
        u, v, z = point
        return width / 2 + scale * u, (height + margin) / 2 + scale * v, scale * z

    edges = [(pixel(a)[:2], pixel(b)[:2]) for (s, a), (t, b) in itertools.combinations(corners.items(), 2)
             if sum(u != v for u, v in zip(s, t)) == 1]
    return lambda xyz: pixel(rotate(xyz)), scale, edges


def _render_in_order(frames, render, workers):
    if workers == 1:
        yield from map(render, frames)
        return
    # Allow only one outstanding frame per worker, in original file order.
    with ThreadPoolExecutor(max_workers=workers) as pool:
        pending = deque()
        for frame in frames:
            pending.append(pool.submit(render, frame))
            if len(pending) == workers:
                yield pending.popleft().result()
        for future in pending:
            yield future.result()


def _save_gif(path, images, fps, loop):
    from PIL import GifImagePlugin
    # Include a local palette for each frame, keeping repeated frames distinct.
    with path.open("xb") as stream:
        for i, image in enumerate(images):
            indexed = image.quantize(colors=256)
            if i == 0:
                stream.writelines(GifImagePlugin.getheader(indexed, info={"loop": loop})[0])
            stream.writelines(GifImagePlugin.getdata(
                indexed, duration=max(1, round(100 / fps)) * 10, include_color_table=i != 0))
        stream.write(b";")


def _save_mp4(path, images, size, fps, encoder):
    command = [encoder, "-n", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24",
               "-s", f"{size[0]}x{size[1]}", "-r", str(fps), "-i", "-", "-an", "-vcodec",
               "libx264", "-threads", "1", "-pix_fmt", "yuv420p", str(path)]
    with subprocess.Popen(command, stdin=subprocess.PIPE) as writer:
        try:
            for frame in images:
                writer.stdin.write(frame.tobytes())
            writer.stdin.close()
        except BaseException:
            writer.kill()
            raise
        if writer.wait():
            raise RuntimeError(f"FFmpeg could not write {path}")


def render_trajectory_movie(sim_dir=".", output="trajectory.gif", *, source="auto", parms_file=None,
                            size=(800, 800), fps=10, loop=0, frame_stride=1, view=(35., 25.),
                            radii=None, radius_scale=3., colors=None, time_unit=None, show_box=True,
                            show_time=True, show_legend=False, time_font_size=None, supersample=2,
                            frames_dir=None, n_jobs=1, progress=True) -> Path | None:
    """Render saved centers with Rust, Pillow and an optional MP4 encoder. Use new output paths."""
    from PIL import Image, ImageDraw, ImageFont
    if output is None and frames_dir is None:
        raise ValueError("Supply output or frames_dir")
    if frame_stride < 1 or fps <= 0 or radius_scale <= 0 or supersample < 1 or min(size) < 1:
        raise ValueError("frame_stride, fps, radius_scale, supersample and size must be positive")
    path = Path(output) if output is not None else None
    if path is not None:
        if path.suffix.lower() not in {".gif", ".mp4"}:
            raise ValueError("Use a .gif or .mp4 destination")
        if path.exists():
            raise FileExistsError(path)
        if path.suffix.lower() == ".mp4":
            from . import _encoder
            encoder = shutil.which("ffmpeg")
            if not _encoder._h264(encoder):
                encoder = _encoder._extra()
    run = Trajectory(sim_dir, model=parms_file)
    box, dt, names = _parameter_file(run.model)
    palette = ("#137c9d", "#dd683d", "#5d50a6", "#1e936f", "#af497b", "#bd841e")
    sites, style = {}, {}
    for i, (name, count, default) in enumerate(_templates(run.model, names)):
        sites[name] = count
        radius = radii.get(name) if isinstance(radii, Mapping) else radii
        shade = _color((colors or {}).get(name, palette[i % len(palette)]))
        style[name] = (float(default if radius is None else radius), shade)
    frames = _centers(run, source, box, sites, frame_stride)
    first = next(frames, None)
    if first is None:
        raise ValueError("No saved frames")
    size = tuple(d + d % 2 for d in size)
    width, height = (d * supersample for d in size)
    font_size = (time_font_size or max(10, round(min(size) * .055))) * supersample
    if width * height > 64_000_000:
        raise ValueError("Reduce frame size or supersampling to at most 64 megapixels")
    margin = min(height // 4, font_size * 2) if show_time or show_legend else 0
    project, scale, edges = _projector(box, width, height, view, margin)
    if frames_dir is not None:
        frames_dir = Path(frames_dir)
        frames_dir.mkdir(parents=True, exist_ok=True)
    if path is not None:
        path.parent.mkdir(parents=True, exist_ok=True)

    def render(item):
        (step, points) = item
        spheres = []
        for name, position in points:
            if name not in style:
                raise ValueError(f"No display type for saved label {name!r}")
            radius, color = style[name]
            spheres.append((project(position), radius * radius_scale * scale, color))
        overlay = _native.spheres(width, height, spheres)
        image = Image.new("RGB", (width, height), "#f8fafc")
        draw = ImageDraw.Draw(image)
        if show_box:
            for edge in edges:
                draw.line(edge, fill="#99acbe", width=supersample)
        layer = Image.frombytes("RGBA", image.size, overlay)
        image.paste(layer, (0, 0), layer)
        if show_time:
            font = ImageFont.load_default(size=font_size)
            # Pillow's built-in face can lack the micro sign. Use the
            # same ASCII unit accepted by the movie command.
            label = _label(step, dt, time_unit or "us").replace("µs", "us")
            draw.text((font_size // 2, font_size // 3), label, fill="#1c3142", font=font)
        if show_legend:
            font = ImageFont.load_default(size=max(9, font_size * 2 // 3))
            x = width - font_size // 2
            for name, (radius, color) in reversed(style.items()):
                text = f"{name}  {radius:.3g} nm"
                x -= draw.textlength(text, font=font)
                draw.text((x, font_size // 2), text, font=font, fill=color)
                x -= font_size
        return image.resize(size, Image.Resampling.LANCZOS) if supersample != 1 else image

    def images():
        seq = itertools.chain([first], frames)
        workers = n_jobs if n_jobs > 0 else (os.cpu_count() or 1)
        output_frames = _render_in_order(seq, render, workers)
        for index, image in enumerate(output_frames):
            if frames_dir is not None:
                with (frames_dir / f"frame_{index:05d}.png").open("xb") as target:
                    image.save(target, format="PNG")
            if progress and index % 100 == 0:
                import sys
                print(f"GROOVE Studio rendered {index + 1} frames", file=sys.stderr)
            yield image

    if path is None:
        for _ in images():
            pass
    elif path.suffix.lower() == ".gif":
        _save_gif(path, images(), fps, loop)
    else:
        _save_mp4(path, images(), size, fps, encoder)
    return path


def _exchange(model, folder, title, encoding):
    """Delegate only the interchange format to the installed Simularium library."""
    import colorsys
    from tempfile import TemporaryDirectory

    if not model.is_file():
        raise FileNotFoundError(model)
    if not folder.is_dir():
        raise FileNotFoundError(folder)
    if encoding not in {"json", "binary"}:
        raise ValueError("output_format must be binary or json")
    templates = sorted(model.parent.glob("*.mol"))
    if not templates:
        raise FileNotFoundError(f"No .mol files beside {model}")
    saved = _pdb_files(folder)
    if not saved:
        raise FileNotFoundError(f"No numbered PDB frames under {folder}")
    box, step, _ = _parameter_file(model)
    if step is None:
        raise ValueError(f"Missing timeStep in {model}")
    try:
        import numpy as np
        from simulariumio import CameraData, DisplayData, DISPLAY_TYPE, MetaData, UnitData
        from simulariumio.nerdss import NerdssConverter, NerdssData
        from simulariumio.filters import TranslateFilter
        from simulariumio.writers import BinaryWriter, JsonWriter
    except ImportError as exc:
        raise ImportError(f"Install the simularium extra for this wheel. Missing {exc.name!r}.") from exc

    display = {}
    items = _native.display_radii(model, templates)
    for i, (label, radii) in enumerate(items):
        rgb = colorsys.hsv_to_rgb(i / len(items), .7, .9)
        color = "#" + "".join(f"{int(component * 255):02X}" for component in rgb)
        for site, radius in radii:
            display[f"{label}#{site}"] = DisplayData(
                name=f"{label}-{site}", color=color, radius=radius, display_type=DISPLAY_TYPE.SPHERE)
    dims = np.array(box, dtype=float)
    camera = CameraData(position=np.array([0., 0., dims[2] / 2]))
    metadata = MetaData(trajectory_title=title, box_size=dims, camera_defaults=camera)
    # Let simulariumio process only numbered snapshots. Link to files when
    # possible and use copies on systems without user-created links.
    with TemporaryDirectory(prefix="groove-exchange-") as temporary:
        for iteration, path in saved:
            target = Path(temporary) / f"{iteration}.pdb"
            try:
                target.symlink_to(path.resolve(strict=True))
            except OSError:
                shutil.copyfile(path, target)
        source = NerdssData(path_to_pdb_files=temporary, display_data=display, meta_data=metadata,
                            time_units=UnitData("µs", float(step)), spatial_units=UnitData("nm", 1))
        frames = NerdssConverter(source).filter_data([TranslateFilter(default_translation=-.5 * dims)])
        writer = JsonWriter if encoding == "json" else BinaryWriter
        writer.save(frames, title, False)


def convert_simularium(input_dir: str, output_name: str, pdb_folder: str = "",
                       output_format: str = "binary") -> None:
    """Write output_name.simularium from numbered snapshots, without ioNERDSS."""
    root = Path(input_dir)
    run = Trajectory(root)
    path = Path(str(output_name) + ".simularium")
    if path.exists():
        raise FileExistsError(path)
    _exchange(run.model, Path(pdb_folder) if pdb_folder else run.pdb, str(output_name),
              output_format.lower())
