# What Pluto writes itself, and what proves it

Concerns: `deny.toml`, `frozen/deny.toml`, `frozen/Cargo.toml`, `frozen/crates/pluto-core/Cargo.toml`,
`frozen/crates/pluto-ffi/Cargo.toml`, `android/app/build.gradle.kts`, `frozen/crates/pluto-core/src/protocol.rs`

What Pluto writes of the client on uwui, of its core and of the phone's app, what it takes from uwui or keeps for good, and
what a part of its own must prove. The owner's choice of 2026-12-29: independence, with the highest bar, as for
[uwui](https://github.com/Slime-Corp/uwui/blob/e847461a43a05ef8ee6fc861d3714ae85437d843/docs/rules/independence.md). The order
and the sizes are in [the plan](../plan/README.md#what-pluto-writes-itself-and-when).

A *part* is what one library does today. The *judge* of a part is what says that its answer is right.

- **A library in use stays until its part has proved itself**, with its new versions. Nothing is replaced in the egui client
  alone, which is about to go.
- **A new library in the core, the clients or the phone's app waits for the owner's word**, whichever session needs it.
- **The server is outside this rule** (owner). T3 Code stays, on [the conditions already written](following-t3-code.md#which-t3): asked
  again on 2026-12-29, the owner changed nothing and added nothing. What its layer makes files with, such as a spreadsheet, runs
  apart: the owner accepts each, and none enters a client.

## Not built yet

### The boundary

- **Pluto writes (owner):**
  - *the terminal's emulation*;
  - *Markdown*, read as it streams: a piece added costs the piece;
  - *the colours of code*: the reader of TextMate's grammars, with its regular expressions. The grammars are data, kept one by one
    under a permissive licence: some of the usual collection are under the GPL, or name none;
  - *mathematics*, from LaTeX to places on the page. KaTeX's fonts are data;
  - *dates*, *the WebSocket*, *QR codes drawn*, and small parts, such as icons' files.
- **It takes from uwui** text, fonts, images, JSON, base64, randomness, the choice of files, notifications and D-Bus. Until uwui has
  one, today's library stays.
- **It keeps for good (owner):**
  - *encryption*: rustls, its provider of cryptography, the reading of the system's certificates, and `zeroize`. One's own would be a
    danger that no test shows;
  - *addresses*: `url` and `idna`. They decide whether the key may travel in clear and what loads by itself, and the web engine
    and the server read the same addresses: a difference is a way round. An older `idna_adapter`, pinned, would take the core from
    79 outside packages to 63;
  - *the web engine, the reader of PDF, the system's codecs*, and Android's own libraries;
  - *`libc`*, as uwui does, and what enters no shipped program: the tools of `crates/`, the references of the tests.
- **Diagrams are drawn by Mermaid itself, on the server (owner)**, apart, without network nor writing, within a limit of time. The
  client shows the image and keeps it. merman does not enter the client on uwui: it holds 10 to 14 MB of code, for a budget of
  30 in all. One of our own may come once all the rest is done: the owner decides then, on real costs.
- **How the phone reaches the computer is weighed again at [its trial](../mobile.md#checked-by-hand) (owner).** iroh brings the phone
  some 250 outside packages, three times the core's. The trial compares it with something lighter, such as a relay of the owner's.
- **No type of a library to be replaced crosses the crate that uses it**, so that a replacement changes one crate. chrono's do in 16
  public places of the core.

Refused by the owner: replacing only where there is a gain to see; a PDF reader of ours; our own addresses; six kinds of diagrams
of ours, the others left as text.

### The proof

uwui's rule holds: its conditions on official tests, on the comparison, on figures (the roadmap's [budgets](../ROADMAP.md#quality-bar)) and on hostile input; never two ways in a
program; a trial of two milestones that gives the cost; the stop at twice that cost, where the owner decides. What a client of
agents changes:

- **The owner works a week in a trial build, beside theirs, before the switch (owner).** The library leaves the day of the switch;
  the way back is a revert. Refused: the automatic proofs alone, and a day.
- **The library replaced is never the only judge**, since its faults would pass for the rule:

  | Part | Judge |
  |---|---|
  | Markdown | the examples of CommonMark and of GitHub's extension, all; a text cut at every place gives what the whole one gives |
  | WebSocket | Autobahn's suite; and what it leaves out: the opening (refused, endless, a byte at a time), a frame cut anywhere, a silent server |
  | Terminal | esctest2, run as a program since it is under the GPL, never copied; vttest; real programs |
  | Colours | `vscode-textmate`, on Shiki's samples |
  | Mathematics | KaTeX: the place of each glyph. Its images alone give no pass mark |
  | Dates | the time-zone database as `zdump` prints it: in each zone, the hours that a change of clock skips and repeats |
  | QR codes | another program reads them back |

- **Dates read the system's time-zone files, in safe Rust**; in a browser, its `Temporal`. Refused: the system's functions, which answer 03:30 for an hour that
  does not exist, where Pluto must refuse it; and jiff, which ADR-0054 had chosen, then replaced in its turn.
- **Every reader has bounds of time, memory and depth, and is fuzzed**: what it reads comes from agents and from the Internet. The
  grammars' expressions count their steps, and what shows past the limit is decided before the code.
- **The conversations of the tests are made up or recorded for them**, never the owner's.

### Where a part lives

- **In a crate of its own in `crates/`, without Pluto's state**, under MIT OR Apache-2.0. A part that uwui or another project of the owner's
  comes to need moves to uwui's repository, as [the heavy components](../adr/0098-the-heavy-components-are-plutos-own-on-uwui.md) do. uwui
  uses none of them today.
