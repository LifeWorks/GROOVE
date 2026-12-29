# Linux ARM64 window check · issue 706

[First attempt](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765/job/162859937729) · [Targeted probe](https://github.com/LifeWorks/GROOVE/actions/runs/52629984455/job/162865573158) · [Issue](https://github.com/LifeWorks/GROOVE/issues/706)

The initial [wheel and native programs](../linux-arm64/native.json) ran
on the Ubuntu ARM64 worker. The separate [window attempt](../linux-arm64/native-display.log.txt)
could not load XKB's X11 integration library. The Kodiak x86-64
[control from PBS 378837](../../delivery/desktop/graphics.txt) found
the library, XKB common and the XCB keyboard extension on the host.

The [hosted preparation](../../../../tools/studio_x11_runtime.sh)
stages the [Ubuntu XKB runtime and dependencies](https://packages.ubuntu.com/noble/libxkbcommon-x11-0)
in a temporary directory. The [package checksums](keyboard-packages.sha256)
record the exact three downloads. Only the probe uses that prefix.
[Control and product revisions](source.txt) identify the difference
between the test driver and the unchanged desktop code. The
[run](run.json) rebuilt only the desktop, installed it under a separate
path with spaces and β, and obtained a [1250 × 810 OpenGL frame](native-display.log.txt).
The [executable digest](program.sha256) refers to that one build.

This qualifies a basic native window on a virtual ARM64 display.
The full GUI and distribution checks still apply only to Linux x86-64.
