# Distributed addition after turnover

Use the [9kh](../9kh/protocol.md) changing-parent solver. Start with
three templates using [9kd](../9kd/README.md)'s two sources in either
order, two sources and a third-type loss, or three sources and three
losses. Compare all four in a box and a sphere. After real births,
introduce two copies of D with its own source and loss in the same file.
Continue for three more steps, then introduce E and F together. Include
D and E birth counters, F removal, plus a switch to zero creation and a
separate resumed growth branch. Old IDs and gaps must persist. The
first ID of a new batch must be the previous never-issued ID.

Check each source draw, deletion decision, ordered type assignment,
per-template count, bond, component, state and observation on each
step. Require both batch starts in NRAM5 and every associated NRAS
version 5 header. Use NRAM4 before the first addition. Check all
immediate saves and direct physical continuations across 1–4 ranks,
including a hybrid grid, with exact merged output comparisons.
Archive inputs, representative pre-addition and post-addition cuts
and the independent expected populations. Replay after changing the
rank layout from each of these cuts using only Git.
