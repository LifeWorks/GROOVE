"""Find explicit simulation programs and install local, published GROOVE bundles."""
from pathlib import Path
import os
import shutil
import subprocess
import warnings

from groove import _native


def resolve_nerdss_executable(nerdss_path=None, *, default_root=None, legacy=False) -> Path:
    target = Path(nerdss_path).expanduser() if nerdss_path is not None else None
    prefix = Path(default_root).expanduser() if default_root is not None else None
    if target and target.is_file() and not os.access(target, os.X_OK):
        raise PermissionError(f"{target} is not executable")
    return Path(_native.resolve(target, prefix, legacy or target is not None))


def _merge_deprecated_nerdss_dir(nerdss_path, nerdss_dir, caller):
    if nerdss_dir is None:
        return nerdss_path
    if nerdss_path is not None:
        raise TypeError(f"{caller} accepts only one executable path")
    warnings.warn("nerdss_dir is deprecated. Pass nerdss_path instead.",
                  DeprecationWarning, stacklevel=3)
    return nerdss_dir


def install_archive(archive: str | Path, destination: str | Path, *,
                    checksums=None, installer=None) -> Path:
    """Use the existing groove-study installer, including manifest verification and doctor."""
    tool = installer or shutil.which("groove-study")
    if tool is None:
        raise FileNotFoundError("Provide installer= with the path to groove-study")
    path = Path(destination).expanduser().absolute()
    cmd = [str(tool), "install", str(Path(archive).expanduser()), str(path)]
    if checksums is not None:
        cmd += ["--checksums", str(Path(checksums).expanduser())]
    subprocess.run(cmd, check=True)
    return resolve_nerdss_executable(path)
