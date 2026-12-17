"""Report divergence without hiding the earlier matching frames."""
from pathlib import Path
import sys
from encounter_reference import weights


def frames(path):
    result = {}
    with path.open('rb') as handle:
        for count in handle:
            header = next(handle)
            step = int(header.split()[-1])
            result[step] = b''.join(next(handle) for _ in range(int(count)))
    return result


def state(path):
    lines = iter(path.read_bytes().splitlines())
    while not next(lines).startswith(b'#All Complexes'):
        pass
    largest = 0
    for _ in range(int(next(lines).split()[0])):
        for _ in range(6):
            next(lines)
        largest = max(largest, int(next(lines).split()[0]))
        next(lines)
        next(lines)
    while not next(lines).startswith(b'#counterArrays.NLoops'):
        pass
    return largest, [next(lines).split() for _ in range(4)]


def main(model, seed):
    cpp = frames(Path('DATA/trajectory.xyz'))
    rust = frames(Path('rust/trajectory.xyz'))
    for step in range(100, 1001, 100):
        text = Path(f'RESTARTS/restart{step}.dat')
        rng = Path(f'RESTARTS/rng_state{step}')
        largest, counters = state(text)
        ref = weights(text)
        retained = weights('rust'/text)
        errors = [abs(w-ref[k]) for k, w in retained.items() if k in ref]
        print(model, seed, step, largest, len(retained), len(retained)-len(errors),
              sum(e > 1e-12 for e in errors), max(errors, default=0),
              int(rng.read_bytes() == ('rust'/rng).read_bytes()),
              int((largest, counters) == state('rust'/text)),
              int(cpp[step] == rust[step]), sep='\t')


if __name__ == '__main__':
    main(*sys.argv[1:])
