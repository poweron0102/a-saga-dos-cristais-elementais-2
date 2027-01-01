"""A página da segunda rodada da dublagem: `prototipos/dublagem/cenas.html`, a partir de
`prototipos/dublagem/cenas/manifesto.json`. Uso: `python3 tools/dublagem_pagina.py`."""

import html
import json
import re
from pathlib import Path

ROOT = Path("prototipos/dublagem")
# As cenas e a direção moram no gerador, que pede o Modal só para gerar.
source = Path("tools/dublagem_drama3.py").read_text()
scope: dict = {}
for name in ("CHOSEN", "NOTES", "SCENE_NAMES"):
    exec(re.search(rf"^{name}(?:: [^=]+)? = \{{.*?^\}}", source, re.S | re.M).group(0), scope | {"Any": object}, scope)
start = source.index("def talk(")
exec("import re\nfrom pathlib import Path\n" + source[start : source.index("def rank(")], scope)

NAMES = {"rudeus": "Rudeus", "mine": "Mine", "narrador": "Narradora"}
clips = json.loads((ROOT / "cenas/manifesto.json").read_text())
esc = html.escape


def player(label: str, src: str) -> str:
    return f'<label><b>{label}</b><audio controls preload="none" src="{src}"></audio></label>'


voices = "".join(
    f"<article><h3>{NAMES[who]}</h3>"
    + player("Inglês", f"drama3/{ref}.wav")
    + "".join(
        player(f"Português {c['n']}", c["path"])
        for c in clips
        if c["kind"] == "voz" and c["who"] == who
    )
    + "</article>"
    for who, ref in scope["CHOSEN"].items()
)
scenes = []
for key, title in scope["SCENE_NAMES"].items():
    sides = []
    for l, (lang, name) in enumerate((("pt", "Português"), ("en", "Inglês"))):
        made = {c["mode"]: c["path"] for c in clips if c["kind"] == "cena" and (c["lang"], c["scene"]) == (lang, key)}
        rows = "".join(
            f'<li class="{t["who"]}"><b>{NAMES[t["who"]]}</b> {esc(t["text"])}'
            + (f"<i>{esc(scope['NOTES'][key][i][l])}</i>" if i in scope["NOTES"][key] else "")
            + "</li>"
            for i, t in enumerate(scope["talk"](lang, key))
        )
        players = "".join(
            player(label, made[mode])
            for mode, label in (("sem", "A · sem direção"), ("leve", "B · direção leve"))
            if mode in made
        )
        sides.append(f"<article><h3>{name}</h3>{players}<ul>{rows}</ul></article>")
    scenes.append(f'<section><h2>{esc(title)}</h2><div class="grid">{"".join(sides)}</div></section>')

(ROOT / "cenas.html").write_text(
    f"""<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Conversas dubladas</title>
<style>
body {{ font: 15px/1.5 system-ui, sans-serif; background: #14161a; color: #eceff4;
  margin: 0 auto; max-width: 1180px; padding: 24px 16px 60px; }}
h2 {{ margin: 40px 0 12px; }}
h3 {{ margin: 0 0 10px; color: #ffd166; font-size: 16px; }}
.grid {{ display: grid; gap: 16px;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr)); }}
article {{ background: #1c2028; border: 1px solid #2b313d; border-radius: 12px; padding: 16px; }}
label {{ display: block; margin-bottom: 10px; font-size: 13px; color: #b8c2d0; }}
label b {{ display: block; margin-bottom: 3px; }}
audio {{ width: 100%; height: 36px; }}
ul {{ list-style: none; margin: 14px 0 0; padding: 0; }}
li {{ margin-top: 8px; }}
li b {{ color: #88c0d0; }}
li.mine b {{ color: #f5a6cf; }}
li.narrador b {{ color: #c9b6ff; }}
li i {{ display: block; color: #8a94a3; font-size: 13px; }}
</style></head><body>
<h1>Conversas dubladas</h1>
<h2>A mesma voz nas duas línguas</h2>
<div class="grid">{voices}</div>
{"".join(scenes)}
<script>
document.addEventListener("play", e => document.querySelectorAll("audio")
  .forEach(a => a !== e.target && a.pause()), true);
</script></body></html>
"""
)
missing = [s for s in re.findall(r'src="([^"]+)"', (ROOT / "cenas.html").read_text()) if not (ROOT / s).exists()]
print("faltam:", missing)
