"""python3 tools/controles.py

Prepara os desenhos dos controles, de `prototipos/controles` para `assets/ui/controles`:

- `xbox.png`, `playstation.png` e `nintendo.png`: o corpo de cada um, sem o fundo verde e
  com o lugar das alavancas vazio, que elas são peças à parte e se mexem.
- `alavanca.png` e `gatilho.png`: as peças que se mexem.
- `botoes.png`: a folha dos botões, a mesma nas dicas do jogo e na tela de controles.
  Cada casa tem 96 × 64. Uma fileira por controle, e a última é o mouse. A ordem das
  colunas é a de `glyphs.rs`.
- `aparelhos.png`: cada aparelho inteiro em miniatura, para dizer quem joga com o quê. São
  casas de 192 × 128: os três controles, o teclado e o celular.

Precisa de Pillow e do Rsvg (`python3-gi gir1.2-rsvg-2.0`), que o Ubuntu já traz.
"""

import io
from pathlib import Path

import cairo
import gi
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

gi.require_version("Rsvg", "2.0")
from gi.repository import Rsvg  # noqa: E402

RAIZ = Path(__file__).resolve().parents[1]
FONTES = RAIZ / "prototipos/controles"
SAIDA = RAIZ / "assets/ui/controles"
LETRA = RAIZ / "assets/fonts/SpaceGrotesk-Bold.ttf"
SAIDA.mkdir(parents=True, exist_ok=True)

# Tudo se desenha quatro vezes maior e encolhe no fim, para a beirada sair lisa.
Z = 4
CONTORNO = "#10162b"
CREME = "#fff2d8"
OURO = "#f7c576"


# ---------- corpos ----------
# Lugar das alavancas no desenho original de 1264 × 848, e o raio do poço de cada uma.
ALAVANCAS = {
    "xbox": ([(320.5, 290), (783, 471.5)], 73),
    "playstation": ([(454.5, 445), (811, 445)], 69),
    "nintendo": ([(320.5, 306), (789.5, 477)], 76),
}
# Botões que no original não são redondos: somem, e a folha de botões os cobre.
TAPAR = {"nintendo": ([(946, 230.5), (862.5, 310), (1028, 310), (946, 392)], 60)}


def recorta(nome):
    img = Image.open(FONTES / f"{nome}.png").convert("RGB")
    r, g, b = img.split()
    outros = ImageChops.lighter(r, b)
    verde = ImageChops.subtract(g, outros)
    alfa = verde.point(lambda v: 255 if v < 50 else max(0, 255 - (v - 50) * 255 // 110))
    # Na beirada o verde do fundo mancha a tinta: ali ele não passa dos outros dois.
    g = Image.composite(g, ImageChops.darker(g, outros), alfa.point(lambda v: 255 * (v == 255)))
    img = Image.merge("RGB", (r, g, b))
    img = tapa(img, nome)
    pocos, raio = ALAVANCAS[nome]
    for x, y in pocos:
        poco(img, x, y, raio)
    img.putalpha(alfa)
    return img


# Um ponto dentro do botão de ombro da esquerda. O da direita é o espelho.
OMBROS = {"xbox": (370, 90), "playstation": (300, 88), "nintendo": (330, 98)}


def ombro_aceso(img, nome):
    """O botão de ombro, dourado: a mancha de cor que o contorno fecha."""
    img = img.convert("RGB")
    marca = img.copy()
    ImageDraw.floodfill(marca, OMBROS[nome], (255, 0, 255), thresh=44)
    r, g, b = marca.split()
    igual = [c.point(lambda v, a=a: 255 * (v == a)) for c, a in ((r, 255), (g, 0), (b, 255))]
    forma = ImageChops.multiply(ImageChops.multiply(igual[0], igual[1]), igual[2])
    forma = forma.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1))
    caixa = forma.getbbox()
    luz = Image.linear_gradient("L").resize((caixa[2] - caixa[0], caixa[3] - caixa[1]))
    luz = Image.merge("RGB", [luz.point(lambda v, a=a, b=b: a + (b - a) * v // 255)
                              for a, b in ((255, 240), (233, 169), (176, 74))])
    luz.putalpha(forma.crop(caixa))
    return luz, caixa


def leve(img):
    """Paleta de 256 cores: um terço do tamanho, sem diferença que se veja."""
    return img.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.FLOYDSTEINBERG)


def tapa(img, nome):
    """Cobre um botão com a cor do corpo ao lado dele."""
    lugares, raio = TAPAR.get(nome, ([], 0))
    for x, y in lugares:
        cor = img.getpixel((int(x), int(y - raio - 4)))
        mancha = Image.new("L", img.size, 0)
        ImageDraw.Draw(mancha).ellipse((x - raio, y - raio, x + raio, y + raio), fill=255)
        mancha = mancha.filter(ImageFilter.GaussianBlur(2))
        img = Image.composite(Image.new("RGB", img.size, cor), img, mancha)
    return img


def poco(img, x, y, r):
    """O buraco escuro em que a alavanca anda, no lugar da que veio desenhada."""
    disco = Image.new("L", (int(r * 2) * Z, int(r * 2) * Z), 0)
    lado = disco.size[0]
    ImageDraw.Draw(disco).ellipse((0, 0, lado - 1, lado - 1), fill=255)
    fundo = Image.radial_gradient("L").resize(disco.size)
    fundo = Image.merge("RGB", [fundo.point(lambda v, a=a, b=b: a + (b - a) * v // 255)
                                for a, b in ((30, 8), (34, 11), (52, 26))])
    menor = (int(r * 2), int(r * 2))
    img.paste(fundo.resize(menor, Image.LANCZOS), (round(x - r), round(y - r)),
              disco.resize(menor, Image.LANCZOS))


# ---------- vetor ----------
def pinta(svg, largura, altura):
    """Um SVG na medida dada, quatro vezes maior."""
    texto = (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{largura}" height="{altura}" '
        f'viewBox="0 0 {largura} {altura}" stroke-linejoin="round" stroke-linecap="round">'
        "<defs>"
        '<linearGradient id="botao" x2="0" y2="1"><stop stop-color="#5c6078"/>'
        '<stop offset="1" stop-color="#30334a"/></linearGradient>'
        '<linearGradient id="aceso" x2="0" y2="1"><stop stop-color="#ffe9b0"/>'
        '<stop offset="1" stop-color="#f0a94a"/></linearGradient>'
        '<linearGradient id="latao" x2="0" y2="1"><stop stop-color="#f3cd8a"/>'
        '<stop offset="1" stop-color="#9a6a3c"/></linearGradient>'
        "</defs>" + svg + "</svg>"
    )
    alca = Rsvg.Handle.new_from_data(texto.encode())
    tela = cairo.ImageSurface(cairo.FORMAT_ARGB32, largura * Z, altura * Z)
    ctx = cairo.Context(tela)
    caixa = Rsvg.Rectangle()
    caixa.x = caixa.y = 0
    caixa.width, caixa.height = largura * Z, altura * Z
    alca.render_document(ctx, caixa)
    png = io.BytesIO()
    tela.write_to_png(png)
    png.seek(0)
    return Image.open(png).convert("RGBA")


def escreve(img, texto, x, y, corpo, cor=CREME):
    """Texto com o meio do desenho das letras, e não da linha, no lugar pedido."""
    fonte = ImageFont.truetype(str(LETRA), corpo * Z)
    a, b, c, d = fonte.getbbox(texto)
    d_ = ImageDraw.Draw(img)
    d_.text((x * Z - (a + c) / 2, y * Z - (b + d) / 2), texto, font=fonte, fill=cor)


def redondo(raio=28.5):
    m = raio - 2.6
    return (
        f'<circle cx="48" cy="32" r="{raio}" fill="{CONTORNO}"/>'
        f'<circle cx="48" cy="32" r="{m}" fill="#8f94ae"/>'
        f'<circle cx="48" cy="33" r="{m - 1.4}" fill="url(#botao)"/>'
    )


def face(letra, cor):
    img = pinta(redondo(), 96, 64)
    escreve(img, letra, 48, 32.4, 35, cor)
    return img


SINAIS = {
    "xis": ('<path d="M37 21L59 43M59 21L37 43" stroke="#8fbaff" {t}/>'),
    "bola": ('<circle cx="48" cy="32" r="12.4" stroke="#ff7d74" {t}/>'),
    "quadrado": ('<rect x="37" y="21" width="22" height="22" rx="1.5" stroke="#f59ad6" {t}/>'),
    "triangulo": ('<path d="M48 17.5L61 40.5H35Z" stroke="#6fe0b0" {t}/>'),
}


def sinal(nome):
    traco = 'fill="none" stroke-width="5"'
    return pinta(redondo() + SINAIS[nome].format(t=traco), 96, 64)


def peca(caminho, espelho):
    vira = ' transform="matrix(-1 0 0 1 96 0)"' if espelho else ""
    return (
        f"<g{vira}>"
        f'<path d="{caminho}" fill="{CONTORNO}" stroke="{CONTORNO}" stroke-width="7"/>'
        f'<path d="{caminho}" fill="url(#botao)" stroke="#8f94ae" stroke-width="2.2"/></g>'
    )


def ombro(texto, espelho):
    img = pinta(peca("M12 46V32Q12 17 30 15.500L78 14Q85 14 85 21V46Q85 49 82 49H15Q12 49 12 46Z",
                     espelho), 96, 64)
    escreve(img, texto, 48, 32.4, 25 if len(texto) > 1 else 28)
    return img


def gatilho(texto, espelho):
    img = pinta(peca("M20 55V34Q20 8 50 7Q75 7 75 26V52Q75 56 71 56H24Q20 56 20 55Z",
                     espelho), 96, 64)
    escreve(img, texto, 48, 35, 25 if len(texto) > 1 else 28)
    return img


# Cada braço da cruz: a posição do meio dele e a ponta da seta.
BRACOS = {
    "cima": "M48 9L54.500 17.500H41.500Z",
    "baixo": "M48 55L54.500 46.500H41.500Z",
    "esquerda": "M25 32L33.500 25.500V38.500Z",
    "direita": "M71 32L62.500 25.500V38.500Z",
}
PARTES = {
    "cima": "M38.500 6Q38.500 3.500 41 3.500H55Q57.500 3.500 57.500 6V22L48 31.500L38.500 22Z",
    "baixo": "M38.500 58Q38.500 60.500 41 60.500H55Q57.500 60.500 57.500 58V42L48 32.500L38.500 42Z",
    "esquerda": "M22 22.500Q19.500 22.500 19.500 25V39Q19.500 41.500 22 41.500H38L47.500 32L38 22.500Z",
    "direita": "M74 22.500Q76.500 22.500 76.500 25V39Q76.500 41.500 74 41.500H58L48.500 32L58 22.500Z",
}


def cruz(acesos, partida):
    """O direcional. O do PlayStation é partido em quatro."""
    svg = ""
    if partida:
        for nome, d in PARTES.items():
            tom = "url(#aceso)" if nome in acesos else "url(#botao)"
            svg += (
                f'<path d="{d}" fill="{CONTORNO}" stroke="{CONTORNO}" stroke-width="5"/>'
                f'<path d="{d}" fill="{tom}" stroke="#8f94ae" stroke-width="1.6"/>'
            )
        svg = f'<g transform="translate(48 32) scale(.93) translate(-48 -32)">{svg}</g>'
    else:
        d = ("M38 7Q38 4 41 4H55Q58 4 58 7V22H73Q76 22 76 25V39Q76 42 73 42H58V57Q58 60 55 60"
             "H41Q38 60 38 57V42H23Q20 42 20 39V25Q20 22 23 22H38Z")
        svg += f'<path d="{d}" fill="{CONTORNO}" stroke="{CONTORNO}" stroke-width="5"/>'
        svg += f'<path d="{d}" fill="url(#botao)" stroke="#8f94ae" stroke-width="1.8"/>'
        for nome in acesos:
            x, y, w, h = {
                "cima": (39, 5, 18, 18), "baixo": (39, 41, 18, 18),
                "esquerda": (21, 23, 18, 18), "direita": (57, 23, 18, 18),
            }[nome]
            svg += f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2.500" fill="url(#aceso)"/>'
    for nome, d in BRACOS.items():
        tom = CONTORNO if nome in acesos else "#aeb3ca"
        svg += f'<path d="{d}" fill="{tom}"/>'
    return pinta(svg, 96, 64)


def alavanca(letra, funda):
    tom = "url(#aceso)" if funda else "url(#botao)"
    svg = (
        f'<circle cx="48" cy="32" r="30" fill="{CONTORNO}"/>'
        '<circle cx="48" cy="32" r="27.500" fill="#23273d" stroke="#8f94ae" stroke-width="2"/>'
    )
    for giro in range(0, 360, 90):
        # Para os lados ela anda; apertada, as setas entram.
        d = "M48 7.500L52.500 12.500H43.500Z" if not funda else "M48 13L52.500 8H43.500Z"
        svg += f'<path d="{d}" fill="{CREME}" transform="rotate({giro} 48 32)"/>'
    svg += (
        f'<circle cx="48" cy="32" r="18.500" fill="{CONTORNO}"/>'
        f'<circle cx="48" cy="32" r="16.500" fill="{tom}" stroke="#8f94ae" stroke-width="1.600"/>'
    )
    img = pinta(svg, 96, 64)
    escreve(img, letra, 48, 32.4, 22, CONTORNO if funda else CREME)
    return img


def miudo(desenho, pilula=False):
    """Os dois botões do meio, com o desenho de cada marca."""
    if pilula:
        base = (
            f'<rect x="35" y="16" width="26" height="44" rx="13" fill="{CONTORNO}"/>'
            '<rect x="37.500" y="18.500" width="21" height="39" rx="10.500" fill="url(#botao)" '
            'stroke="#8f94ae" stroke-width="2"/>'
        )
    else:
        base = redondo(25)
    return pinta(base + desenho, 96, 64)


TRACO = f'fill="none" stroke="{CREME}" stroke-width="3.400"'
LINHAS = f'<path d="M38 24.500H58M38 32H58M38 39.500H58" {TRACO}/>'
JANELAS = (
    f'<rect x="36.500" y="22" width="15" height="13" rx="2" {TRACO}/>'
    f'<path d="M56 29.500H58Q59.500 29.500 59.500 31V41Q59.500 42.500 58 42.500H46.500Q45 42.500 45 41V39.500" {TRACO}/>'
)
RAIOS = f'<path d="M48 3V9M37 5.500L40 10.500M59 5.500L56 10.500" {TRACO}/>'
TRES = f'<path d="M39 3.500H57M39 9.500H57" {TRACO}/>'
MENOS = f'<path d="M37 32H59" fill="none" stroke="{CREME}" stroke-width="5.500"/>'
MAIS = f'<path d="M37 32H59M48 21V43" fill="none" stroke="{CREME}" stroke-width="5.500"/>'


def mouse(aceso):
    corpo = "M29 24Q29 4 48 4Q67 4 67 24V40Q67 60 48 60Q29 60 29 40Z"
    lado = {
        "esquerdo": "M31 26V24Q31 6 47 6V26Z",
        "direito": "M65 26V24Q65 6 49 6V26Z",
    }
    svg = (
        f'<path d="{corpo}" fill="{CONTORNO}" stroke="{CONTORNO}" stroke-width="6"/>'
        f'<path d="{corpo}" fill="{CREME}"/>'
        '<path d="M29 40Q29 60 48 60Q67 60 67 40V37Q67 55 48 55Q29 55 29 37Z" fill="#c79a5a"/>'
    )
    if aceso in lado:
        svg += f'<path d="{lado[aceso]}" fill="#ff8a3a"/>'
    svg += f'<path d="M29 27H67M48 5V27" fill="none" stroke="{CONTORNO}" stroke-width="3"/>'
    roda = "#ff8a3a" if aceso == "roda" else "#5c6078"
    svg += (
        f'<rect x="44" y="12" width="8" height="14" rx="4" fill="{roda}" '
        f'stroke="{CONTORNO}" stroke-width="2.500"/>'
    )
    if aceso == "anda":
        svg += "".join(
            f'<path d="M48 -3L55 5H41Z" fill="{CREME}" stroke="{CONTORNO}" stroke-width="2.500" '
            f'transform="rotate({g} 48 32) translate(0 {4 if g % 180 else 0})"/>'
            for g in (90, 270)
        )
    return pinta(svg, 96, 64)


def fileira(marca):
    sony = marca == "playstation"
    if marca == "xbox":
        rostos = [face("A", "#8be36a"), face("B", "#ff7d6e"), face("X", "#6fb8ff"), face("Y", "#ffd45c")]
        nomes = ("LB", "RB", "LT", "RT")
        meio = [miudo(JANELAS), miudo(LINHAS)]
    elif sony:
        rostos = [sinal("xis"), sinal("bola"), sinal("quadrado"), sinal("triangulo")]
        nomes = ("L1", "R1", "L2", "R2")
        meio = [miudo(RAIOS, True), miudo(TRES, True)]
    else:
        # As mesmas letras noutros lugares: o de baixo é o B, e o da direita, o A.
        rostos = [face(letra, "#f6f1e4") for letra in "BAYX"]
        nomes = ("L", "R", "ZL", "ZR")
        meio = [miudo(MENOS), miudo(MAIS)]
    lb, rb, lt, rt = nomes
    lados = ["esquerda", "direita"]
    return (
        rostos
        + [ombro(lb, False), ombro(rb, True), gatilho(lt, False), gatilho(rt, True)]
        + [cruz(a, sony) for a in ([], ["cima"], ["baixo"], ["esquerda"], ["direita"], lados, ["cima", "baixo"])]
        + meio
        + [alavanca("L", False), alavanca("R", False), alavanca("L", True), alavanca("R", True)]
    )


def folha():
    linhas = [fileira(m) for m in ("xbox", "playstation", "nintendo")]
    linhas.append([mouse(m) for m in ("esquerdo", "direito", "roda", "anda")])
    colunas = max(map(len, linhas))
    img = Image.new("RGBA", (96 * colunas, 64 * len(linhas)))
    for j, linha in enumerate(linhas):
        for i, casa in enumerate(linha):
            img.paste(casa.resize((96, 64), Image.LANCZOS), (96 * i, 64 * j))
    return img


def cabeca():
    """O alto da alavanca, que anda dentro do poço."""
    svg = (
        f'<circle cx="80" cy="84" r="68" fill="#0a0e1c" opacity=".55"/>'
        f'<circle cx="80" cy="80" r="70" fill="{CONTORNO}"/>'
        '<circle cx="80" cy="80" r="64" fill="#8f94ae"/>'
        '<circle cx="80" cy="82" r="62" fill="url(#botao)"/>'
        f'<circle cx="80" cy="80" r="46" fill="{CONTORNO}"/>'
        '<circle cx="80" cy="81" r="43" fill="#3a3d53"/>'
        '<path d="M44 66A39 39 0 0 1 116 66" fill="none" stroke="#6b7090" stroke-width="4"/>'
    )
    return pinta(svg, 160, 160).resize((160, 160), Image.LANCZOS)


def aba():
    """O gatilho da esquerda, que some atrás do corpo quando se aperta."""
    d = "M14 130V70Q14 16 78 10L168 6Q192 6 192 30V130Z"
    svg = (
        f'<path d="{d}" fill="{CONTORNO}" stroke="{CONTORNO}" stroke-width="12"/>'
        f'<path d="{d}" fill="url(#botao)"/>'
        '<path d="M26 74Q28 28 82 22L168 18Q178 18 180 26" fill="none" stroke="#8f94ae" stroke-width="5"/>'
    )
    return pinta(svg, 208, 132).resize((208, 132), Image.LANCZOS)


def rato():
    """O mouse grande da tela de controles, e os dois botões dele acesos, à parte."""
    corpo = "M12 78Q12 10 72 10Q132 10 132 78V132Q132 196 72 196Q12 196 12 132Z"
    base = (
        f'<path d="{corpo}" fill="{CONTORNO}" stroke="{CONTORNO}" stroke-width="12"/>'
        f'<path d="{corpo}" fill="#efe3c8"/>'
        '<path d="M12 128Q12 196 72 196Q132 196 132 128V120Q132 184 72 184Q12 184 12 120Z" fill="#c79a5a"/>'
        f'<path d="M12 84H132M72 12V84" fill="none" stroke="{CONTORNO}" stroke-width="5"/>'
        f'<rect x="62" y="34" width="20" height="38" rx="10" fill="#5c6078" stroke="{CONTORNO}" stroke-width="5"/>'
        '<path d="M26 62Q30 26 62 22" fill="none" stroke="#fffaf0" stroke-width="5"/>'
    )
    lado = '<path d="M16 80V76Q18 16 68 13V30Q58 34 58 46V80Z" fill="url(#aceso)"/>'
    return pinta(base, 144, 206), pinta(lado, 144, 206)


# Onde ficam as peças em cada corpo já recortado: os quatro botões, o direcional com metade
# do comprimento, os dois do meio com a altura, e as alavancas com o raio. São os números
# de `src/game/ui/guide/drawing.rs`.
PECAS = {
    "xbox": ([(886, 321), (968, 240), (805, 240), (886, 160.5)], 42, (426, 431, 92),
             [(493.5, 241.5), (667, 241.5)], 66, [(269.5, 240), (732, 421.5)], 62),
    "playstation": ([(929.5, 312.5), (1014, 226), (846, 226), (929.5, 140)], 42, (219, 226, 106),
                    [(310.5, 98), (835.5, 98)], 92, [(395.5, 385), (752, 385)], 59),
    "nintendo": ([(878, 325), (960, 243), (794.5, 243), (878, 163.5)], 46, (403.5, 407.5, 90),
                 [(480.5, 243), (647.5, 243)], 66, [(252.5, 239), (721.5, 410)], 64),
}


def miniatura(nome):
    """O controle montado, pequeno."""
    corpo = Image.open(SAIDA / f"{nome}.png").convert("RGBA")
    linha = list(PECAS).index(nome)
    faces, face, (cx, cy, braco), meio, alto, alavancas, raio = PECAS[nome]
    letras = Image.open(SAIDA / "botoes.png").convert("RGBA")
    casa = lambda i, larga=False: letras.crop(
        (96 * i + (0 if larga else 16), 64 * linha, 96 * (i + 1) - (0 if larga else 16), 64 * (linha + 1)))

    def poe(peca, x, y, altura):
        lado = (round(peca.width * altura / peca.height), round(altura))
        corpo.alpha_composite(peca.resize(lado, Image.LANCZOS), (round(x - lado[0] / 2), round(y - lado[1] / 2)))

    # O desenho redondo ocupa 57 dos 64 da casa.
    for i, (x, y) in enumerate(faces):
        poe(casa(i), x, y, face * 2 * 64 / 57)
    poe(casa(8), cx, cy, braco * 2 * 64 / 57)
    for i, (x, y) in enumerate(meio):
        poe(casa(15 + i), x, y, alto * 64 / 57)
    for x, y in alavancas:
        poe(cabeca(), x, y, raio * 2 * 160 / 140)
    corpo.thumbnail((188, 124), Image.LANCZOS)
    return corpo


def teclado():
    teclas = "".join(
        f'<rect x="{22 + i * 25 + j * 6}" y="{30 + j * 22}" width="19" height="16" rx="4" fill="{cor}"/>'
        for j in range(2) for i, cor in enumerate(["#fff2d8"] * 6))
    svg = (
        f'<rect x="8" y="16" width="176" height="96" rx="16" fill="{CONTORNO}"/>'
        '<rect x="13" y="21" width="166" height="86" rx="12" fill="url(#latao)"/>'
        '<rect x="13" y="21" width="166" height="80" rx="12" fill="#3a4468"/>'
        + teclas +
        '<rect x="50" y="76" width="92" height="16" rx="5" fill="#f7c576"/>'
    )
    return pinta(svg, 192, 128)


def celular():
    svg = (
        f'<rect x="14" y="20" width="164" height="88" rx="18" fill="{CONTORNO}"/>'
        '<rect x="19" y="25" width="154" height="78" rx="14" fill="url(#latao)"/>'
        '<rect x="34" y="31" width="124" height="66" rx="6" fill="#3a4468"/>'
        '<circle cx="60" cy="72" r="15" fill="#5b6a98"/><circle cx="60" cy="72" r="8" fill="#fff2d8"/>'
        '<circle cx="134" cy="76" r="10" fill="#f7c576"/><circle cx="112" cy="84" r="7" fill="#78eddb"/>'
        '<circle cx="140" cy="54" r="7" fill="#ff98c5"/>'
    )
    return pinta(svg, 192, 128)


def aparelhos():
    casas = [miniatura(n) for n in PECAS] + [teclado(), celular()]
    img = Image.new("RGBA", (192 * len(casas), 128))
    for i, casa in enumerate(casas):
        casa.thumbnail((192, 128), Image.LANCZOS)
        img.paste(casa, (192 * i + (192 - casa.width) // 2, (128 - casa.height) // 2))
    return img


if __name__ == "__main__":
    for nome in ALAVANCAS:
        corpo = recorta(nome)
        caixa = corpo.getchannel("A").getbbox()
        leve(corpo.crop(caixa)).save(SAIDA / f"{nome}.png", optimize=True)
        luz, lugar = ombro_aceso(Image.open(FONTES / f"{nome}.png"), nome)
        luz.save(SAIDA / f"{nome}_ombro.png", optimize=True)
        # Os números que `guide.rs` usa, já na conta do desenho recortado.
        a, b, c, d = lugar
        print(nome, "corpo", corpo.crop(caixa).size, "ombro", (a - caixa[0], b - caixa[1]), (c - a, d - b))
    cabeca().save(SAIDA / "alavanca.png", optimize=True)
    aba().save(SAIDA / "gatilho.png", optimize=True)
    folha().save(SAIDA / "botoes.png", optimize=True)
    for nome, img in zip(("mouse", "mouse_aceso"), rato()):
        img.resize((288, 412), Image.LANCZOS).save(SAIDA / f"{nome}.png", optimize=True)
    aparelhos().save(SAIDA / "aparelhos.png", optimize=True)
