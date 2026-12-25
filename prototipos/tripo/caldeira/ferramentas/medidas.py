"""Medidas e ossos da Caldeira. Unidade: a altura do corpo da Tripo é 1. Frente é -Y, o lado D dela é x negativo."""
ESCALA = 1.82               # no GLB a Mine mede 1. No jogo dá 3,7 m até a boca das chaminés
OMBRO = (-.398, .0, .622)
COTOVELO = (-.398, .0, .4286)
PUNHO = (-.398, .0, .205)   # fundo da boca do antebraço, de onde saem a mão e o canudo
DOBRADICA = (0, -.160, .515)
OLHO = (0, -.227, .628); R_OLHO = .085
CINTURA = .485
RECUO = (.105, .095, .235)  # quanto cada gomo do canudo entra no outro, e o conjunto no braço
DEDOS = (-.051, -.017, .017, .051)


def ossos():
    """nome: (pai, lugar). Todo osso nasce sem giro, então a pose é só o quanto ele se mexe."""
    o = dict(raiz=(None, (0, 0, 0)), corpo=('raiz', (0, 0, 0)), bojo=('corpo', (0, 0, .24)), cabeca=('corpo', (0, .02, CINTURA)), tampa=('cabeca', (0, 0, .783)),
             olho=('cabeca', OLHO), palpebra_cima=('cabeca', OLHO), palpebra_baixo=('cabeca', OLHO), mandibula=('cabeca', DOBRADICA), placa=('bojo', (0, -.37, .245)),
             boca=('cabeca', (0, -.26, .475)), fornalha=('bojo', (0, -.30, .245)), chamine_D=('tampa', (-.1835, -.005, .985)), chamine_E=('tampa', (.1835, -.005, .985)))
    for L, s in (('D', 1), ('E', -1)):
        p = lambda x, y, z: (s * (PUNHO[0] + x), PUNHO[1] + y, PUNHO[2] + z)
        o |= {f'ombro_{L}': ('cabeca', (s * OMBRO[0], *OMBRO[1:])), f'braco_{L}': (f'ombro_{L}', (s * OMBRO[0], *OMBRO[1:])), f'antebraco_{L}': (f'braco_{L}', (s * COTOVELO[0], *COTOVELO[1:])),
              f'mao_{L}': (f'antebraco_{L}', p(0, 0, 0)), f'polegar_a_{L}': (f'mao_{L}', p(.062, 0, -.045)), f'polegar_b_{L}': (f'polegar_a_{L}', p(.0905, .004, -.0755)),
              f'canudo1_{L}': (f'antebraco_{L}', p(0, 0, 0)), f'canudo2_{L}': (f'canudo1_{L}', p(0, 0, -.14)), f'canudo3_{L}': (f'canudo2_{L}', p(0, 0, -.25)), f'bico_{L}': (f'canudo3_{L}', p(0, 0, -.415))}
        for i, x in enumerate(DEDOS, 1): o |= {f'dedo{i}_a_{L}': (f'mao_{L}', p(x, 0, -.110)), f'dedo{i}_b_{L}': (f'dedo{i}_a_{L}', p(x, 0, -.150))}
    # Sinais para o jogo: não movem malha. O valor fica na posição do osso, na altura do GLB dividida por 10.
    o |= {f's_{n}': ('raiz', (0, 0, 0)) for n in SINAIS}
    return o


# x, y e z de cada sinal, de 0 a 1.
SINAIS = dict(calor=('fornalha acesa', 'ferro em brasa', 'olho aceso'), vapor=('chaminés', 'jato do canudo', 'anel em volta'), fogo=('boca', 'faísca', 'fumaça preta'), agua=('gole subindo', 'respingo', 'vapor pelas frestas'))
