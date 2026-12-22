"""Build the two frozen P11 configurations from the original pair fixture."""
from pathlib import Path
import sys


def prepare(base, dest, model):
    assert model in ('flat', 'combined')
    mixed = model == 'combined'
    dest.mkdir()
    text = (base/'short.inp').read_text()
    for old, new in [('939.993,939.993,939.993', '200,200,200'),
                     ('onRate3Dka = 988.19', 'onRate3Dka = 400'),
                     ('offRatekb = 99.15', 'offRatekb = 2e6')]:
        assert text.count(old) == 1
        text = text.replace(old, new)
    (dest/'planes.inp').write_text(text)
    for name, d in [('A', 1.331), ('R', .778)]:
        soluble = name == 'A' and mixed
        text = (base/f'{name}.mol').read_text()
        old = 'D       = [20.0,20.0,20.0]'
        assert text.count(old) == 1 and 'Dr      = [0.0,0.0,0.0]' in text
        change = f'D = [{d},{d},{d if soluble else 0}]'
        if not soluble:
            change += '\nisLipid = true'
        (dest/f'{name}.mol').write_text(text.replace(old, change))
    coords = (base/'contact.txt').read_text().splitlines()
    assert len(coords) == 2
    x = .6 if mixed else 1.
    for filename, positions in [('contact', [(-x, -98.4 if mixed else -100.), (x, -100.)]),
                                ('far', [(-50., 0. if mixed else -100.), (50., -100.)])]:
        data = ''.join(f'{line[:30]}{a:8.3f}{0.:8.3f}{z:8.3f}\n'
                       for line, (a, z) in zip(coords, positions))
        (dest/f'{filename}.txt').write_text(data)


if __name__ == '__main__':
    assert __debug__
    prepare(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
