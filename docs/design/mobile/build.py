#!/usr/bin/env python3
"""Writes the phone's page whole, `phone.html`, in one file that opens from the disk. Its fonts, its icons,
its logos and its invented threads are the desktop's (`../desktop/parts`); what a phone adds is in `parts`.

    python3 docs/design/mobile/build.py
"""
from base64 import b64encode
from pathlib import Path
import json
import re

here = Path(__file__).resolve().parent
parts = here / "parts"
desktop = here.parent / "desktop" / "parts"
# In the order they are read: what each file needs stands before it.
SCRIPTS = ["views", "conversation", "requests", "voice", "bot", "pages", "kinds", "library", "pick", "find",
           "memory", "settings", "link", "crew", "outside", "lift", "plus", "reel", "app"]
# What a logo shows at 20 pixels, without its margins or a name too small to read.
FRAMES = {"slatty": "200 160 854 934", "uwui": "284 228 678 532"}


def data_uri(kind, data):
    return "data:" + kind + ";base64," + b64encode(data).decode()


def tint(found):
    """A maker's mark keeps its maker's colours. Black, white and grey follow the text beside them."""
    tones = [int(found[0][i:i + 2], 16) for i in (1, 3, 5)]
    return found[0] if max(tones) - min(tones) > 24 else "currentColor"


fonts = ""
for font in sorted((desktop / "fonts").glob("*.woff2")):
    family, weight = font.stem.split("-")
    fonts += f"@font-face{{font-family:{family};font-weight:{weight};src:url({data_uri('font/woff2', font.read_bytes())})}}\n"

logos = {"pluto": data_uri("image/webp", (desktop / "logo.webp").read_bytes())}
for project in sorted((desktop / "projects").glob("*.svg")):
    svg = project.read_text().replace("0 0 1254 1254", FRAMES.get(project.stem, "0 0 1254 1254"), 1)
    logos[project.stem] = data_uri("image/svg+xml", svg.encode())

icons = {}
for path in sorted([*(desktop / "icons").glob("*.svg"), *(parts / "icons").glob("*.svg")]):
    svg = re.sub(r"#[0-9a-fA-F]{6}\b", tint, path.read_text())
    if path.stem == "claude":
        svg = svg.replace("currentColor", "#d97757")
    if path.stem in ("menu", "list", "text-align-start", "camera"):
        svg = svg.replace("<svg ", '<svg stroke="currentColor" stroke-linecap="round" ', 1)
    maker = path.stem.startswith("provider-") or path.stem in ("claude", "openai", "opencode")
    icons[path.stem] = svg.replace("<svg ", ('<svg class="brand" ' if maker else "<svg ") + 'aria-hidden="true" ', 1).strip()
# The sidebar opens from the left: the same icon, its line on the other side.
icons["panel-left"] = icons["panel-right"].replace("M15 3v18", "M9 3v18")

data = (desktop / "data.js").read_text() + (parts / "more-data.js").read_text()
script = "\n".join((parts / f"{name}.js").read_text() for name in SCRIPTS)
html = f"""<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<!-- Geist and Geist Mono: SIL OFL, docs/design/desktop/parts/fonts/OFL.txt. Icons: Lucide, docs/design/desktop/parts/LUCIDE-LICENSE.
Project and provider marks identify their respective owners. -->
<title>Pluto</title>
<style>{fonts}{(parts / "phone.css").read_text()}</style>
<body><div id="phone"><div id="app"></div><div id="overlay"></div>
<div id="outside"></div><div id="heads" role="status"></div><div role="status" id="notice"></div></div>
<script>{data}</script>
<script>(()=>{{'use strict';
const icons={json.dumps(icons)},logos={json.dumps(logos)};
{script}
}})()</script></body></html>"""
(here / "phone.html").write_text(html)
print("phone.html", len(html) // 1024, "KB")
