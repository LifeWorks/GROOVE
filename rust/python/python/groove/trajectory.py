"""Present GROOVE and legacy run layouts to optional trajectory readers."""
from __future__ import annotations

from contextlib import contextmanager
import csv
from decimal import Decimal
from pathlib import Path
from tempfile import TemporaryDirectory

from . import compat, _native


def _new(path: Path | str) -> Path:
    result = Path(path).absolute()
    if result.exists() or result.is_symlink():
        raise FileExistsError(f"Choose a new output path. Already exists: {result}")
    if not result.parent.is_dir():
        raise FileNotFoundError(f"Create the parent directory {result.parent}")
    return result


def _model(root: Path) -> Path:
    if (root / "groove.input").is_file():
        first = (root / "groove.input").read_text().splitlines()
        if first and first[0]:
            return root / first[0]
    if (root / "parms.inp").is_file():
        return root / "parms.inp"
    inputs = sorted(root.glob("*.inp"))
    if len(inputs) == 1:
        return inputs[0]
    raise ValueError(f"Specify model= or --model FILE for {root} ({len(inputs)} input files)")


class Trajectory:
    """Read a run without moving tables, replacing snapshots or changing directory."""

    def __init__(self, root: str | Path, *, model: str | Path | None = None):
        self.root = Path(root).expanduser().resolve(strict=True)
        if self.root.name == "DATA" and not (self.root / "DATA").exists():
            self.root = self.root.parent
        self.data = self.root / "DATA" if (self.root / "DATA").is_dir() else self.root
        self.pdb = self.data / "PDB"
        if self.data != self.root and (self.root / "PDB").is_dir():
            if self.pdb.is_dir() and self.pdb.resolve() != (self.root / "PDB").resolve():
                raise ValueError("Two different PDB directories are present. Select an unambiguous run.")
            self.pdb = self.root / "PDB"
        self.model = (Path(model).expanduser() if model else _model(self.root)).resolve(strict=True)
        if not self.model.is_file():
            raise FileNotFoundError(self.model)

    @contextmanager
    def _layout(self):
        # Only link existing inputs into a disposable, private directory.
        # All output destinations are absolute and outside this directory.
        with TemporaryDirectory(prefix="groove-view-") as directory:
            base = Path(directory)
            (base / "parms.inp").symlink_to(self.model)
            (base / "DATA").symlink_to(self.data, target_is_directory=True)
            if self.pdb.is_dir():
                (base / "PDB").symlink_to(self.pdb, target_is_directory=True)
            for file in self.model.parent.glob("*.mol"):
                (base / file.name).symlink_to(file)
            for pattern in ("*_system.json", "*detailed_summary*.txt"):
                for file in self.root.glob(pattern):
                    (base / file.name).symlink_to(file)
            yield base

    def movie(self, output: str | Path | None, *, frames_dir=None, backend="auto", **options):
        """Write GIF, MP4 or PNG frames. Pass remaining renderer options by name."""
        path = _new(output) if output is not None else None
        frames = _new(frames_dir) if frames_dir is not None else None
        if backend not in ("auto", "studio", "compat"):
            raise ValueError("backend must be auto, studio or compat")
        if backend == "studio" or (backend == "auto" and not compat.installed()):
            from .media import render_trajectory_movie
            options.setdefault("parms_file", self.model)
            return render_trajectory_movie(self.root, path, frames_dir=frames, **options)
        with self._layout() as base:
            if path is not None and path.suffix.lower() == ".mp4":
                from . import _encoder
                return _encoder.render(base, path, frames, options)
            return compat.render_trajectory_movie(base, path, frames_dir=frames, **options)

    def simularium(self, output: str | Path, *, format: str = "binary", backend="auto") -> Path:
        """Write one binary or JSON .simularium file from numeric PDB frames."""
        dest = _new(output)
        if dest.suffix != ".simularium" or format not in ("binary", "json"):
            raise ValueError("use a .simularium destination and binary or json format")
        if backend not in ("studio", "auto", "compat"):
            raise ValueError("backend must be auto, studio or compat")
        if backend == "studio" or (backend == "auto" and not compat.installed()):
            from .media import _exchange
            _exchange(self.model, self.pdb, str(dest.with_suffix("")), format)
        else:
            with self._layout() as base:
                compat.convert_simularium(str(base), str(dest.with_suffix("")), output_format=format)
        if not dest.is_file() or dest.stat().st_size == 0:
            raise RuntimeError("No output. Check the Simularium extras and pandas<3.")
        return dest

    def ovito(self, output: str | Path, **options) -> Path:
        """Use the legacy XYZ animation with a dedicated OVITO installation."""
        path = _new(output)
        if path.suffix.lower() != ".gif":
            raise ValueError("the legacy OVITO exporter writes GIF")
        compat.visualize_trajectory_ovito(
            str(self.data / "trajectory.xyz"), save_gif=True, gif_name=str(path), **options)
        return path

    def timestamps(self) -> list[tuple[int, str]]:
        """Sort saved iterations numerically and preserve microsecond resolution."""
        _, fields = _native.inventory(self.model)
        step, = [Decimal(value) for _, section, _, key, value in fields
                 if section.lower() == "parameters" and key.lower() == "timestep"]
        iterations = sorted(int(f.stem) for f in self.pdb.glob("*.pdb") if f.stem.isdecimal())
        if not iterations or len(set(iterations)) != len(iterations):
            raise ValueError(f"expected distinct numeric PDB frames in {self.pdb}")
        return [(n, format((step * n).normalize(), "f")) for n in iterations]

    def pymol(self, directory: str | Path, *, add_timestamp_overlay=True,
              timestamp_font_size=18, **options) -> Path:
        """Export in a dedicated PyMOL process. Keep times in a side table, even without overlays."""
        from .analysis.visualization import add_timestamp_overlay_to_frame, export_pymol_pdb_movie
        path = _new(directory)
        labels = self.timestamps()
        with self._layout() as base:
            export_pymol_pdb_movie(
                base_dir=base, pdb_dir=base / "PDB", out_dir_name=str(path),
                add_timestamp_overlay=False, **options)
        with (path / "times.csv").open("x", encoding="utf-8", newline="") as stream:
            writer = csv.writer(stream)
            writer.writerow(("file", "iteration", "time_us"))
            places = max(len(stamp.partition(".")[2]) for _, stamp in labels)
            anchor = None
            for number, (iteration, stamp) in enumerate(labels, 1):
                frame = path / f"frame{number:04d}.png"
                if not frame.is_file():
                    raise FileNotFoundError(frame)
                if add_timestamp_overlay:
                    anchor = add_timestamp_overlay_to_frame(
                        frame, f"t = {Decimal(stamp):.{places}f} µs", font_size=timestamp_font_size,
                        margin_x=12, margin_y=12, pad_x=10, pad_y=6, anchor=anchor)
                writer.writerow((frame.name, iteration, stamp))
        return path
