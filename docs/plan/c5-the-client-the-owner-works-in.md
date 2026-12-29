# C5 The client the owner works in

**Goal.** The first threshold: the owner works a whole day in the client on uwui, on the desktop, with the egui one
still there to fall back on.

**What it holds.** The list of threads; a conversation; the composer; an answer to every kind of request an agent may
make; the changes and their panels; the palette and the dialogs; the choice of files; the notifications and the tray;
one instance at a time; the accessibility tree. The interface is [the desktop's](../desktop.md); what the server's
layer must send for it is [listed there](../desktop.md#what-the-server-does-not-send-yet). C4's marks complete this
list.

**Its libraries.** Markdown, the colours of code and mathematics come with today's, each behind a crate of Pluto's that shows
none of its types ([the rule](../rules/independence.md)). To hold [C2](c2-from-the-server-to-the-screen.md)'s cost of a piece added, the finished blocks
of an answer are kept and the last one alone is read again. C2 tries it, one very long block of code included, whose cost would
still grow with each piece: it needs a bound, or a way of its own. merman does not come: [the server draws the
diagrams](c5b-diagrams-drawn-by-the-server.md).

**It begins with a thin slice**: one real thread, read and answered, against a server.

**The two clients side by side.**

- The new one copies the settings and the drafts into files of its own, versioned. It never writes the old one's.
- One of the two notifies, never both.

**Before it**, the trial of two servers of the same version side by side
([ADR-0123](../adr/0123-a-profile-is-a-server-of-its-own.md)); and a small server for the tests, since the fixture
fetches too much to be started at each run.

**Out of scope.** What C4 marks for later. The phone and the web.

**Done when** every line that C4 marks for this threshold is done and tested; the budgets touched are measured beside
the egui client's; the owner has worked a day in it and says so.
