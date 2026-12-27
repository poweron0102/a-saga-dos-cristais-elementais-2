#!/usr/bin/env python3
"""Desenha os conceitos da HUD de celular: python3 prototipos/mobile/gerar.py

Cada SVG é um celular de 20:9 com a tela em 1600 x 720 unidades (6,5 polegadas: 10,6
unidades por milímetro). Os fundos são fotos do jogo, e molduras e ícones vêm de
assets/ui. Precisa só do Pillow.
"""
import base64
import io
import math
from pathlib import Path

from PIL import Image

AQUI = Path(__file__).resolve().parent
UI = AQUI.parent.parent / "assets/ui"
LETRAS = AQUI.parent / "magia/assets"
CREME, OURO, MENTA, TINTA, NOITE, ROSA = "#fff2d8", "#f7c576", "#78eddb", "#070f1e", "#101a2b", "#ff98c5"
VERDE, AMBAR, VERMELHO, CINZA = "#7ddc6a", "#ffc64a", "#ff5a45", "#b9c9dc"
FEITOS = []
COR = dict(fogo="#ff6a35", agua="#4aa8ff", terra="#8fd66a", ar="#a8f0e4", gelo="#8fe6ff")

# folha, coluna, linha
ICONES = {n: ("icons", i % 8, i // 8) for i, n in enumerate(
    "rudeus mine coracao pocao martelo escudo esquiva troca dardo onda infusao engrenagem livro mais certo mira "
    "bloco besta prisma ferro vapor pedra cadeado pausa fogo agua terra ar ricochete ampliar busca desfaz".split())}
ICONES |= {n: ("runas", i % 4, i // 4) for i, n in enumerate(
    "sopro muro selo orbita elo tocar fim pulso rastro guia nuvem magma explosao gelo raizes estilhacos".split())}


def b64(dado, tipo):
    return f"data:{tipo};base64,{base64.b64encode(dado).decode()}"


def arco(cx, cy, r, a, b):
    """Arco de a até b graus, no sentido do relógio, com zero na direita."""
    p = [(cx + r * math.cos(math.radians(t)), cy + r * math.sin(math.radians(t))) for t in (a, b)]
    return f"M{p[0][0]:.1f} {p[0][1]:.1f}A{r} {r} 0 {int(b - a > 180)} 1 {p[1][0]:.1f} {p[1][1]:.1f}"


def polar(c, r, graus):
    """Ponto em volta de c, com 90 para cima."""
    return c[0] + r * math.cos(math.radians(graus)), c[1] - r * math.sin(math.radians(graus))


class Tela:
    def __init__(self):
        self.usadas, self.corpo, self.n = {}, [], 0

    def __call__(self, texto):
        self.corpo.append(texto)

    # ---------- desenhos ----------
    def imagem(self, nome, lado=160):
        """Guarda a imagem uma vez só no arquivo e devolve o id dela."""
        if nome not in self.usadas:
            if nome in ICONES:
                folha, c, l = ICONES[nome]
                im = Image.open(UI / f"{folha}.png").convert("RGBA").crop((c * 128, l * 128, c * 128 + 128, l * 128 + 128))
            else:
                f = next(p for p in (UI / f"hud/{nome}.png", AQUI / f"fontes/{nome}.webp", AQUI / f"fontes/{nome}.jpg") if p.exists())
                im = Image.open(f)
                if f.suffix == ".jpg":
                    self.usadas[nome] = (b64(f.read_bytes(), "image/jpeg"), im.size)
                    return f"i-{nome}"
                im = im.convert("RGBA")
            im.thumbnail((lado, lado))
            saida = io.BytesIO()
            im.save(saida, "PNG", optimize=True)
            self.usadas[nome] = (b64(saida.getvalue(), "image/png"), im.size)
        return f"i-{nome}"

    def pic(self, nome, cx, cy, w, h=None, extra=""):
        h = h or w
        self(f'<use href="#{self.imagem(nome)}" transform="translate({cx - w / 2:.1f} {cy - h / 2:.1f}) scale({w / 100:.4f} {h / 100:.4f})" {extra}/>')

    def abre(self, extra):
        self(f"<g {extra}>")

    def fecha(self):
        self("</g>")

    def texto(self, x, y, s, tam=22, cor=CREME, lado="middle", letra="g", extra=""):
        self(f'<text x="{x}" y="{y}" class="{letra}" font-size="{tam}" fill="{cor}" text-anchor="{lado}" {extra}>{s}</text>')

    def fundo(self, nome, escuro=0.0):
        self(f'<use href="#{self.imagem(nome)}" transform="scale(16 7.2)"/>')
        if escuro:
            self(f'<rect width="1600" height="720" fill="{TINTA}" opacity="{escuro}"/>')

    # ---------- peças da HUD ----------
    def botao(self, cx, cy, r, icone, cor=CREME, alfa=0.66, tam=None, espera=None, gira=0):
        self(f'<circle cx="{cx}" cy="{cy}" r="{r + 3}" fill="#000" opacity=".22"/>')
        self(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{TINTA}" fill-opacity="{alfa}" stroke="{cor}" stroke-width="3" stroke-opacity=".85"/>')
        self.pic(icone, cx, cy, tam or r * 1.15)
        if espera:
            self.espera(cx, cy, r - 2, *espera)

    def espera(self, cx, cy, r, parte, segundos):
        x, y = polar((cx, cy), r, 90 - 360 * parte)
        self(f'<path d="M{cx} {cy}V{cy - r}A{r} {r} 0 {int(parte > .5)} 1 {x:.1f} {y:.1f}Z" fill="{TINTA}" opacity=".78"/>')
        self.texto(cx, cy + 11, segundos, 32, extra='font-weight="700"')

    def martelo(self, cx, cy, r=78, icone="martelo", apertado=False):
        self(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{TINTA}" opacity="{.86 if apertado else .62}"/>')
        self.pic("m_rudeus", cx, cy, r * 2.12)
        self.pic(icone, cx, cy, r * 1.06)

    def maquina(self, cx, cy, foto, tam=90, vida=None, doses=0, espera=None, custo=None, alfa=1):
        self.abre(f'opacity="{alfa}"')
        s = tam / 60
        if vida is not None:
            self(f'<rect x="{cx - tam * .56:.1f}" y="{cy - tam * .56:.1f}" width="{tam * 1.12:.1f}" height="{tam * 1.12:.1f}" rx="18" fill="#3fd79a" filter="url(#brilho)" opacity=".75"/>')
        lado = 48 * s
        self(f'<rect x="{cx - lado / 2:.1f}" y="{cy - lado / 2:.1f}" width="{lado:.1f}" height="{lado:.1f}" fill="#2b4164" fill-opacity=".92"/>')
        if foto == "carro":
            self.pic(foto, cx, cy, lado, extra=f'clip-path="inset(0)"')
        else:
            self.pic(foto, cx, cy, 52 * s)
        if espera:
            parte, seg = espera
            c = lado / 2
            self(f'<rect x="{cx - c:.1f}" y="{cy - c + lado * (1 - parte):.1f}" width="{lado:.1f}" height="{lado * parte:.1f}" fill="{TINTA}" opacity=".8"/><rect x="{cx - c:.1f}" y="{cy - c:.1f}" width="{lado:.1f}" height="{lado:.1f}" fill="{TINTA}" opacity=".45"/>')
            self.texto(cx, cy + 11, seg, 32, extra='font-weight="700"')
        self.pic("m_maquina", cx, cy, tam)
        if vida is not None:
            w = tam * .62
            self(f'<rect x="{cx - w / 2 - 2:.1f}" y="{cy + tam * .27:.1f}" width="{w + 4:.1f}" height="12" rx="4" fill="{TINTA}"/><rect x="{cx - w / 2:.1f}" y="{cy + tam * .27 + 2:.1f}" width="{w * vida:.1f}" height="8" rx="3" fill="{"#7af0c0" if vida > .6 else AMBAR}"/>')
        for i in range(doses):
            self.pic("losango", cx + (i - (doses - 1) / 2) * 14, cy + tam * .33, 13)
        if custo:
            self.selo("s_carga", *custo, 48)
        self.fecha()

    def magia(self, cx, cy, forma, elemento, tam=92, alfa=1, custo=None, apertado=False):
        """Hexágono da HUD: forma no meio, elemento no canto."""
        w, h = tam, tam * 62 / 57
        s = tam / 57
        cor = COR.get(elemento, ROSA)
        self.abre(f'opacity="{alfa}"')
        rx, ry = w * .43, h * .46
        pts = " ".join(f"{cx + rx * math.sin(math.radians(60 * i)) * 1.0:.1f},{cy - ry * math.cos(math.radians(60 * i)):.1f}" for i in range(6))
        self(f'<polygon points="{pts}" fill="#14213a" fill-opacity=".94"/><polygon points="{pts}" fill="{cor}" fill-opacity="{.6 if apertado else .34}"/>')
        self.pic(forma, cx - 1 * s, cy + 1.5 * s, 34 * s)
        if elemento:
            self.pic(elemento, cx + 13 * s, cy - 11 * s, 19 * s)
        self.pic("m_magia", cx, cy, w, h)
        if custo:
            self.selo("s_mana", cx, cy - h * .7, custo, 46)
        self.fecha()

    def selo(self, nome, cx, cy, numero, tam=54):
        self.pic(nome, cx, cy, tam)
        self.texto(cx, cy + tam * .13, numero, round(tam * .38), extra=f'stroke="{TINTA}" stroke-width="4" paint-order="stroke"')

    def aba(self, cx, cy, para, r=40):
        """Vira a gaveta do arco: mostra o que está do outro lado."""
        cor = "#c98bff" if para == "magia" else OURO
        self(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{TINTA}" fill-opacity=".66" stroke="{cor}" stroke-width="3"/>')
        self.pic("infusao" if para == "magia" else "engrenagem", cx, cy, r * 1.0)
        for a in (205, 25):
            self(f'<path d="{arco(cx, cy, r + 9, a, a + 58)}" fill="none" stroke="{cor}" stroke-width="5" stroke-linecap="round"/>')
            x, y = cx + (r + 9) * math.cos(math.radians(a + 58)), cy + (r + 9) * math.sin(math.radians(a + 58))
            self(f'<path d="M-9 -8L9 0L-9 8Z" fill="{cor}" transform="translate({x:.1f} {y:.1f}) rotate({a + 148 + 8})"/>')

    def retrato(self, cx, cy, r, quem, vida=1.0, cura=False, caido=None, numeros=None):
        cor = VERDE if vida > .6 else AMBAR if vida > .33 else VERMELHO
        g = r * .17
        fora = r + g * .72
        self(f'<path d="{arco(cx, cy, fora, 135, 405)}" fill="none" stroke="{TINTA}" stroke-width="{g + 6:.1f}" stroke-linecap="round"/>')
        self(f'<path d="{arco(cx, cy, fora, 135, 405)}" fill="none" stroke="#26374f" stroke-width="{g:.1f}" stroke-linecap="round"/>')
        self(f'<path d="{arco(cx, cy, fora, 135, 135 + 270 * vida)}" fill="none" stroke="{cor}" stroke-width="{g:.1f}" stroke-linecap="round"/>')
        self.n += 1
        self(f'<clipPath id="r{self.n}"><circle cx="{cx}" cy="{cy}" r="{r * .7}"/></clipPath><circle cx="{cx}" cy="{cy}" r="{r * .8}" fill="#16233a"/><g clip-path="url(#r{self.n})">')
        self.pic("r_" + quem, cx, cy, r * 1.42)
        self.fecha()
        self.pic("m_" + quem, cx, cy, r * 2)
        if cura:
            x, y = cx + r * .98, cy + r * .86
            self(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="33" fill="{TINTA}" fill-opacity=".85" stroke="{VERDE}" stroke-width="3"/>')
            self.pic("pocao", x, y, 44)
        if numeros:
            self.selo("s_vida", cx - 30, cy + r + 42, numeros[0], 58)
            self.selo("s_carga" if quem == "rudeus" else "s_mana", cx + 30, cy + r + 42, numeros[1], 58)

    def direcional(self, cx=250, cy=530, dx=0, dy=0, alfa=1):
        self.abre(f'opacity="{alfa}"')
        self(f'<circle cx="{cx}" cy="{cy}" r="104" fill="{TINTA}" fill-opacity=".3" stroke="{CREME}" stroke-width="3" stroke-opacity=".55"/>')
        for a in range(0, 360, 90):
            self(f'<path d="M-11 6L0 -6L11 6" fill="none" stroke="{CREME}" stroke-opacity=".6" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" transform="translate({cx} {cy}) rotate({a}) translate(0 -84)"/>')
        self(f'<circle cx="{cx + dx}" cy="{cy + dy}" r="47" fill="{CREME}" fill-opacity=".34" stroke="{CREME}" stroke-width="3"/>')
        self.fecha()

    def topo(self, mesa=True):
        """Pausa e, quando dá para abrir, Oficina e Grimório."""
        self.botao(1514, 58, 38, "pausa", CREME, .5, 38)
        if mesa:
            self.botao(1420, 58, 38, "livro", OURO, .5, 46)

    def dedo(self, x, y, de=None):
        """Onde o dedo está, e de onde veio."""
        if de:
            self(f'<path d="M{de[0]} {de[1]}L{x} {y}" stroke="#fff" stroke-width="54" stroke-linecap="round" opacity=".16"/>')
        self(f'<circle cx="{x}" cy="{y}" r="46" fill="#fff" fill-opacity=".3" stroke="#fff" stroke-width="4"/><circle cx="{x}" cy="{y}" r="58" fill="none" stroke="#fff" stroke-width="2" opacity=".5"/>')

    def alvo(self, cx, cy, rx, ry=None, cor=VERMELHO, alto=0):
        """Marca de quem está na mira: quatro cantos no chão e a seta em cima."""
        ry = ry or rx * .5
        for a in (20, 110, 200, 290):
            t = [math.radians(a + k * 5) for k in range(11)]
            d = "M" + "L".join(f"{cx + rx * math.cos(q):.1f} {cy + ry * math.sin(q):.1f}" for q in t)
            self(f'<path d="{d}" fill="none" stroke="{TINTA}" stroke-width="11" stroke-linecap="round" opacity=".6"/><path d="{d}" fill="none" stroke="{cor}" stroke-width="6" stroke-linecap="round"/>')
        if alto:
            self(f'<path d="M-15 -11L0 9L15 -11Z" fill="{cor}" stroke="{TINTA}" stroke-width="4" stroke-linejoin="round" transform="translate({cx} {cy - alto})"/>')

    def fala(self, quem, nome, s, y=600, x=570, w=450):
        cor = OURO if quem == "rudeus" else ROSA
        self(f'<path d="M{x + 18} {y}H{x + w - 6}a6 6 0 0 1 6 6V{y + 66}a18 18 0 0 1 -18 18H{x + 6}a6 6 0 0 1 -6 -6V{y + 18}a18 18 0 0 1 18 -18Z" fill="#0b1424" fill-opacity=".88" stroke="{cor}" stroke-width="2.5"/>')
        self.pic("r_" + quem, x + 44, y + 42, 62, extra='clip-path="circle(48%)"')
        self.texto(x + 90, y + 32, nome, 17, cor, "start")
        self.texto(x + 90, y + 61, s, 21, CREME, "start")

    def titulo(self, nome, y=150):
        self.pic("sombra", 800, y, 900, 260, 'opacity=".0"')
        self(f'<ellipse cx="800" cy="{y + 8}" rx="430" ry="95" fill="url(#escuro)"/>')
        self.texto(800, y, nome, 58, CREME, letra="t")
        self.pic("orn_titulo", 800, y + 40, 380, 69)

    def rotulo(self, x, y, s, lado="middle"):
        w = len(s) * 11.6 + 26
        x0 = x - w / 2 if lado == "middle" else x if lado == "start" else x - w
        self(f'<rect x="{x0:.1f}" y="{y - 24}" width="{w:.1f}" height="34" rx="8" fill="{TINTA}" fill-opacity=".86"/>')
        self.texto(x0 + w / 2, y, s, 20)

    # ---------- arranjo A ----------
    def gaveta(self, tipo, alfas=(1, 1, 1, 1), custo=False, maquinas=None):
        if tipo == "maquina":
            for k, (p, a) in enumerate(zip(ARCO, alfas)):
                q = dict((maquinas or MAQUINAS)[k])
                if custo:
                    q["custo"] = (p[0] - 70 * (k < 2), p[1] - 70 * (k > 1), (11, 28, 19, 25)[k])
                self.maquina(*p, alfa=a, **q)
        else:
            for k, (p, a) in enumerate(zip(ARCO, alfas)):
                self.magia(*p, *MAGIAS[k], alfa=a, custo=(9, 9, 14, 16)[k] if custo else None)

    # ---------- arquivo ----------
    def salva(self, arquivo, titulo, notas):
        img = "".join(
            f'<symbol id="i-{n}" viewBox="0 0 100 100" preserveAspectRatio="none" width="100" height="100"><image href="{u}" width="100" height="100" preserveAspectRatio="{"none" if n.startswith(("fundo", "orn", "carro", "hex", "losango_")) or s[0] != s[1] else "xMidYMid"}"/></symbol>'
            for n, (u, s) in self.usadas.items())
        letras = "".join(f'@font-face{{font-family:"{f}";font-weight:{p};src:url({b64((LETRAS / a).read_bytes(), "font/woff2")})}}' for f, p, a in
                         (("Gelasio", 700, "Gelasio-Bold.woff2"), ("Grotesk", 500, "SpaceGrotesk-Medium.woff2"), ("Grotesk", 700, "SpaceGrotesk-Bold.woff2")))
        cols = "".join(
            f'<circle cx="{84 + k * 540}" cy="{899}" r="7" fill="{OURO}"/>' + "".join(
                f'<text x="{104 + k * 540}" y="{907 + j * 32}" class="g" font-size="24" fill="{CREME if j == 0 else CINZA}">{l}</text>' for j, l in enumerate(n))
            for k, n in enumerate(notas))
        svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1720 1010" width="1720" height="1010" role="img" aria-label="{titulo}">
<title>{titulo}</title>
<defs><style>{letras}.t{{font-family:Gelasio,Georgia,serif;font-weight:700}}.g{{font-family:Grotesk,system-ui,sans-serif;font-weight:500}}</style>
<filter id="brilho" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="9"/></filter>
<radialGradient id="escuro"><stop offset="0" stop-color="#000" stop-opacity=".62"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<radialGradient id="borda" cx=".5" cy=".5" r=".72"><stop offset=".62" stop-color="#ff2a1a" stop-opacity="0"/><stop offset="1" stop-color="#ff2a1a" stop-opacity=".62"/></radialGradient>
<radialGradient id="lento" cx=".5" cy=".45" r=".75"><stop offset=".45" stop-color="#1d4f86" stop-opacity=".1"/><stop offset="1" stop-color="#061a38" stop-opacity=".66"/></radialGradient>
<clipPath id="vidro"><rect width="1600" height="720" rx="54"/></clipPath>{img}</defs>
<rect width="1720" height="1010" fill="#1b2433"/>
<rect x="36" y="16" width="1648" height="768" rx="80" fill="#05070b" stroke="#4a566b" stroke-width="3"/>
<g transform="translate(60 40)" clip-path="url(#vidro)">
{chr(10).join(self.corpo)}
</g>
<circle cx="86" cy="400" r="11" fill="#05070b"/>
<text x="76" y="850" class="t" font-size="40" fill="{CREME}">{titulo}</text>
{cols}
</svg>'''
        (AQUI / "svg" / arquivo).write_text(svg)
        FEITOS.append((arquivo, titulo, notas))
        print(f"{arquivo}  {len(svg) // 1024} KB")


PRINCIPAL = (1410, 570)
# em escada, para as casas quadradas não se tocarem
ARCO = [(1190, 574), (1204, 476), (1298, 426), (1394, 390)]
ESQUIVA, ESCUDO, ABA = (1290, 648), (1512, 484), (1490, 372)
SUBIR, MOCHILA = (1108, 654), (1006, 654)
MAQUINAS = [dict(foto="carro", vida=.86), dict(foto="m_bombarda", doses=0), dict(foto="m_punho", espera=(.45, 6)), dict(foto="m_muralha")]
MAGIAS = [("dardo", "fogo"), ("dardo", "terra"), ("sopro", "gelo"), ("onda", "agua")]


def base_rudeus(t, gaveta="maquina", **k):
    t.martelo(*PRINCIPAL)
    t.botao(*ESQUIVA, 44, "esquiva", MENTA)
    t.botao(*ESCUDO, 44, "escudo", OURO)
    t.gaveta(gaveta, **k)
    t.aba(*ABA, "magia" if gaveta == "maquina" else "maquina")


def dupla(t, ativo="rudeus", vr=.82, vm=1.0, cr=False, cm=False, **k):
    """Quem você controla é o retrato grande. Tocar no pequeno troca."""
    outro = "mine" if ativo == "rudeus" else "rudeus"
    v, c = dict(rudeus=vr, mine=vm), dict(rudeus=cr, mine=cm)
    t.retrato(118, 86, 54, ativo, v[ativo], c[ativo], numeros=k.get("na"))
    t.retrato(248, 70, 38, outro, v[outro], c[outro], numeros=k.get("no"))


def luta_a():
    t = Tela()
    t.fundo("fundo-luta")
    t.alvo(900, 274, 50, alto=104)
    t.direcional(dx=36, dy=-26)
    dupla(t)
    base_rudeus(t)
    t.topo()
    t.salva("1a-luta-gaveta.svg", "Arranjo A: gaveta (o que eu sugiro)", [
        ("Um arco só, com 4 casas", "Aqui, as máquinas do Rudeus."),
        ("O botão do cristal vira o arco", "Aparecem as 4 magias da Mine."),
        ("Vida e troca de herói no alto", "Os polegares não cobrem os rostos.")])


def luta_b():
    t = Tela()
    t.fundo("fundo-luta")
    t.alvo(900, 274, 50, alto=104)
    t.direcional(dx=36, dy=-26)
    dupla(t)
    t.abre('opacity=".4"')
    t.martelo(*PRINCIPAL)
    t.botao(*ESQUIVA, 44, "esquiva", MENTA)
    t.botao(*ESCUDO, 44, "escudo", OURO)
    t.botao(1394, 396, 46, "infusao", "#c98bff")
    t.fecha()
    c = (1248, 486)
    t(f'<circle cx="{c[0]}" cy="{c[1]}" r="206" fill="{TINTA}" opacity=".6"/><circle cx="{c[0]}" cy="{c[1]}" r="206" fill="none" stroke="{OURO}" stroke-width="3" opacity=".7"/>')
    for k, a in enumerate((195, 145, 95, 45)):
        t.maquina(*polar(c, 143, a), tam=106 if k == 1 else 86, **MAQUINAS[k])
    t.botao(*c, 46, "engrenagem", OURO, .85)
    fim = polar(c, 70, 145)
    t.dedo(round(fim[0]), round(fim[1]), c)
    t.topo()
    t.salva("1b-luta-rodas.svg", "Arranjo B: duas rodas", [
        ("Só 5 botões fixos na direita", "É a tela mais limpa das três."),
        ("Segure a engrenagem ou o cristal", "A roda abre em volta do dedo."),
        ("Contra: a espera fica escondida", "Só se vê com a roda aberta.")])


def luta_c():
    t = Tela()
    t.fundo("fundo-luta")
    t.alvo(900, 274, 50, alto=104)
    j = (236, 560)
    t.direcional(*j, dx=36, dy=-26)
    for k, a in enumerate((94, 64, 34, 5)):
        t.maquina(*polar(j, 212, a), tam=84, **MAQUINAS[k])
    t.retrato(118, 86, 54, "rudeus", .82)
    t.retrato(1306, 70, 38, "mine", 1)
    t.martelo(*PRINCIPAL)
    t.botao(*ESQUIVA, 44, "esquiva", MENTA)
    t.botao(*ESCUDO, 44, "escudo", OURO)
    for p, m in zip(ARCO, MAGIAS):
        t.magia(*p, *m)
    t.topo()
    t.salva("1c-luta-dois-lados.svg", "Arranjo C: um kit em cada lado", [
        ("Rudeus à esquerda, Mine à direita", "Igual à HUD do computador."),
        ("Nada escondido", "As 8 casas ficam sempre à vista."),
        ("Contra: 11 botões na luta", "Para mirar, solta-se o direcional.")])


def explorar():
    t = Tela()
    t.fundo("fundo-explorar")
    t.titulo("O canal")
    t.direcional(alfa=.42)
    t.abre('opacity=".5"')
    t.martelo(*PRINCIPAL, r=70)
    t.botao(*ESQUIVA, 40, "esquiva", MENTA)
    t.fecha()
    t.abre('opacity=".62"')
    t.aba(*ABA, "magia", 36)
    t.fecha()
    t.abre('opacity=".75"')
    t.topo()
    t.fecha()
    t.salva("2-explorar.svg", "Sem luta: quase nada na tela", [
        ("O kit some 6 s depois da luta", "Mesmo tempo da HUD atual."),
        ("Botões ficam pela metade", "Discretos, mas o dedo ainda os acha."),
        ("Tocar no lado direito acorda tudo", "O título fica 2,75 s e sai.")])


def mirar():
    t = Tela()
    t.fundo("fundo-mirar")
    t('<rect width="1600" height="720" fill="url(#lento)"/>')
    t('<path d="M775 322Q700 262 640 258" fill="none" stroke="#dffcff" stroke-width="5" stroke-dasharray="3 14" stroke-linecap="round"/>')
    # quanto cabe, em cima da máquina
    x, y = 520, 104
    t(f'<rect x="{x - 14}" y="{y - 34}" width="250" height="68" rx="16" fill="{TINTA}" opacity=".78"/>')
    t.selo("s_carga", x + 22, y, 11, 56)
    for i in range(15):
        cor = "#ffd25a" if i < 5 else "#1a2a44"
        t(f'<rect x="{x + 58 + i * 11}" y="{y - 13}" width="9" height="26" rx="2" fill="{cor}" stroke="{TINTA}"/>')
    t.direcional(alfa=.45)
    t.botao(424, 560, 52, "i_gira", OURO, .8, 62)
    dupla(t)
    # o martelo vira a lixeira da mira
    t(f'<circle cx="{PRINCIPAL[0]}" cy="{PRINCIPAL[1]}" r="78" fill="#3a0f12" fill-opacity=".82" stroke="{VERMELHO}" stroke-width="4" stroke-dasharray="14 10"/>')
    t.pic("i_cancela", *PRINCIPAL, 74)
    t.gaveta("maquina", alfas=(0, .45, .45, .45))
    p = ARCO[0]
    fim = (round(p[0] - 100), round(p[1] - 52))
    t.maquina(*p, foto="carro", tam=100)
    t.dedo(*fim, p)
    t.salva("3-mirar-maquina.svg", "Chamar máquina: segurar, arrastar, soltar", [
        ("Arraste a casa, o fantasma segue", "O dedo não cobre a mira."),
        ("O tempo fica lento, como no PC", "O polegar esquerdo gira a máquina."),
        ("O martelo vira o X", "Solte em cima dele para desistir.")])


def mine():
    t = Tela()
    t.fundo("fundo-mine")
    o, d = (482, 392), (1004, 486)
    a = math.atan2(d[1] - o[1], d[0] - o[0])
    L = math.hypot(d[0] - o[0], d[1] - o[1])
    pts = [o] + [(o[0] + L * math.cos(a + math.radians(k)), o[1] + L * math.sin(a + math.radians(k)) * 1.0) for k in range(-13, 14, 2)]
    t(f'<polygon points="{" ".join(f"{x:.0f},{y:.0f}" for x, y in pts)}" fill="{COR["gelo"]}" fill-opacity=".3" stroke="#e6fbff" stroke-width="4" stroke-linejoin="round"/>')
    t.pic("gelo", d[0] - 76, d[1] - 14, 74)
    t.direcional(dx=0, dy=0, alfa=.8)
    dupla(t, "mine", vr=1, vm=.9)
    t(f'<circle cx="{PRINCIPAL[0]}" cy="{PRINCIPAL[1]}" r="60" fill="#000" opacity=".25"/>')
    t.magia(*PRINCIPAL, "dardo", "fogo", 150)
    t.botao(*ESQUIVA, 44, "esquiva", MENTA)
    t.magia(*ARCO[1], "dardo", "terra", 92, .6)
    t.magia(*ARCO[2], "sopro", "gelo", 104, apertado=True)
    t.magia(*ARCO[3], "onda", "agua", 92, .6)
    t.aba(*ABA, "maquina")
    p = ARCO[2]
    t.dedo(round(p[0] + 60), round(p[1] + 22), p)
    t.topo()
    t.salva("4-mine-mirando.svg", "Com a Mine: cada magia é um botão que mira", [
        ("Toque: lança no alvo mais perto", "Segurar repete."),
        ("Arraste: você escolhe a direção", "Para o rio, as raízes e o vento."),
        ("A magia 1 é o botão grande", "As outras três ficam no arco.")])


def pedir():
    t = Tela()
    t.fundo("fundo-pedir")
    m = (944, 404)
    t.alvo(*m, 118, 62, OURO, 96)
    t(f'<path d="M850 372Q890 330 {m[0] - 10} {m[1] - 20}" fill="none" stroke="{COR["fogo"]}" stroke-width="6" stroke-dasharray="3 15" stroke-linecap="round"/>')
    t.pic("fogo", m[0], m[1] - 142, 58)
    t.direcional(dx=30, dy=-30)
    dupla(t)
    base_rudeus(t, "magia", alfas=(0, 1, 1, 1))
    p = ARCO[0]
    fim = (round(p[0] - 112), round(p[1] - 60))
    t.magia(*p, "dardo", "fogo", 102, apertado=True)
    t.dedo(*fim, p)
    t.topo()
    t.salva("5-pedir-magia.svg", "Rudeus pede magia: arco virado", [
        ("O mesmo arco, do outro lado", "O martelo continua no lugar."),
        ("Mire na máquina e solte", "É o Shift do teclado: ela leva o fogo."),
        ("Toque simples vai no inimigo", "A Mine mira sozinha.")])


def fuga():
    t = Tela()
    t.fundo("fundo-fuga")
    t.alvo(780, 206, 86, 84, VERMELHO, 118)
    y = 560
    t(f'<rect x="84" y="{y - 58}" width="340" height="116" rx="58" fill="{TINTA}" fill-opacity=".42" stroke="{CREME}" stroke-width="3" stroke-opacity=".55"/>')
    for x, s in ((122, 1), (386, -1)):
        t(f'<path d="M{x + 9 * s} {y - 16}L{x - 7 * s} {y}L{x + 9 * s} {y + 16}" fill="none" stroke="{CREME}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>')
    t(f'<circle cx="312" cy="{y}" r="50" fill="{CREME}" fill-opacity=".3" stroke="{CREME}" stroke-width="3"/>')
    t.pic("i_volante", 312, y, 76)
    dupla(t, vr=1, vm=1)
    t(f'<rect x="318" y="60" width="164" height="22" rx="11" fill="{TINTA}"/><rect x="321" y="63" width="112" height="16" rx="8" fill="#7af0c0"/>')
    t.pic("carro", 518, 70, 62, extra='clip-path="circle(46%)"')
    t.magia(*PRINCIPAL, "dardo", "fogo", 150)
    for p, q in zip(ARCO[1:], MAGIAS[1:]):
        t.magia(*p, *q)
    t.fala("rudeus", "Rudeus", "Eu olho pra frente, você pra trás!", 16, 958, 480)
    t.topo(False)
    t.salva("6-fuga.svg", "Fuga: um polegar dirige, o outro atira", [
        ("O direcional vira volante", "O carro acelera sozinho."),
        ("Só as magias da Mine na direita", "Com a Caldeira já na mira."),
        ("A fala sobe para o alto", "O carro fica livre embaixo.")])


def chefe():
    t = Tela()
    t.fundo("fundo-chefe")
    t('<rect width="1600" height="720" fill="url(#borda)"/>')
    for k, (nome, v) in enumerate((("p_punho", .7), ("p_punho", 0), ("boca", .55), ("p_placa", .8), ("p_fornalha", 1))):
        x = 800 + (k - 2) * 82
        t(f'<g opacity="{1 if v else .4}"><path d="M{x - 20} 18H{x + 30}a6 6 0 0 1 6 6V72a16 16 0 0 1 -16 16H{x - 30}a6 6 0 0 1 -6 -6V34a16 16 0 0 1 16 -16Z" fill="#0b1424" fill-opacity=".84" stroke="{OURO if k == 2 else "#5b6b84"}" stroke-width="{4 if k == 2 else 2}"/>')
        t.pic(nome, x, 45, 48 if nome == "boca" else 50, extra='clip-path="circle(49%)"' if nome == "boca" else "")
        if v:
            t(f'<rect x="{x - 28}" y="74" width="56" height="8" rx="3" fill="{TINTA}"/><rect x="{x - 27}" y="75" width="{54 * v}" height="6" rx="3" fill="#ff6a4a"/>')
        else:
            t.pic("i_cancela", x, 50, 36)
        t.fecha()
    t.direcional(dx=-42, dy=20)
    dupla(t, vr=.22, vm=.55, cr=True, cm=True)
    base_rudeus(t, maquinas=[dict(foto="carro", espera=(.8, 11)), *MAQUINAS[1:]])
    t.topo()
    t.salva("7-chefe-e-perigo.svg", "Chefe, com o Rudeus em perigo", [
        ("Ferido ganha um frasco no retrato", "Toque no de quem você quer curar."),
        ("Partes da Caldeira no alto", "O centro da tela continua livre."),
        ("Borda vermelha abaixo de 35%", "O celular vibra nos golpes fortes.")])


def tudo():
    t = Tela()
    t.fundo("fundo-luta", .42)
    t.direcional()
    dupla(t, na=(82, 11), no=(100, 87))
    base_rudeus(t, custo=True)
    t.botao(*SUBIR, 42, "i_volante", OURO)
    t.botao(*MOCHILA, 36, "i_mochila", CREME)
    t.topo()
    for x, y, s, l in ((250, 676, "Andar", "middle"), (1410, 634, "Martelo", "middle"), (1290, 710, "Esquiva", "middle"), (1500, 550, "Escudo", "middle"),
                       (1108, 712, "Subir", "middle"), (1006, 610, "Recolher", "middle"), (1410, 126, "Oficina e Grimório", "middle"), (1500, 316, "Magias", "middle"),
                       (302, 78, "Trocar de herói", "start")):
        t.rotulo(x, y, s, l)
    t.salva("8-ver-tudo.svg", "Ver tudo: o Q do teclado", [
        ("Toque no retrato grande", "Mostra tudo por 4 s, ou até tocar."),
        ("Número dentro do ícone", "Vida, Carga, mana e custo."),
        ("O nome fica no próprio botão", "No lugar da lista de comandos.")])


def painel(t, x, y, w, h, cor="#101a2b", borda="#344358", grosso=2):
    t(f'<path d="M{x + 16} {y}H{x + w - 6}a6 6 0 0 1 6 6V{y + h - 16}a16 16 0 0 1 -16 16H{x + 6}a6 6 0 0 1 -6 -6V{y + 16}a16 16 0 0 1 16 -16Z" fill="{cor}" stroke="{borda}" stroke-width="{grosso}"/>')


def abas(t, livro):
    """Voltar, as duas mesas e os quatro projetos ou magias."""
    t('<rect width="1600" height="720" fill="#0d1b2f"/><rect width="1600" height="92" fill="#070f1e"/>')
    for x, quem, on in ((56, "rudeus", not livro), (146, "mine", livro)):
        painel(t, x, 10, 82, 74, ("#3a2438" if livro else "#35303a") if on else "#101a2b", (ROSA if livro else OURO) if on else "#344358", 3 if on else 2)
        t.pic(quem, x + 41, 47, 62, extra=f'opacity="{1 if on else .55}"')
    for k in range(4):
        x = 262 + k * 118
        on = k == (2 if livro else 0)
        painel(t, x, 10, 108, 74, ("#3a2438" if livro else "#35303a") if on else "#101a2b", (ROSA if livro else OURO) if on else "#344358", 3 if on else 2)
        if livro:
            t.pic(MAGIAS[k][0], x + 48, 48, 56)
            t.pic(MAGIAS[k][1], x + 76, 62, 32)
        else:
            t.pic(("carro", "m_bombarda", "m_punho", "m_muralha")[k], x + 54, 47, 66, extra='clip-path="circle(48%)"' if k == 0 else "")
    painel(t, 1392, 10, 152, 74, "#143a3a", MENTA, 3)
    t.pic("certo", 1424, 47, 42)
    t.texto(1490, 55, "Pronto", 25)
    painel(t, 1296, 10, 84, 74)
    t.pic("desfaz", 1338, 47, 42)


def peca(t, x, y, nome, falta, total, rotulo, na_mao=False, w=112):
    painel(t, x, y, w, 118, "#35303a" if na_mao else "#101a2b", OURO if na_mao else "#344358", 3 if na_mao else 2)
    t.pic(nome, x + w / 2, y + 48, 82, extra=f'opacity="{1 if falta else .35}"')
    t(f'<rect x="{x + w - 48}" y="{y + 6}" width="42" height="25" rx="7" fill="{TINTA}" fill-opacity=".85"/>')
    t.texto(x + w - 27, y + 25, f"{falta}/{total}", 18, CREME if falta else "#ff786e")
    t.texto(x + w / 2, y + 107, rotulo, 17, CREME if falta else CINZA)


def grupos(t, icones, ligado):
    for k, n in enumerate(icones):
        y = 112 + k * 112
        if k == ligado:
            t(f'<rect x="44" y="{y}" width="92" height="100" rx="14" fill="#35303a" stroke="{OURO}" stroke-width="3"/>')
        t.pic(n, 90, y + 50, 62, extra=f'opacity="{1 if k == ligado else .5}"')


def ficha(t, nome, selo, custo, linhas):
    """A peça na mão, embaixo da gaveta."""
    painel(t, 152, 392, 236, 132)
    t.texto(170, 430, nome, 24, lado="start", letra="t")
    t.selo(selo, 356, 424, custo, 46)
    for k, l in enumerate(linhas):
        t.texto(170, 466 + k * 28, l, 18, CINZA, "start")


def oficina(tocar):
    t = Tela()
    abas(t, False)
    t(f'<svg x="470" y="96" width="700" height="624" viewBox="0 0 536 478" preserveAspectRatio="xMidYMid meet"><use href="#{t.imagem("bancada")}" transform="scale(5.36 4.78)"/></svg>')
    grupos(t, ("p_bloco", "p_roda", "p_serra", "p_canhao", "p_ima"), 2)
    for k, (n, f, q, r) in enumerate((("p_serra", 0, 1, "Serra"), ("p_espinhos", 2, 2, "Espinhos"), ("p_punho", 1, 1, "Punho"), ("p_mola", 1, 2, "Mola"))):
        peca(t, 152 + (k % 2) * 124, 112 + (k // 2) * 130, n, f, q, r, n == "p_espinhos" and not tocar)
    # resumo
    painel(t, 1196, 112, 348, 384)
    t.texto(1220, 156, "Carro da dupla", 27, letra="t", lado="start")
    for y, n, v, cor, s in ((190, "s_carga", 13 / 16 if not tocar else 11 / 16, OURO, "13/16" if not tocar else "11/16"), (238, "s_vida", .69, VERDE, "690")):
        t.pic(n, 1238, y, 38)
        t(f'<rect x="1266" y="{y - 8}" width="180" height="16" rx="8" fill="#26374f"/><rect x="1266" y="{y - 8}" width="{180 * v:.0f}" height="16" rx="8" fill="{cor}"/>')
        t.texto(1530, y + 7, s, 20, lado="end")
    for k, (n, a, b) in enumerate((("p_serra", "Serra", "ao encostar"), ("p_roda", "4 Rodas", "levam à briga"), ("p_fornalha", "Fornalha", "protegida"))):
        t.pic(n, 1244, 300 + k * 66, 56)
        t.texto(1284, 296 + k * 66, a, 20, lado="start")
        t.texto(1284, 320 + k * 66, b, 17, CINZA, "start")
    # ferramentas da bancada, na mão direita
    for x, n, on, r in ((1246, "espelho", True, "Espelho"), (1370, "i_gira", False, "Virar"), (1494, "lixo", False, "Limpar")):
        if tocar and r == "Virar":
            continue
        t(f'<circle cx="{x}" cy="566" r="46" fill="{"#35303a" if on else NOITE}" stroke="{OURO if on else "#344358"}" stroke-width="3"/>')
        if n == "espelho":
            t(f'<path d="M{x} 538V594" stroke="{CREME}" stroke-width="3" stroke-dasharray="7 6"/><path d="M{x - 9} 548V584L{x - 32} 584Z" fill="{OURO}"/><path d="M{x + 9} 548V584L{x + 32} 584Z" fill="none" stroke="{OURO}" stroke-width="3"/>')
        elif n == "lixo":
            t(f'<path d="M{x - 20} 552H{x + 20}M{x - 8} 552V544H{x + 8}V552M{x - 15} 552L{x - 11} 588H{x + 11}L{x + 15} 552" fill="none" stroke="{CREME}" stroke-width="4" stroke-linejoin="round" stroke-linecap="round"/>')
        else:
            t.pic(n, x, 566, 54)
        t.texto(x, 640, r, 18, CINZA)
    if tocar:
        ficha(t, "Serra", "s_carga", 3, ("Corta quem encosta.", "Escudo gasta a lâmina."))
        # a serra escolhida, com o balão
        t(f'<ellipse cx="986" cy="534" rx="112" ry="78" fill="none" stroke="{CREME}" stroke-width="5" stroke-dasharray="16 10"/>')
        x, y = 944, 312
        t(f'<path d="M{x - 112} {y}h224a18 18 0 0 1 18 18v72a18 18 0 0 1 -18 18h-94l-18 24l-18 -24h-94a18 18 0 0 1 -18 -18v-72a18 18 0 0 1 18 -18Z" fill="{TINTA}" fill-opacity=".95" stroke="{OURO}" stroke-width="3"/>')
        t.pic("i_gira", x - 66, y + 44, 56)
        t.texto(x - 66, y + 96, "Virar", 18)
        t.pic("i_mochila", x + 62, y + 44, 60)
        t.texto(x + 62, y + 96, "Tirar", 18)
        t.dedo(1010, 548)
        t.salva("9b-oficina-tocar.svg", "Oficina: tocar numa peça já montada", [
            ("O balão troca o clique direito", "Virar e Tirar, ao lado da peça."),
            ("Com o espelho, a gêmea vai junto", "Como no computador."),
            ("Segurar e puxar também tira", "A peça volta para a gaveta.")])
        return
    ficha(t, "Espinhos", "s_carga", 2, ("Furam quem encosta.", "Não se ferem ao bater."))
    t(f'<path d="M812 420L890 388L958 426L875 459Z" fill="{MENTA}" fill-opacity=".5" stroke="{MENTA}" stroke-width="5" stroke-linejoin="round"/>')
    dedo = (1072, 396)
    t(f'<path d="M392 170Q800 90 {dedo[0]} {dedo[1]}" fill="none" stroke="#fff" stroke-width="5" stroke-dasharray="3 16" stroke-linecap="round" opacity=".6"/>')
    t(f'<path d="M1010 300L904 408" stroke="{MENTA}" stroke-width="5" stroke-dasharray="9 9"/>')
    t.pic("p_espinhos", 1072, 252, 132)
    t.dedo(*dedo)
    t.salva("9a-oficina-arrastar.svg", "Oficina: arrastar a peça até a face", [
        ("A peça flutua acima do dedo", "A face onde encaixa acende."),
        ("Grupos no canto, peças grandes", "Cabe o arsenal inteiro, sem rolar."),
        ("Um dedo gira, dois aproximam", "Começando fora das peças.")])


def grimorio():
    t = Tela()
    abas(t, True)
    grupos(t, ("agua", "dardo", "pulso", "ampliar"), 0)
    for k, (n, f, r) in enumerate((("fogo", 0, "Fogo"), ("agua", 0, "Água"), ("terra", 0, "Terra"), ("ar", 1, "Ar"))):
        peca(t, 152 + (k % 2) * 124, 112 + (k // 2) * 130, n, f, 1, r, n == "ar")
    c, e = (800, 392), 1.13
    casa = lambda q, r: (c[0] + 142 * e * (q + r / 2), c[1] + 123 * e * r)
    for r in (262, 252):
        t(f'<circle cx="{c[0]}" cy="{c[1]}" r="{r * 1.02:.0f}" fill="none" stroke="#9a8a78" stroke-width="2" opacity=".35"/>')
    hexa = lambda p, w: " ".join(f"{p[0] + w * math.sin(math.radians(60 * i)):.1f},{p[1] - w * math.cos(math.radians(60 * i)):.1f}" for i in range(6))
    for q, r in ((1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)):
        t(f'<polygon points="{hexa(casa(q, r), 88)}" fill="#13253f" stroke="#35496a" stroke-width="3"/>')
    forma, agua, ar = casa(1, 0), casa(0, 1), casa(1, -1)

    def liga(a, b, cor):
        t(f'<path d="M{a[0]:.0f} {a[1]:.0f}L{b[0]:.0f} {b[1]:.0f}" stroke="{cor}" stroke-width="15" opacity=".45"/><path d="M{a[0]:.0f} {a[1]:.0f}L{b[0]:.0f} {b[1]:.0f}" stroke="{cor}" stroke-width="7" stroke-dasharray="1 14" stroke-linecap="round"/>')
    liga(c, forma, ROSA)
    liga(agua, forma, COR["gelo"])
    liga(ar, forma, COR["gelo"])
    t(f'<polygon points="{hexa(forma, 78)}" fill="#1d3a4c" stroke="{COR["gelo"]}" stroke-width="4"/>')
    t.pic("sopro", forma[0], forma[1] - 8, 76)
    t(f'<circle cx="{forma[0] + 46}" cy="{forma[1] - 50}" r="30" fill="#0b1424" stroke="{COR["gelo"]}" stroke-width="3"/>')
    t.pic("gelo", forma[0] + 46, forma[1] - 50, 42)
    t.texto(forma[0], forma[1] + 54, "Gelo", 18, COR["gelo"])
    losango = lambda p, cor, a: t(f'<path d="M{p[0]:.0f} {p[1] - 64:.0f}L{p[0] + 55:.0f} {p[1]:.0f}L{p[0]:.0f} {p[1] + 64:.0f}L{p[0] - 55:.0f} {p[1]:.0f}Z" fill="#14273f" fill-opacity="{a}" stroke="{cor}" stroke-width="4" stroke-opacity="{a}"/>')
    losango(agua, COR["agua"], 1)
    t.pic("agua", *agua, 58)
    t(f'<polygon points="{hexa(ar, 84)}" fill="{MENTA}" fill-opacity=".14" stroke="{MENTA}" stroke-width="5"/>')
    t(f'<circle cx="{c[0]}" cy="{c[1]}" r="74" fill="#0b1424" stroke="{ROSA}" stroke-width="4"/>')
    t.pic("r_mine", *c, 128, extra='clip-path="circle(49%)"')
    # resumo
    painel(t, 1196, 112, 348, 384)
    t(f'<circle cx="1370" cy="206" r="96" fill="{COR["gelo"]}" opacity=".18" filter="url(#brilho)"/>')
    t.pic("sopro", 1356, 200, 116)
    t.pic("gelo", 1422, 242, 60)
    t.texto(1370, 316, "Sopro de Gelo", 28, letra="t")
    t.pic("s_mana", 1238, 356, 38)
    t(f'<rect x="1266" y="348" width="180" height="16" rx="8" fill="#26374f"/><rect x="1266" y="348" width="42" height="16" rx="8" fill="#5ab8ff"/>')
    t.texto(1530, 363, "14", 20, lado="end")
    for k, s in enumerate(("Congela o rio por 10 s", "Congela e empurra inimigos")):
        t.pic("gelo", 1238, 412 + k * 44, 30)
        t.texto(1266, 419 + k * 44, s, 19, lado="start")
    t(f'<circle cx="1494" cy="566" r="46" fill="{NOITE}" stroke="#344358" stroke-width="3"/><path d="M1474 552H1514M1486 552V544H1502V552M1479 552L1483 588H1505L1509 552" fill="none" stroke="{CREME}" stroke-width="4" stroke-linejoin="round" stroke-linecap="round"/>')
    t.texto(1494, 640, "Limpar", 18, CINZA)
    ficha(t, "Ar", "s_mana", 3, ("Empurra e espalha fogo.", "Com Água, vira Gelo."))
    dedo = (round(ar[0] - 40), round(ar[1] + 66))
    t(f'<path d="M332 300Q620 360 {dedo[0]} {dedo[1]}" fill="none" stroke="#fff" stroke-width="5" stroke-dasharray="3 16" stroke-linecap="round" opacity=".6"/>')
    losango((ar[0], ar[1] - 14), COR["ar"], 1)
    t.pic("ar", ar[0], ar[1] - 14, 60)
    t.dedo(*dedo)
    t.salva("10-grimorio.svg", "Grimório: arrastar o cristal até a casa", [
        ("Mesma mão da Oficina", "Aprendeu uma, sabe a outra."),
        ("O resultado aparece antes de soltar", "Aqui, Água e Ar já dão Gelo."),
        ("Toque na peça para tirar", "Ou arraste para fora do círculo.")])


def medidas():
    t = Tela()
    t.fundo("fundo-luta", .74)
    t('<defs><radialGradient id="alcE" gradientUnits="userSpaceOnUse" cx="60" cy="760" r="620"><stop offset=".62" stop-color="#4fd08a" stop-opacity=".42"/><stop offset=".85" stop-color="#ffc64a" stop-opacity=".26"/><stop offset="1" stop-color="#ffc64a" stop-opacity="0"/></radialGradient>'
      '<radialGradient id="alcD" gradientUnits="userSpaceOnUse" cx="1540" cy="760" r="620"><stop offset=".62" stop-color="#4fd08a" stop-opacity=".42"/><stop offset=".85" stop-color="#ffc64a" stop-opacity=".26"/><stop offset="1" stop-color="#ffc64a" stop-opacity="0"/></radialGradient></defs>'
      '<rect width="800" height="720" fill="url(#alcE)"/><rect x="800" width="800" height="720" fill="url(#alcD)"/>')
    t(f'<rect x="44" y="16" width="1512" height="682" rx="30" fill="none" stroke="{MENTA}" stroke-width="3" stroke-dasharray="14 10" opacity=".8"/>')
    t.abre('opacity=".62"')
    t.direcional()
    dupla(t)
    base_rudeus(t, maquinas=[dict(foto=m["foto"]) for m in MAQUINAS])
    t.botao(*SUBIR, 42, "i_volante", OURO)
    t.botao(*MOCHILA, 36, "i_mochila", CREME)
    t.topo()
    t.fecha()

    def cota(x, y, s):
        w = len(s) * 11.5 + 20
        t(f'<rect x="{x - w / 2:.1f}" y="{y - 19}" width="{w:.1f}" height="30" rx="7" fill="{CREME}"/>')
        t.texto(x, y + 3, s, 19, TINTA, extra='font-weight="700"')
    for p, r, s in ((PRINCIPAL, 78, "15 mm"), (ARCO[0], 45, "8,5"), (ESQUIVA, 44, "8,3"), (ESCUDO, 44, "8,3"), (ARCO[2], 45, "8,5"), (ABA, 40, "7,5"), (SUBIR, 42, "7,9"), ((118, 86), 54, "10"), ((248, 70), 38, "7,2"), ((1514, 58), 38, "7,2"), ((250, 530), 104, "20 mm")):
        t(f'<circle cx="{p[0]:.0f}" cy="{p[1]}" r="{r}" fill="none" stroke="{CREME}" stroke-width="3"/>')
        cota(round(p[0]), round(p[1]), s)
    t(f'<rect x="500" y="110" width="560" height="470" rx="26" fill="none" stroke="{OURO}" stroke-width="3" stroke-dasharray="6 12"/>')
    t.texto(780, 160, "A luta acontece aqui", 28, OURO)
    t.texto(780, 194, "nada fixo neste espaço", 20, CINZA)
    t.texto(250, 392, "O direcional nasce", 20)
    t.texto(250, 418, "onde o polegar tocar", 20)
    t.salva("11-medidas.svg", "Medidas num celular de 6,5 polegadas", [
        ("Verde: o polegar chega fácil", "Amarelo: chega esticando."),
        ("Botão de luta com 8 mm ou mais", "Apple e Google pedem de 7 a 8 mm."),
        ("Tracejado: fora do furo da câmera", "E da barra do sistema, embaixo.")])


def camera():
    t = Tela()
    t.abre('transform="translate(-400 0)"')
    t.fundo("fundo-longe")
    t.fecha()
    t('<defs><clipPath id="meio"><rect x="800" width="800" height="720"/></clipPath></defs><g clip-path="url(#meio)"><g transform="translate(396 0)">')
    t.fundo("fundo-perto")
    t.fecha()
    t.fecha()
    t(f'<path d="M800 0V720" stroke="{CREME}" stroke-width="6"/>')
    t.rotulo(400, 60, "Hoje: herói de 7 mm")
    t.rotulo(1200, 60, "Mais perto: herói de 9,5 mm")
    t.salva("12-camera.svg", "Câmera mais perto no celular", [
        ("As lutas a pé usam a da direita", "Chefe e fuga ficam como hoje."),
        ("O rato e o virote ficam legíveis", "A tela tem só 7 cm de altura."),
        ("Contra: vê-se menos em volta", "Setas na borda avisam quem está fora.")])


def main():
    (AQUI / "svg").mkdir(exist_ok=True)
    for f in (luta_a, luta_b, luta_c, explorar, mirar, mine, pedir, fuga, chefe, tudo, lambda: oficina(False), lambda: oficina(True), grimorio, medidas, camera):
        f()
    galeria()


def galeria():
    """index.html: as telas sem a moldura, para ver no celular em tamanho real."""
    grupos = (("arranjos", "Escolha um arranjo", "A mesma luta, três jeitos de guardar as 4 máquinas e as 4 magias.", "1"),
              ("situacoes", "Cada situação no arranjo A", "Servem também para o B e o C: só o arco muda de lugar.", "2345678"),
              ("mesas", "Oficina e Grimório", "As duas funcionam arrastando, com o jogo pausado.", "9g"),
              ("medidas", "Tamanho na mão", "Num celular de 6,5 polegadas, deitado.", "m"))
    chave = lambda a: "g" if a.startswith("10") else "m" if a[:2] in ("11", "12") else a[0]
    html = ""
    for ident, nome, sub, quais in grupos:
        telas = "".join(
            f'<figure><button class="tela" aria-label="Abrir em tela cheia: {t}"><img src="svg/{a}" alt="{t}" loading="lazy"></button>'
            f'<figcaption><h3>{t}</h3><ul>{"".join(f"<li><b>{x}.</b> {y}</li>" for x, y in n)}</ul></figcaption></figure>'
            for a, t, n in FEITOS if chave(a) in quais)
        html += f'<section id="{ident}"><h2>{nome}</h2><p>{sub}</p><div class="grade">{telas}</div></section>'
    (AQUI / "index.html").write_text((AQUI / "fontes/pagina.html").read_text().replace("%%telas%%", html))


if __name__ == "__main__":
    main()
