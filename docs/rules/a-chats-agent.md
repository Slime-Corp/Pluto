# What a chat's agent is given

Concerns: `frozen/crates/pluto-core/src/chat_tools.rs`, `frozen/src/ui/chat_tools.rs`,
`frozen/crates/pluto-ffi/src/chat_setup.rs`,
`frozen/src/ui/chat_mode.rs`, `scripts/chat-agents.mjs`

A chat goes through the same agents as code: Claude Code, Codex, OpenCode. These are the rules on what they are told, what
they can do and how long they stay. The code is the server's, and how it does it is in its `PLUTO.md`, *What a chat's
agent is given*. What the chats remember has [its page](memory.md), and [their files](a-chats-files.md) theirs; their images and the providers' terms still have their
[ADRs](../adr/README.md#topics-without-a-page).

- **A chat starts clean** (owner). Its agent has the chat's instructions in place of those for code, and nothing of what the
  owner set it up with for their projects: no `AGENTS.md` nor `CLAUDE.md`, no skill, hook, tool server or connector. A
  chat that carries them is heavy, spends quota and answers as a developer would.
- **It has about ten tools, the same for every agent** (owner): Python, [documents read and searched](a-chats-files.md), a page in the answer, the memory, the other
  threads, the web; and the three of [a research](research.md). One list on the server says which; any other is refused when
  it is called, and not only hidden, since a model can call a tool by a name that a page gave it. [The owner's notes](connectors.md) add two once they are connected. A temporary chat has none of what is the owner's, nor
  has one whose agent is not to know them. Only chats have the memory or the notes.
- **What cannot be read is given a temporary chat's tools**, until it can: a thread, which may be a chat, or a chat's own
  file, missing or damaged. An agent whose tool servers cannot be listed starts no chat, rather than one with them all.
- **The owner ticks what they want besides** (owner), among their tool servers and their accounts' connectors, once for
  every chat, in Settings, Personalization. What is ticked asks before each call, the chat's own tools do not. Refused:
  none of the owner's tools ever, which gives up a mail or a calendar; all of them without the coding rules, which
  keeps every chat heavy.
- **An agent whose own settings cannot be kept out starts no chat, and says why.** Codex signed in through the system's
  keyring sees a home without the owner's rules, through bubblewrap; OpenCode's chats wait until it says that the owner's
  plugins are out of their folder. Refused: a chat that starts all the same with a warning in the log, which nobody reads; a
  second OpenCode for the chats, 250 to 340 MB more for the same result.
- **An agent opens the files of its own chat unasked, and no other**: what was sent in it, its project's, what its Python
  made. For any other, Claude asks, and the rest refuse. A path in a message opens nothing either, since the text may be pasted.
  Checked with the real programs by `scripts/chat-agents.mjs --files`.
- **The owner's accounts are reached by their own programs alone.** Pluto starts the official `claude`, `codex` and
  `opencode`, unmodified, and names itself as T3 does; it offers no sign-in of its own to Claude, and neither reads nor uses
  Claude's token to claim the resets that an account has saved. Anthropic's terms, read on 2026-12-30, allow a person's own
  subscription in the unmodified program, and forbid another program to hold its credentials. Look at them again at each
  update of the server.
- **What an agent cannot do is written down and said in the chat** (owner). What falls short today is in the
  [debt](../debt.md#the-server).
- **Claude, Codex and OpenCode search with their own tools, live, without a key; the others with the engine that the
  owner chose and their key: Brave, Tavily or Exa** (owner, 2026-12-29). It is always on, with no switch in a chat. The server counts
  the searches that it makes with a key each month, and the chat says once when they near the number that the owner's plan covers, and
  once when they pass it: no search is refused for that, the engine's own limit does it. The key never comes before an agent's own search; an agent with neither says that it
  cannot search. OpenCode picks the service that receives the words searched (Exa, Parallel or Firecrawl), a local
  model's too, and asks once whether it may. Refused: Exa alone, through Pluto's own tool, which would hold the choice of
  the service; search on the Claude plan, which spends its quota and sends a local model's questions to Anthropic;
  SearXNG, whose results the owner finds poor. Look at it again if one of these services asks for a key.
- **One agent is kept ready, that of the last chat used, for 15 minutes after the owner's last action** (owner). The
  desktop says `chats.keepReady` when a chat opens, when its agent changes and when the owner starts to write; the phone,
  when a chat that exists opens. Nothing repeats it.
  Refused: an agent always ready, which holds hundreds of megabytes with nothing to do.
- **No Claude nor Codex process is started ahead of a new chat.** It would save about a tenth of a second and hold 110 to
  190 MB ([the figures](../measurements.md#a-chats-agent)). OpenCode's server is, since it takes a second or more.
- **At most 5,000 tokens come with a chat's first message**, memory apart, for each of the three agents.
  `scripts/chat-agents.mjs` counts them, with the real programs on the fake model, in a throwaway home. It is run at
  each update of the server or of one of these programs: their switches change without notice. `--codex-model` gives Codex the name of a model that it knows,
  which changes the tools ([how](../debt.md#the-server)).
- **A new switch of an agent's is proved there, never read in its documentation alone**: stand-ins for the owner's rules,
  tool servers and program are in that home, wherever the agent reads them from, and the script says which reached the
  chat.
