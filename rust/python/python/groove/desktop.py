"""Desktop entry points. Imported only on an explicit GUI request."""
import os
from pathlib import Path
import sys


def desktop(options):
    if options.tk:
        if not options.out or options.path or options.seed is not None or options.coordinates:
            raise ValueError("use groove gui --tk --out NEW_DIR for the input editor")
    elif options.out:
        raise ValueError("--out is for the Tk input editor")
    if sys.platform.startswith("linux") and not os.environ.get("DISPLAY"):
        if options.tk or not os.environ.get("WAYLAND_DISPLAY"):
            raise RuntimeError("No display available. Use an interactive display or "
                               "groove model, groove plot and groove movie on headless nodes.")
    if options.tk:
        from . import _tk
        dest = Path(options.out).expanduser().absolute()
        original = Path.cwd()
        dest.mkdir()
        try:
            # The packaged standalone Tk editor writes relative to the working directory.
            os.chdir(dest)
            _tk.gui()
        finally:
            os.chdir(original)
        return dest
    from .compat import reference
    reference()
    from ._qt import show
    show(options.path, options.seed, options.coordinates)
