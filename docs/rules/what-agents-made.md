# What agents made

Concerns: `frozen/crates/pluto-core/src/library_made.rs`, `frozen/crates/pluto-core/src/library_made`,
`frozen/crates/pluto-ffi/src/library_made.rs`, `frozen/src/ui/library/made.rs`, `frozen/src/ui/library/made`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/LibraryMade.kt`

The list of what was made in the [Library](../library.md), its versions and its export, on both clients. The server's half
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
- **What an export does not hold is said** before the file is put away. A file is written whole or not at all. On the phone,
  a document of the owner's that was chosen to be replaced is never deleted by a failure, which says that it is not whole;
  one that held nothing goes.

## Not built yet

- **Comments** on an element or a region, gathered and sent in one message, on the computer. They come with the end of
  [LB2](../library.md#lb2--versions-comments-export-the-list-of-what-was-made).
