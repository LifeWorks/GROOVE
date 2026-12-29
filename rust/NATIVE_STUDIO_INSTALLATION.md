# Native desktop installation contract

[User instructions](../docs/studio-installation.md) · [Tutorial](../docs/studio-tutorial.md) · [Dependency report](NATIVE_STUDIO_DEPENDENCY_REPORT.md) · [Platform evidence](NATIVE_STUDIO_PLATFORM_MATRIX.md)

## Layout and launch

The independent Linux x86-64 desktop is a relocatable directory.
Extract into a new user-owned prefix. Open **bin/groove-studio**. It looks
for the sibling **groove** before using the program search path. Keep
**nerdss-data** available for the CLI. The included replay project is in
**examples/replay**. The package carries illustrated Markdown guides,
the original license, third-party text under **licenses**, and **BUILD.txt**
with the full source ID, target, toolchain, PBS job and matching source
archive. Check both the external and internal **SHA256SUMS**.

The ordinary serial archive contains no desktop. The command dispatcher
also accepts `groove studio --native` or `groove gui --native` when
the native application is installed. The explicit Qt and Tk routes
remain optional. The separate MPI builds require a matching MPI runtime.
Embedded typefaces are identified by the desktop notice inventory.

The executable itself serves as the launcher. A fixed `.desktop` entry
would need an installation-specific path and integration with a local
menu. That is unnecessary for folder launch and complicates moving the
installation. AppImage would require its own validation of mounting or
extraction and graphics drivers. The verified tarball already launches
from an ordinary folder, so this version adds neither a system entry
nor a second package format.

## Qualification

1. [Bundle creation](pbs/studio_bundle.sh) stages one pinned source
   revision with both Cargo locks, the vendor tree, offline Cargo
   configuration and the package guides. A fresh empty Cargo home builds
   the three programs from the extracted sources with locked offline
   resolution. Check the extracted manifests again after compilation.
2. Verify the legacy native viewer controls. [Independent installation](pbs/native_install.sh)
   extracts the binary into a separate local directory containing
   spaces and β. It checks the version of each binary, links, both
   native routes, the headless message, a displayed frame, loaded graphics
   libraries and the documented Bash and Fish selections.
3. Provide the app with a new home, an empty executable search path,
   X11 connection credentials and standard system Mesa. The controller
   runs outside that environment. Click the example, complete the full
   local journey and upgrade from the previous numbered run. Preserve
   both the extracted folder and working directories in `installed/`.
   Recheck internal hashes to detect changes to the distribution.
4. Use [the installed-client comparison](pbs/native_crosscheck.py)
   in the joint package readback. Check the matching ABI3 wheel
   separately. No interpreter receives any of the desktop actions.

[378784](reports/studio07/jobs/378784.log.txt) confirmed use of local
system libraries. [378791 and 378794](reports/studio07/placement/)
preserve the initial placement rejection and the corrected verification
of the rehearsal archive. The [candidate checklist](NATIVE_STUDIO_RELEASE_CHECKLIST.md)
identifies the final archive and its own checks. Kodiak provides the
system graphics libraries. These tests isolate tool discovery and use
only local resources. They do not require removing software from
the shared operating system.
