# Ordered additions of soluble catalysts on an explicit membrane

Use the 9lc explicit state model with starts switch, plane, survive,
side and release. For each start use seed 123 and the realigned seed
17 from 9lc. Begin at step one in native Rust and in the stock
316507 serial program. Keep all existing labels and the seed's
chosen coordinates.

Apply one slow or disabled rate file at step one. Insert new soluble
templates, then the fast rate file. Apply the same edits to an original
serial step-one file. Use both of these addition sequences.

* One batch declaring alt and third.
* One batch declaring alt, followed by a second declaring third.

Both catalysts have the original two site offsets and their own
conversion and adapter link. Give both new conversions either distinct
labels, the original pip2P label or no label. This produces 60 starts
per schedule. Keep the initial model and the two additions in every
restart command. Compare the two batch layouts separately, since
each input chain has its own fingerprint.

Save immediately after each prefix. Compare the continuation from
each saved native and exported serial prefix against the direct run.
Repeat at step four. Keep the original copy and observable rows, frame
sequence, last coordinates and generator files. Require the native
snapshots to match at the final step. Check the conversion total
through all ten observations. Record the original import and both
serial returns at steps one and four, including differences. The
comparison windows are those in 9lc. Keep the original outcomes even
if a subsequent correction changes any field.
