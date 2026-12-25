"""Leva os movimentos escritos nas medidas da Mine para outro corpo.

A Mine posa primeiro, com o código dela. Daqui saem o giro do tronco, o caminho de mãos e
pés em proporção ao braço e à perna, e para onde dedos e palma olham. O outro corpo alcança
os mesmos alvos com os ossos dele, e as peças soltas dele balançam com molas próprias.
"""
import importlib
import math
import os
import sys
from mathutils import Matrix, Quaternion, Vector
import esqueleto

RAIZ = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../..'))
MINE = os.path.join(RAIZ, 'prototipos/tripo/mine/ferramentas')
sys.path.insert(0, MINE)
boneco, poses, clipes = (importlib.import_module(n) for n in ('boneco', 'poses', 'clipes'))
giro, base3 = boneco.giro, poses.base3
X = Vector((-1, 1, 1))


class Corpo(boneco.Boneco):
    """O mesmo boneco de cinemática da Mine, com os ossos do corpo.json."""

    def __init__(self, cfg):
        self.ini, self.fim, self.pai, self.ordem = {}, {}, {}, []
        for n, a, b, p in esqueleto.lista(cfg):
            self.ini[n], self.fim[n], self.pai[n] = Vector(a), Vector(b), p
            self.ordem.append(n)
        self.ordem.sort(key=self.fundo)
        self.zerar()


class Molas:
    """Cada osso solto tem um peso na ponta, puxado para o repouso e freado."""

    def __init__(self, b, cfg, vento):
        self.b, self.vento, self.cfg = b, Vector(vento), cfg
        self.par = {}
        for c in cfg.get('soltas', []):
            for s in ('_E', '_D') if c.get('par') else ('',):
                n = len(c['pontos']) - 1
                for i in range(1, n + 1):
                    k = (i - 1) / max(n - 1, 1)
                    rig, freio = c.get('mola', [160, 13])
                    # Quanto mais na ponta, mais solta.
                    self.par[f'{c["nome"]}{i}{s}'] = (rig * (1 - .5 * k), freio * (1 - .3 * k), c.get('vento', .6) * (.6 + .6 * k), c.get('pende', 0.) * (.5 + .5 * k), math.radians(c.get('limite', 50)))
        self.ossos = [n for n in b.ordem if n in self.par]
        self.p = {}

    def passo(self, dt, primeiro=False):
        b = self.b
        caps = [(b.ponto(o, p), b.ponto(o2, p2), r) for o, p, o2, p2, r in self.cfg.get('bate_em', [])]
        for n in self.ossos:
            rig, freio, peso, pende, lim = self.par[n]
            g = b.G[b.pai[n]]
            cab, solto = g @ b.ini[n], b.fim[n] - b.ini[n]
            rep = g @ b.fim[n]
            if pende:
                q = b.G['cabeca' if 'cabeca' in b.G else 'peito'].to_quaternion() @ Vector((0, -1, 0))
                vert = Quaternion((0, 0, 1), math.atan2(q.x, -q.y)) @ solto.normalized()
                rep = cab + (rep - cab).normalized().slerp(vert, pende) * solto.length
            if primeiro or n not in self.p:
                self.p[n] = [rep.copy(), Vector()]
            pos, vel = self.p[n]
            vel = vel + ((rep - pos) * rig - (vel - self.vento * peso) * freio * .5 - vel * freio * .5) * dt
            pos = pos + vel * dt
            for a, c, raio in caps:
                e = c - a
                r = pos - (a + e * max(0, min(1, (pos - a).dot(e) / e.dot(e))))
                if 1e-6 < r.length < raio:
                    pos = pos - r + r.normalized() * raio
                    vel *= .6
            pos = cab + (pos - cab).normalized() * solto.length
            r0 = (rep - cab).normalized()
            if r0.angle(pos - cab, 0) > lim:
                pos = cab + Quaternion(r0.cross(pos - cab).normalized(), lim) @ r0 * solto.length
                vel *= .5
            self.p[n] = [pos, vel]
            b.mirar(n, pos)


MARCHA = ('andar', 'correr', 'correr_tras', 'correr_E', 'correr_D')
GESTOS = ('parada', 'usar', 'conversa', 'conversa_brava', 'tedio', 'apontar', 'rir', 'pensar', 'acenar', 'triste', 'abrir_livro', 'ler_livro', 'curar')


def modo_da_direita(nome, cfg):
    """A direita da Mine segura o cajado. Sem ferramenta: balança na marcha, descansa no gesto e espelha no resto."""
    m = cfg.get('mao_direita', {})
    if nome in m:
        return m[nome]
    if m.get('padrao') == 'ferramenta':
        return 'ferramenta'
    return 'fase' if nome in MARCHA else 'descansa' if nome in GESTOS else 'espelha'


class Transfere:
    def __init__(self, cfg):
        self.cfg = cfg
        self.a, self.b = boneco.Boneco(), Corpo(cfg)
        c = lambda b, n, m: (b.ini[m] - b.ini[n]).length
        braco = lambda b: c(b, 'braco_E', 'antebraco_E') + c(b, 'antebraco_E', 'mao_E')
        self.kb = braco(self.b) / braco(self.a) * cfg.get('alcance', 1.)
        perna = lambda b: b.ini['coxa_E'].z - b.ini['pe_E'].z
        self.kp = perna(self.b) / perna(self.a)
        self.kx = self.b.ini['pe_E'].x / self.a.ini['pe_E'].x
        J = {k: Vector(v) for k, v in cfg['juntas'].items()}
        # Dedos e palma no repouso: a palma é o lado para onde os dedos fecham.
        self.dedo = (J['ponta'] - J['pulso']).normalized()
        self.palma = Vector(cfg['palma']).normalized()

    def ler_mao(self, p, s):
        """Alvo de uma mão da Mine, visto do peito dela e em proporção ao braço."""
        a = self.a
        qi = a.G['peito'].to_quaternion().inverted()
        om, pu, co = a.ponto('braco_' + s), a.ponto('mao_' + s), a.ponto('antebraco_' + s)
        L = (a.ini['antebraco_E'] - a.ini['braco_E']).length + (a.ini['mao_E'] - a.ini['antebraco_E']).length
        q = qi @ a.G['mao_' + s].to_quaternion()
        d, n = (poses.D_E, poses.N_E) if s == 'E' else (poses.D_E * poses.VIRA, poses.N_E * poses.VIRA)
        meio = om + (pu - om) * .5
        dobra = co - meio
        if dobra.length < .004:
            dobra = Vector((0, .5, -.3))
        return dict(rel=qi @ (pu - om) / L, dedo=q @ d, palma=q @ n, dobra=qi @ dobra.normalized(), fecha=p['fecha' + s], chao=pu.copy())

    @staticmethod
    def virar(m):
        return {k: v * X if isinstance(v, Vector) else v for k, v in m.items()}

    def posar_mine(self, clipe, t):
        p = clipe.pose(t)
        poses.posar(self.a, p)
        return p

    def pose(self, clipe, t, modo):
        a, b, cfg = self.a, self.b, self.cfg
        direita = None
        if getattr(clipe, 'direita', None):
            # Movimento próprio com as duas mãos livres: a direita copia, em espelho, a esquerda deste outro clipe.
            direita = self.virar(self.ler_mao(self.posar_mine(clipe.direita, t), 'E'))
        elif modo == 'fase':
            p = self.posar_mine(clipe, (t + clipe.dura / 2) % clipe.dura)
            direita = self.virar(self.ler_mao(p, 'E'))
        elif modo == 'descansa':
            p = self.posar_mine(PARADO, t % PARADO.dura)
            direita = self.virar(self.ler_mao(p, 'E'))
        p = self.posar_mine(clipe, t)
        maos = {'E': self.ler_mao(p, 'E')}
        maos['D'] = direita or (self.virar(maos['E']) if modo == 'espelha' else self.ler_mao(p, 'D'))

        b.zerar()
        b.desloca['quadril'] = Vector(p['corpo']) * self.kp
        for n in ('quadril', 'coluna', 'peito', 'pescoco', 'cabeca', 'ombro_E', 'ombro_D'):
            b.rot[n] = a.rot[n].copy()
        b.calcular()
        for s in 'ED':
            o, ini = a.ponto('pe_' + s), a.ini['coxa_E']
            alvo = Vector((o.x * self.kx, (o.y - ini.y) * self.kp + b.ini['coxa_E'].y, (o.z - a.ini['pe_E'].z) * self.kp + b.ini['pe_E'].z))
            jo = a.ponto('canela_' + s) - (a.ponto('coxa_' + s) + o) * .5
            jo = jo if jo.length > .004 else Vector((0, -1, 0))
            q = a.G['pe_' + s].to_quaternion()
            # Bota maior que a da Mine: sobe o tornozelo até a sola não passar do chão.
            k = X if s == 'D' else Vector((1, 1, 1))
            fundo = min((q @ (Vector(v) * k - b.ini['pe_' + s])).z for v in cfg.get('sola', [cfg['juntas']['pe_ponta']]))
            alvo.z = max(alvo.z, -fundo)
            b.alcancar('coxa_' + s, 'canela_' + s, alvo, jo)
            b.orientar('pe_' + s, q)
        P = b.G['peito'].to_quaternion()
        for s in 'ED':
            self.mao(s, maos[s], P)
        b.calcular()
        return p

    def mao(self, s, m, P):
        b, cfg = self.b, self.cfg
        om = b.ponto('braco_' + s)
        L = (b.ini['antebraco_E'] - b.ini['braco_E']).length + (b.ini['mao_E'] - b.ini['antebraco_E']).length
        alvo = om + P @ m['rel'] * L * cfg.get('alcance', 1.)
        # Perto do chão vale a altura do chão, não a do ombro.
        w = max(0., min(1., (.20 - m['chao'].z) / .08))
        if w:
            alvo = alvo.lerp(Vector((m['chao'].x * self.kx, m['chao'].y * self.kp, m['chao'].z + cfg.get('mao_no_chao', 0.))), w)
        # A mão não entra no corpo: empurra para fora do tronco.
        for o, p1, o2, p2, raio in cfg.get('tronco', []):
            a1, a2 = b.ponto(o, p1), b.ponto(o2, p2)
            e = a2 - a1
            r = alvo - (a1 + e * max(0, min(1, (alvo - a1).dot(e) / e.dot(e))))
            if 1e-6 < r.length < raio:
                alvo += r.normalized() * (raio - r.length)
        b.alcancar('braco_' + s, 'antebraco_' + s, alvo, P @ m['dobra'])
        k = X if s == 'D' else Vector((1, 1, 1))
        d, n = self.dedo * k, self.palma * k
        Q = (base3(P @ m['dedo'], P @ m['palma']) @ base3(d, n).transposed()).to_quaternion()
        o = 'antebraco_' + s
        eixo = (b.fim[o] - b.ini[o]).normalized()
        rel = b.G[o].to_quaternion().inverted() @ Q
        t = 2 * math.atan2(Vector((rel.x, rel.y, rel.z)).dot(eixo), rel.w)
        t = (t + math.pi) % (2 * math.pi) - math.pi
        b.rot[o] = b.rot[o] @ Quaternion(eixo, t * cfg.get('torcao_antebraco', .55))
        b.calcular([o])
        b.orientar('mao_' + s, Q)
        fecha = d.cross(n).normalized()
        f = m['fecha'] * cfg.get('fecha', 1.)
        b.rot['dedos_' + s] = Quaternion(fecha, math.radians(78 * f))
        b.rot['dedos2_' + s] = Quaternion(fecha, math.radians(84 * f))
        b.rot['polegar_' + s] = Quaternion(fecha, math.radians(cfg.get('polegar_fecha', 25) * f))

    def gravar(self, clipe, fps=30):
        """[(rotações, deslocamento do quadril)] por quadro, já com as molas."""
        b, modo = self.b, modo_da_direita(clipe.nome, self.cfg)
        molas = Molas(b, self.cfg, clipe.vento)
        n, sub, saida = max(1, round(clipe.dura * fps)), 4, []

        def quadro(i, guarda):
            self.pose(clipe, i / n * clipe.dura, modo)
            for _ in range(sub):
                molas.passo(1 / fps / sub)
            if guarda:
                saida.append(({o: b.rot[o].copy() for o in b.ordem}, b.desloca['quadril'].copy()))
        self.pose(clipe, 0, modo)
        molas.passo(1e-4, True)
        if not clipe.laco:
            for _ in range(30):
                quadro(0, False)
            for i in range(n + 1):
                quadro(i, True)
            return saida
        # Laço: roda até as molas entrarem no ritmo e só então grava uma volta.
        voltas = -(-45 // n)
        for i in range(voltas * n):
            quadro(i % n, False)
        for i in range(n + 1):
            quadro(i % n, True)
        for j in range(1, 6):
            if n + 1 - j > 0:
                for o in molas.ossos:
                    saida[n + 1 - j][0][o] = saida[n + 1 - j][0][o].slerp(saida[0][0][o], 1 - j / 6)
        saida[n] = saida[0]
        return saida


PARADO = next(c for c in clipes.CLIPES if c.nome == 'parada')


def escolher(cfg, pasta):
    """Movimentos do personagem: os da Mine que ele usa e os próprios, em clipes_extra.py."""
    todos = {c.nome: c for c in clipes.CLIPES}
    quais = cfg.get('movimentos', 'todos')
    r = list(todos.values()) if quais == 'todos' else [todos[n] for n in quais]
    if os.path.exists(os.path.join(pasta, 'clipes_extra.py')):
        sys.path.insert(0, pasta)
        novos = importlib.import_module('clipes_extra').CLIPES
        r = [c for c in r if c.nome not in {n.nome for n in novos}] + list(novos)
    return r
