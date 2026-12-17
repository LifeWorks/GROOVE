"""Measure growth before selecting unmodified serial checkpoints for replay."""
from pathlib import Path
import sys
from assembly_prefix import frames, state
from encounter_reference import weights


def compare(seed):
    cpp = frames(Path('DATA/trajectory.xyz'))
    rust = frames(Path('rust/trajectory.xyz'))
    if cpp[0] != rust[0]:
        print('initial placement differs', seed, file=sys.stderr)
    for step in range(1, 201):
        text = Path(f'RESTARTS/restart{step}.dat')
        rng = Path(f'RESTARTS/rng_state{step}')
        largest, counters = state(text)
        joins = sum(map(int, counters[1][2:]))
        # A non-closing join reduces the number of components by one.
        # Only a separation into two components reverses that change.
        lines = iter(text.read_bytes().splitlines())
        while not next(lines).startswith(b'#All Complexes'):
            pass
        groups = int(next(lines).split()[0])
        breaks = int(counters[0][-2]) + groups - 48
        ref = weights(text, 48)
        retained = weights('rust'/text, 48)
        errors = [abs(w-ref[k]) for k, w in retained.items() if k in ref]
        print(seed, step, largest, joins, breaks, len(retained), len(retained)-len(errors),
              sum(e > 1e-12 for e in errors), max(errors, default=0),
              int(rng.read_bytes() == ('rust'/rng).read_bytes()),
              int((largest, counters) == state('rust'/text)),
              int(cpp[step] == rust[step]), sep='\t')


if __name__ == '__main__':
    compare(sys.argv[1])
