# Specific and fallback conditions in the coupled module

[367817](367817.log.txt) runs [680a50a0](queue.tsv) with unchanged
production code from [9xv](../9xv/README.md). The focused test and
then the full coupled module passed with 347 passes, no failures
and 41 existing ignores. The original failed assertion is retained
in [367735](../9xv/367735.log.txt) under #477.

- [wide_states](../../tests/coupled/wide_states.rs) now follows
  [the original selection order](../9xb/README.md). At the same
  contact, two matching sites select the active rate over the
  one-site fallback. Changing x to P leaves only the zero fallback
  and no bond. Both paths restore at step one and agree through step
  ten. Equal, inconsistent and primary-site conditions still fail.
- [transit](../../tests/coupled/transit.rs) checks a new passage between
  existing types, an extra template and separate reservoir pairs.
  The immediate cut preserves pre-existing bonds, side assignments and
  serial channels. A new pair becomes active on the next step.
  [The C++ add reader](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input_for_add_file.cpp)
  passes a local transmission list to the parser. This result describes
  the Rust continuation and makes no claim that C++ retains that local list.
  Stateful sites and changing populations are assessed separately in W05.
