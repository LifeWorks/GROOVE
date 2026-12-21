"""Materialize the three small population controls fixed in protocol.md."""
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
for name in ('Free','Bound','Mixed'):
    text='''start parameters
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
A:1(x~L)
B:1
end molecules
start reactions
B(x) + A(x~L) <-> B(x!1).A(x~L!1)
onRate3Dka=250
offRatekb=2e6
sigma=1
observeLabel=pairs

A(x~H) -> NULL
rate=1.5e6
observeLabel=remaining

'''
    if name!='Bound':
        text+='''A(x~L) -> A(x~L) + A(x~H)
rate=3e6
creationRadius=1.75
observeLabel=children

'''
    if name!='Free':
        text+='''B(x!*).A(x~L!*) -> B(x!*).A(x~L!*) + A(x~H)
rate=4e6
creationRadius=1.75
observeLabel=children

'''
    if name=='Mixed':
        text+='''A(x~H) + A(x~H) <-> A(x~H!1).A(x~H!1)
onRate3Dka=100
offRatekb=1e6
sigma=1.25
observeLabel=childpairs

'''
    (dest/f'{name}.inp').write_text(text+'end reactions\n')
