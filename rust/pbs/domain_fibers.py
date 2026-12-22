"""Directed controls for distributed axial and axial-bulk encounters."""
from pathlib import Path
import shutil
import sys

from domain_rules import layouts, seeds

tracks = ('near_y', 'near_z', 'far', 'chain')
models = tracks+('axial_first', 'bulk_first', 'transfer', 'opposite')


def prepare(root, base):
    dest = root/'input'
    dest.mkdir()
    (dest/'cases').write_text(''.join(name+'\n' for name in models))
    (dest/'seeds').write_text(''.join(f'{n}\n' for n in seeds))
    (dest/'layouts').write_text(''.join(' '.join(map(str, r))+'\n' for r in layouts))
    for name in models:
        folder = dest/name
        folder.mkdir()
        if name in tracks:
            source = base
            text = (base/'chain.inp').read_text()
            if name == 'chain':
                coords = (base/'chain.txt').read_text()
            else:
                offset = 12 if name == 'far' else .125
                axis = 1 if name == 'near_z' else 0
                coords = ''
                for j, row in enumerate((base/'parallel.txt').read_text().splitlines()):
                    yz = [0., 0.]
                    yz[axis] = offset if j % 2 else -offset
                    coords += row[:38]+''.join(f'{n:8.3f}' for n in yz)+'\n'
        elif name in ('axial_first', 'bulk_first'):
            source = base/('bulk-A' if name == 'axial_first' else 'bulk-R')
            text = (source/'release.inp').read_text()
            coords = (source/'contact.txt').read_text()
        else:
            source = base/'competition'
            text = (source/'transfer.inp').read_text()
            text = text.replace('onRate3Dka = 988.19','onRate3Dka = 300')
            text = text.replace('offRatekb = 10000000','offRatekb = 5e6')
            points = [(-.8, -1.2), (-.8, 1.2), (.8, 0)]
            if name == 'opposite':
                points = [(-x, -y) for x, y in points]
            coords = ''.join(f'{line[:30]}{x:8.3f}{y:8.3f}{0.:8.3f}\n'
                             for line,(x,y) in zip((source/'transfer.txt').read_text().splitlines(), points))
        text = text.replace('nItr = 65','nItr = 33').replace('nItr = 11','nItr = 33')
        text = text.replace('    checkPoint = 1\n','').replace('restartWrite = 1000000','restartWrite = 8')
        text = text.replace('939.993,939.993,939.993','40,40,40')
        text = text.replace('end parameters','    assocDissocWrite = true\nend parameters')
        assert 'nItr = 33' in text and 'restartWrite = 8' in text
        (folder/'points.inp').write_text(text)
        (folder/'start.txt').write_text(coords)
        for mol in source.glob('*.mol'):
            if name in ('transfer', 'opposite'):
                d = '4.0' if mol.stem == 'B' else '0.2'
                (folder/mol.name).write_text(mol.read_text().replace('20.0', d))
            else:
                shutil.copy(mol, folder)


if __name__ == '__main__':
    assert __debug__
    prepare(Path(sys.argv[1]), Path(sys.argv[2]))
