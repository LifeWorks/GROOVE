"""Evaluate the zero-capture limit in a PBS-local reference for #179."""
from hashlib import sha256
from pathlib import Path
import sys

src = Path(sys.argv[1])/"src/reactions/functions_implicitlipid.cpp"
assert sha256(src.read_bytes()).hexdigest()=="0d9f035feef9096e9570e7d102f298f39159d414d0ca45ac7151970deedd9104"
text = src.read_text()
start = "    double KD = 2.0 * kb / ka;"
assert text.count(start)==1
src.write_text(text.replace(start,"    if (ka == 0.0) return 1.0 - exp(-kb * h);\n"+start))
