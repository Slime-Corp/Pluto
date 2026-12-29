# C5b Diagrams drawn by the server

**Goal.** A diagram of an answer is drawn by Mermaid itself, on the server, so that the client on uwui does without merman
([why](../rules/independence.md#the-boundary)). It is made in the server's repository, beside C2 to C5, and holds none of them back:
until it is there, a diagram shows its source.

**Shape.** An addition of Pluto's layer. The client sends a diagram's source, whole, and its colours; it receives an SVG without
script nor foreign HTML, which uwui's images draw, and keeps it, so that a thread read again asks nothing. Mermaid runs in a process
apart, without network nor writing, with a limit of time, of memory and of size.

**Known.** Tried on 2026-12-29: Mermaid 13.0.0, of 2026-12-16, draws on Node without a browser; eight kinds took 16 to 78 ms the first
time, then about 1 ms; resvg 0.45 drew the SVG of six. The server's lock holds 12.4.1, for T3's web client: the version is chosen at
its start.

**Out of scope.** Today's clients, which keep merman. A drawing of Pluto's own.

**Done when** every kind that merman draws today is drawn, or named with its reason; a diagram that is refused, endless or enormous
shows its source and stops nothing else; one drawn before shows without the server; no process stays once there is nothing to
draw.
