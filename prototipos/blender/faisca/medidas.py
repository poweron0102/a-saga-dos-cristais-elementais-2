"""Medidas da Faísca, tiradas de imagens/ref_frente, ref_lado e ref_costas. É o contrato entre as partes.

Altura 1 (com as orelhas), pé em z=0, frente em -Y, lado esquerdo dela (E) em +X.
"""
PARTES = ['cabeca', 'orelhas', 'corpo', 'peito', 'cauda', 'cristais']
ROSTO_VISTA = .56, .62
CORPO_VISTA = 1.30

COR = dict(
    pelo='#3FC4C6', pelo_claro='#5FDAD6', pelo_escuro='#1F7F92',
    azul='#2585B4', azul_claro='#3E9CCB', azul_escuro='#154E7C',
    branco='#CFE2E3', branco_claro='#DDEDEC', branco_escuro='#93B2BE',
    olho='#16343F', olho_baixo='#23666B', nariz='#1D3A48', nariz_claro='#3E6272', boca='#6B4A58', risco='#93787C',
    almofada='#5C8E9C', cristal='#30E0E4', cristal_claro='#7CF6F0', cristal_escuro='#07829C',
)
RUG = dict(pelo=.94, branco=.95, olho=.20, nariz=.34, cristal=.30)
AZUL_METAL = .35          # sem um pouco de metal, o sol do jogo deixa o azul das costas leitoso

CENTRO = (0., -.170, .530)          # de onde saem os raios que formam a malha da cabeça
OLHO = dict(x=.1140, z=.5205, rx=.0375, rz=.0530)
NARIZ = dict(z=.4640, rx=.0272, rz=.0175)
BOCA = dict(meio=.4190, fundo=.4075, canto=.4215, x_fundo=.0285, meia=.0560)        # o "w": alturas do meio, das barrigas e dos cantos
