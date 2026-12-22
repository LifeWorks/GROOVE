"""Replay the axial and axial-bulk output comparisons with the 9fe checks."""
from pathlib import Path
import runpy
import sys

here = Path(__file__).resolve().parent
revision = '7f000ec26ecd8d3cd5054905ad25593625166da2'
jobs = dict(axial=317917, axial_bulk=317918)
counts = dict(axial=[32, 776, 152, 1090, 946, 254, 440, 274],
              axial_bulk=[32, 776, 152, 488, 416, 254, 440, 190])
output = runpy.run_path(str(here.parent/'9fe/check.py'))


def check(root=None):
    output['verify'](here, jobs, revision, counts, {mode:10 for mode in jobs}, root)
    for mode, totals in zip(jobs, ([554, 536, 38], [246, 242, 48])):
        frames = output['read'](here/f'{mode}-output.tsv')
        events = output['read'](here/f'{mode}-events.tsv')
        assert [sum(int(row[k]) for row in frames) for k in ['tables', 'cifs', 'checksums']] == [218,464,250]
        assert [sum(int(row[k]) for row in events) for k in ['bonds','breaks','empty']] == totals
        # Adding an observation label changes only the emitted observables.
        control = {}
        for frame, log in zip(frames, events):
            key = frame['case'], frame['seed']
            val = frame['frames_sha256'], log['sha256']
            assert control.setdefault(key, val) == val
        assert len(control) == 16


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
