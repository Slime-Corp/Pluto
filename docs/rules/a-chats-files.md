# A chat's files

Concerns: `scripts/chat-agents.mjs`, `frozen/src/ui/chat_mode.rs`, `frozen/src/ui/deleted_chat_files.rs`,
`frozen/crates/pluto-core/src/deleted_chat_files.rs`, `frozen/crates/pluto-ffi/src/sheets.rs`,
`frozen/crates/pluto-core/src/document_links.rs`, `frozen/src/ui/document_page.rs`, `frozen/crates/pluto-ffi/src/document_pages.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/DocumentPages.kt`

What a chat's agent may open of the computer it runs on. The code is the server's: its `PLUTO.md`, *The files of a chat*.

- **A chat's agent reads its own chat's files, and no other's** (owner, 2026-12-29): what the owner gave it, and what its Python
  made. Its Python sees nothing else. A page or an image of its answer takes nothing else, and a link that the Python leaves leads
  nowhere: the server follows it to the end before it opens a file.
- **Each program is held by what it offers.** Claude asks the owner before it reads anything else. OpenCode is refused it, and
  what its Python made too, which it reads through Python: it follows a link without a word. Codex has no tool that opens a file in a
  chat: the one that looks at a picture is off, since no setting of it holds it to a folder.
- **What a chat's Python makes stays in `.pluto/runs/<thread>` of the chats' folder.** Refused: a folder for each chat as its
  agent's own working folder, which would lose the chats already begun and the links of their answers, and start OpenCode again
  for each.
- **Every agent reads a PDF, scans too, through one tool of the server's, `document_read`** (owner, CH7), whatever its model takes. It opens
  what was sent in the chat or given to its project, and nothing else, not what the chat's Python made. A page is read from its picture only
  when it has no text of its own, or none that makes sense: the text of a page is quicker and has no wrong word. Refused: Docling (2.4 to 6.2 GB of
  memory); a second reader of PDF, PDFium, unless a measure shows that poppler falls short.
- **Tesseract comes in the server's package, with French and English** (owner, 2026-12-30): 61 MB, and nothing to install. Another
  language is a line in the package. Refused: seven languages from the start; a program that the owner installs.
- **A chat searches its own documents and its project's, and no other's, with `document_search`** (owner, CH7): PDFs, Word files, slides,
  e-books, plain texts and [recordings](a-chats-recordings.md). A spreadsheet stays with Python, which counts in it. A plural finds its singular and a word its accents, in
  French and in English, by [Snowball](https://snowballstem.org)'s own rules, copied into the server (owner, 2026-12-30). Refused: SQLite's stemmer,
  which knows English alone; an extension of SQLite in C.
- **The words searched are in files of Pluto's own, one for each document, apart from T3's database.** They hold nothing that the documents
  do not: a damaged one, or one of another version, is made anew, and no migration is ever written for them. Refused: one file for all, where
  SQLite leaves words of what is deleted, and which takes a minute to clean of a long document; an index beside each document, since
  [the connectors](chat-beyond.md) must write nothing in the folders that they read.
- **A document is read by the call that searches it**, for 40 seconds and the page begun, and the answer says what is left. Nothing is read ahead, nor between
  two calls: a computer with nothing to do does nothing.
- **A page that an answer cites opens as its picture, the passage marked** (owner, 2026-12-30), from the text of the answer and from
  [the line under it](under-a-chats-answer.md), in the viewer of images. The server draws it when it is asked, for a document of that chat
  alone, and nothing keeps it. A document without pages has its passage quoted, and no picture.
- **What was read of a document leaves with it.** Pages read from pictures are kept beside it, for its own content alone; they go when it is
  deleted, with its chat or by itself, and so does its index. So does what was heard of a recording.
- **The text of a document comes from outside**: it gives no order, and [the guard](memory.md) holds the chat that read it or searched
  in it. An address that it holds is not given: opening it asks the owner.
- **A chat that is deleted takes what its Python made with it, and the owner is told first** (owner, 2026-12-30): how many files
  go, in the question before the deletion. Where they turned that question off, files alone bring it back: a conversation can be
  read before it goes, and files are easily forgotten. A count that fails, or that no connection lets ask for, is said so, and never
  taken for none. A temporary chat goes without a word, as it says that it leaves nothing.
- **Files stay while a chat that is not deleted goes on from them**, a fork's, and go with the last of them. What a link leads to is never
  touched, and only the server deletes: a client that deleted by itself would know of neither. It waits for the chat's Python to end,
  and holds each folder that it empties rather than its name, in whose place a program could still put a link.
- **It is proved with the real programs**, by `scripts/chat-agents.mjs --files`: another chat's file, one of the owner's, and a link
  to it, each asked for by each agent; a scanned PDF, read and searched, its own and another chat's. A new way for an agent to open a file is tried there first.
