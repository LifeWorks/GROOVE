# Native model editor

[Shared draft API](SHARED_WORKFLOW_API.md) · [Desktop controls](reports/studio07/editor/) · [Acceptance requirements](NATIVE_STUDIO_DEFINITION_OF_DONE.md)

Reuse `Inventory` to locate named fields. A field change is applied to
one physical line. The source editor handles declarations without a
structured control. The Changes tab compares line positions, including
line additions. Saving a copy checks the target relative to its own
templates. Explicit in-place save preserves a numbered original and
refuses an intervening disk change.

PBS 378714 checked the draft API, including a failed parse and stale
source. PBS 378727 edited, undid, redid and validated a real parameter
in X11. The unchanged source and exact changed copy are linked in the
[readback](reports/studio07/editor/README.md). Missing templates and
unsupported scientific settings are diagnosed by the existing resolver.
Line navigation is offered when the originating line can be located.
Use the message and source for diagnostics without a unique line.

Routine editing covers existing input files. Keep the optional Tk creation
tools and advanced interfaces. Neither checking the parser nor reading a
template implies a successful trajectory.
