"""Test #194 on a pinned copy of the serial reader inside a PBS job."""
from hashlib import sha256
from pathlib import Path
import sys

src = Path(sys.argv[1])/"EXEs/nerdss.cpp"
assert sha256(src.read_bytes()).hexdigest()=="1c9b46a8c8efd568d35daa38d5df8f2492069f5568bb8eb9b88137b0efd7c216"
text = src.read_text()
update = "    oneComplex.update_properties(moleculeList, molTemplateList);"
assert text.count(update)==1
src.write_text(text.replace(update, """    auto loadedCenter = oneComplex.comCoord;
""" + update + """
    if (params.fromRestart && membraneObject.isSphere &&
        oneComplex.memberList.size() == 1 && oneComplex.linksToSurface == 1)
      oneComplex.comCoord = loadedCenter;"""))
