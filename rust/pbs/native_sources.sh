#!/bin/bash
# A named, reviewed object pins all of the shared adapters and solver.
# Run from the archive or worktree with the original Git object directory.
set -euo pipefail
repo=${1:?expected the Git directory}
rev=${2:?expected candidate commit}
v6=06935ab13558e8769b3fad7bcf8b5ace77acb8d6
reviewed=58a8dee84eb818ec115b1c741da68a07232258bd
[[ $rev =~ ^[0-9a-f]{40}$ ]]
git --git-dir="$repo" merge-base --is-ancestor "$reviewed" "$rev"
# Keep the earlier historical invariant, including its original exceptions.
git --git-dir="$repo" diff --exit-code 5a41e07e026506c4230e843d0f038e2e330e4faf "$v6" -- \
    rust/IONERDSS_FEATURE_MATRIX.tsv rust/mpi/src rust/mpi/build.rs rust/hybrid/src \
    rust/rsmpi/src rust/rayon/src rust/src ':!rust/src/workflow.rs' ':!rust/src/workflow/doctor.rs' \
    ':!rust/src/bin/nerdss-data/coordinates.rs' ':!rust/src/bin/nerdss-data/saved.rs' \
    ':!rust/src/bin/nerdss-data/mod.rs'
# No changes permitted to the accepted scientific matrix or MPI/Rayon paths.
git --git-dir="$repo" diff --exit-code "$v6" "$rev" -- rust/IONERDSS_FEATURE_MATRIX.tsv \
    rust/mpi/src rust/mpi/build.rs rust/hybrid/src rust/rsmpi/src rust/rayon/src
# Record the exact object IDs of the reviewed difference. No exceptions in
# the candidate check, including files exposing the new typed APIs.
git --git-dir="$repo" diff --no-abbrev --raw "$v6" "$reviewed" -- rust/src rust/python/src
git --git-dir="$repo" diff --exit-code "$reviewed" "$rev" -- rust/src rust/python/src
echo "PASS frozen 0.5 to 0.6 controls, 0.7 reviewed adapters and unchanged solver and parallel sources"
