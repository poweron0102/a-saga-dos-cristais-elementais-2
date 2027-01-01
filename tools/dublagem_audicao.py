"""Audicao de vozes no Modal (GPU L4) usando Qwen3-TTS VoiceDesign + Base (Voice Clone).

Cria estilos de voz do zero com `Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign` e depois fixa cada
voz com `Qwen/Qwen3-TTS-12Hz-1.7B-Base` (`create_voice_clone_prompt`) para gerar varias
falas reais do Rudeus e da Mine mantendo o mesmo timbre em todas as frases do estilo.

Suporta portugues (pt) e ingles (en), usando as falas reais de `assets/idiomas/pt.ron`
e `assets/idiomas/en.ron`.

Uso:
    uv run --with "modal>=1.1" modal run tools/dublagem_audicao.py --lang pt
    uv run --with "modal>=1.1" modal run tools/dublagem_audicao.py --lang en
"""

# Sem `from __future__ import annotations`: Modal inspeciona assinaturas em runtime.

import io
import json
import time
from pathlib import Path
from typing import Any

import modal

APP_NAME = "cristais-tts-audicao"
CACHE_VOLUME_NAME = "cristais-tts-cache"

VOICE_DESIGN_MODEL = "Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign"
BASE_CLONE_MODEL = "Qwen/Qwen3-TTS-12Hz-1.7B-Base"

tts_image = (
    modal.Image.debian_slim(python_version="3.12")
    .apt_install("sox", "libsox-fmt-all", "ffmpeg")
    .pip_install(
        "torch",
        "torchaudio",
        "qwen-tts",
        "soundfile",
        "hf_transfer",
    )
    .env(
        {
            "HF_HUB_ENABLE_HF_TRANSFER": "1",
            "HF_HOME": "/cache/huggingface",
            "PYTHONUNBUFFERED": "1",
        }
    )
)

app = modal.App(APP_NAME)
cache_volume = modal.Volume.from_name(CACHE_VOLUME_NAME, version=2, create_if_missing=True)

AUDITION_SPECS: dict[str, dict[str, Any]] = {
    "pt": {
        "language_name": "Portuguese",
        "title": "Português (PT-BR)",
        "characters": {
            "rudeus": {
                "lines": [
                    {
                        "id": "01_chegada",
                        "label": "Confiante / Abertura (referência VoiceDesign)",
                        "text": (
                            "Dois dias de subida e nem um arranhão. "
                            "Eu esperava mais dessa montanha. "
                            "Só pra deixar claro: eu vou na frente."
                        ),
                    },
                    {
                        "id": "02_fornalha",
                        "label": "Empolgado / Máquinas",
                        "text": (
                            "Espera! Isso aqui é uma Fornalha das antigas! "
                            "As minhas morreram com o Veio, mas essa tem brasa própria. "
                            "Conserto é carinho, com martelo!"
                        ),
                    },
                    {
                        "id": "03_sincero",
                        "label": "Admirado / Sincero",
                        "text": (
                            "Ela voltou para o lugar! Isso foi lindo! "
                            "Você é assustadora... era elogio, viu?"
                        ),
                    },
                    {
                        "id": "04_acao",
                        "label": "Ação / Fuga",
                        "text": (
                            "Mine! Segura o volante! Só enquanto eu martelo! "
                            "É a Caldeira, ela existe!"
                        ),
                    },
                ],
                "styles": [
                    {
                        "id": "01_shonen_energetico",
                        "title": "Energético / Aventura (estilo anime dublado BR)",
                        "seed": 101,
                        "instruct": (
                            "Young Brazilian man in his early twenties speaking natural Brazilian "
                            "Portuguese. Bright, energetic, youthful tenor voice with confident "
                            "bravado and playful enthusiasm, crisp diction, dynamic expressive "
                            "pitch, like a lively Brazilian anime protagonist."
                        ),
                    },
                    {
                        "id": "02_carismatico_malandro",
                        "title": "Carismático / Descontraído (quente e brincalhão)",
                        "seed": 202,
                        "instruct": (
                            "Young Brazilian man in his mid-twenties speaking natural Brazilian "
                            "Portuguese. Warm, relaxed medium baritone voice with a charming, "
                            "slightly cocky grin in his tone, friendly natural conversational "
                            "delivery, effortless charisma."
                        ),
                    },
                    {
                        "id": "03_heroico_encorpado",
                        "title": "Heróico / Firme (voz mais encorpada e protetora)",
                        "seed": 303,
                        "instruct": (
                            "Young adult Brazilian man in his mid-twenties speaking natural "
                            "Brazilian Portuguese. Rich, resonant medium-low voice, bold and steady "
                            "with grounded warmth and strong vocal projection, sounding like a "
                            "dependable, confident vanguard hero."
                        ),
                    },
                    {
                        "id": "04_impulsivo_oficina",
                        "title": "Empolgado / Impulsivo (expressivo e meio rasgado)",
                        "seed": 404,
                        "instruct": (
                            "Young Brazilian man in his early twenties speaking natural Brazilian "
                            "Portuguese. Lively, slightly raspy light voice with fast, animated "
                            "rhythm and genuine excitement, quirky and impulsive tinkerer energy "
                            "with big expressive inflections."
                        ),
                    },
                ],
            },
            "mine": {
                "lines": [
                    {
                        "id": "01_chegada",
                        "label": "Irônica / Abertura (referência VoiceDesign)",
                        "text": (
                            "Eu esperava menos conversa. "
                            "Ótimo, vai na frente mesmo... assim você acha as armadilhas "
                            "primeiro, artífice."
                        ),
                    },
                    {
                        "id": "02_magia",
                        "label": "Orgulhosa / Magia",
                        "text": (
                            "Dardo de Fogo. Água, terra, ar e fogo... "
                            "agora eu tenho os quatro elementos de novo. Agora eu misturo."
                        ),
                    },
                    {
                        "id": "03_tsundere",
                        "label": "Tsundere / Disfarçando preocupação",
                        "text": (
                            "Machucou? Por nada, você ia atrasar a gente. "
                            "Foi um susto... não se acostuma, artífice."
                        ),
                    },
                    {
                        "id": "04_acao",
                        "label": "Ação / Pânico cômico na fuga",
                        "text": (
                            "Como assim, existe?! Isso explica muita coisa! "
                            "Rudeus, parede! Rudeus, PAREDE!"
                        ),
                    },
                ],
                "styles": [
                    {
                        "id": "01_ironica_elegante",
                        "title": "Irônica / Elegante (seca, inteligente e controlada)",
                        "seed": 505,
                        "instruct": (
                            "Young Brazilian woman in her early twenties speaking natural Brazilian "
                            "Portuguese. Clear, cool mezzo-soprano voice, composed and articulate "
                            "with sharp dry irony and proud scholar confidence, subtle warmth "
                            "hidden beneath her poise."
                        ),
                    },
                    {
                        "id": "02_tsundere_anime",
                        "title": "Tsundere Expressiva (viva, espirituosa, estilo dublagem BR)",
                        "seed": 606,
                        "instruct": (
                            "Young Brazilian woman in her early twenties speaking natural Brazilian "
                            "Portuguese. Bright, agile youthful voice with crisp attitude and "
                            "lively sarcastic punch, expressive and spirited like a sharp-tongued "
                            "Brazilian anime heroine."
                        ),
                    },
                    {
                        "id": "03_firme_madura",
                        "title": "Firme / Grave (segura, ácida e serena)",
                        "seed": 707,
                        "instruct": (
                            "Young adult Brazilian woman in her mid-twenties speaking natural "
                            "Brazilian Portuguese. Smooth, slightly low alto voice with calm "
                            "authority, deadpan wit, and poised elegance, measured conversational "
                            "pacing with subtle edge."
                        ),
                    },
                    {
                        "id": "04_suave_orgulhosa",
                        "title": "Suave / Orgulhosa (timbre leve com casca dura)",
                        "seed": 808,
                        "instruct": (
                            "Young Brazilian woman in her early twenties speaking natural Brazilian "
                            "Portuguese. Soft, crystalline high-medium voice with a proud, slightly "
                            "haughty edge, delicate yet stubborn tone that sounds charmingly "
                            "flustered when defensive."
                        ),
                    },
                ],
            },
        },
    },
    "en": {
        "language_name": "English",
        "title": "English (EN)",
        "characters": {
            "rudeus": {
                "lines": [
                    {
                        "id": "01_chegada",
                        "label": "Confident / Opening (VoiceDesign reference)",
                        "text": (
                            "Two days of climbing and not a scratch. "
                            "I expected more from this mountain. "
                            "Just so we're clear: I'm going first."
                        ),
                    },
                    {
                        "id": "02_fornalha",
                        "label": "Excited / Machines",
                        "text": (
                            "Hold on! This is one of the old Furnaces! "
                            "My machines died with the Vein, but this one has her own embers. "
                            "Fixing is petting, with a hammer!"
                        ),
                    },
                    {
                        "id": "03_sincero",
                        "label": "Amazed / Sincere",
                        "text": (
                            "It went back into place! That was beautiful! "
                            "You're terrifying... that was a compliment, you know."
                        ),
                    },
                    {
                        "id": "04_acao",
                        "label": "Action / Chase",
                        "text": (
                            "Mine, take the wheel! Just while I hammer! "
                            "It's the Boiler, she's real!"
                        ),
                    },
                ],
                "styles": [
                    {
                        "id": "01_shonen_energetico",
                        "title": "Energetic / Adventure (anime dub style)",
                        "seed": 1101,
                        "instruct": (
                            "Young American man in his early twenties speaking natural English. "
                            "Bright, energetic, youthful tenor voice with confident bravado and "
                            "playful enthusiasm, crisp diction, dynamic expressive pitch, like a "
                            "lively action-RPG or anime protagonist."
                        ),
                    },
                    {
                        "id": "02_carismatico_malandro",
                        "title": "Charismatic / Relaxed (warm and playful)",
                        "seed": 1202,
                        "instruct": (
                            "Young American man in his mid-twenties speaking natural English. "
                            "Warm, relaxed medium baritone voice with a charming, slightly cocky "
                            "grin in his tone, friendly natural conversational delivery, "
                            "effortless charisma."
                        ),
                    },
                    {
                        "id": "03_heroico_encorpado",
                        "title": "Heroic / Steady (richer, protective voice)",
                        "seed": 1303,
                        "instruct": (
                            "Young adult man in his mid-twenties speaking clear natural English. "
                            "Rich, resonant medium-low voice, bold and steady with grounded warmth "
                            "and strong vocal projection, sounding like a dependable, confident "
                            "vanguard artificer."
                        ),
                    },
                    {
                        "id": "04_impulsivo_oficina",
                        "title": "Excitable / Impulsive (raspy, animated tinkerer)",
                        "seed": 1404,
                        "instruct": (
                            "Young American man in his early twenties speaking natural English. "
                            "Lively, slightly raspy light voice with fast, animated rhythm and "
                            "genuine excitement, quirky impulsive inventor energy with big "
                            "expressive inflections."
                        ),
                    },
                ],
            },
            "mine": {
                "lines": [
                    {
                        "id": "01_chegada",
                        "label": "Ironic / Opening (VoiceDesign reference)",
                        "text": (
                            "I expected less talking. "
                            "Great, go ahead... that way you'll find the traps first, artificer."
                        ),
                    },
                    {
                        "id": "02_magia",
                        "label": "Proud / Magic",
                        "text": (
                            "Fire Dart. Water, earth, air and fire... "
                            "now I have all four elements again. Now I mix them."
                        ),
                    },
                    {
                        "id": "03_tsundere",
                        "label": "Tsundere / Hiding concern",
                        "text": (
                            "Are you hurt? No reason, you'd slow us down. "
                            "I was startled... don't get used to it, artificer."
                        ),
                    },
                    {
                        "id": "04_acao",
                        "label": "Action / Comic panic in chase",
                        "text": (
                            "What do you mean, real?! That explains a lot! "
                            "Rudeus, wall! Rudeus, WALL!"
                        ),
                    },
                ],
                "styles": [
                    {
                        "id": "01_ironica_elegante",
                        "title": "Ironic / Poised (dry, smart, controlled)",
                        "seed": 1505,
                        "instruct": (
                            "Young woman in her early twenties speaking crisp natural English. "
                            "Clear, cool mezzo-soprano voice, composed and articulate with sharp "
                            "dry irony and proud scholar confidence, subtle warmth hidden beneath "
                            "her poise."
                        ),
                    },
                    {
                        "id": "02_tsundere_anime",
                        "title": "Expressive Tsundere (sharp, spirited anime dub)",
                        "seed": 1606,
                        "instruct": (
                            "Young American woman in her early twenties speaking natural English. "
                            "Bright, agile youthful voice with crisp tsundere attitude and lively "
                            "sarcastic punch, proud and spirited like a sharp-tongued anime heroine."
                        ),
                    },
                    {
                        "id": "03_firme_madura",
                        "title": "Steady / Alto (composed, deadpan wit)",
                        "seed": 1707,
                        "instruct": (
                            "Young adult woman in her mid-twenties speaking natural English. "
                            "Smooth, slightly low alto voice with calm authority, deadpan wit, "
                            "and poised elegance, measured conversational pacing with subtle edge."
                        ),
                    },
                    {
                        "id": "04_suave_orgulhosa",
                        "title": "Soft / Proud (delicate timbre, stubborn shell)",
                        "seed": 1808,
                        "instruct": (
                            "Young woman in her early twenties speaking natural English. "
                            "Soft, crystalline high-medium voice with a proud, slightly haughty "
                            "edge, delicate yet stubborn tone that sounds charmingly defensive."
                        ),
                    },
                ],
            },
        },
    },
}


@app.function(
    image=tts_image,
    gpu="L4",
    cpu=4,
    memory=16384,
    volumes={"/cache/huggingface": cache_volume},
    scaledown_window=60,
    timeout=1800,
)
def generate_audition(lang_spec: dict[str, Any]) -> dict[str, Any]:
    import gc

    import numpy as np
    import soundfile as sf
    import torch
    from qwen_tts import Qwen3TTSModel

    language_name = str(lang_spec["language_name"])
    characters = lang_spec["characters"]

    def to_numpy(wav: Any) -> np.ndarray:
        if hasattr(wav, "detach"):
            arr = wav.detach().cpu().float().numpy()
        else:
            arr = np.asarray(wav, dtype=np.float32)
        return arr.squeeze()

    def encode_wav(arr: np.ndarray, sr: int) -> bytes:
        buf = io.BytesIO()
        sf.write(buf, arr, sr, format="WAV", subtype="PCM_16")
        return buf.getvalue()

    def set_seed(seed: int) -> None:
        torch.manual_seed(seed)
        if torch.cuda.is_available():
            torch.cuda.manual_seed_all(seed)

    t_start = time.monotonic()
    print(f"[1/2] Carregando {VOICE_DESIGN_MODEL} ({language_name})...", flush=True)
    design_model = Qwen3TTSModel.from_pretrained(
        VOICE_DESIGN_MODEL,
        device_map="cuda:0",
        dtype=torch.bfloat16,
        attn_implementation="sdpa",
    )
    cache_volume.commit()
    print(f"[1/2] VoiceDesign pronto em {time.monotonic() - t_start:.1f}s", flush=True)

    anchors: dict[tuple[str, str], tuple[np.ndarray, int, str]] = {}
    outputs: list[dict[str, Any]] = []

    # Gera em lote por personagem (4 estilos juntos) para acelerar na GPU
    for char_id, char_cfg in characters.items():
        first_line = char_cfg["lines"][0]
        styles = char_cfg["styles"]
        t0 = time.monotonic()
        set_seed(int(styles[0]["seed"]))
        wavs, sr = design_model.generate_voice_design(
            text=[first_line["text"]] * len(styles),
            language=[language_name] * len(styles),
            instruct=[s["instruct"] for s in styles],
            max_new_tokens=512,
        )
        batch_s = round(time.monotonic() - t0, 2)
        for style, raw_wav in zip(styles, wavs, strict=True):
            style_id = style["id"]
            arr = to_numpy(raw_wav)
            dur = round(len(arr) / float(sr), 2)
            peak = round(float(np.max(np.abs(arr))) if len(arr) else 0.0, 4)
            anchors[(char_id, style_id)] = (arr, int(sr), first_line["text"])
            outputs.append(
                {
                    "character": char_id,
                    "style_id": style_id,
                    "line_id": first_line["id"],
                    "stage": "voice_design",
                    "sr": int(sr),
                    "duration_s": dur,
                    "peak": peak,
                    "gen_s": round(batch_s / len(styles), 2),
                    "wav_bytes": encode_wav(arr, int(sr)),
                }
            )
            print(
                f"  VoiceDesign {char_id}/{style_id}/{first_line['id']}: "
                f"{dur}s (peak={peak})",
                flush=True,
            )

    del design_model
    gc.collect()
    torch.cuda.empty_cache()

    t_base = time.monotonic()
    print(f"[2/2] Carregando {BASE_CLONE_MODEL} ({language_name})...", flush=True)
    base_model = Qwen3TTSModel.from_pretrained(
        BASE_CLONE_MODEL,
        device_map="cuda:0",
        dtype=torch.bfloat16,
        attn_implementation="sdpa",
    )
    cache_volume.commit()
    print(f"[2/2] Base pronto em {time.monotonic() - t_base:.1f}s", flush=True)

    for char_id, char_cfg in characters.items():
        follow_lines = char_cfg["lines"][1:]
        if not follow_lines:
            continue
        texts = [ln["text"] for ln in follow_lines]
        langs = [language_name] * len(follow_lines)

        for style in char_cfg["styles"]:
            style_id = style["id"]
            ref_arr, ref_sr, ref_text = anchors[(char_id, style_id)]
            t0 = time.monotonic()
            clone_prompt = base_model.create_voice_clone_prompt(
                ref_audio=(ref_arr, ref_sr),
                ref_text=ref_text,
                x_vector_only_mode=False,
            )
            set_seed(int(style["seed"]) + 1000)
            wavs, sr = base_model.generate_voice_clone(
                text=texts,
                language=langs,
                voice_clone_prompt=clone_prompt,
                max_new_tokens=512,
            )
            batch_s = round(time.monotonic() - t0, 2)
            for ln, raw_wav in zip(follow_lines, wavs, strict=True):
                arr = to_numpy(raw_wav)
                dur = round(len(arr) / float(sr), 2)
                peak = round(float(np.max(np.abs(arr))) if len(arr) else 0.0, 4)
                outputs.append(
                    {
                        "character": char_id,
                        "style_id": style_id,
                        "line_id": ln["id"],
                        "stage": "voice_clone",
                        "sr": int(sr),
                        "duration_s": dur,
                        "peak": peak,
                        "gen_s": round(batch_s / len(follow_lines), 2),
                        "wav_bytes": encode_wav(arr, int(sr)),
                    }
                )
                print(
                    f"  Clone       {char_id}/{style_id}/{ln['id']}: "
                    f"{dur}s (peak={peak})",
                    flush=True,
                )

    total_s = round(time.monotonic() - t_start, 1)
    print(f"Concluido ({language_name}): {len(outputs)} audios em {total_s}s", flush=True)
    return {"total_seconds": total_s, "outputs": outputs}


def _rebuild_combined_html(out_root: Path) -> None:
    lang_blocks: list[str] = []
    for lang_code in ("pt", "en"):
        manifest_file = out_root / lang_code / "manifesto.json"
        if not manifest_file.exists():
            continue
        data = json.loads(manifest_file.read_text("utf-8"))
        spec_chars = data["spec"]["characters"] if "characters" in data["spec"] else data["spec"]
        lang_title = AUDITION_SPECS[lang_code]["title"]
        by_key = {(m["character"], m["style_id"], m["line_id"]): m for m in data["clips"]}

        char_sections: list[str] = []
        for char_id, char_cfg in spec_chars.items():
            char_name = "Rudeus" if char_id == "rudeus" else "Mine"
            cards: list[str] = []
            for style in char_cfg["styles"]:
                rows: list[str] = []
                for ln in char_cfg["lines"]:
                    m = by_key[(char_id, style["id"], ln["id"])]
                    rel = f"{lang_code}/{m['rel_path']}"
                    rows.append(
                        f"""
                        <div class="line">
                          <div class="line-meta">
                            <strong>{ln['label']}</strong>
                            <span>{m['duration_s']}s · {m['stage']}</span>
                          </div>
                          <p class="quote">"{ln['text']}"</p>
                          <audio controls preload="none" src="{rel}"></audio>
                        </div>
                        """
                    )
                cards.append(
                    f"""
                    <article class="card">
                      <h4>{style['id']} — {style['title']}</h4>
                      <p class="instruct">{style['instruct']}</p>
                      {"".join(rows)}
                    </article>
                    """
                )
            char_sections.append(
                f"""
                <div class="char-group">
                  <h3>{char_name}</h3>
                  <div class="grid">{"".join(cards)}</div>
                </div>
                """
            )
        lang_blocks.append(
            f"""
            <section class="lang-section" id="lang-{lang_code}">
              <h2>{lang_title}</h2>
              {"".join(char_sections)}
            </section>
            """
        )

    html = f"""<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8" />
  <title>Audição de Dublagem — Rudeus e Mine (Qwen3-TTS)</title>
  <style>
    body {{ font-family: system-ui, sans-serif; background: #14161a; color: #eceff4; margin: 0; padding: 24px; }}
    h1 {{ margin: 0 0 8px; }}
    .sub {{ color: #9aa4b2; margin: 0 0 18px; }}
    .nav {{ display: flex; gap: 12px; margin-bottom: 24px; }}
    .nav a {{ color: #ffd166; text-decoration: none; background: #1c2028; border: 1px solid #2b313d; padding: 8px 14px; border-radius: 8px; }}
    h2 {{ border-bottom: 2px solid #ffd166; padding-bottom: 8px; margin-top: 36px; }}
    h3 {{ border-bottom: 1px solid #2b313d; padding-bottom: 6px; margin-top: 24px; color: #88c0d0; }}
    .grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(360px, 1fr)); gap: 18px; }}
    .card {{ background: #1c2028; border: 1px solid #2b313d; border-radius: 12px; padding: 16px; }}
    .card h4 {{ margin: 0 0 8px; font-size: 15px; color: #ffd166; }}
    .instruct {{ font-size: 12px; color: #9aa4b2; margin: 0 0 14px; line-height: 1.4; }}
    .line {{ border-top: 1px solid #2b313d; padding-top: 10px; margin-top: 10px; }}
    .line-meta {{ display: flex; justify-content: space-between; font-size: 12px; color: #b8c2d0; }}
    .quote {{ font-size: 13px; margin: 6px 0 8px; color: #e5e9f0; }}
    audio {{ width: 100%; height: 34px; }}
  </style>
</head>
<body>
  <h1>Audição de Dublagem — A Saga dos Cristais Elementais 2</h1>
  <p class="sub">Gerado no Modal (L4) com Qwen3-TTS-12Hz-1.7B-VoiceDesign + Base (Voice Clone).</p>
  <nav class="nav">
    <a href="#lang-pt">Português (PT-BR)</a>
    <a href="#lang-en">English (EN)</a>
  </nav>
  {"".join(lang_blocks)}
</body>
</html>
"""
    (out_root / "index.html").write_text(html, encoding="utf-8")


@app.local_entrypoint()
def main(lang: str = "en", out_dir: str = "prototipos/dublagem") -> None:
    langs = ["pt", "en"] if lang == "both" else [lang]
    out_root = Path(out_dir)
    out_root.mkdir(parents=True, exist_ok=True)

    for code in langs:
        if code not in AUDITION_SPECS:
            raise ValueError(f"Idioma invalido: {code} (use pt, en ou both)")
        lang_spec = AUDITION_SPECS[code]
        lang_dir = out_root / code
        lang_dir.mkdir(parents=True, exist_ok=True)

        print(f"Disparando geração ({lang_spec['title']}) na GPU L4 do Modal...", flush=True)
        result = generate_audition.remote(lang_spec)

        manifest_items: list[dict[str, Any]] = []
        for item in result["outputs"]:
            wav_bytes = item.pop("wav_bytes")
            rel_path = Path(item["character"]) / item["style_id"] / f"{item['line_id']}.wav"
            dest = lang_dir / rel_path
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(wav_bytes)
            item["rel_path"] = rel_path.as_posix()
            manifest_items.append(item)

        manifest = {
            "lang": code,
            "voice_design_model": VOICE_DESIGN_MODEL,
            "base_clone_model": BASE_CLONE_MODEL,
            "total_seconds": result["total_seconds"],
            "spec": lang_spec,
            "clips": manifest_items,
        }
        (lang_dir / "manifesto.json").write_text(
            json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        print(
            f"Salvos {len(manifest_items)} arquivos ({code}) em {lang_dir.resolve()} "
            f"(tempo na GPU: {result['total_seconds']}s)",
            flush=True,
        )

    _rebuild_combined_html(out_root)
    print(f"Player atualizado em {(out_root / 'index.html').resolve()}", flush=True)
