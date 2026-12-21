"""Materialize the three prespecified state and bond comparisons."""
from pathlib import Path
import shutil
import sys

dest = Path(sys.argv[1])
dest.mkdir()
for name in ('A.mol','B.mol'):
    shutil.copy(Path('rust/tests/fixtures/point_types')/name,dest)
(dest/'coords.txt').write_text('''ATOM      1 COM    A     1      -0.500   0.000   0.000
ATOM      2 COM    B     2       0.500   0.000   0.000
''')
for name in ('L','H','Bond'):
    text = f'''start parameters
nItr=11
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=5
end parameters
start boundaries
WaterBox=[200,200,200]
end boundaries
start molecules
A:1(x~{'H' if name=='H' else 'L'})
B:1
end molecules
start reactions
'''
    if name=='Bond':
        text += '''B(x) + A(x~L) -> B(x) + A(x~H)
onRate3Dka=250
sigma=1
observeLabel=changes

A(x~H) + B(x) <-> A(x~H!1).B(x!1)
onRate3Dka=190
offRatekb=2e6
sigma=1
observeLabel=pairs
'''
    else:
        text += '''B(x) + A(x~L) <-> B(x) + A(x~H)
onRate3Dka=250
offRatekb=190
sigma=1
observeLabel=net
'''
    (dest/f'{name}.inp').write_text(text+'end reactions\n')
