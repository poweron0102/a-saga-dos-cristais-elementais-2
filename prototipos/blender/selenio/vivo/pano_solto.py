"""O que balança no Selênio: a barba escorrega por cima do peito e das mangas, e a boca das mangas pende em volta do braço.

Cada manga tem quatro varetas (alto, frente, baixo, trás) que saem do cotovelo e vão até a boca. Elas caem com o peso,
não passam para dentro do braço e se deitam sobre ele quando encostam na túnica. `punho` desfaz a torção do pulso,
que é da mão e não do pano, e mantém a parte de baixo da manga virada para o chão.
"""
import math
from mathutils import Quaternion, Vector
import numpy as np
import marionete

CHAO = Vector((0, 0, -1))
# Túnica parada: altura, meia largura, y da frente e de trás.
TUNICA = np.array([(.160, .187, -.1815, .1385), (.240, .168, -.169, .1205), (.320, .150, -.158, .105), (.400, .136, -.1485, .093), (.440, .130, -.144, .088), (.480, .1245, -.1385, .084), (.510, .120, -.131, .082), (.540, .113, -.118, .0795),
                   (.570, .103, -.104, .0745), (.600, .086, -.082, .066), (.625, .066, -.060, .053)])
CABECA = np.array([(.605, .100, -.110, .070), (.640, .150, -.185, .130), (.700, .195, -.200, .158), (.760, .182, -.205, .156), (.820, .162, -.190, .150), (.900, .138, -.185, .180), (.960, .097, -.125, .110), (1.00, .03, -.03, .03)])
VARETAS = {'alto': .35, 'frente': .45, 'baixo': .60, 'tras': .45}            # quanto cada uma cede ao peso
BRACO_RAIO = .053


# Frente da barba parada: altura, y; e o ponto do queixo de onde ela pende.
BARBA = np.array([(.425, -.176), (.460, -.191), (.500, -.200), (.540, -.2025), (.580, -.2005), (.620, -.193), (.660, -.181), (.700, -.168)])
QUEIXO = Vector((0, -.145, .672))


def suave(t):
    t = max(0., min(1., t))
    return t * t * (3 - 2 * t)


def fora(q, tab, folga):
    """Quanto falta para `q` (medida do boneco parado) sair, na horizontal, de um corpo descrito por alturas."""
    if not tab[0, 0] < q.z < tab[-1, 0]:
        return Vector()
    w, f, c = (float(np.interp(q.z, tab[:, 0], tab[:, i])) for i in (1, 2, 3))
    m, h = (f + c) / 2, (c - f) / 2
    r = ((abs(q.x) / (w + folga)) ** 2.15 + (abs(q.y - m) / (h + folga)) ** 2.15) ** (1 / 2.15)
    if not 1e-3 < r < 1:
        return Vector()
    borda = min(1, (q.z - tab[0, 0]) / .02, (tab[-1, 0] - q.z) / .02)
    return Vector((q.x * (1 / r - 1), (q.y - m) * (1 / r - 1), 0)) * borda


def partes(b, cabeca=False):
    r = [(b.G['quadril'], b.G['quadril'].inverted(), TUNICA[:5]), (b.G['peito'], b.G['peito'].inverted(), TUNICA[3:])]
    return r + [(b.G['cabeca'], b.G['cabeca'].inverted(), CABECA)] if cabeca else r


def da_linha(p, a, c, raio):
    e = c - a
    r = p - (a + e * max(0., min(1., (p - a).dot(e) / e.dot(e))))
    return r.normalized() * (raio - r.length) if 1e-5 < r.length < raio else Vector()


def desentorta(self, b, s, dt, primeiro):
    """Osso `punho`: segue o antebraço sem a torção da mão, com o lado de baixo da manga para o chão."""
    ante, braco, n = 'antebraco_' + s, 'braco_' + s, f'punho_{s}1'
    a0 = (b.fim[ante] - b.ini[ante]).normalized()
    a = (b.ponta(ante) - b.ponto(ante)).normalized()
    Rb = b.G[braco].to_quaternion()
    R = (Rb @ a0).rotation_difference(a) @ Rb
    baixo = R @ (CHAO - a0 * CHAO.dot(a0)).normalized()
    g = CHAO - a * CHAO.dot(a)
    deitado = suave((g.length - .25) / .45)
    g = g.normalized() if g.length > 1e-4 else baixo
    ang = math.degrees(math.atan2(baixo.cross(g).dot(a), baixo.dot(g)))
    if abs(ang) > 100:                              # perto da meia volta o giro some, para não saltar de um lado para o outro
        ang = math.copysign((180 - abs(ang)) * 1.25, ang)
    ang *= deitado
    velho = self.giro.get(s, ang)
    ang = ang if primeiro else velho + (ang - velho) * (1 - math.exp(-dt * 14))
    self.giro[s] = ang
    b.rot[n] = b.G[ante].to_quaternion().inverted() @ Quaternion(a, math.radians(ang)) @ R
    b.calcular([n])


def mola(self, n, rep, dt, primeiro, rig, freio, peso, lim, empurra):
    b = self.b
    cab, comp = b.G[b.pai[n]] @ b.ini[n], (b.fim[n] - b.ini[n]).length
    if primeiro or n not in self.p:
        self.p[n] = [rep.copy(), Vector()]
    pos, vel = self.p[n]
    vel = vel + ((rep - pos) * rig - (vel - self.vento * peso) * freio * .5 - vel * freio * .5) * dt
    novo = pos + vel * dt
    r0 = (rep - cab).normalized()
    for _ in range(4):
        d = empurra(novo)
        novo = cab + (novo + d - cab).normalized() * comp
        if d.length > 1e-5:
            vel = vel * .6
    if r0.angle(novo - cab, 0) > lim:
        novo = cab + Quaternion(r0.cross(novo - cab).normalized(), lim) @ r0 * comp
        vel = vel * .5
    self.p[n] = [novo, vel]
    b.mirar(n, novo)


def varetas(self, b, s, dt, primeiro):
    ante = 'antebraco_' + s
    a, c = b.ponto(ante), b.ponta(ante)
    fim = c + (c - a).normalized() * .05
    corpo = partes(b)

    def empurra(x):
        d = Vector()
        for G, Gi, tab in corpo:
            d += G.to_3x3() @ fora(Gi @ (x + d), tab, .006)
        return d + da_linha(x + d, a, fim, BRACO_RAIO)
    for v, cede in VARETAS.items():
        n = f'{v}_{s}1'
        G = b.G[b.pai[n]]
        cab, rep = G @ b.ini[n], G @ b.fim[n]
        d = rep - cab
        # O peso só conta no que passa da inclinação que a manga já tem parada.
        passa = d.angle(CHAO) - (b.fim[n] - b.ini[n]).angle(CHAO)
        if passa > 0:
            eixo = d.cross(CHAO)
            if eixo.length > 1e-5:
                rep = cab + Quaternion(eixo.normalized(), min(passa * cede, math.radians(42))) @ d
        mola(self, n, rep, dt, primeiro, 170, 14, .5, math.radians(60), empurra)


def barba(self, b, dt, primeiro):
    corpo = partes(b)
    linhas = []
    for s in 'D' if getattr(b, 'alisa', 0.) else 'ED':             # a mão que alisa passa rente: não empurra
        linhas.append((b.ponto('antebraco_' + s), b.ponta('antebraco_' + s), .062))
        linhas.append((b.ponto('braco_' + s), b.ponta('braco_' + s), .058))
        linhas.append((b.ponto('mao_' + s), b.ponto('mao_' + s).lerp(b.ponta('dedos2_' + s), .8), .040))
    cab0 = b.G['cabeca'].to_quaternion()
    f = cab0 @ Vector((0, -1, 0))
    vira = Quaternion((0, 0, 1), math.atan2(f.x, -f.y))
    frente = b.G['peito'].to_quaternion() @ Vector((0, -1, 0))
    for i, pende in ((1, .55), (2, .95), (3, 1.)):
        n = f'barba{i}'
        G = b.G[b.pai[n]]
        cab, d = G @ b.ini[n], b.fim[n] - b.ini[n]
        rep = cab + (G.to_3x3() @ d).normalized().slerp((vira @ d).normalized(), pende) * d.length

        def empurra(x):
            k = Vector()
            for a, c, raio in linhas:                # por cima do braço e da mão: sempre para a frente
                e = da_linha(x + k, a, c, raio)
                if e.length:
                    falta = e.length
                    k += (e * .4 + frente * falta)
            for G_, Gi, tab in corpo:
                k += G_.to_3x3() @ fora(Gi @ (x + k), tab, .021)
            return k
        mola(self, n, rep, dt, primeiro, 150 - 25 * i, 12, .3 + .2 * i, math.radians(20 + 10 * i), empurra)


def passo(antes):
    def novo(self, dt, primeiro=False):
        b, todos = self.b, self.ossos
        meus = lambda n: n.startswith(('barba', 'punho_', *(v + '_' for v in VARETAS)))
        if not hasattr(self, 'giro'):
            self.giro = {}
        self.ossos = [n for n in todos if not meus(n)]
        antes(self, dt, primeiro)
        self.ossos = todos
        for s in 'ED':
            desentorta(self, b, s, dt, primeiro)
            varetas(self, b, s, dt, primeiro)
        barba(self, b, dt, primeiro)
        for i, d in (('indicador1', 'dedos_E'), ('indicador2', 'dedos2_E')):
            b.rot[i] = b.rot[d].slerp(Quaternion(), getattr(b, 'aponta', 0.))
        b.calcular(['indicador1', 'indicador2'])
    return novo


def na_barba(b, x, folga):
    """Quanto falta para `x` ficar na frente da barba, que pende do queixo na vertical."""
    f = b.G['cabeca'].to_quaternion() @ Vector((0, -1, 0))
    vira = Quaternion((0, 0, 1), math.atan2(f.x, -f.y))
    q = vira.inverted() @ (x - b.G['cabeca'] @ QUEIXO) + QUEIXO
    if not BARBA[0, 0] < q.z < BARBA[-1, 0]:
        return Vector()
    y0, h = -.090, min(.985, abs(q.x) / .130)
    frente = y0 + (float(np.interp(q.z, BARBA[:, 0], BARBA[:, 1])) - y0) * (1 - h ** 2.35) ** (1 / 2.35) - folga
    return vira @ Vector((0, min(0., frente - q.y), 0)) if abs(q.x) < .125 else Vector()


def mao(antes, tamanho):
    """A mão dele nunca entra na túnica nem no rosto: mede no pulso, na palma e nos dedos."""
    def nova(self, s, m, P):
        b = self.b
        if getattr(self, 'dele', False):
            m = dict(m, chao=Vector((0, 0, 1)))
        if m['chao'].z > .20:
            L = tamanho * self.cfg.get('alcance', 1.)
            om, fecha = b.ponto('braco_' + s), max(0., min(1., m['fecha']))
            alvo, d = om + P @ m['rel'] * L, P @ m['dedo']
            corpo = partes(b, True)
            for _ in range(8):
                if (alvo - om).length > L * .99:
                    alvo = om + (alvo - om).normalized() * L * .99
                for k in (0., .045, .085, .125):
                    x = alvo + d * k * (1 - .45 * fecha)
                    for G, Gi, tab in corpo:
                        e = G.to_3x3() @ fora(Gi @ x, tab, .030 if k else .038)
                        alvo, x = alvo + e, x + e
                    if s == 'E' and getattr(b, 'alisa', 0.):
                        e = na_barba(b, x, .024) * b.alisa
                        alvo, x = alvo + e, x + e
            m = dict(m, rel=P.inverted() @ (alvo - om) / L)
        antes(self, s, m, P)
    return nova


def ligar(tamanho):
    if not getattr(marionete, '_selenio', False):
        marionete._selenio = True
        marionete.Molas.passo = passo(marionete.Molas.passo)
        marionete.Transfere.mao = mao(marionete.Transfere.mao, tamanho)
