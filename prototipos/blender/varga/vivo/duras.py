"""Chapas de aço que se mexem inteiras: ombreiras e escarcelas. E o indicador da mão E, que estica para apontar.

Cada uma tem um osso em `soltas`, para existir no esqueleto, mas não balança: gira uma parte do que gira o braço ou a coxa.
Assim a chapa acompanha o corpo sem entortar e sem ser atravessada.
"""
import math
from mathutils import Quaternion
import marionete

BRACO = {'crista': .12, 'ombreira': .58, 'lamina': 1.}         # quanto cada chapa do ombro acompanha o braço
FRENTE, TRAS, LADO, ABRE = .62, .20, .85, .16                   # quanto a escarcela acompanha a coxa, e quanto abre para fora quando ela sobe
_init, _passo, _pose = marionete.Molas.__init__, marionete.Molas.passo, marionete.Transfere.pose


def _novo(self, *a, **k):
    _init(self, *a, **k)
    dura = lambda n: n.split('_')[0] in BRACO or n.startswith(('escarcela', 'indicador'))
    self.duras = [n for n in self.ossos if dura(n)]
    self.ossos = [n for n in self.ossos if not dura(n)]


def _anda(self, dt, primeiro=False):
    _passo(self, dt, primeiro)
    b = self.b
    for n in self.duras:
        if n.startswith('indicador'):          # repete os outros dedos, menos no quadro em que aponta
            q = b.rot[{'1': 'dedos_E', '2': 'dedos2_E'}[n[-1]]]
            b.rot[n] = q.slerp(Quaternion(), getattr(b, 'aponta', 0.))
        elif n.startswith('escarcela'):
            s = n[-1]
            k = 1 if s == 'E' else -1
            v = b.rot['coxa_' + s] @ (b.ini['canela_' + s] - b.ini['coxa_' + s]).normalized()
            frente, fora = math.atan2(-v.y, -v.z), math.atan2(v.x * k, math.hypot(v.y, v.z))
            f = frente * (FRENTE if frente > 0 else TRAS)
            l = max(0., fora) * LADO + max(0., frente) * ABRE
            b.rot[n] = Quaternion((0, -1, 0), l * k) @ Quaternion((-1, 0, 0), f)
        else:
            q = b.rot['braco_' + n.split('_')[1][0]]
            b.rot[n] = Quaternion().slerp(q if q.w >= 0 else -q, BRACO[n.split('_')[0]])
        b.calcular([n])


def _posa(self, clipe, t, modo):
    p = _pose(self, clipe, t, modo)
    self.b.aponta = clipe.aponta(t) if hasattr(clipe, 'aponta') else 0.
    return p


def ligar():
    marionete.Molas.__init__, marionete.Molas.passo, marionete.Transfere.pose = _novo, _anda, _posa
