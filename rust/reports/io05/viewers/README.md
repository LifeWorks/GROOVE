# Optional display environments

[PBS receipts](receipts.tsv) · [OVITO log](378368.log.txt) · [PyMOL log](378369.log.txt)

These checks cover installation and imports. Viewer acceptance also requires
reading a real file and rendering a frame. Keep the different Qt and NumPy
combinations in separate processes.

* PBS 378368 used Python 3.12.8 with [OVITO](https://pypi.org/project/ovito/)
  3.18.1, NumPy 2.6.0 and PySide6 Essentials 6.12.1. The
  [job body](378368.body.sh) fetched a local [wheel set](SHA256SUMS) and
  installed [the pinned environment](py312.lock) offline.
* PBS 378369 installed the [conda-forge PyMOL build](https://anaconda.org/conda-forge/pymol-open-source)
  in a private prefix with Python 3.12 and NumPy 1.26.4. The Python 3.12
  Linux wheels on PyPI target glibc 2.35 and this host has glibc 2.34.
  [The job](378369.body.sh) used the [micromamba](https://mamba.readthedocs.io/en/latest/installation/micromamba-installation.html)
  package from conda-forge, checked its published digest and left shell
  configuration unchanged. The [explicit package list](pymol.explicit.txt)
  retains the package URLs without the machine-local environment heading.

These job bodies take the PBS driver's private `run` directory and Python
path `py`. The first install staged third-party downloads for local use.
The original artifacts and logs remain in `target/pbs/<job>.bcm11`.
