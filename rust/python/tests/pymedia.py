"""Read back both exchange formats and exercise both sources of the movie writer."""
import collections
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from unittest.mock import patch

import numpy as np
from PIL import Image, ImageSequence
import pytest
import groove
from simulariumio import InputFileData
from simulariumio.readers.simularium_binary_reader import SimulariumBinaryReader

engine = Path(os.environ["GROOVE_TEST_EXECUTABLE"]).absolute()
root = Path("media")
root.mkdir()
os.chdir(root)
inputs = Path(os.environ["GROOVE_TEST_FIXTURE"]).absolute()


def cli(*args):
    subprocess.run([engine, *args], check=True, env=dict(os.environ, GROOVE_PYTHON=sys.executable))


cli("batch", "start", inputs / "model.inp", "-c", inputs / "coords.txt",
    "--out", "replicas", "--seed", "123")
example = Path("replicas/1")
run = groove.Trajectory(example)
assert run.model.name == "model.inp"
assert groove.Trajectory(run.data).model == run.model
assert run.timestamps() == [(0, "0"), (1, "0.3"), (2, "0.6"), (3, "0.9"), (4, "1.2")]


def files():
    return {p: hashlib.sha256(p.read_bytes()).hexdigest() for p in example.rglob("*") if p.is_file()}


original = files()
with patch("groove._encoder._h264", return_value=False), pytest.raises(RuntimeError, match="libx264"):
    run.movie("unavailable.mp4", frames_dir="unused")
assert not Path("unavailable.mp4").exists() and not Path("unused").exists()
print("PASS #668 missing codec exits before rendering")
cli("movie", example, "--out", "movie.gif", "--size", "360", "240", "--fps", "5",
    "--source", "pdb", "--frames-dir", "pdb", "--legend")
cli("movie", example, "--out", "movie.mp4", "--size", "360", "240", "--fps", "5",
    "--source", "xyz", "--frames-dir", "xyz", "--stride", "2", "--view", "10", "25")
with pytest.raises(FileExistsError):
    run.movie("movie.gif")
with pytest.raises(ValueError, match="stride"):
    run.movie("bad.gif", frame_stride=0)
with Image.open("movie.gif") as stream:
    assert stream.n_frames == 5 and stream.size == (360, 240)
    assert [f.info["duration"] for f in ImageSequence.Iterator(stream)] == [200] * 5
video = json.loads(subprocess.check_output([
    "ffprobe", "-v", "error", "-select_streams", "v:0", "-count_frames",
    "-show_entries", "stream=nb_read_frames,width,height,r_frame_rate", "-of", "json",
    "movie.mp4"]))["streams"][0]
assert video["width"] == 360 and video["height"] == 240
assert int(video["nb_read_frames"]) == 3 and video["r_frame_rate"] == "5/1"
for folder, total in [("pdb", 5), ("xyz", 3)]:
    frames = sorted(Path(folder).glob("*.png"))
    assert len(frames) == total
    images = [np.asarray(Image.open(f).convert("RGB")) for f in frames]
    assert all(im.shape == (240, 360, 3) and np.ptp(im) > 100 for im in images)
    assert np.count_nonzero(images[0] != images[-1]) > 10
print("PASS PDB GIF, XYZ MP4, actual stride, rate, dimensions and frame content", video)

cli("convert", "simularium", example, "--out", "text.simularium", "--json")
binary = run.simularium("binary.simularium")
data = [json.loads(Path("text.simularium").read_text()),
        SimulariumBinaryReader.load_binary(InputFileData(file_path=str(binary)))]
for document in data:
    meta = document["trajectoryInfo"]
    names = {int(key): obj["name"] for key, obj in meta["typeMapping"].items()}
    assert meta["totalSteps"] == 5 and meta["timeStepSize"] == 300
    assert meta["timeUnits"]["name"] == "ns" and meta["spatialUnits"]["name"] == "nm"
    frames = document["spatialData"]["bundleData"]
    assert len(frames) == 5
    for step, frame in enumerate(frames):
        assert frame["frameNumber"] == step and frame["time"] == 300 * step
        expected = [row.split() for row in (run.pdb / f"{step}.pdb").read_text().splitlines()
                    if row.startswith("ATOM")]
        values = frame["data"]
        items, offset = [], 0
        while offset < len(values):
            row = values[offset:offset+11]
            if int(row[0]) == 1000:
                items.append((int(row[1]), names[int(row[2])], row[3:6]))
            offset += 11 + int(row[10])
        assert offset == len(values)
        assert len(items) == len(expected) == 9
        assert collections.Counter(item[1] for item in items) == {"A-COM": 3, "A-c": 3, "A-q": 3}
        for (serial, name, coords), row in zip(items, expected):
            assert serial == int(row[1]) and name == row[3] + "-" + row[2]
            # Input positions in [0, 60] nm go through the file format's float32 conversion.
            np.testing.assert_allclose(coords, np.array(row[5:8], dtype=float) - 30.,
                                       rtol=0., atol=np.spacing(np.float32(60.)))
for text, packed in zip(*(document["spatialData"]["bundleData"] for document in data)):
    np.testing.assert_array_equal(np.asarray(text["data"], dtype=np.float32), packed["data"])
assert files() == original
print("PASS JSON and binary readback, exact 5 times, 45 points, identities, centered positions and source preservation")
