"""Audição de vozes com o Drama 3 (Fish Audio) no Modal, com as mesmas frases do teste do
Qwen (`tools/dublagem_audicao.py`) e mais o narrador.

Cada voz nasce de uma descrição escrita entre colchetes, na primeira frase. Essa gravação
vira a referência, e as outras frases são clonadas dela. O modelo às vezes emudece ou troca
palavra, então cada fala tem várias tentativas: o Whisper transcreve todas, e fica a mais
fiel ao texto e com o timbre pedido.

    uv run --with "modal>=1.1" modal run tools/dublagem_drama3.py::baixar
    uv run --with "modal>=1.1" modal run tools/dublagem_drama3.py::main --lang both
    uv run --with "modal>=1.1" modal run tools/dublagem_drama3.py::cenas

`cenas` é a segunda rodada: as vozes escolhidas em conversas inteiras do jogo, com os dois
personagens no mesmo pedido, para um reagir ao outro. O português é clonado da voz em inglês.

Sai em `prototipos/dublagem/drama3/`, e a comparação em `prototipos/dublagem/comparar.html`.
Os pesos têm licença da Fish Audio: uso comercial livre até 500 mil dólares de receita por
ano, com o crédito "Built with Fish Audio".
"""

import base64
import html
import json
import re
import sys
import time
from pathlib import Path
from typing import Any

import modal

MODEL = "fishaudio/drama-3"
WHISPER = "large-v3"
TOP_K = 1024
CACHE = {"/cache/huggingface": modal.Volume.from_name("cristais-tts-cache", version=2)}
ENV = {"HF_HOME": "/cache/huggingface", "PYTHONUNBUFFERED": "1"}

app = modal.App("cristais-drama3")

hub_image = (
    modal.Image.debian_slim(python_version="3.12").pip_install("huggingface_hub>=1.0").env(ENV)
)
# O 0.34 em diante não foi validado com este modelo.
# Nesta versão o `top_k` do pedido vale também para os códigos finos do som, e abrir os dois
# suja a voz. A correção oficial, que veio depois, abre só o principal: é o que o remendo faz.
FIX = (
    "F=$(python3 -c \"import importlib.util as u; "
    "print(u.find_spec('vllm_omni').submodule_search_locations[0])\")"
    "/model_executor/models/fish_omni/fish_omni_model.py"
    " && sed -i 's/temperature, top_k, top_p, noise, k - 1)"
    "/temperature, top_k.clamp(max=30), top_p, noise, k - 1)/' $F"
    " && grep -q 'top_k.clamp(max=30)' $F"
)
voice_image = (
    modal.Image.from_registry("vllm/vllm-omni:v0.32.0-x86_64").run_commands(FIX).env(ENV)
)
ear_image = (
    modal.Image.debian_slim(python_version="3.12")
    .pip_install(
        "faster-whisper>=1.1",
        "nvidia-cublas-cu12",
        "nvidia-cudnn-cu12==9.*",
        "librosa",
        "soundfile",
        "numpy",
    )
    .env(
        ENV
        | {
            "LD_LIBRARY_PATH": "/usr/local/lib/python3.12/site-packages/nvidia/cublas/lib:"
            "/usr/local/lib/python3.12/site-packages/nvidia/cudnn/lib"
        }
    )
)

# Além de transcrever, compara a voz de cada fala com a do personagem.
scene_image = (
    modal.Image.debian_slim(python_version="3.12")
    .pip_install(
        "torch==2.5.1",
        "torchaudio==2.5.1",
        "speechbrain==1.0.2",
        "huggingface_hub<0.30",
        "faster-whisper>=1.1",
        "nvidia-cublas-cu12",
        "nvidia-cudnn-cu12==9.*",
        "librosa",
        "soundfile",
        "numpy<2.3",
        "requests",
    )
    .env(
        ENV
        | {
            "LD_LIBRARY_PATH": "/usr/local/lib/python3.12/site-packages/nvidia/cublas/lib:"
            "/usr/local/lib/python3.12/site-packages/nvidia/cudnn/lib"
        }
    )
)

# A descrição da voz em cada língua, e a faixa de altura (Hz) em que ela tem de cair.
VOICES: dict[str, dict[str, Any]] = {
    "rudeus": {
        "01_shonen_energetico": (
            "jovem brasileiro, voz clara e enérgica, herói de anime dublado",
            "energetic young American man, bright tenor voice, anime hero",
        ),
        "02_carismatico_malandro": (
            "jovem brasileiro, voz quente e descontraída, charmoso e convencido",
            "relaxed young American man, warm baritone voice, charming and cocky",
        ),
        "03_heroico_encorpado": (
            "homem brasileiro jovem, voz encorpada e firme, herói confiante",
            "young man, rich medium-low voice, steady confident hero",
        ),
        "04_impulsivo_oficina": (
            "jovem brasileiro, voz leve e um pouco rouca, inventor empolgado e impulsivo",
            "young American man, light slightly raspy voice, excitable inventor",
        ),
        "pitch": (85, 215),
    },
    "mine": {
        "01_ironica_elegante": (
            "jovem brasileira, voz clara e elegante, irônica e controlada",
            "young woman, clear elegant voice, dry irony, poised",
        ),
        "02_tsundere_anime": (
            "jovem brasileira, voz viva e afiada, heroína tsundere de anime dublado",
            "young American woman, bright sharp voice, tsundere anime heroine",
        ),
        "03_firme_madura": (
            "mulher brasileira jovem, voz grave e calma, humor seco",
            "young woman, low calm alto voice, deadpan wit",
        ),
        "04_suave_orgulhosa": (
            "jovem brasileira, voz suave e delicada, orgulhosa e teimosa",
            "young woman, soft delicate voice, proud and stubborn",
        ),
        "pitch": (160, 400),
    },
    "narrador": {
        "01_epico_grave": (
            "homem brasileiro, voz grave e profunda, narrador épico de cinema",
            "man, deep resonant voice, epic movie narrator",
        ),
        "02_contador_caloroso": (
            "senhor brasileiro, voz quente e rouca, contador de histórias à beira do fogo",
            "older man, warm husky voice, fireside storyteller",
        ),
        "03_sereno_firme": (
            "homem brasileiro adulto, voz serena e firme, narrador de documentário",
            "adult man, calm steady voice, documentary narrator",
        ),
        "04_narradora_misteriosa": (
            "mulher brasileira madura, voz aveludada e misteriosa, narradora de conto de fadas",
            "mature woman, velvety mysterious voice, fairy tale narrator",
        ),
        "pitch": (60, 170),
    },
}
TITLES = {
    "01_epico_grave": "Épico / Grave (trailer de cinema)",
    "02_contador_caloroso": "Contador de histórias (quente, mais velho)",
    "03_sereno_firme": "Sereno / Firme (documentário)",
    "04_narradora_misteriosa": "Narradora (aveludada, conto de fadas)",
}
# A direção de cada frase que não é a primeira.
CUES = {
    ("rudeus", "02_fornalha"): ("empolgado, maravilhado", "excited, amazed"),
    ("rudeus", "03_sincero"): ("admirado, sincero", "in awe, sincere"),
    ("rudeus", "04_acao"): ("gritando, com urgência", "shouting, urgent"),
    ("mine", "02_magia"): ("orgulhosa, satisfeita", "proud, satisfied"),
    ("mine", "03_tsundere"): ("disfarçando a preocupação, sem jeito", "hiding concern, flustered"),
    ("mine", "04_acao"): ("em pânico, gritando", "panicking, shouting"),
    ("narrador", "02_brilho"): ("misterioso", "mysterious"),
    ("narrador", "03_catastrofe"): ("sombrio, tenso", "dark, tense"),
    ("narrador", "04_portao"): ("com uma ponta de ironia", "with a hint of irony"),
}
SCENES = ["01_cidade", "02_brilho", "03_catastrofe", "04_portao"]


@app.function(image=hub_image, volumes=CACHE, timeout=3600, cpu=4)
def baixar() -> None:
    from huggingface_hub import snapshot_download

    t = time.monotonic()
    snapshot_download(MODEL, max_workers=16)
    snapshot_download("Systran/faster-whisper-large-v3")
    CACHE["/cache/huggingface"].commit()
    print(f"pesos prontos em {time.monotonic() - t:.0f}s")


@app.cls(
    image=voice_image,
    gpu=["H100", "H200"],
    cpu=8,
    memory=65536,
    volumes=CACHE,
    timeout=1800,
    startup_timeout=1500,
    # A escuta das primeiras frases acontece com a voz esperando: abrir de novo leva minutos.
    scaledown_window=240,
    max_containers=1,
)
class Voice:
    @modal.enter()
    def start(self) -> None:
        import subprocess
        import urllib.request

        import vllm_omni
        import yaml

        t = time.monotonic()
        conf = yaml.safe_load(
            (Path(vllm_omni.__file__).parent / "deploy/fish_omni.yaml").read_text()
        )
        first = conf["stages"][0]
        # Com o corte padrão em 30 a fala às vezes emudece no meio.
        first["hf_overrides"] = {"fish_omni_max_top_k": TOP_K}
        first["default_sampling_params"]["top_k"] = TOP_K
        # Poucos pedidos por vez: menos grafos para gravar, e o servidor abre antes.
        first["max_num_seqs"] = conf["stages"][1]["max_num_seqs"] = 16
        first["compilation_config"] = {
            "cudagraph_mode": "FULL_AND_PIECEWISE",
            "max_cudagraph_capture_size": 512,
            "cudagraph_capture_sizes": [1, 2, 4, 8, 16, 64, 128, 256, 512],
        }
        # O isolamento do Modal não tem o serviço MPS da NVIDIA.
        conf["platforms"]["cuda"]["cuda_mps"] = False
        Path("/tmp/drama3.yaml").write_text(yaml.safe_dump(conf))
        self.server = subprocess.Popen(
            ["vllm", "serve", MODEL, "--omni", "--port", "8091"]
            + ["--deploy-config", "/tmp/drama3.yaml"]
        )
        while True:
            if self.server.poll() is not None:
                raise RuntimeError("o servidor do Drama 3 caiu ao abrir")
            try:
                urllib.request.urlopen("http://localhost:8091/health", timeout=5)
                break
            except OSError:
                time.sleep(3)
        print(f"servidor pronto em {time.monotonic() - t:.0f}s", flush=True)

    @modal.exit()
    def stop(self) -> None:
        self.server.terminate()

    @modal.method()
    def speak(self, jobs: list[dict[str, Any]]) -> list[bytes | None]:
        """Cada pedido: text, seed e, para clonar, ref (wav) e ref_text."""
        import urllib.error
        import urllib.request
        from concurrent.futures import ThreadPoolExecutor

        def one(job: dict[str, Any]) -> bytes | None:
            body = {
                "model": MODEL,
                "input": job["text"],
                "response_format": "wav",
                "seed": job["seed"],
                # 21,5 quadros por segundo, com folga para uma leitura lenta.
                "max_new_tokens": min(120 + len(job["text"]) * 3, 2000),
                "extra_params": {"top_k": TOP_K, "top_p": 0.9 if job.get("ref") else 1.0},
            }
            if job.get("ref"):
                body["ref_audio"] = (
                    "data:audio/wav;base64," + base64.b64encode(job["ref"]).decode()
                )
                body["ref_text"] = job["ref_text"]
            request = urllib.request.Request(
                "http://localhost:8091/v1/audio/speech",
                json.dumps(body).encode(),
                {"content-type": "application/json"},
            )
            try:
                with urllib.request.urlopen(request, timeout=300) as r:
                    return r.read()
            except urllib.error.HTTPError as e:
                print(f"pedido recusado ({e.code}): {e.read().decode()[:300]}", flush=True)
                return None

        t = time.monotonic()
        with ThreadPoolExecutor(16) as pool:
            out = list(pool.map(one, jobs))
        print(f"{len(jobs)} tentativas em {time.monotonic() - t:.0f}s", flush=True)
        return out


@app.function(
    image=ear_image, gpu="L4", cpu=4, memory=8192, volumes=CACHE, timeout=1200, scaledown_window=60
)
def judge(takes: list[dict[str, Any]]) -> list[dict[str, Any] | None]:
    """Ouve cada tentativa: o que foi dito, a altura da voz, e o áudio já limpo."""
    import io
    from concurrent.futures import ThreadPoolExecutor

    import librosa
    import numpy as np
    import soundfile as sf
    from faster_whisper import WhisperModel

    model = WhisperModel(WHISPER, device="cuda", compute_type="float16")

    def clean(data: bytes) -> tuple[np.ndarray, int] | None:
        x, sr = sf.read(io.BytesIO(data), dtype="float32")
        if x.ndim > 1:
            x = x.mean(axis=1)
        hop = sr // 100
        if len(x) < hop * 30:
            return None
        level = np.sqrt(np.mean(x[: len(x) // hop * hop].reshape(-1, hop) ** 2, axis=1))
        if level.max() < 1e-3:
            return None
        heard = np.flatnonzero(level > level.max() * 0.02)
        x = x[max(heard[0] - 3, 0) * hop : (heard[-1] + 12) * hop].copy()
        x *= 0.12 / np.sqrt(np.mean(level[level > level.max() * 0.1] ** 2))
        over = np.abs(x) > 0.6
        x[over] = np.sign(x[over]) * (0.6 + 0.35 * np.tanh((np.abs(x[over]) - 0.6) / 0.35))
        return x, sr

    def pitch(sound: tuple[np.ndarray, int] | None) -> float:
        if sound is None:
            return 0.0
        y = librosa.resample(sound[0], orig_sr=sound[1], target_sr=16000)
        f0, voiced, _ = librosa.pyin(y, fmin=55, fmax=500, sr=16000)
        return float(np.nanmedian(f0[voiced])) if voiced.any() else 0.0

    sounds = [clean(t["wav"]) if t["wav"] else None for t in takes]
    with ThreadPoolExecutor(4) as pool:
        pitches = list(pool.map(pitch, sounds))
    out: list[dict[str, Any] | None] = []
    for take, sound, hz in zip(takes, sounds, pitches, strict=True):
        if sound is None:
            out.append(None)
            continue
        x, sr = sound
        y = librosa.resample(x, orig_sr=sr, target_sr=16000)
        parts, _ = model.transcribe(
            y, language=take["lang"], beam_size=5, condition_on_previous_text=False
        )
        parts = list(parts)
        buf = io.BytesIO()
        sf.write(buf, x, sr, format="WAV", subtype="PCM_16")
        out.append(
            {
                "heard": " ".join(p.text.strip() for p in parts),
                "sure": float(np.mean([p.avg_logprob for p in parts])) if parts else -9.0,
                "hz": round(hz),
                "seconds": round(len(x) / sr, 2),
                "wav": buf.getvalue(),
            }
        )
    return out


def bare(text: str) -> list[str]:
    return re.sub(r"[^\w\s]", " ", text.lower()).split()


def errors(said: str, heard: str) -> float:
    """Palavras erradas sobre o total."""
    a, b = bare(said), bare(heard)
    row = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        last, row[0] = row[0], i
        for j, y in enumerate(b, 1):
            last, row[j] = row[j], min(row[j] + 1, row[j - 1] + 1, last + (x != y))
    return row[-1] / len(a)


def pick(line: dict[str, Any], takes: list[dict[str, Any] | None]) -> dict[str, Any] | None:
    """A tentativa mais fiel ao texto. Timbre fora da faixa só ganha se não houver outra."""

    def cost(t: dict[str, Any]) -> float:
        low, high = line["pitch"]
        off = 0.0 if low <= t["hz"] <= high else 1.0
        # Frase arrastada ou engolida: de 7 a 24 letras por segundo é fala normal.
        pace = len(line["text"]) / t["seconds"]
        return t["wer"] + off + (0.0 if 7 <= pace <= 24 else 0.5) - 0.2 * t["sure"]

    alive = [t for t in takes if t]
    for t in alive:
        t["wer"] = round(errors(line["text"], t["heard"]), 3)
    return min(alive, key=cost, default=None)


def spec(lang: str) -> dict[str, Any]:
    """As frases do teste do Qwen e a abertura do jogo."""
    sys.path.insert(0, str(Path(__file__).parent))
    from dublagem_audicao import AUDITION_SPECS

    cast = json.loads(json.dumps(AUDITION_SPECS[lang]["characters"]))
    table = Path(f"assets/idiomas/{lang}.ron").read_text()
    tale = re.findall(r'"abertura\.\d": "((?:[^"\\]|\\.)*)"', table)
    cast["narrador"] = {
        "lines": [
            {"id": i, "label": f"Abertura {n}", "text": t}
            for n, (i, t) in enumerate(zip(SCENES, tale, strict=True), 1)
        ],
        "styles": [{"id": s, "title": t} for s, t in TITLES.items()],
    }
    return cast


@app.local_entrypoint()
def main(lang: str = "both", tentativas: int = 6, so: str = "") -> None:
    out = Path("prototipos/dublagem/drama3")
    began = time.monotonic()
    first: list[dict[str, Any]] = []
    rest: list[dict[str, Any]] = []
    for code in ("pt", "en") if lang == "both" else (lang,):
        n = ("pt", "en").index(code)
        for who, cast in spec(code).items():
            if so and who != so:
                continue
            for style in cast["styles"]:
                for k, line in enumerate(cast["lines"]):
                    pitch = VOICES[who]["pitch"]
                    if "narradora" in style["id"]:
                        pitch = (140, 300)
                    # Gritando a voz sobe.
                    if line["id"] == "04_acao":
                        pitch = (pitch[0], pitch[1] * 1.5)
                    cue = VOICES[who][style["id"]][n] if k == 0 else CUES[who, line["id"]][n]
                    (rest if k else first).append(
                        {
                            "lang": code,
                            "who": who,
                            "style": style["id"],
                            "line": line["id"],
                            "text": line["text"],
                            "cue": cue,
                            "pitch": pitch,
                        }
                    )

    voice = Voice()
    anchors: dict[tuple[str, str, str], dict[str, Any]] = {}
    clips: list[dict[str, Any]] = []

    def round_of(lines: list[dict[str, Any]], count: int, base: int) -> None:
        jobs = []
        for i, line in enumerate(lines):
            ref = anchors.get((line["lang"], line["who"], line["style"]))
            for s in range(count):
                job = {"text": f"[{line['cue']}] {line['text']}", "seed": base + i * 100 + s}
                if ref:
                    job |= {"ref": ref["wav"], "ref_text": ref["text"]}
                jobs.append(job)
        sounds = voice.speak.remote(jobs)
        takes = [
            {"wav": w, "lang": lines[i // count]["lang"]} for i, w in enumerate(sounds)
        ]
        # Quatro escutas ao mesmo tempo.
        share = -(-len(takes) // 4)
        parts = [takes[i : i + share] for i in range(0, len(takes), share)]
        heard = [t for part in judge.map(parts) for t in part]
        for i, line in enumerate(lines):
            best = pick(line, heard[i * count : (i + 1) * count])
            tag = f"{line['lang']}/{line['who']}/{line['style']}/{line['line']}"
            if best is None:
                print(f"SEM VOZ {tag}")
                continue
            path = out / f"{tag}.wav"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(best["wav"])
            if base == 1000:
                anchors[line["lang"], line["who"], line["style"]] = {
                    "wav": best["wav"],
                    "text": line["text"],
                }
            info = {k: best[k] for k in ("wer", "hz", "seconds", "heard")}
            clips.append(line | info | {"path": str(path)})
            print(f"{tag}: erro {best['wer']:.0%}, {best['hz']} Hz, {best['seconds']} s")

    round_of(first, tentativas + 2, 1000)
    # Quem ficou sem a primeira frase não tem de onde clonar.
    rest = [l for l in rest if (l["lang"], l["who"], l["style"]) in anchors]
    round_of(rest, tentativas, 50000)

    manifest = out / "manifesto.json"
    old = json.loads(manifest.read_text()) if manifest.exists() else []
    fresh = {c["path"] for c in clips}
    clips = [c for c in old if c["path"] not in fresh] + clips
    manifest.write_text(json.dumps(clips, indent=1, ensure_ascii=False) + "\n")
    page(clips)
    print(f"{len(fresh)} áudios em {time.monotonic() - began:.0f}s")


def page(clips: list[dict[str, Any]]) -> None:
    """Cada frase com o Drama 3 e, quando houver, o Qwen ao lado."""
    root = Path("prototipos/dublagem")
    made = {(c["lang"], c["who"], c["style"], c["line"]): c for c in clips}
    names = {"rudeus": "Rudeus", "mine": "Mine", "narrador": "Narrador"}
    body = []
    for code, title in (("pt", "Português"), ("en", "Inglês")):
        for who, cast in spec(code).items():
            cards = []
            for style in cast["styles"]:
                rows = []
                for line in cast["lines"]:
                    clip = made.get((code, who, style["id"], line["id"]))
                    if not clip:
                        continue
                    tail = f"{code}/{who}/{style['id']}/{line['id']}.wav"
                    qwen = (
                        f'<label>Qwen<audio controls preload="none" src="{tail}"></audio></label>'
                        if (root / tail).exists()
                        else ""
                    )
                    rows.append(
                        f"<li><p>{html.escape(line['text'])}</p><label>Drama 3"
                        f'<audio controls preload="none" src="drama3/{tail}"></audio></label>'
                        f"{qwen}</li>"
                    )
                if rows:
                    cue = VOICES[who][style["id"]][code == "en"]
                    cards.append(
                        f"<article><h3>{html.escape(style['title'])}</h3>"
                        f"<small>{html.escape(cue)}</small><ol>{''.join(rows)}</ol></article>"
                    )
            if cards:
                body.append(
                    f'<section id="{code}-{who}"><h2>{names[who]} <span>{title}</span></h2>'
                    f'<div class="grid">{"".join(cards)}</div></section>'
                )
    links = "".join(
        f'<a href="#{c}-{w}">{names[w]} {c}</a>' for c in ("pt", "en") for w in names
    )
    (root / "comparar.html").write_text(
        f"""<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Vozes: Drama 3 e Qwen</title>
<style>
body {{ font: 15px/1.45 system-ui, sans-serif; background: #14161a; color: #eceff4;
  margin: 0; padding: 24px 16px; }}
nav {{ position: sticky; top: 0; background: #14161a; padding: 10px 0; display: flex;
  flex-wrap: wrap; gap: 8px; }}
nav a {{ color: #ffd166; text-decoration: none; border: 1px solid #333b49; border-radius: 8px;
  padding: 5px 11px; }}
h2 span, small {{ color: #9aa4b2; font-weight: 400; }}
section {{ scroll-margin-top: 60px; }}
.grid {{ display: grid; gap: 16px;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 360px), 1fr)); }}
article {{ background: #1c2028; border: 1px solid #2b313d; border-radius: 12px; padding: 16px; }}
h3 {{ margin: 0; color: #ffd166; font-size: 16px; }}
ol {{ list-style: none; margin: 0; padding: 0; }}
li {{ border-top: 1px solid #2b313d; margin-top: 12px; padding-top: 4px; }}
li p {{ margin: 8px 0; }}
label {{ display: grid; grid-template-columns: 62px 1fr; align-items: center; color: #b8c2d0;
  font-size: 13px; margin-bottom: 6px; }}
audio {{ width: 100%; height: 34px; }}
</style></head><body>
<h1>Vozes: Drama 3 e Qwen</h1><nav>{links}</nav>
{"".join(body)}
<script>
document.addEventListener("play", e => document.querySelectorAll("audio")
  .forEach(a => a !== e.target && a.pause()), true);
</script>
</body></html>
"""
    )


# ---------- segunda rodada: conversas inteiras ----------
CHOSEN = {
    "rudeus": "en/rudeus/02_carismatico_malandro/01_chegada",
    "mine": "en/mine/03_firme_madura/01_chegada",
    "narrador": "en/narrador/04_narradora_misteriosa/01_cidade",
}
# Fala calma e comum, para a voz em português nascer sem emoção nenhuma por cima.
PLAIN = {
    "rudeus": (
        "Então, a gente dorme aqui hoje e amanhã continua subindo. Eu fico com a primeira guarda, "
        "não se preocupa. Ah, e guardei um pedaço de pão pra você."
    ),
    "mine": (
        "Eu li sobre esse lugar uma vez. Diziam que a montanha inteira era oca por dentro. Não sei "
        "se acredito, mas também não quero ser a primeira a descobrir."
    ),
    "narrador": (
        "Esta é uma história antiga, e quase ninguém se lembra de como ela começa. Dizem que foi "
        "numa noite sem vento, quando as ruas da cidade ainda tinham luz."
    ),
}
NATIVE = "[falando português do Brasil com naturalidade, como nativa] "
# A direção leve: a situação de quem fala, e só nas falas que precisam. O número é o da fala.
NOTES: dict[str, dict[int, tuple[str, str]]] = {
    "chegada": {
        0: (
            "falando por cima do ombro enquanto anda, tranquilo",
            "talking over his shoulder as he walks, relaxed",
        ),
        3: ("seca, sem olhar para ele", "dry, not even looking at him"),
    },
    "subiu": {
        0: ("baixinho, sem acreditar no que viu", "quietly, not quite believing it"),
        3: ("sem graça com o elogio, mudando de assunto", "caught off guard, changing the subject"),
    },
    "quatro": {
        0: ("aliviada, falando mais para si mesma", "relieved, mostly to herself"),
        2: ("baixo, com meio sorriso", "low, with half a smile"),
    },
    "machucou": {
        0: ("rápido, preocupada sem querer", "quick, worried in spite of herself"),
        2: ("voltando atrás, já indo embora", "taking it back, already walking off"),
    },
    "lenda": {
        0: ("falando alto por cima do motor, encantado", "calling over the engine, delighted"),
        1: ("respondendo alto do banco do carona", "calling back from the passenger seat"),
        3: ("respondendo alto do banco do carona", "calling back from the passenger seat"),
    },
    "moldes": {
        0: ("em voz baixa, olhando em volta", "keeping his voice down, looking around"),
        3: ("ligando os pontos enquanto fala", "working it out as she speaks"),
        4: ("calmo, com certeza", "calm, sure of it"),
    },
    "abertura": {
        0: ("contando a história para uma pessoa só, sem pressa", "telling one person, unhurried"),
    },
}
SCENE_NAMES = {
    "chegada": "A chegada",
    "subiu": "A escada volta para o lugar",
    "quatro": "Os quatro elementos",
    "machucou": "Machucou?",
    "lenda": "A Caldeira existe (fuga)",
    "moldes": "Os quatro moldes",
    "abertura": "Abertura do jogo",
}


@app.function(
    image=scene_image, gpu="L4", cpu=4, memory=12288, volumes=CACHE, timeout=1200, scaledown_window=90
)
def listen(takes: list[dict[str, Any]], refs: dict[str, bytes]) -> list[dict[str, Any] | None]:
    """Ouve conversas. Cada uma traz `lines`: quem fala e o texto. Devolve a hora de cada fala,
    se a voz é a certa e quanto o tom salta de uma palavra para outra."""
    import difflib
    import io

    import librosa
    import numpy as np
    import soundfile as sf
    import torch
    from faster_whisper import WhisperModel
    from speechbrain.inference.speaker import EncoderClassifier

    model = WhisperModel(WHISPER, device="cuda", compute_type="float16")
    who_is = EncoderClassifier.from_hparams("speechbrain/spkrec-ecapa-voxceleb", savedir="/tmp/ecapa")

    def load(data: bytes) -> tuple[np.ndarray, int]:
        x, sr = sf.read(io.BytesIO(data), dtype="float32")
        return (x.mean(axis=1) if x.ndim > 1 else x), sr

    def face(y: np.ndarray) -> np.ndarray:
        e = who_is.encode_batch(torch.from_numpy(y.copy())[None]).squeeze().numpy()
        return e / np.linalg.norm(e)

    known = {
        k: face(librosa.resample(load(v)[0], orig_sr=load(v)[1], target_sr=16000))
        for k, v in refs.items()
    }
    out: list[dict[str, Any] | None] = []
    for take in takes:
        if not take["wav"]:
            out.append(None)
            continue
        x, sr = load(take["wav"])
        hop = sr // 100
        level = np.sqrt(np.mean(x[: len(x) // hop * hop].reshape(-1, hop) ** 2, axis=1))
        if len(level) < 50 or level.max() < 1e-3:
            out.append(None)
            continue
        heard = np.flatnonzero(level > level.max() * 0.02)
        x = x[max(heard[0] - 3, 0) * hop : (heard[-1] + 15) * hop].copy()
        x *= 0.12 / np.sqrt(np.mean(level[level > level.max() * 0.1] ** 2))
        over = np.abs(x) > 0.6
        x[over] = np.sign(x[over]) * (0.6 + 0.35 * np.tanh((np.abs(x[over]) - 0.6) / 0.35))
        y = librosa.resample(x, orig_sr=sr, target_sr=16000)
        parts, _ = model.transcribe(
            y,
            language=take["lang"],
            beam_size=5,
            condition_on_previous_text=False,
            word_timestamps=True,
        )
        parts = list(parts)
        said = [(b, float(w.start), float(w.end), float(w.probability)) for p in parts for w in p.words for b in bare(w.word)]
        want = [(b, i) for i, l in enumerate(take["lines"]) for b in bare(l["text"])]
        pairs = difflib.SequenceMatcher(
            None, [w[0] for w in want], [w[0] for w in said], autojunk=False
        ).get_matching_blocks()
        spans: dict[int, list[float]] = {}
        for a, b, n in pairs:
            for k in range(n):
                s = spans.setdefault(want[a + k][1], [said[b + k][1], said[b + k][2]])
                s[1] = said[b + k][2]
        f0, voiced, _ = librosa.pyin(y, fmin=60, fmax=600, sr=16000)
        tone = np.where(voiced, 12 * np.log2(np.maximum(f0, 1) / 100), np.nan)
        clock = librosa.times_like(tone, sr=16000)
        lines, jumps = [], []
        for i, line in enumerate(take["lines"]):
            a, b = spans.get(i, [0.0, 0.0])
            piece = y[int(a * 16000) : int(b * 16000)]
            near = {}
            if len(piece) > 6400:
                e = face(piece)
                near = {k: round(float(e @ v), 3) for k, v in known.items()}
            mine = near.get(line["who"], 0.0)
            other = max((v for k, v in near.items() if k in take["cast"] and k != line["who"]), default=-1.0)
            lines.append({"at": [round(a, 2), round(b, 2)], "like": mine, "swap": bool(near) and other > mine})
            # O tom médio de cada palavra contra o da fala inteira.
            whole = tone[(clock >= a) & (clock <= b)]
            if np.isfinite(whole).sum() > 5:
                base = np.nanmedian(whole)
                for _, s, t, _ in (w for w in said if a <= w[1] < b):
                    word = tone[(clock >= s) & (clock <= t)]
                    if np.isfinite(word).sum() > 3:
                        jumps.append(abs(float(np.nanmedian(word) - base)))
        buf = io.BytesIO()
        sf.write(buf, x, sr, format="WAV", subtype="PCM_16")
        out.append(
            {
                "heard": " ".join(p.text.strip() for p in parts),
                "sure": round(float(np.mean([w[3] for w in said])), 3) if said else 0.0,
                "jump": round(float(np.percentile(jumps, 90)), 2) if jumps else 9.0,
                "seconds": round(len(x) / sr, 2),
                "lines": lines,
                "wav": buf.getvalue(),
            }
        )
    return out


def talk(lang: str, scene: str) -> list[dict[str, str]]:
    """Uma conversa do jogo, com quem fala. A abertura é toda do narrador."""
    table = Path(f"assets/idiomas/{lang}.ron").read_text()
    if scene == "abertura":
        tale = re.findall(r'"abertura\.\d": "((?:[^"\\]|\\.)*)"', table)
        return [{"who": "narrador", "text": t} for t in tale]
    body = re.search(rf'"{scene}": \[\n(.*?)\n\s*\],', table, re.S)
    out = []
    for line in re.findall(r'"((?:[^"\\]|\\.)*)"', body.group(1)):
        head, text = line.split(": ", 1)
        # Tudo em maiúsculas vira grito e ênfase em cada palavra.
        if text.isupper():
            text = ". ".join(p.capitalize() for p in text.split(". "))
        out.append({"who": "rudeus" if head[0] == "R" else "mine", "text": text})
    return out


def rank(takes: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """Da melhor para a pior: diz o texto, na voz certa, e lê como a maioria das tentativas,
    sem palavra saltando do nada."""
    import statistics as st

    def z(key: str, t: dict[str, Any]) -> float:
        all_ = [x[key] for x in takes]
        return (t[key] - st.median(all_)) / (st.pstdev(all_) or 1.0)

    def cost(t: dict[str, Any]) -> float:
        swaps = sum(l["swap"] for l in t["lines"])
        like = sum(l["like"] for l in t["lines"]) / len(t["lines"])
        return (
            6 * t["wer"] + 2 * swaps - 2 * like - 2 * t["sure"]
            + 0.25 * abs(z("seconds", t)) + 0.3 * z("jump", t)
        )

    return sorted(takes, key=cost)


@app.local_entrypoint()
def cenas(tentativas: int = 10, ensaio: bool = False) -> None:
    root = Path("prototipos/dublagem")
    out = root / "cenas"
    began = time.monotonic()
    table = {
        (c["lang"], c["who"], c["style"], c["line"]): c["text"]
        for c in json.loads((root / "drama3/manifesto.json").read_text())
    }
    refs = {"en": {}, "pt": {}}
    for who, name in CHOSEN.items():
        wav = (root / f"drama3/{name}.wav").read_bytes()
        refs["en"][who] = {"wav": wav, "text": table[tuple(name.split("/"))]}
    voices = {k: v["wav"] for k, v in refs["en"].items()}

    def hear(takes: list[dict[str, Any]]) -> list[dict[str, Any] | None]:
        share = -(-len(takes) // 5)
        parts = [takes[i : i + share] for i in range(0, len(takes), share)]
        heard = [t for p in listen.map(parts, kwargs={"refs": voices}) for t in p]
        for take, t in zip(takes, heard, strict=True):
            if t:
                t["wer"] = round(errors(" ".join(l["text"] for l in take["lines"]), t["heard"]), 3)
        return heard

    if ensaio:
        # Só a escuta, com áudio que já existe, para não acender a H100 à toa.
        takes = [
            {"wav": v["wav"], "lang": "en", "cast": [k], "lines": [{"who": k, "text": v["text"]}]}
            for k, v in refs["en"].items()
        ]
        for t in hear(takes):
            print({k: v for k, v in t.items() if k != "wav"})
        return

    voice = Voice()
    shown: list[dict[str, Any]] = []

    def save(name: str, t: dict[str, Any], **info: Any) -> None:
        path = out / f"{name}.wav"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(t["wav"])
        note = {k: v for k, v in t.items() if k != "wav"}
        shown.append(info | note | {"path": f"cenas/{name}.wav"})
        like = min(l["like"] for l in t["lines"])
        swaps = sum(l["swap"] for l in t["lines"])
        print(
            f"{name}: erro {t['wer']:.0%}, certeza {t['sure']}, salto {t['jump']}, "
            f"voz {like}, trocas {swaps}, {t['seconds']} s"
        )

    # 1. A voz em português, clonada da inglesa.
    jobs, takes = [], []
    for w, (who, text) in enumerate(PLAIN.items()):
        for s in range(24):
            ref = refs["en"][who]
            cue = NATIVE if s % 2 else ""
            jobs.append(
                {"text": cue + text, "seed": 7000 + w * 100 + s, "ref": ref["wav"], "ref_text": ref["text"]}
            )
            takes.append({"lang": "pt", "cast": [who], "lines": [{"who": who, "text": text}]})
    for take, wav in zip(takes, voice.speak.remote(jobs), strict=True):
        take["wav"] = wav
    heard = hear(takes)
    for w, (who, text) in enumerate(PLAIN.items()):
        best = rank([t for t in heard[w * 24 : w * 24 + 24] if t])
        for n, t in enumerate(best[:3], 1):
            save(f"pt/voz-{who}-{n}", t, kind="voz", lang="pt", who=who, n=n, text=text)
        refs["pt"][who] = {"wav": best[0]["wav"], "text": text}

    # 2. As conversas, sem direção e com direção leve.
    pairs = {
        lang: {
            "wav": join([refs[lang][w]["wav"] for w in ("rudeus", "mine")]),
            "text": f"<|speaker:0|> {refs[lang]['rudeus']['text']} "
            f"<|speaker:1|> {refs[lang]['mine']['text']}",
        }
        for lang in refs
    }
    plan, jobs, takes = [], [], []
    for l, lang in enumerate(("pt", "en")):
        for k, scene in enumerate(SCENE_NAMES):
            lines = talk(lang, scene)
            for m, mode in enumerate(("sem", "leve")):
                turns = []
                for i, line in enumerate(lines):
                    note = NOTES[scene].get(i) if mode == "leve" else None
                    cue = f"[{note[l]}] " if note else ""
                    tag = "" if scene == "abertura" else f"<|speaker:{int(line['who'] == 'mine')}|> "
                    turns.append(tag + cue + line["text"])
                ref = refs[lang]["narrador"] if scene == "abertura" else pairs[lang]
                plan.append((lang, scene, mode))
                for s in range(tentativas):
                    seed = 90000 + l * 10000 + k * 1000 + m * 100 + s
                    jobs.append(
                        {"text": " ".join(turns), "seed": seed, "ref": ref["wav"], "ref_text": ref["text"]}
                    )
                    cast = sorted({x["who"] for x in lines})
                    takes.append({"lang": lang, "cast": cast, "lines": lines})
    for take, wav in zip(takes, voice.speak.remote(jobs), strict=True):
        take["wav"] = wav
    heard = hear(takes)
    for p, (lang, scene, mode) in enumerate(plan):
        best = rank([t for t in heard[p * tentativas : (p + 1) * tentativas] if t])
        if not best:
            print(f"SEM VOZ {lang}/{scene}/{mode}")
            continue
        save(f"{lang}/{scene}-{mode}", best[0], kind="cena", lang=lang, scene=scene, mode=mode)
    (out / "manifesto.json").write_text(json.dumps(shown, indent=1, ensure_ascii=False) + "\n")
    print(f"{len(shown)} áudios em {time.monotonic() - began:.0f}s")


def join(wavs: list[bytes]) -> bytes:
    """Emenda gravações com meio segundo de silêncio entre elas."""
    import io
    import wave

    out = io.BytesIO()
    with wave.open(out, "wb") as w:
        for i, data in enumerate(wavs):
            with wave.open(io.BytesIO(data)) as r:
                if i == 0:
                    w.setparams(r.getparams())
                else:
                    w.writeframes(bytes(r.getframerate() // 2 * r.getsampwidth()))
                w.writeframes(r.readframes(r.getnframes()))
    return out.getvalue()
