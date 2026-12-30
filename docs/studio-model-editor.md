# Review and edit an existing model

[Projects](studio-projects.md) · [Simulation](studio-simulation.md) · [Model file tools](modeling.md)

Use [Geometry and Snapshot](studio-model-projects.md) to inspect site
offsets and save an input with its templates and initial coordinates.

Open an `.inp` or `.mol` file. **Parameters** shows recognized fields in
source order, with section and line information. For a deck, examine
parameters, boundaries, molecules and reactions where present. The raw
text remains available in **Source**. Use it for syntax that cannot be
represented by the table.

![Existing deck in the field editor](../rust/reports/studio07/screenshots/editor.png)

1. Click the displayed value to edit it. Choose **Apply** or press Enter.
   Right-click a value to copy it or show the corresponding source line.
   The field operation preserves surrounding comments, whitespace,
   line endings and the spelling of other numbers.
2. Use **Changes** to compare lines with the opened file. Choose **Undo**
   or **Redo** to revise a draft. **File → Reload from disk** rereads the
   original. A dirty draft prompts before you leave it.
3. Select **NERDSS 1.4** only for the matching profile. Press **Check
   input** or F4. A deck check resolves its templates and reports the
   main parameters, molecule types, reaction count and parser notices.
   Choose **Review line** when an error has a location. Check the
   parent deck again after editing a template.
4. Prefer **Save copy…** or Ctrl+S. Choose a new path with the same
   extension. The draft is checked relative to that destination, so
   copy associated files first if you are moving the deck. A renamed
   template will not automatically change the molecule name in a deck.
5. Only if you want to replace the opened file, use **File → Replace
   original… → Back up and replace**. An external change is rejected.
   A numbered sibling such as `model.inp.groove-1.bak` preserves the
   prior version. To recover, keep the current file and copy the backup
   to a fresh `.inp` in the same project.

![A check that needs correction](../rust/reports/studio07/screenshots/invalid.png)

A successful check means the parser accepted the input. It does not
predict completion, establish the scientific suitability of the model
or validate every starting coordinate. Review the solver notices and
actual run log before interpreting results. **Configure run** uses
a saved deck. It remains unavailable for unsaved edits.
