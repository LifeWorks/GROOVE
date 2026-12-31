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
v7=511b6373018237c0b86c6719b783ec3fb728fb9e
motion=3f51aa393ec717f1bb592ecbd6d07d2334ddbc23
help=a4f55bbd73971954c22e1ba0cb054b3ec02b9e58
git --git-dir="$repo" merge-base --is-ancestor "$v7" "$motion"
git --git-dir="$repo" merge-base --is-ancestor "$motion" "$help"
git --git-dir="$repo" merge-base --is-ancestor "$help" "$rev"
git --git-dir="$repo" diff --exit-code "$reviewed" "$v7" -- rust/src rust/python/src
# v0.8.0 reads files using the data adapters. Keep the path inventory narrow.
git --git-dir="$repo" diff --no-abbrev --raw "$v7" "$motion" -- rust/src rust/python/src
git --git-dir="$repo" diff --exit-code "$v7" "$motion" -- rust/src rust/python/src \
    ':!rust/src/bin/nerdss-data/coordinates.rs' ':!rust/src/bin/nerdss-data/mod.rs' \
    ':!rust/src/bin/nerdss-data/saved.rs' ':!rust/src/bin/nerdss-data/motion.rs' \
    ':!rust/src/bin/nerdss-data/motion/annotations.rs' ':!rust/src/bin/nerdss-data/motion/pdb.rs' \
    ':!rust/src/bin/nerdss-data/motion/tests.rs'
git --git-dir="$repo" diff --exit-code "$motion" "$help" -- rust/src rust/python/src ':!rust/src/workflow.rs'
git --git-dir="$repo" diff "$motion" "$help" -- rust/src/workflow.rs
cell=4c379208fd640e940eede0edf668b3d1dfc921a5
git --git-dir="$repo" merge-base --is-ancestor "$help" "$cell"
git --git-dir="$repo" merge-base --is-ancestor "$cell" "$rev"
git --git-dir="$repo" diff --no-abbrev --raw "$help" "$cell" -- rust/src rust/python/src
git --git-dir="$repo" diff --exit-code "$help" "$cell" -- rust/src rust/python/src \
    ':!rust/src/bin/nerdss-data/motion/pdb.rs'
v8=6a927e2eec0b1a08c2e725195227f0c2acaeeaee
modeling=8cc6d048d5fa255bdd7b11c2c36e369085cebb67
git --git-dir="$repo" merge-base --is-ancestor "$cell" "$v8"
git --git-dir="$repo" merge-base --is-ancestor "$v8" "$modeling"
git --git-dir="$repo" merge-base --is-ancestor "$modeling" "$rev"
git --git-dir="$repo" diff --exit-code "$cell" "$v8" -- rust/src rust/python/src
# Bound the new public surface to the reviewed object. The coordinate entry
# calls the existing reader. The archive and editor changes expose adapters.
git --git-dir="$repo" diff --no-abbrev --raw "$v8" "$modeling" -- rust/src rust/python/src
git --git-dir="$repo" diff --exit-code "$v8" "$modeling" -- rust/src rust/python/src \
    ':!rust/src/archive.rs' ':!rust/src/archive/json.rs' ':!rust/src/coordinates.rs' \
    ':!rust/src/input/editor.rs' ':!rust/src/input/editor/project.rs' ':!rust/src/lib.rs' \
    ':!rust/src/workflow.rs' ':!rust/src/workflow/model.rs' ':!rust/src/workflow/doctor.rs' \
    ':!rust/python/src/lib.rs' ':!rust/python/src/model.rs' ':!rust/python/src/project.rs'
git --git-dir="$repo" diff "$v8" "$modeling" -- rust/src/archive.rs rust/src/archive/json.rs \
    rust/src/coordinates.rs rust/src/input/editor.rs rust/src/lib.rs
v9=73507500166696e304679645d0d423659c08984e
welcome=bd06395fad0af3ebab420c1a2b52bdbbf8352d8f
git --git-dir="$repo" merge-base --is-ancestor "$v9" "$welcome"
git --git-dir="$repo" merge-base --is-ancestor "$welcome" "$rev"
git --git-dir="$repo" diff --exit-code "$modeling" "$v9" -- rust/src rust/python/src
git --git-dir="$repo" diff --no-abbrev --raw "$v9" "$welcome" -- rust/src rust/studio/src rust/python/src
git --git-dir="$repo" diff --exit-code "$v9" "$welcome" -- rust/src rust/studio/src rust/python \
    ':!rust/src/workflow.rs' ':!rust/src/workflow/doctor.rs' ':!rust/src/workflow/model.rs' \
    ':!rust/src/workflow/example.json' ':!rust/studio/src/shell.rs' ':!rust/studio/src/snapshot.rs'
git --git-dir="$repo" diff --exit-code "$welcome" "$rev" -- rust/src rust/studio/src rust/python/src rust/python/python
echo "PASS 0.9.0 to 1.0.0 reviewed first-run and inventory changes only"
echo "PASS frozen 0.5–0.8 controls, reviewed model, CLI and Python adapters, unchanged solver and parallel sources"
