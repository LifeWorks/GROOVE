# Two-step numeric replay for #359

Archive all 72 generated 9mo inputs and the original step-one and
step-two histories from 347566 and 347568. Each archive must contain
the model, coordinates, both edits, all five templates, original
checkpoints and matching RNG. Match source tables and regenerate the
same directed cases from the frozen inputs. Do not regenerate positions
from the probe when measuring a new solver.

For each original restart compare the remaining copy and observation
tables, every XYZ frame, final coordinates and all saved random states.
Record unequal printed scalars, maximum absolute error in nm and the
particle-center differences against the original records at steps one
and two. Also compare final native coordinates before formatting.
Retain the exact byte result even for a single differing printed digit.
Require the original two returns per history and compare the count and
state histories with 9mo. Preserve the first results separately from
any subsequent corrections.
