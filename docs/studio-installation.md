# Install the native GROOVE Studio desktop

**[Download GROOVE 1.2.0 for Linux x86-64](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0)** · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/SHA256SUMS)

Use files from the same release. Install in a fresh directory to keep your previous version available.

[Create your first project](first-project.md) · [Walk through a simulation](studio-tutorial.md) · [Choose a window](studio.md) · [Other platforms](platform-support.md)

Use the **Linux x86-64 native desktop** archive for editing, running
serial experiments and analyzing results. It includes `groove-studio`,
`groove`, `nerdss-data`, a small replay model, this guide and the
third-party notices. You do not need Rust, Cargo, Python, Qt, ioNERDSS
or MPI to use these programs.

You do need a Linux graphical session with X11, XKB, XCB and OpenGL.
A Wayland session needs a working X11 bridge. The qualification host
uses glibc 2.34 or later and Mesa software rendering on an X server.
Use a machine with a display for the desktop. For a server or cluster,
choose the [serial or parallel tools](getting-started.md) and run jobs
in the [scheduler](kodiak.md).

After installation use the [Experiments walkthrough](experiments-tutorial.md) for parameter studies.

## Choose and unpack

1. Locate the `groove-studio-1.2.0-<build>-linux-x86_64.tar.gz`
   and `SHA256SUMS` from the matching [1.2.0 distribution](../rust/releases/v1.2.0.md).
   The archive includes the solver and [3D trajectory viewer](studio-trajectory.md). Keep both files together.
2. Check the archive's SHA-256 against the matching line. In a file
   manager, extract into a **new** folder. Keep `bin`, `examples`,
   `docs` and the support files together. The archive name without
   `.tar.gz` is the top folder inside it.
3. Open `bin/groove-studio` as an application. If the file manager asks,
   choose Run. On a volume that disallows execution, extract instead in
   an application directory you own. Choose **Create example copy…** or
   [open a project](studio-projects.md). Use a writable project
   directory for work, separate from an installation you might replace.

![The installed workbench](../rust/reports/studio07/standalone/installed-welcome.png)

## Verify in a terminal

This optional Bash example uses only the desktop archive and its matching
manifest. Start in a new directory containing those files. It leaves
your shell settings alone.

```bash
set -euo pipefail
archive=$(awk '$2 ~ /^groove-studio-1[.]2[.]0-[0-9a-f]+-linux-x86_64[.]tar[.]gz$/ {print $2}' SHA256SUMS)
test -f "$archive"
awk -v file="$archive" '$2 == file' SHA256SUMS | sha256sum --check --strict
mkdir desktop
tar -xzf "$archive" --strip-components=1 -C desktop
cd desktop
sha256sum --check --strict --quiet SHA256SUMS
bin/groove-studio --version
bin/groove check examples/replay/model.inp
bin/groove studio --native --check-display
```

In Fish, start inside the extracted desktop folder.

```fish
bin/groove-studio --version
bin/groove check examples/replay/model.inp
bin/groove studio --native --check-display
```

The display check renders a welcome frame, reports its size and closes.
For a lasting session, open `bin/groove-studio` directly. From the same
directory, `bin/groove studio --native` opens the same window.
`bin/groove gui --native` is an alias. `bin/groove studio` opens the bundled native workbench.
For the Python desktop, choose `bin/groove studio --qt` or `bin/groove gui`.
Try [moving an editable model](studio-model-projects.md) to check a fresh install.

## Upgrade and offline use

Keep the previous installation intact. Extract the new version beside it,
copy or open your project folder, then check the executable in
**Simulation**. Old runs may contain absolute paths in their logs.
Keep the entire numbered run directory and its input snapshots together
for a [native restart](studio-restart.md). No conversion is necessary.

The extracted programs work offline. The separate
`groove-studio-source-1.2.0-<build>.tar.gz` contains the locked Rust
sources, vendored dependencies and build instructions for developers.
The desktop archive's `BUILD.txt`, `LICENSE` and `licenses/index.tsv`
identify the build and the dependencies. No installation step writes
a system menu entry or modifies your shell.
