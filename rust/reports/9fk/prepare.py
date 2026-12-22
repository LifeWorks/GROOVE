"""Generate the inputs for the frozen near-wall experiment."""
from pathlib import Path
import sys


def prepare(base, dest):
    dest.mkdir()
    s = (base/'short.inp').read_text()
    for old, new in [('WaterBox = [939.993,939.993,939.993]', 'isSphere = true\n    sphereR = 40'),
                     ('onRate3Dka = 988.19', 'onRate3Dka = 2000'),
                     ('offRatekb = 99.15', 'offRatekb = 1e6')]:
        assert s.count(old) == 1
        s = s.replace(old, new)
    (dest/'sphere.inp').write_text(s)
    for name in 'AR':
        s = (base/f'{name}.mol').read_text()
        before = 'Dr      = [0.0,0.0,0.0]'
        assert s.count(before) == 1 and 'D       = [20.0,20.0,20.0]' in s
        (dest/f'{name}.mol').write_text(s.replace(before, 'Dr = [1.6,1.6,1.6]'))
    rows = (base/'contact.txt').read_text().splitlines()
    assert len(rows) == 2
    for file, x, y in [('far',39,0), ('contact',1,39.75)]:
        coords = ''.join(f'{row[:30]}{u:8.3f}{y:8.3f}{0:8.3f}\n' for row,u in zip(rows, (-x,x)))
        (dest/f'{file}.txt').write_text(coords)


if __name__ == '__main__':
    assert __debug__
    prepare(Path(sys.argv[1]), Path(sys.argv[2]))
