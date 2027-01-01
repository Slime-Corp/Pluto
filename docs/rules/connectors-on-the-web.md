# What the chats read of the web that their owner connected

Concerns: `frozen/crates/pluto-core/src/connectors.rs`, `scripts/chat-agents.mjs`

Two [connectors](connectors.md) read the web: the feeds that the owner follows, and GitHub. Both give public texts, which strangers write. The code
is the server's (`PLUTO.md`, *The connectors*); what does not hold is in the [debt](../debt.md#the-server).

- **GitHub is read without an account, and only what is public** (owner, CH8): projects, releases, issues with pull requests, discussions and security
  advisories. Every request is a reading of `api.github.com`, written from the parts of a name that were checked, with no sign-in of any program on
  the computer; a redirect to any other place is refused. No request that writes exists there. Refused: the token that the owner codes with, whatever its rights.
  T3 stays the only owner of the code mode's pull requests, issues and checks.
- **What a chat asks of GitHub leaves the computer**, as a search of the web does, and [waits like one](what-may-leave-a-chat.md) once the chat holds both a text from
  outside and something of the owner's. What GitHub gives counts as a page, never as the owner's. It is neither searched ahead nor kept on the disk: a text is given again for ten minutes, four at
  most, since GitHub answers a computer without an account 60 readings an hour, and a long one is read in several calls. Once it says that it is enough, it is asked nothing until its time.
- **What GitHub is asked for is what the owner was shown.** A name is read into its parts first, and the address shown is written from them, as the request is: one that Git allows no tag to
  have is refused, since `..` in it has the address read as another. An address counts as the owner's however the site writes the same thing (`/pull/12`, `/issues/12`).
- **A text of GitHub's cannot pass for another person's**: the lines that say who wrote what follows begin with a sign that is taken out of every text.
- **Feeds never ask** (owner, 2026-12-31), not even for an agent whose searches Pluto does not see: anybody may read what they say. For the guard an entry is a page:
  a text from outside, whose addresses are given, and nothing of the owner's. So their names are not protected, and no private one is to be
  connected. No agent is told its address, which may hold a key.
- **What a chat looks for in the feeds decides nothing of what leaves**: the call that needs them asks for them all, and none is asked for again for ten minutes, whether it
  answered or not. Refused: asking for one as it is read, which tells its site what a stranger's text chose.
- **A feed is asked for at public addresses alone** (owner, CH8), checked again as the connection opens and at each redirect, five at most; within 5 MiB, as sent and
  once unpacked, and 15 seconds; without the entities of XML; its HTML as plain text, of which nothing is fetched.
- **Feeds are added one by one** (owner, 2026-12-31), thirty at most, by the address of a feed or of a site that names its own, and each leaves alone.

## Not built yet

- **A token for GitHub, made for this** (owner, 2027-01-01), with CH8's last session: the owner makes it on GitHub, able only to read, for private repositories that they choose, and types it in Pluto;
  never the one that they code with. It is kept as the key of the chats' search engine is. What a private repository gives is the owner's, as a note is, and what GitHub does not say to be public counts
  as private. One that can write is refused, as far as GitHub lets it be known. Until then there is no account, and it stays possible to go without.
