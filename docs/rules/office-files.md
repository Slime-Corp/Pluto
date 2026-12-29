# Office files

Concerns: `frozen/crates/pluto-core/src/local_plugins.rs`, `frozen/crates/pluto-core/src/library_made.rs`,
`frozen/src/ui/plugins_settings.rs`, `frozen/src/ui/plugins_settings/`

The Word, PowerPoint and Excel files that agents make for the [Library](../library.md), and OnlyOffice, the
[local plugin](local-plugins.md) that shows them. How the server does it is in its `PLUTO.md`, *Files that serve elsewhere*
and *Local plugins*.

- **OnlyOffice shows, it makes nothing** (owner). Python makes the Word, PowerPoint and Excel files, with or without it.
  Where the computer has it, its converter draws their pages, for the agent to see and for the Library's picture. It is
  the computer's own, never in the server's package. Without it, or where it was never opened, the files are made and
  checked all the same, and say that nobody saw their layout, and why. Refused: LibreOffice, and both programs together
  ([compared](../library.md#lb8--office-files-docx-pptx-and-local-onlyoffice-plugin)); editing in its window.
- **An Office file reaches nothing.** The converter has no network and no home folder: what a file links to elsewhere is
  never asked for, which a test shows with a server that listens. `make_file` refuses a file that would fetch
  something or start a program when it opens, or that holds a macro; a link to click may stay.
- **Of OnlyOffice's folder in the owner's home, only the list of fonts is read,** and the fonts that it names. The
  application writes that list the first time that it opens; where there is none, or where an update made it stale, the
  settings ask to open it once. Pluto never opens it by itself.
- **An agent gets six pictures at most,** whatever the number of pages, so that a long document does not fill what it can
  read; past six pages a picture shows several, and the notes say what was left out.
