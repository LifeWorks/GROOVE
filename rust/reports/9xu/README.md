# Independent reactions between existing surface types

[72986495](queue.tsv) runs two additional declarations on existing
templates. Both hit the rate-edit parser at line three, before any
propagation. [367712](367712.log.txt) rejected a second conversion by
a resident catalyst (#475). [367718](367718.log.txt) rejected a new
soluble pair of resident rod types (#476). Both exited 101. The
[original parser](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input.cpp) hands add-file
reactions to reaction parsing even in the absence of a new template.
See [9xv](../9xv/README.md) for the same tests after the fix.
