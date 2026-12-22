"""Build the P11 inputs for an axial line and a soluble partner."""
from pathlib import Path
import shutil
import sys


def prepare(base, dest, model):
    assert model in ('axial', 'mixed')
    source = base if model == 'axial' else base/'bulk-A'
    dest.mkdir()
    text = (source/'release.inp').read_text()
    for old, new in [('939.993,939.993,939.993', '200,200,200'),
                     ('offRatekb = 10000000', 'offRatekb = 2e6'),
                     ('    checkPoint = 1\n', '')]:
        assert text.count(old) == 1
        text = text.replace(old, new)
    assert 'onRate3Dka = 988.19' in text and 'timeStep = 0.1' in text
    (dest/'fiber.inp').write_text(text)
    for name in 'AR':
        path = source/f'{name}.mol'
        content = path.read_text()
        fiber = name == 'A' or model == 'axial'
        diff = '[20.0,0.0,0.0]' if fiber else '[20.0,20.0,20.0]'
        assert f'D = {diff}' in content and 'Dr      = [0.0,0.0,0.0]' in content
        assert f'isPromoter = {str(fiber).lower()}' in content
        shutil.copy(path, dest/path.name)
    coords = (base/'contact.txt').read_text().splitlines()
    assert len(coords) == 2
    contact = [(-1, 0), (1, 0)] if model == 'axial' else [(-.6, 0), (.6, 1.6)]
    for filename, positions in [('contact', contact), ('far', [(-50., 0.), (50., 0.)])]:
        data = ''.join(f'{line[:30]}{a:8.3f}{0.:8.3f}{z:8.3f}\n'
                       for line, (a, z) in zip(coords, positions))
        (dest/f'{filename}.txt').write_text(data)


if __name__ == '__main__':
    assert __debug__
    prepare(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
