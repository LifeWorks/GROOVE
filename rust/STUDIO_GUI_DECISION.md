# Retain Qt for integrated tasks and offer a native results preview

[PBS 378582](STUDIO_PERFORMANCE_REPORT.md) measured 45 ms to first window for
the Rust explorer, 1.20 seconds for the new independent Qt workbench and
1.97 seconds for 0.5.0. The desktop [installation](DEPLOYMENT_COMPARISON.md)
shrunk from 781 to 451 MB. Use the faster native path for saved tables.
Retain Qt for the broader task set while its tested editor, run control
and playback have no native equivalents.

[User actions](STUDIO_GUI_AUDIT.md) · [Qt and Tk checks](reports/studio06/desktop/) · [Native checks](reports/studio06/native/)

Choose **A** for the complete optional desktop in 0.6.0. Preserve the Tk
editor and the compatibility window. Offer **B** as a small independent
explorer. A user who only wants a local chart and export can avoid Python.
The ability to run and inspect a model in one window justifies keeping an
integrated UI. A complete framework replacement would require new work in
several areas already covered by real interaction tests.

| Option | Delivery and maintenance | User workflow and deployment |
|---|---|---|
| A · Qt with existing PyQt6 | Reuses the launcher, model checks, charts and 3D playback. GROOVE owns the independent layouts. Two window variants remain to test. | Optional Python environment. Interactive desktop verification is on Linux. Qt and OpenGL system requirements remain. Users keep current scripts. |
| B · Rust egui / eframe | One tested prototype. Reuses the solver library's table and directory readers. Separate Cargo lock and window stack. A full replacement would need editor, live progress, accessible controls, 3D and high-quality multi-series charts. | No Python. Native X11 and graphics support required in this build. Background reads, series switching and CSV/SVG work. No macOS or Windows desktop claim. |
| C · Tauri with a web frontend | A separate UI build, Rust bridge and web runtime testing would add work. Scientific charts, selection, large table virtualization and 3D require additional libraries and interface design. | OS webviews vary. A remote HPC node typically needs a separate client. No new prototype, download size or startup claim. |
| D · Separate historical controls only | Lowest development cost. Preserves every legacy entry and its upstream dependency. Leaves users to move between editor, runner and viewer. | The historical desktop resolves 55 packages. Existing plots work. No improvement to project navigation or independent installation. |

[Riverbank's licensing information](https://www.riverbankcomputing.com/software/pyqt/)
describes the GPLv3 and commercial options for PyQt. This project uses
the GPL distribution path. [Qt for Python](https://doc.qt.io/qtforpython-6/licenses.html)
has separate terms. Switching bindings would require verification of
signals, charts and packaging without solving an observed failure.
[egui](https://github.com/emilk/egui) and [eframe](https://docs.rs/crate/eframe/0.38.1)
offer direct Rust integration under MIT or Apache-2.0 terms. Preserve
the applicable notices, including fonts, with any binary distribution.
[Tauri](https://github.com/tauri-apps/tauri) also has a permissive core.
Its [architecture](https://v2.tauri.app/concept/architecture/) and
[platform webviews](https://v2.tauri.app/reference/webview-versions/)
would add a frontend and independent runtime support needs.

No GUI is mandatory on a cluster. Run jobs through PBS, keep the original
data, and open saved results on a host with a display. Prefer CLI exports
for results too large for an interactive table.
