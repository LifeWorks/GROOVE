# Live dispatch in the remaining W09 channels

[369914](369914.log.txt) reached the following code paths on the original executable 316507. The [observed exits and counts](scope.tsv) are unchanged. See [original inputs, logs, trajectories, checkpoints and generator states](reference.zip) and [the complete job output](original.zip). The display log omits trailing spaces.

| Input | Original behavior | Rust at 66d3ff2a |
|---|---|---|
| bulk | `perform_bimolecular_state_change_box` converts clat(td1) from U to P at step 1 while two reversible contacts remain declared. | Routed to the single-site compiler. #512. |
| dual | `check_implicit_reactions` evaluates two soluble species with different diffusion constants on one carrier. Both capture, leaving 11,898 free. | Identical nonrotating rods required. #513. |
| globe | `perform_implicitlipid_state_change_sphere` converts three lipids at steps 1, 5 and 8. | Stateful implicit template rejected. #514. |
| lipid | The corresponding box control ended before the first update. No usable continuation or numerical verdict. | Stateful implicit template rejected. Preserve this as unavailable. |

The first stock bulk archive stores site `6 3 1 1 P 0` and one observation. The CSV instead changes the two ap2 populations to 0 and 2 although its two free interfaces remain present. The known #126 update uses the local old and new state offsets 0 and 1 as global species indices. Require one free ap2 site of each kind and the U to P change at global species 5 to 6. Keep the unmodified reference and test geometry, observation, physical counts and generator independently. This evidence cannot close the original C++ issue.
