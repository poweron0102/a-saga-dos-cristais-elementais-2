"""Chapas que se mexem inteiras: a ombreira e a crista giram uma parte do que gira o braço, sem entortar."""
from mathutils import Quaternion
import marionete

BRACO = {'ombreira1': .55, 'crista1': .12}
_init, _passo = marionete.Molas.__init__, marionete.Molas.passo


def _novo(self, *a, **k):
    _init(self, *a, **k)
    self.ossos = [n for n in self.ossos if n not in BRACO]


def _anda(self, dt, primeiro=False):
    _passo(self, dt, primeiro)
    q = self.b.rot['braco_E']
    for n, f in BRACO.items():
        self.b.rot[n] = Quaternion().slerp(q if q.w >= 0 else -q, f)
    self.b.calcular(list(BRACO))


def ligar():
    if marionete.Molas.passo is not _anda:
        marionete.Molas.__init__, marionete.Molas.passo = _novo, _anda
