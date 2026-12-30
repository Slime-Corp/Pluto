# What agents made

Concerns: `frozen/crates/pluto-core/src/library_made.rs`, `frozen/crates/pluto-core/src/library_made`,
`frozen/crates/pluto-ffi/src/library_made.rs`, `frozen/src/ui/library/made.rs`, `frozen/src/ui/library/made`,
`frozen/src/preview/elements.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/LibraryMade.kt`

The list of what was made in the [Library](../library.md), its versions and its export, on both clients, and the owner's
comments on it, on the computer alone. The server's half
is in its own repository, whose `PLUTO.md` says what it holds to.

- **The server searches, filters and pages.** A client keeps what shows, and never the whole list: there may be thousands.
  It is asked one thing at a time, and an answer to an older search is dropped. Read again, the list stays as long as it
  was: it never shrinks under the reader.
- **It is followed only while the Library shows**, and read again only when the server says that it may have changed.
- **What the client does not know, it shows**: a type or an export of a later server has its own name.
- **A page that an agent wrote is a stranger's.** The desktop shows it in the browser that agents' pages have, never as a
  page of the client's; the phone opens it in its own browser, and shows the picture that the server drew.
- **What a check found is said of the file as it is now**, never beside an earlier version, which is another file. A fault
  comes first and is marked. The server's notes, and who drew an image, are shown as they come. The picture of the whole is
  of its first file now, and shows with no other. Until the server has told the files of the chosen version, a client says
  nothing of them.
- **An address is the server's, and lasts an hour.** One on another host is refused, no token goes with it, and a page that
  shows again is asked another: an old one would be answered "Not Found", drawn as if it were the page.
- **A restore asks first, runs once, and says what it came to** even when its page was left. After a cut, nobody knows: the
  client says so and never sends it again by itself.
- **Of two versions side by side, the later is on the right and is the one that stays.** Nothing is saved nor restored
  while two show, since it would not be plain which one.
- **A PDF in a design's folder is listed only beside the `.typ` of its name**: another is an export that somebody put there.
- **What an export does not hold is said** before the file is put away. A file is written whole or not at all. On the phone,
  a document of the owner's that was chosen to be replaced is never deleted by a failure, which says that it is not whole;
  one that held nothing goes.

## Comments

- **The server keeps them**, and says whether each is to send, on its way or sent. The client holds only the one being written:
  until the server has it, it stays in its field, though the page is left. It is named here, so that asking again after a cut adds it
  once.
- **They leave in one message**, composed in `pluto-core` and sent as any other to the design's conversation, with the ids
  that the server gave. The client never says by itself that they were sent. After a cut, "Send again" sends the same message, which the
  server takes once; a refusal gives them back, and what one client took back, another cannot send any more.
- **Only the page can say that an element is gone**, and only the version that shows: it is not kept. A page that has not come,
  or does not answer, says nothing, nor does what it said before; one that hides the element at this width still has it.
- **An element is found again** by its selector with the same text; else by its text, when only one has it, since a new version moves
  things; else by its selector alone, since the text is what changes most. The client then says that its text has changed: when it
  was deleted, the next one like it may have taken its place, and only its picture tells.
- **A region is a part of an element**, the smallest that holds it, so that it follows it at another width.
- **The page is asked in a world of the client's own**, by the browser's own prototypes, and never for more than two seconds: it can
  neither answer in the client's place nor hold it. Where the elements are is asked at most four times a second, and only when
  the page moved: never at rest. What is under the pointer is asked one place at a time.
- What a page says of its elements is a stranger's: it is cut to the server's limits, shown on one line, and never run.
