"""Verify independent display data, actual media and encoder controls without the provider."""
from decimal import Decimal
from importlib.metadata import distributions
from importlib.util import find_spec
import json
import math
import os
from pathlib import Path
import subprocess
import sys

from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageSequence
import groove
from groove import media, _native

assert all(find_spec(name) is None for name in ("ionerdss", "numpy", "scipy", "pandas", "matplotlib"))
assert groove.render_trajectory_movie is media.render_trajectory_movie
engine = os.environ["GROOVE_TEST_EXECUTABLE"]
fixture = Path(os.environ["GROOVE_TEST_FIXTURE"])
subprocess.run([engine, "batch", "start", fixture / "model.inp", "-c", fixture / "coords.txt",
                "--out", "replicas", "--seed", "123"], check=True)
run = groove.Trajectory("replicas/1")
box, step, names = media._parameter_file(run.model)
assert box == (60, 60, 60) and step == Decimal("0.3") and names == ["A"]
name, sites, radius = next(media._templates(run.model, names))
assert name == "A" and sites == 2 and radius == math.hypot(-1.515335, .33318, .701461)
assert media._label(4, step, "us") == "1.2 µs"
assert media._label(4, step, "ms") == "0.0012 ms"
assert media._label(4, None, "s") == "Step 4"
for source in ("pdb", "xyz"):
    frames = list(media._centers(run, source, box, {"A": sites}, 1))
    assert [i for i, _ in frames] == list(range(5))
    if source == "xyz":
        lines = (run.data / "trajectory.xyz").read_text().splitlines()
    for i, particles in frames:
        if source == "pdb":
            rows = (run.pdb / f"{i}.pdb").read_text().splitlines()
            expected = [(row[3], tuple(float(v) - 30 for v in row[5:8]))
                        for row in map(str.split, rows) if row[0] == "ATOM" and row[2] == "COM"]
        else:
            expected = [("A", tuple(map(float, lines[11 * i + j].split()[1:]))) for j in (2, 5, 8)]
        assert len(particles) == 3
        assert [(n, tuple(p)) for n, p in particles] == expected
    print("PASS", source, "5 saved iterations and 15 exact centers")
pixels = Image.frombytes("RGBA", (9, 9), _native.spheres(9, 9, [
    ((4.5, 4.5, 2), 2., (255, 0, 0)), ((4.5, 4.5, 0), 2., (0, 0, 255))]))
assert pixels.getpixel((4, 4))[0] > pixels.getpixel((4, 4))[2]
assert pixels.getpixel((0, 0))[3] == 0

subprocess.run([engine, "movie", run.root, "--size", "360", "240", "--fps", "5", "--legend",
                "--frames-dir", "pdb", "--out", "movie.gif"], check=True)
with Image.open("movie.gif") as movie:
    assert movie.size == (360, 240) and movie.n_frames == 5
    assert [f.info["duration"] for f in ImageSequence.Iterator(movie)] == [200] * 5
# Match the actual saved crop. A correct timestamp string alone does
# not detect a missing glyph in the movie-only font.
stamp = Image.new("RGB", (720, 480), "#f8fafc")
ImageDraw.Draw(stamp).text((13, 8), "1.2 us", font=ImageFont.load_default(size=26), fill="#1c3142")
stamp = stamp.resize((360, 240), Image.Resampling.LANCZOS)
roi = (0, 0, 68, 24)
assert ImageChops.difference(stamp.crop(roi), Image.open("pdb/frame_00004.png").crop(roi)).getbbox() is None
print("PASS #680 saved time raster shows 1.2 us with the bundled movie font")
clip = run.movie("movie.mp4", frames_dir="xyz", source="xyz", frame_stride=2, fps=5,
                 size=(359, 239), view=(10, 25), progress=False, n_jobs=2)
video = json.loads(subprocess.check_output([
    "ffprobe", "-v", "error", "-select_streams", "v:0", "-count_frames",
    "-show_entries", "stream=nb_read_frames,width,height,r_frame_rate", "-of", "json", clip
]))["streams"][0]
assert video["width"] == 360 and video["height"] == 240 and video["r_frame_rate"] == "5/1"
assert int(video["nb_read_frames"]) == 3
for folder, n in [("pdb", 5), ("xyz", 3)]:
    images = sorted(Path(folder).glob("*.png"))
    assert len(images) == n
    a, b = Image.open(images[0]), Image.open(images[-1])
    assert a.size == b.size == (360, 240)
    assert ImageChops.difference(a, b).getbbox() and max(x[1] - x[0] for x in a.getextrema()) > 100
assert groove.render_trajectory_movie(run.root, None, frames_dir="still", size=(160, 120),
                                      colors={"A": "#0066cc"}, radii=2, frame_stride=5,
                                      show_time=False, progress=False) is None
assert len(list(Path("still").glob("*.png"))) == 1
try:
    run.movie("bad.gif", frame_stride=0)
except ValueError as exc:
    assert "stride" in str(exc)
else:
    raise AssertionError("invalid stride was accepted")
assert not any(name.startswith("ionerdss") for name in sys.modules)
print("PASS CLI GIF, MP4, PNG only, depth, label units, stride, output frames and two workers", video)
print("Installed", sorted(d.metadata["Name"] for d in distributions()))
