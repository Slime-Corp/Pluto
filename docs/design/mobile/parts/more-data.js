// What the phone adds to the desktop's invented world: an answer for each chat, the Bot's messages, the pages of the Library.
{
  const D = window.DATA, ago = (s) => Date.now() - s * 1000;
  const say = { c2: ["Rédige une lettre de résiliation pour mon assurance habitation.", "La voici, avec le délai d'un mois et l'envoi en recommandé électronique.", "Il manque ton numéro de contrat : je l'ai laissé entre crochets."],
    c3: ["What does “paper white” mean in HDR games?", "It is how bright plain white is drawn, in nits, apart from the highlights.", "200 nits suits a dim room, 300 a bright one. The highlights keep the rest of the range up to the panel's peak."],
    c4: ["Une recette de pain sans pétrissage ?", "500 g de farine, 375 g d'eau, 10 g de sel, 2 g de levure, et 14 heures d'attente.", "Four à 240 °C, 30 minutes en cocotte fermée, puis 15 minutes ouverte."],
    c5: ["Compare three e-ink tablets for reading papers.", "The largest one wins for papers in two columns; the lightest, for reading in bed.", "Six reviews were read. None measures the delay of the pen the same way."],
    c6: ["Fais-moi un plan de révision du permis sur trois semaines.", "Vingt minutes par jour, une série de 40 questions tous les deux jours.", "La troisième semaine ne garde que les thèmes ratés deux fois."],
    c7: ["What does a mutex cost when nobody waits?", "About 20 nanoseconds: one atomic exchange to take it, one to give it back.", "The kernel is not called. It is, as soon as a second thread has to sleep."],
    c8: ["Des idées de noms pour une boutique de plantes ?", "« Terreau », « La Bouture », « Mousse et Cie ».", "Les trois sont courts et se disent au téléphone sans les épeler."],
    c9: ["Traduis cette notice du japonais.", "C'est un cuiseur à riz : quatre programmes et un mode maintien au chaud.", "La ligne en rouge dit de ne pas laver la cuve au lave-vaisselle."],
    c10: ["Budget pour cinq jours à Lisbonne, à deux ?", "Environ 900 € sans l'avion, dont la moitié pour dormir.", "Compte 25 € par repas à deux dans les quartiers hauts, 40 € au bord de l'eau."] };
  D.TALKS = Object.fromEntries(Object.entries(say).map(([id, [ask, head, more]]) => [id, { ask, head, body: [["p", more]] }]));
  // The pages the agents made, with their versions and where each was asked.
  D.ARTS = [
    { id: "uwui", title: "uwui, landing page", kind: "Landing page", icon: "panels-top-left", is: "design", from: "d1", at: ago(360), kept: "", dirs: [["quiet", "Quiet"], ["blueprint", "Blueprint"], ["loud", "Loud"]], vs: [["First pass", ago(1860)], ["Larger title, one button", ago(360)]] },
    { id: "haze", title: "La brume de Pluton", kind: "Interactive page", icon: "globe", is: "page", from: "c1", at: ago(540), vs: [["A table of five colours", ago(840)], ["The curve", ago(720)], ["A slider to compare", ago(540)]] },
    { id: "frame", title: "The first frame, measured", kind: "Report", icon: "chart-no-axes-column", is: "doc", from: "t12", at: ago(3300), vs: [["First pass", ago(3300)]] },
    { id: "letter", title: "Lettre de résiliation", kind: "Document", icon: "file-text", is: "doc", from: "c2", at: ago(9000), vs: [["First pass", ago(9000)]] }];
  D.T.push({ id: "d1", title: "uwui, landing page", project: "uwui", agent: "claude", state: "rest", at: ago(360), line: "Three directions, with the same text. Which one stays?" });
  // What the desktop's page holds in its own scripts: who else works on a thread, its pull requests, what fills it.
  const min = (n) => Date.now() - n * 6e4;
  D.KIDS = {
    t1: [
      { id: "a1", name: "Look for the same fault elsewhere", model: "Opus 5.6", state: "works", at: min(1.4), line: "Reading src/ui/files.rs", used: "38k tokens", ask: "Find every place that empties a list before it has the new one. Read only. Give each place as path and line, and say whether it can be seen.", did: [["text-search", "Searched clear()", "31 places"], ["search", "Read 6 files", "panel.rs, files.rs and 4 more"]], say: ["Two places so far: <c>panel.rs:148</c> and <c>files.rs:91</c>. The second one cannot be seen, its list is refilled before the frame ends."] },
      { id: "a2", name: "Write the panel's test first", model: "Opus 5.6", state: "rest", at: min(9), took: "3 min 10 s", line: "Two tests, both fail before the fix", used: "52k tokens", ask: "Write a test that shows the right panel losing its scroll at a reconnection. It must fail now.", did: [["search", "Read 4 files", ""], ["flask-conical", "Wrote 2 tests", "both fail: line 0 where 212 was expected"]], say: ["Both tests are in <c>tests/panels.rs</c>. They fail on the fault itself, not on a missing file."] },
      { id: "a3", name: "Read how the list keeps its place", model: "Opus 5.6", state: "rest", at: min(12), took: "48 s", line: "By identifier, never by position", used: "11k tokens", ask: "How does the list of threads keep its scroll when rows move? Answer in three sentences.", did: [["search", "Read 2 files", "rows.rs, sidebar.rs"]], say: ["The list keeps the identifier of the first row shown and its offset. After a change it looks the row up again. Nothing depends on pixels from the top."] },
    ],
    t5: [{ id: "a4", name: "Clean the worktrees", model: "Opus 5.6", state: "waits", at: min(1.6), line: "Wants to delete a folder", used: "9k tokens", ask: "Remove what the merged reviews left behind. Ask before you delete.", did: [["square-terminal", "Ran git worktree list", "4 worktrees, one of them merged"]], say: [], wait: "w1" }],
    t8: [
      { id: "a5", name: "Compare images 1 to 12", model: "Opus 5.6", state: "works", at: min(4), line: "Image 9 of 12", used: "61k tokens", part: "Compare", ask: "Compare each image with its reference and name what differs.", did: [["image", "Compared 8 images", "2 differ at the edge of a shadow"]], say: [] },
      { id: "a6", name: "Compare images 13 to 24", model: "Opus 5.6", state: "works", at: min(4), line: "Image 17 of 24", used: "44k tokens", part: "Compare", ask: "Compare each image with its reference and name what differs.", did: [["image", "Compared 4 images", "none differs"]], say: [] },
      { id: "a7", of: "a5", name: "Measure the edge of image 9", model: "Sonnet 5.6", state: "works", at: min(1), line: "Reading 9 by 9 pixels", used: "6k tokens", part: "Compare", ask: "Say how many pixels differ along the shadow's edge in image 9, and by how much.", did: [], say: [] },
      { id: "a7", name: "Draw the 24 images", model: "GPT-6.3", state: "rest", at: min(9), took: "2 min 02 s", line: "24 images, one adapter", used: "7k tokens", part: "Draw", ask: "Draw the 24 images of reference on this machine.", did: [["square-terminal", "Ran the capture", "24 images"]], say: ["All 24 are drawn."] },
    ],
  };
  D.ASIDE = { t1: [{ id: "q1", at: min(6), says: [["you", "C'est quoi une révision, ici ?"], ["it", "Un compteur que le serveur augmente à chaque changement d'un fil. En comparant deux révisions, on sait lequel est le plus récent sans regarder l'heure."]] }] };
  D.PRS = [
    { n: 128, thread: "t12", project: "pluto", title: "Load each font when a text first needs it", on: "fonts-when-needed", at: min(52), checks: [["Linux", "ok", "4 min 10 s"], ["Windows", "ok", "7 min 32 s"], ["macOS", "works", ""]], notes: [{ by: "lea-m", at: min(20), where: "src/fonts.rs:61", text: "What happens when the file is missing? It looks like the text would stay invisible.", ask: true }] },
    { n: 44, thread: "t14", project: "uwui", title: "Rows of any height in the virtual list", on: "rows-any-height", at: min(130), checks: [["Linux", "ok", "3 min"], ["Windows", "bad", "one test fails"]], notes: [] },
    { n: 126, thread: "t19", project: "pluto", title: "Keep a thread through two cuts", on: "two-cuts", at: min(320), merged: true, checks: [["Linux", "ok", "4 min"]], notes: [] },
  ];
}
