# Candidate checklist · 0.7.0

[Work register](NATIVE_STUDIO_REMAINING_WORK.md) · [Workflows](NATIVE_STUDIO_WORKFLOW_REPORT.md) · [Supported hosts](NATIVE_STUDIO_PLATFORM_MATRIX.md)

1. Record the source commit and clean worktree on `feature/native-studio`.
   Retain the packaged guide checks before selecting the candidate.
2. Build the same object in isolated PBS directories. Require serial,
   Open MPI 4 and 5, offline parallel sources, native desktop and its
   offline sources, Python source and Linux x86-64 wheel.
3. Verify the same revision on each available non-Kodiak wheel host.
   Record unassigned jobs and every unsuccessful startup. Keep native
   window behavior separate from interpreter tests.
4. Verify program versions, internal digests, toolchain, runtime,
   license material, offline paths and a fresh extraction. Confirm
   actual window interaction, GUI/CLI comparisons, an old project,
   a 0.6.0 continuation and the Python upgrade.
5. Check the established scientific workflows, command guides, Qt,
   Tk, Jupyter, Rayon and both MPI implementations and adapters.
   Preserve failed outputs. Only investigate affected failures.
6. Verify one combined manifest and every staged file. Read back
   `SHA256SUMS` and the revision recorded per artifact. Keep external
   caches out of the distribution.
7. Record the final engineering estimate, technical recommendation,
   outstanding issues and the complete transfer instructions. Leave
   default selection, integration and release to the maintainer.
