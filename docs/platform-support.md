# Choose a supported build

[Desktop installation](studio-installation.md) · [Command line](getting-started.md) · [Python](python-installation.md) · [1.1 release notes](../rust/releases/v1.1.0.md)

**Linux x86-64 is the 1.1.0 distribution target.** Choose among [eight downloads](https://github.com/LifeWorks/GROOVE/releases/tag/v1.1.0) and verify their [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/SHA256SUMS). The [public catalog](https://github.com/LifeWorks/GROOVE/releases) describes previously published versions. The platform status of one build does not transfer to another.

| Product | Required environment |
|---|---|
| Serial | Linux x86-64. The solver and experiment runner work without Python, MPI or a display. |
| Native Studio | Linux x86-64 with X11, XKB, XCB and OpenGL. Includes the serial solver. |
| Parallel executables | Linux x86-64 and the corresponding Open MPI 4.1.8 or 5.0.8 runtime. `groove experiment` uses local serial children in both packages. |
| Offline parallel and desktop source | Matching system libraries, linker, Rust and Cargo. Retain the bundled vendor and configuration directories. |
| Python | `groove_nerdss-1.1.0-cp310-abi3-manylinux_2_34_x86_64.whl`, glibc 2.34 or newer. The qualification environment uses regular CPython 3.12. The ABI tag sets a 3.10 floor and does not certify every interpreter. |
| Python source and installer | A Python environment with `venv` and pip. The wheel supplies `import groove`. Add separate wheels for optional scientific tools. |

Use the native desktop for graphical operation or move a [saved export](experiments.md#review-bundle) to a Python environment. The wheel alone does not supply a simulator. PyPy, free-threaded CPython and musl Linux are outside the qualification environment.

## Apple Silicon Preview

Apple Silicon remains a local Preview. The Mac builds have separate provenance and no public installer or wheel in this release. They have shown differences in geometry, full checkpoint coordinates and resumed trajectories under [issue #744](https://github.com/LifeWorks/GROOVE/issues/744). Matching copy numbers or printed frames alone cannot establish replay. For a reference result, keep the Linux executable, inputs, seed or original checkpoint and runtime together. Resume in the same environment. Keep Mac exploratory results separate.

## Earlier platforms

The [1.0.0 platform record](../rust/reports/stable10/platforms/) and [Windows interaction check](../rust/reports/stable10/windows/) describe the **previous** version. Its Linux ARM64 and Windows x86-64 desktop previews were unsigned. Its Intel macOS, Windows and ARM64 Linux wheels remain separate historical products. There are no corresponding 1.1.0 downloads.
