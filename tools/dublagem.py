"""Dublagem do prólogo com a ElevenLabs.

Lê as falas de `assets/idiomas/<língua>.ron` e grava em `assets/vozes/<língua>/` um .ogg
por fala, mais `assets/vozes/<língua>.ron`, com a duração e a hora de cada palavra. O jogo
usa essa tabela para o texto e a boca andarem junto com a voz.

O áudio que veio da ElevenLabs fica em `prototipos/dublagem/bruto/`. Só se paga de novo
pela fala que mudou de texto, de tom ou de voz.

    export ELEVENLABS_KEY_FILE=/caminho/da/chave
    uv run --with numpy tools/dublagem.py            # gera o que falta
    uv run --with numpy tools/dublagem.py --ver      # só mostra o que falta e o custo
    uv run --with numpy tools/dublagem.py chegada    # só estas conversas
    uv run --with numpy tools/dublagem.py --refazer chegada-0   # outra tentativa da mesma fala
"""

import argparse
import base64
import hashlib
import json
import os
import re
import subprocess
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT / "prototipos/dublagem/bruto"
MODEL = "eleven_v3"
VOICES = {
    "M": "TbMNBJ27fH2U0VgpSNko",
    "R": "VUcFs55bq4HcNpjU9hej",
    "N": "JBFqnCBsd6RMkjVDRZzb",
}
# O rosto que a fala pede na tabela vira a marca de atuação do modelo.
TONES = {
    "pensativa": "[thoughtful]",
    "espanto": "[surprised]",
    "alegre": "[cheerful]",
    "ironica": "[sarcastic]",
    "grito": "[shouting]",
    "neutra": "[calm]",
    "sorrisao": "[excited]",
    "confiante": "[confident]",
    "tedio": "[deadpan]",
    "medo": "[nervous]",
    "brava": "[annoyed]",
    "triste": "[sad]",
    "emburrada": "[grumpy]",
    "corada": "[embarrassed]",
    "piscadela": "[playful]",
    "terna": "[softly]",
    "narrador": "[storytelling, solemn]",
}
# Onde o rosto sozinho não diz como a fala sai.
SPECIAL = {
    "sorrindo-0": "[whispers, scared]",
    "vem-0": "[whispers, scared]",
    "vem-1": "[quietly]",
}
RATE = 44100


def lines(lang):
    """(nome, quem, tom, texto) de cada fala, com a abertura no começo."""
    table = (ROOT / f"assets/idiomas/{lang}.ron").read_text()
    text = r'"((?:[^"\\]|\\.)*)"'
    clean = lambda s: s.replace('\\"', '"')
    out = [
        (f"abertura-{n}", "N", "narrador", clean(t))
        for n, t in re.findall(rf'"abertura\.(\d)": {text}', table)
    ]
    talks = table[re.search(r"^\s*falas:", table, re.M).end() :]
    for name, body in re.findall(r'"([^"]+)": \[\n(.*?)\n\s*\],', talks, re.S):
        for i, line in enumerate(re.findall(text, body)):
            head, said = clean(line).split(": ", 1)
            who, tone = head.split(" ", 1)
            out.append((f"{name}-{i}", who, tone.split("/")[0], said))
    return out


def ask(lang, name, who, tone, said, take):
    """Uma fala na ElevenLabs. Guarda o áudio e a hora de cada letra."""
    prompt = f"{SPECIAL.get(name, TONES[tone])} {said}"
    seed = int(hashlib.sha1(f"{name}{take}".encode()).hexdigest()[:7], 16)
    key = hashlib.sha1(f"{MODEL}{VOICES[who]}{prompt}{take}".encode()).hexdigest()[:10]
    path = RAW / lang / f"{name}.{key}.json"
    if path.exists():
        return path, 0
    if ARGS.ver:
        return None, len(prompt)
    body = {
        "text": prompt,
        "model_id": MODEL,
        "language_code": lang,
        "seed": seed,
        "voice_settings": {"stability": 0.5, "similarity_boost": 0.8},
    }
    for attempt in range(6):
        request = urllib.request.Request(
            f"https://api.elevenlabs.io/v1/text-to-speech/{VOICES[who]}/with-timestamps"
            "?output_format=mp3_44100_128",
            json.dumps(body).encode(),
            {"xi-api-key": KEY, "content-type": "application/json"},
        )
        try:
            with urllib.request.urlopen(request, timeout=120) as r:
                cost = int(r.headers.get("character-cost") or len(prompt))
                data = json.load(r)
            break
        except urllib.error.HTTPError as e:
            why = e.read().decode()[:400]
            if e.code not in (429, 500, 502, 503) or attempt == 5:
                raise SystemExit(f"{name}: {e.code} {why}")
            time.sleep(3 * (attempt + 1))
    path.parent.mkdir(parents=True, exist_ok=True)
    data["prompt"] = prompt
    data["said"] = said
    path.write_text(json.dumps(data))
    return path, cost


def master(raw, out, loud):
    """Corta o silêncio das pontas, iguala o volume e grava. Devolve a hora de cada palavra."""
    data = json.loads(raw.read_text())
    sound = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", "-", "-f", "f32le", "-ac", "1", "-ar", str(RATE), "-"],
        input=base64.b64decode(data["audio_base64"]),
        stdout=subprocess.PIPE,
        check=True,
    ).stdout
    x = np.frombuffer(sound, np.float32).copy()
    hop = RATE // 100
    level = np.sqrt(np.mean(x[: len(x) // hop * hop].reshape(-1, hop) ** 2, axis=1))
    heard = np.flatnonzero(level > max(level.max() * 0.02, 1e-4))
    a = max(heard[0] - 3, 0) * hop
    b = min((heard[-1] + 12) * hop, len(x))
    x = x[a:b]
    fade = np.linspace(0, 1, hop * 2)
    x[: len(fade)] *= fade
    x[-len(fade) :] *= fade[::-1]
    # Volume pela parte falada, e um teto macio para os gritos não estourarem.
    voiced = level[level > level.max() * 0.1]
    x *= (0.17 if loud else 0.12) / np.sqrt(np.mean(voiced**2))
    knee = 0.6
    over = np.abs(x) > knee
    x[over] = np.sign(x[over]) * (knee + 0.35 * np.tanh((np.abs(x[over]) - knee) / 0.35))
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", "1", "-ar", str(RATE), "-i", "-"]
        + ["-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "2", str(out)],
        input=x.astype(np.float32).tobytes(),
        check=True,
    )
    return len(x) / RATE, words(data, a / RATE, len(x) / RATE)


def words(data, cut, whole):
    """Começo e fim de cada palavra do texto, em centésimos de segundo."""
    al = data["alignment"]
    chars = al["characters"]
    heard = "".join(chars)
    start = heard.rfind(data["said"])
    if start < 0 or len(heard) != len(chars):
        raise SystemExit(f"alinhamento estranho: {heard!r}")
    clock = lambda t: round(min(max(t - cut, 0), whole) * 100)
    out, last = [], 0
    for m in re.finditer(r"\S+", data["said"]):
        i, j = start + m.start(), start + m.end() - 1
        a = max(clock(al["character_start_times_seconds"][i]), last)
        last = max(clock(al["character_end_times_seconds"][j]), a)
        out.append((a, last))
    return out


def main():
    lang = ARGS.lingua
    takes_file = ROOT / "tools/dublagem_tomadas.json"
    takes = json.loads(takes_file.read_text()) if takes_file.exists() else {}
    every = lines(lang)
    names = {n for n, *_ in every}
    for n in ARGS.refazer:
        if n not in names:
            raise SystemExit(f"não existe a fala {n}")
        takes[f"{lang}/{n}"] = takes.get(f"{lang}/{n}", 0) + 1
    if ARGS.refazer and not ARGS.ver:
        takes_file.write_text(json.dumps(takes, indent=1, sort_keys=True) + "\n")
    wanted = [
        l
        for l in every
        if not (ARGS.conversas or ARGS.refazer)
        or l[0].rsplit("-", 1)[0] in ARGS.conversas
        or l[0] in ARGS.conversas + ARGS.refazer
    ]

    def work(l):
        raw, cost = ask(lang, *l, takes.get(f"{lang}/{l[0]}", 0))
        if raw is None:
            return l[0], cost, None
        return l[0], cost, master(raw, ROOT / f"assets/vozes/{lang}/{l[0]}.ogg", l[2] == "grito")

    table_file = ROOT / f"assets/vozes/{lang}.ron"
    old = {}
    if table_file.exists():
        for name, body in re.findall(r'"([^"]+)": (\(.*\)),', table_file.read_text()):
            old[name] = body
    total = 0
    with ThreadPoolExecutor(ARGS.juntas) as pool:
        for name, cost, done in pool.map(work, wanted):
            total += cost
            if done:
                whole, spans = done
                marks = ", ".join(f"({a}, {b})" for a, b in spans)
                old[name] = f"({round(whole * 100)}, [{marks}])"
                if cost:
                    print(f"{name}: {whole:.1f} s, {cost} créditos", flush=True)
    print(f"{len(wanted)} falas, {total} créditos" + (" a gastar" if ARGS.ver else " gastos"))
    if ARGS.ver:
        return
    body = "".join(f'    "{n}": {old[n]},\n' for n, *_ in every if n in old)
    table_file.write_text(
        "// Feito por tools/dublagem.py. Duração da fala e começo e fim de cada palavra, em\n"
        "// centésimos de segundo.\n{\n" + body + "}\n"
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("conversas", nargs="*")
    p.add_argument("--lingua", default="pt")
    p.add_argument("--refazer", nargs="+", default=[])
    p.add_argument("--ver", action="store_true")
    p.add_argument("--juntas", type=int, default=2)
    ARGS = p.parse_args()
    KEY = "" if ARGS.ver else Path(os.environ["ELEVENLABS_KEY_FILE"]).read_text().strip()
    main()
