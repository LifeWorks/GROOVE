"""Choose the membrane reactant for the mixed orientation diagnostic only."""
from pathlib import Path
import sys

unit = Path(sys.argv[1])/"src/reactions/associate_box.cpp"
text = unit.read_text()
old = """if (reactCom1.D.x + reactCom1.D.y + reactCom1.D.z <
        reactCom2.D.x + reactCom2.D.y + reactCom2.D.z) {"""
new = """if (reactCom1.OnSurface != reactCom2.OnSurface ? reactCom1.OnSurface :
        reactCom1.D.x + reactCom1.D.y + reactCom1.D.z <
        reactCom2.D.x + reactCom2.D.y + reactCom2.D.z) {"""
assert text.count(old) == 1
unit.write_text(text.replace(old, new))
