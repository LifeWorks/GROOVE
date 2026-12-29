"""Isolate the optional movie writer's FFmpeg selection from the caller."""
from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory


def _h264(exe: str | None) -> bool:
    if not exe:
        return False
    try:
        cmd = subprocess.run([exe, "-hide_banner", "-encoders"], capture_output=True, timeout=10)
    except (OSError, subprocess.TimeoutExpired):
        return False
    return cmd.returncode == 0 and any(row.split()[1:2] == [b"libx264"]
                                        for row in cmd.stdout.splitlines())


def _extra() -> str:
    try:
        import imageio_ffmpeg
        encoder = imageio_ffmpeg.get_ffmpeg_exe()
        if _h264(encoder):
            return encoder
    except (ImportError, RuntimeError):
        pass
    raise RuntimeError("MP4 needs FFmpeg with libx264. Install imageio-ffmpeg in this "
                       "environment, select a compatible ffmpeg, or choose GIF or PNG.")


def render(base: Path, output: Path, frames: Path | None, options: dict) -> Path:
    from . import compat
    if _h264(shutil.which("ffmpeg")):
        return compat.render_trajectory_movie(base, output, frames_dir=frames, **options)
    # 2.2.5 always invokes the first ffmpeg it finds. Limit the alternative to
    # one child, preserving streaming and keeping the caller's PATH intact.
    encoder = _extra()
    with TemporaryDirectory(prefix="groove-ffmpeg-") as directory:
        (Path(directory) / "ffmpeg").symlink_to(Path(encoder).resolve(strict=True))
        env = dict(os.environ, PATH=directory + os.pathsep + os.environ.get("PATH", ""))
        request = json.dumps([base, output, frames, options], default=os.fspath)
        proc = subprocess.run([sys.executable, "-B", "-m", "groove._encoder"], input=request,
                              text=True, stderr=subprocess.PIPE, env=env)
        if proc.returncode:
            raise RuntimeError(f"MP4 rendering failed for {output}\n{proc.stderr.strip()}")
    return output


if __name__ == "__main__":
    from . import compat
    source, dest, directory, kwargs = json.load(sys.stdin)
    compat.render_trajectory_movie(source, dest, frames_dir=directory, **kwargs)
