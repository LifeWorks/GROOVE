# Runtime boundary of the Rust desktop

[Manifest](studio/Cargo.toml) · [CLI selection](src/workflow.rs) · [Installation](../docs/studio-installation.md)

| Scope | Components |
|---|---|
| End-user executables | `groove-studio` links the local Rust library. It invokes the selected sibling `groove` for local jobs. `nerdss-data` is included for external scripts. |
| UI and file generation | eframe 0.38.1 with Glow, egui_plot 0.39.0, serde_json, getrandom, tiny-skia, png, ab_glyph and epaint_default_fonts are locked separately. Fonts and renderers are compiled into the program. |
| Linux host | Standard runtime libraries, X11 with XKB and XCB, a GLX/OpenGL implementation and the appropriate display driver. Xvfb and Mesa demonstrate a virtual software display. |
| Optional | Qt/Python desktop, Tk wizard, analysis containers, Jupyter, upstream compatibility, external renderers, studies, MPI and Rayon. These are never started by the required native route. |
| Build | Rust 1.95 minimum for the desktop crate, Cargo, a linker and the locked sources. Qualification uses 1.100.0. No interpreter needed for the cargo builds. |
| Test and package preparation | XTest via x11rb, ImageMagick, Bash, Fish, Python verifiers, Git, GNU tar, gzip and checksum tools. These run outside the tested GUI. |

PBS [378782](reports/studio07/standalone/) used a new home, empty
program search path and released example data under a fresh path with
spaces and Unicode. The desktop itself launched the solver. Test
processes separately captured its window and verified outputs. Inspect
both the startup dependency listings and graphics loader trace. A
link listing alone cannot describe libraries loaded by the driver.

PBS [378784](reports/studio07/jobs/378784.log.txt) additionally removed
the earlier X11 library prefix and rendered the welcome frame using
[44 system library paths](reports/studio07/standalone/stock-graphics.txt).
These are observed shared objects on one system, including driver
internals. They are not a list of 44 packages a user must install.
The native route requires zero Python distributions, Qt bindings or
MPI installations. GUI actions did not need an application embedded
interpreter, compatibility provider or development toolchain.

The [candidate install](reports/studio07/delivery/desktop/) at
9a1c17c7 repeated the fresh path, empty PATH, old-state restoration,
both launch routes and headless diagnostic in PBS 378837. It loaded
[44 graphics and system library paths](reports/studio07/delivery/desktop/graphics.txt)
and retained [160 dependency notices](reports/studio07/delivery/desktop/notices.tsv).
The app opened the shipped example and ran experiments with no vendor
directory or tool prefix in its search path. Only the host X11,
keyboard and OpenGL libraries were used for graphics. The
[ARM64 case](reports/studio07/platforms/arm-display/) shows why XKB
must be included in a host qualification.

Kodiak remains a general-purpose OS. These tests isolate executable
lookup and the runtime environment, test local files without a network
service and inspect the build graph and graphics dependencies. They do
not assert that all system software was physically uninstalled or that
the host network was disconnected.
