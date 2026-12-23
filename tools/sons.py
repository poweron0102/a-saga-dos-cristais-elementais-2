#!/usr/bin/env python3
"""Sintetiza a trilha e os efeitos do jogo com numpy e grava em OGG (ffmpeg).

Uso: python3 tools/sons.py            (a partir da raiz do projeto)
As faixas são circulares: a cauda das notas e do eco volta para o começo,
então o laço não tem emenda audível.
"""
import subprocess
import sys
from pathlib import Path

import numpy as np

SR = 32000
RNG = np.random.default_rng(7)
ROOT = Path(__file__).resolve().parent.parent / "assets"


def hz(note):
    return 440.0 * 2 ** ((note - 69) / 12)


def env(n, a, r, curve=1.0):
    t = np.arange(n) / SR
    e = np.minimum(t / max(a, 1e-4), 1.0)
    tail = np.clip((n / SR - t) / max(r, 1e-4), 0, 1)
    return e * tail**curve


def pluck(f, dur, bright=0.5):
    """Corda pinçada: harmônicos que morrem mais rápido no agudo."""
    n = int(dur * SR)
    t = np.arange(n) / SR
    out = np.zeros(n)
    for k in range(1, 9):
        if f * k > SR * 0.45:
            break
        out += bright ** (k - 1) / k * np.sin(2 * np.pi * f * k * t + k) * np.exp(-t * (2.2 + 1.5 * k))
    return out * np.minimum(t / 0.003, 1)


def bell(f, dur):
    n = int(dur * SR)
    t = np.arange(n) / SR
    out = sum(a * np.sin(2 * np.pi * f * m * t) * np.exp(-t * d)
              for m, a, d in [(1, 1, 3), (2.76, 0.4, 5), (5.4, 0.2, 9)])
    return out * np.minimum(t / 0.002, 1)


def flute(f, dur):
    n = int(dur * SR)
    t = np.arange(n) / SR
    vib = 1 + 0.004 * np.sin(2 * np.pi * 5.1 * t) * np.minimum(t / 0.4, 1)
    ph = 2 * np.pi * np.cumsum(f * vib) / SR
    air = np.convolve(RNG.standard_normal(n), np.ones(9) / 9, "same") * 0.05
    return (np.sin(ph) + 0.22 * np.sin(2 * ph) + 0.07 * np.sin(3 * ph) + air) * env(n, 0.06, 0.16)


def pad(f, dur, bright=0.35):
    n = int(dur * SR)
    t = np.arange(n) / SR
    out = np.zeros(n)
    for det in (-0.004, 0.0, 0.005):
        for k in range(1, 7):
            out += bright ** (k - 1) / k * np.sin(2 * np.pi * f * (1 + det) * k * t + det * 900 * k)
    return out / 3 * env(n, dur * 0.25, dur * 0.4)


def saw(f, dur, a=0.01, r=0.08):
    n = int(dur * SR)
    t = np.arange(n) / SR
    out = sum(np.sin(2 * np.pi * f * k * t) / k * np.exp(-k * 0.16) for k in range(1, 14) if f * k < SR * 0.45)
    return out * env(n, a, r)


def kick(d=0.32, low=46):
    n = int(d * SR)
    t = np.arange(n) / SR
    return np.sin(2 * np.pi * (low * t + 60 * (1 - np.exp(-t * 34)) / 34)) * np.exp(-t * 13)


def snare(d=0.2):
    n = int(d * SR)
    t = np.arange(n) / SR
    noise = np.diff(RNG.standard_normal(n + 1))
    return (0.5 * noise + 0.6 * np.sin(2 * np.pi * 190 * t)) * np.exp(-t * 24)


def hat(d=0.06):
    n = int(d * SR)
    return np.diff(RNG.standard_normal(n + 2), 2) * np.exp(-np.arange(n) / SR * 70) * 0.35


def tom(f, d=0.4):
    n = int(d * SR)
    t = np.arange(n) / SR
    return np.sin(2 * np.pi * (f * t + 26 * (1 - np.exp(-t * 20)) / 20)) * np.exp(-t * 8)


class Loop:
    def __init__(self, bpm, bars, beats=4):
        self.beat = 60 / bpm
        self.beats = beats
        self.n = int(round(bars * beats * self.beat * SR))
        self.mix = np.zeros((2, self.n))

    def add(self, sound, at, gain=1.0, pan=0.0):
        """`at` em tempos. O que passa do fim continua no começo."""
        i = (int(round(at * self.beat * SR)) + np.arange(len(sound))) % self.n
        for ch, g in enumerate((np.sqrt(0.5 * (1 - pan)), np.sqrt(0.5 * (1 + pan)))):
            np.add.at(self.mix[ch], i, sound * gain * g)

    def echo(self, wet, seconds):
        m = min(int(seconds * SR), self.n)
        t = np.arange(m) / SR
        out = []
        for ch in range(2):
            ir = np.zeros(self.n)
            ir[:m] = RNG.standard_normal(m) * np.exp(-t * 6.2 / seconds)
            ir[:m] = np.convolve(ir[:m], np.ones(6) / 6, "same")
            ir /= np.sqrt((ir**2).sum())
            out.append(np.fft.irfft(np.fft.rfft(self.mix[ch]) * np.fft.rfft(ir), self.n))
        self.mix = self.mix + wet * np.array(out)


MAJ, MIN, SUS = (0, 4, 7), (0, 3, 7), (0, 5, 7)


def village():
    s = Loop(84, 16)
    chords = [(50, MAJ), (57, MAJ), (47, MIN), (55, MAJ), (50, MAJ), (55, MAJ), (52, MIN), (57, SUS)] * 2
    tune = {0: [(0, 78, 1.5), (1.5, 76, .5), (2, 74, 2)], 1: [(0, 73, 1), (1, 74, 1), (2, 76, 2)],
            2: [(0, 74, 1.5), (1.5, 73, .5), (2, 71, 2)], 3: [(0, 74, 3)],
            4: [(0, 78, 1), (1, 81, 1), (2, 83, 1.5)], 5: [(0, 83, 1), (1, 81, 1), (2, 79, 2)],
            6: [(0, 78, 1), (1, 76, 1), (2, 79, 2)], 7: [(0, 76, 3)]}
    for bar, (root, kind) in enumerate(chords):
        b = bar * 4
        tones = [root + 12 + k for k in kind] + [root + 24]
        s.add(pluck(hz(root - 12), 2.4, 0.35), b, 0.55)
        s.add(pluck(hz(root - 5), 1.6, 0.35), b + 2, 0.4)
        for i, k in enumerate((0, 1, 2, 3, 2, 1, 2, 1)):
            s.add(pluck(hz(tones[k] + 12), 1.3), b + i * 0.5, 0.27, -0.4 + 0.1 * i)
        for k in kind:
            s.add(pad(hz(root + 12 + k), 4.4 * s.beat), b, 0.055)
        for at, note, d in tune.get(bar % 8, []):
            if bar >= 8:
                s.add(flute(hz(note), d * s.beat), b + at, 0.2, 0.2)
            elif at == 0:
                s.add(bell(hz(note), 1.6), b, 0.1, 0.3)
        for i in range(4):
            s.add(hat(), b + i + 0.5, 0.05, 0.4)
    s.echo(0.45, 1.8)
    return s.mix


def adventure():
    s = Loop(92, 16)
    chords = [(50, MIN), (48, MAJ), (55, MAJ), (50, MIN), (53, MAJ), (48, MAJ), (55, MIN), (57, SUS)] * 2
    motif = [62, 65, 69, 67, 65, 64, 62, 60]
    for bar, (root, kind) in enumerate(chords):
        b = bar * 4
        s.add(pad(hz(root - 12), 4.6 * s.beat, 0.45), b, 0.2)
        for j, k in enumerate(kind):
            s.add(pad(hz(root + k), 4.6 * s.beat), b, 0.09, -0.5 + 0.5 * j)
        for i, step in enumerate((0, 1.5, 3)):
            s.add(tom(74 if i else 58), b + step, 0.2 if i else 0.34)
        for i in range(8):
            if (i * 3 + bar) % 4 != 1:
                k = kind[(i + bar) % 3]
                s.add(bell(hz(root + 24 + k), 0.9), b + i * 0.5, 0.075, 0.5 * np.sin(i + bar))
        if bar % 4 >= 2:
            for i in range(2):
                note = motif[(bar % 8) + i - 2 if bar % 8 < 4 else (bar % 8) + i - 2]
                s.add(flute(hz(note + 12), 1.8 * s.beat), b + i * 2, 0.13, -0.2)
    s.echo(0.6, 2.6)
    return s.mix


def combat():
    s = Loop(132, 16)
    chords = [(45, MIN), (41, MAJ), (48, MAJ), (43, MAJ), (45, MIN), (41, MAJ), (50, MIN), (52, MAJ)] * 2
    lead = [69, 72, 76, 74, 72, 71, 72, 69]
    for bar, (root, kind) in enumerate(chords):
        b = bar * 4
        for i in range(8):
            s.add(saw(hz(root - 12 + (12 if i % 4 == 3 else 0)), 0.45 * s.beat), b + i * 0.5, 0.26)
            s.add(hat(), b + i * 0.5, 0.13 if i % 2 else 0.07, 0.3)
        for at in (0, 1.5, 2) if bar % 2 else (0, 2, 2.5):
            s.add(kick(), b + at, 0.75)
        for at in (1, 3):
            s.add(snare(), b + at, 0.3)
        for i in range(16):
            k = [0, 1, 2, 1][i % 4]
            s.add(pluck(hz(root + 24 + kind[k]), 0.5, 0.6), b + i * 0.25, 0.13, 0.5 * (-1) ** i)
        for k in kind:
            s.add(saw(hz(root + 12 + k), 0.7 * s.beat, 0.02, 0.2), b, 0.055)
            s.add(saw(hz(root + 12 + k), 0.4 * s.beat, 0.02, 0.1), b + 1.5, 0.05)
        if bar >= 8:
            s.add(saw(hz(lead[bar - 8]), 1.4 * s.beat, 0.03, 0.2), b, 0.08, 0.2)
            s.add(saw(hz(lead[bar - 8] + 3), 1.4 * s.beat, 0.03, 0.2), b + 2, 0.07, -0.2)
    s.echo(0.22, 1.1)
    return s.mix


def boss():
    s = Loop(144, 24)
    roots = [40, 40, 41, 40, 38, 38, 41, 43] * 3
    for bar, root in enumerate(roots):
        b = bar * 4
        for i in range(8):
            accent = 1.0 if i in (0, 3, 6) else 0.55
            s.add(saw(hz(root - (0 if i % 4 else 12)), 0.42 * s.beat, 0.005, 0.06), b + i * 0.5, 0.32 * accent)
            s.add(hat(), b + i * 0.5, 0.12)
        for at, f in ((0, 52), (1.5, 62), (3, 70), (3.5, 58)):
            s.add(tom(f, 0.5), b + at, 0.5)
        for at in (0, 2):
            s.add(kick(0.36, 42), b + at, 0.8)
        s.add(snare(0.26), b + 1, 0.3)
        s.add(snare(0.26), b + 3, 0.34)
        for j, k in enumerate((0, 7, 12, 15)):
            s.add(pad(hz(root + 12 + k), 4.2 * s.beat, 0.6), b, 0.1, -0.6 + 0.4 * j)
        if bar >= 8:
            for i, k in enumerate((12, 13, 12, 7)):
                s.add(saw(hz(root + 24 + k), 0.9 * s.beat, 0.02, 0.15), b + i, 0.085, 0.25)
        if bar >= 16:
            for i in range(16):
                s.add(bell(hz(root + 36 + (0, 3, 7, 12)[i % 4]), 0.4), b + i * 0.25, 0.05, -0.3)
    s.echo(0.3, 1.5)
    return s.mix


def noise(d):
    return RNG.standard_normal(int(d * SR))


def low(x, k):
    return np.convolve(x, np.ones(k) / k, "same")


def fall(d, rate):
    return np.exp(-np.arange(int(d * SR)) / SR * rate)


def sweep(a, b, d):
    n = int(d * SR)
    return np.sin(2 * np.pi * np.cumsum(np.linspace(a, b, n)) / SR)


def effects():
    seq = lambda notes, gap, make: sum(
        np.pad(make(hz(x)), (int(i * gap * SR), int((len(notes) - i) * gap * SR)))[: int((len(notes) * gap + 0.6) * SR)]
        for i, x in enumerate(notes)
    )
    b6 = lambda f: bell(f, 0.6)
    return {
        "impacto": low(noise(0.18), 5) * fall(0.18, 30) + 0.8 * kick(0.18, 80),
        "explosao": low(noise(0.7), 18) * fall(0.7, 7) * 2 + kick(0.7, 38),
        "esquiva": low(noise(0.2), 7) * env(int(0.2 * SR), 0.05, 0.14),
        "cura": seq([74, 78, 81, 86], 0.07, b6),
        "fragmento": seq([88, 95], 0.06, b6),
        "foco": bell(hz(86), 0.12) * 0.6,
        "confirmar": seq([79, 86], 0.05, lambda f: bell(f, 0.6)) * 0.8,
        "fala": pluck(hz(72), 0.06, 0.4),
        "aviso": sweep(330, 620, 0.32) * env(int(0.32 * SR), 0.2, 0.1) + 0.3 * saw(220, 0.32),
        "janela": seq([81, 88, 93], 0.09, b6),
        "rugido": low(noise(1.1), 24) * 2.4 * env(int(1.1 * SR), 0.12, 0.8) + 0.8 * saw(52, 1.1, 0.1, 0.8) * (1 + 0.5 * np.sin(np.arange(int(1.1 * SR)) / SR * 150)),
        "portao": low(noise(0.8), 30) * 2.2 * env(int(0.8 * SR), 0.05, 0.5) + 0.5 * tom(60, 0.8),
        "dano": sweep(420, 160, 0.2) * fall(0.2, 14) + 0.4 * low(noise(0.2), 4) * fall(0.2, 24),
        "gelo": seq([98, 93, 100, 95], 0.03, lambda f: bell(f, 0.6)) * 0.7 + np.pad(noise(0.1) * fall(0.1, 40) * 0.3, (0, int(0.62 * SR)))[: int(0.72 * SR)],
        "vento": low(noise(1.4), 12) * 1.8 * env(int(1.4 * SR), 0.5, 0.7),
        "queda": seq([62, 58, 55, 50], 0.16, lambda f: pluck(f, 0.6)),
        "vitoria": seq([74, 78, 81, 86, 90], 0.12, b6) ,
    }


def save(name, data, quality):
    data = np.atleast_2d(data)
    data = np.tanh(data / np.abs(data).max() * 1.15) * 0.82
    pcm = (data.T * 32767).astype("<i2").tobytes()
    path = ROOT / name
    path.parent.mkdir(exist_ok=True)
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(SR), "-ac", str(len(data)), "-i", "-",
         "-c:a", "libvorbis", "-q:a", str(quality), str(path)],
        input=pcm, check=True,
    )
    print(f"{name}  {data.shape[1] / SR:.1f} s  {path.stat().st_size // 1024} KB")


if __name__ == "__main__":
    only = sys.argv[1:]
    for name, make in [("vila", village), ("aventura", adventure), ("combate", combat), ("chefe", boss)]:
        if not only or name in only:
            save(f"musica/{name}.ogg", make(), 3)
    if not only or "sfx" in only:
        for name, data in effects().items():
            save(f"sfx/{name}.ogg", data, 3)
