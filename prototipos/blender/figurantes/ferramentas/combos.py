"""Escreve combos.json: cores por grupo, o que combina com o quê e as pessoas prontas. Rode com python3, sem Blender."""
import json
import os

AQUI = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PELE = {'clara': '#F2C7A6', 'rosada': '#EBB596', 'media': '#D39C74', 'morena': '#B5784F', 'escura': '#8A5638', 'retinta': '#643C29'}
CABELO = {'preto': '#2B2429', 'castanho_escuro': '#4A2F22', 'castanho': '#74492E', 'ruivo': '#8E4420', 'palha': '#C29656', 'grisalho': '#8D868A', 'branco': '#D3CDCB'}
C = {
    'morador': dict(pano1=['#7B8450', '#96693F', '#6E5140', '#A68B5B', '#8C4F3A', '#5F6B4E', '#B08A4A', '#69605A'], pano2=['#E3D3B0', '#C9B68E', '#A9A276', '#B97F4E', '#D8C6A8', '#8E7355'], couro=['#503728', '#66452D', '#3A2B24'], metal=['#B08D4A', '#9A9AA0']),
    'ordem': dict(pano1=['#9C4A2C', '#1F4B55', '#B35E33', '#2C5A60', '#7D3B2A'], pano2=['#D9C29A', '#245059', '#A9542F'], couro=['#613D27', '#4C3122', '#3E2D28'], metal=['#C0924A', '#A9793F']),
    'conclave': dict(pano1=['#6A4A94', '#9C7CC0', '#57407F', '#B49AD0', '#7E5CA6'], pano2=['#D6A640', '#C9973A'], couro=['#3F314C', '#4C382F'], metal=['#D6A640']),
    'guarda': dict(pano1=['#3E5C86', '#34507A', '#4A6A94'], pano2=['#2B456C', '#34507A'], couro=['#4F3526', '#322C2C'], metal=['#AEB6C2', '#9BA4B2']),
}
CALCAS = {'morador': ['#5B4A3C', '#6B6350', '#4F5245', '#7A5F45'], 'ordem': ['#23464F', '#3C3A3A', '#4E4038'], 'conclave': ['#57407F'], 'guarda': ['#5C616C', '#4A4E5A']}
POR_CABELO = ['raspado', 'curto', 'coque', 'repartido', 'chanel', 'rabo', 'calvo', 'cacheado', 'ondulado']
CHAPEUS = {  # cabelos que cabem embaixo
    'nenhum': ['raspado', 'curto', 'coque', 'chanel', 'rabo', 'calvo', 'cacheado', 'ondulado', 'repartido'],
    'gorro': ['raspado', 'repartido', 'coque', 'chanel', 'calvo', 'ondulado'],
    'boina': ['raspado', 'repartido', 'coque', 'chanel', 'calvo', 'rabo', 'ondulado'],
    'lenco': ['repartido', 'raspado'],
    'capuz': ['repartido', 'raspado'],
    'elmo': ['raspado', 'repartido'],
    'oculos': ['raspado', 'repartido', 'coque', 'chanel', 'curto', 'rabo', 'ondulado'],
}
EXTRAS = {  # troncos em que cada extra serve
    'cachecol': ['camisa', 'casaco', 'sueter', 'avental', 'couraca'],
    'xale': ['camisa', 'sueter'],
    'capa': ['couraca'],
    'luvas': ['camisa', 'avental', 'sueter'],
    'bolsa': ['camisa', 'avental', 'sueter'],
    'avental_pano': ['camisa', 'sueter'],
}
PERNAS = {'camisa': ['calca', 'calca_bota_alta', 'saia'], 'casaco': ['calca', 'calca_bota_alta', 'saia'], 'avental': ['calca', 'calca_bota_alta'], 'sueter': ['calca', 'calca_bota_alta', 'saia'], 'tunica': ['tunica'], 'couraca': ['calca', 'calca_bota_alta']}

P = []


def pessoa(nome, grupo, rosto, pele, cabelo, cor, tronco, pernas, p1, p2, largo=0., chapeu=None, barba=None, extras=(), couro=None, metal=None, altura=1., cabeca=1., **por):
    pecas = [f'rosto__{rosto}', f'cabelo__{cabelo}'] + ([f'barba__{barba}'] if barba else []) + ([f'chapeu__{chapeu}'] if chapeu else []) + [f'tronco__{tronco}', f'pernas__{pernas}'] + [f'extra__{x}' for x in extras]
    g = C[grupo]
    P.append(dict(nome=nome, grupo=grupo, pecas=pecas, cores=dict(pele=PELE[pele], cabelo=CABELO[cor], pano1=p1, pano2=p2, couro=couro or g['couro'][0], metal=metal or g['metal'][0]), por_peca={k: v for k, v in por.items()}, largo=largo, altura=altura, cabeca=cabeca))


# ---------- moradores ----------
pessoa('lavadeira', 'morador', 'moca', 'clara', 'coque', 'castanho', 'camisa', 'saia', '#7B8450', '#E3D3B0', .15, extras=['xale'], altura=.96, pernas__saia=dict(pano1='#6E5140', pano2='#8E7355'), extra__xale=dict(pano2='#8E7F4C'))
pessoa('lenhador', 'morador', 'moco', 'rosada', 'curto', 'castanho_escuro', 'casaco', 'calca', '#A8743A', '#E3D3B0', .45, extras=['cachecol'], altura=1.04, pernas__calca=dict(pano1='#5B4A3C'), extra__cachecol=dict(pano2='#8C4F3A'))
pessoa('avo_do_gorro', 'morador', 'velho', 'clara', 'calvo', 'grisalho', 'sueter', 'calca', '#5F6B4E', '#C9B68E', .70, chapeu='gorro', barba='bigode', altura=.97, pernas__calca=dict(pano1='#5B4A3C'), chapeu__gorro=dict(pano1='#96693F', pano2='#B08A4A'))
pessoa('avo_do_lenco', 'morador', 'velha', 'rosada', 'repartido', 'grisalho', 'sueter', 'saia', '#8C4F3A', '#D8C6A8', .55, chapeu='lenco', extras=['avental_pano'], altura=.91, pernas__saia=dict(pano1='#5F6B4E', pano2='#A9A276'), chapeu__lenco=dict(pano2='#A9A276'))
pessoa('padeira', 'morador', 'moca', 'escura', 'cacheado', 'preto', 'camisa', 'saia', '#B97F4E', '#E3D3B0', .80, extras=['avental_pano'], altura=.97, pernas__saia=dict(pano1='#8C4F3A', pano2='#B97F4E'), extra__avental_pano=dict(pano2='#E3D3B0'))
pessoa('carregador', 'morador', 'moco', 'retinta', 'raspado', 'preto', 'sueter', 'calca_bota_alta', '#B08A4A', '#6E5140', .65, barba='cheia', extras=['cachecol'], altura=1.05, pernas__calca_bota_alta=dict(pano1='#4F5245'), extra__cachecol=dict(pano2='#5F6B4E'))
pessoa('viajante', 'morador', 'moca', 'media', 'rabo', 'ruivo', 'camisa', 'calca_bota_alta', '#69605A', '#D8C6A8', .0, extras=['bolsa'], altura=1.0, pernas__calca_bota_alta=dict(pano1='#7A5F45'))
pessoa('feirante', 'morador', 'moco', 'morena', 'ondulado', 'castanho_escuro', 'camisa', 'calca', '#8C4F3A', '#C9B68E', .35, barba='cavanhaque', altura=1.01, pernas__calca=dict(pano1='#6B6350'))
pessoa('viuva', 'morador', 'velha', 'morena', 'coque', 'branco', 'casaco', 'saia', '#69605A', '#D8C6A8', .30, altura=.93, pernas__saia=dict(pano1='#4F4440', pano2='#69605A'))
pessoa('menino', 'morador', 'moco', 'rosada', 'curto', 'palha', 'sueter', 'calca', '#96693F', '#E3D3B0', .10, chapeu=None, extras=['cachecol'], altura=.70, cabeca=1.16, pernas__calca=dict(pano1='#5F6B4E'), extra__cachecol=dict(pano2='#B97F4E'))
pessoa('menina', 'morador', 'moca', 'clara', 'chanel', 'castanho', 'casaco', 'saia', '#A4553C', '#E3D3B0', .05, chapeu='gorro', altura=.68, cabeca=1.18, pernas__saia=dict(pano1='#6E5140', pano2='#8E7355'), chapeu__gorro=dict(pano1='#E3D3B0', pano2='#7B8450'))
# ---------- Ordem dos Artífices ----------
pessoa('ferreiro', 'ordem', 'moco', 'rosada', 'curto', 'ruivo', 'avental', 'calca', '#9C4A2C', '#D9C29A', .90, chapeu='oculos', barba='cheia', extras=['luvas'], altura=1.04, pernas__calca=dict(pano1='#23464F'))
pessoa('montadora', 'ordem', 'moca', 'clara', 'chanel', 'preto', 'avental', 'calca_bota_alta', '#2C5A60', '#D9C29A', .05, chapeu='boina', extras=['bolsa'], altura=.98, pernas__calca_bota_alta=dict(pano1='#3C3A3A'), chapeu__boina=dict(pano2='#1F4B55'))
pessoa('mestre_de_obra', 'ordem', 'velho', 'morena', 'calvo', 'branco', 'avental', 'calca', '#B35E33', '#D9C29A', .75, barba='bigode', couro='#4C3122', altura=.99, pernas__calca=dict(pano1='#3C3A3A'))
pessoa('aprendiz', 'ordem', 'moco', 'escura', 'cacheado', 'preto', 'camisa', 'calca', '#1F4B55', '#D9C29A', .0, extras=['luvas'], altura=.92, pernas__calca=dict(pano1='#4E4038'))
pessoa('caldeireira', 'ordem', 'moca', 'media', 'rabo', 'castanho_escuro', 'sueter', 'calca_bota_alta', '#9C4A2C', '#245059', .40, chapeu='oculos', altura=1.0, pernas__calca_bota_alta=dict(pano1='#23464F'))
pessoa('relojoeiro', 'ordem', 'velho', 'clara', 'ondulado', 'grisalho', 'camisa', 'calca', '#245059', '#D9C29A', .20, chapeu='boina', barba='cavanhaque', altura=.96, pernas__calca=dict(pano1='#4E4038'), chapeu__boina=dict(pano2='#9C4A2C'))
# ---------- Conclave das Runas ----------
pessoa('novico', 'conclave', 'moco', 'clara', 'raspado', 'palha', 'tunica', 'tunica', '#9C7CC0', '#D6A640', .05, chapeu='capuz', altura=.95, chapeu__capuz=dict(pano1='#6A4A94'))
pessoa('copista', 'conclave', 'moca', 'morena', 'repartido', 'preto', 'tunica', 'tunica', '#6A4A94', '#D6A640', .25, chapeu='capuz', altura=.97, chapeu__capuz=dict(pano1='#9C7CC0'))
pessoa('leitora', 'conclave', 'moca', 'clara', 'chanel', 'ruivo', 'tunica', 'tunica', '#B49AD0', '#C9973A', .0, altura=1.0)
pessoa('arquivista', 'conclave', 'velho', 'rosada', 'calvo', 'grisalho', 'tunica', 'tunica', '#57407F', '#D6A640', .95, altura=.97)
pessoa('runista', 'conclave', 'velha', 'escura', 'coque', 'branco', 'tunica', 'tunica', '#7E5CA6', '#C9973A', .50, altura=.93)
pessoa('escriba', 'conclave', 'moco', 'media', 'ondulado', 'castanho_escuro', 'tunica', 'tunica', '#7E5CA6', '#D6A640', .30, barba='cavanhaque', altura=1.02)
# ---------- guardas ----------
pessoa('guarda_da_muralha', 'guarda', 'moco', 'rosada', 'raspado', 'castanho_escuro', 'couraca', 'calca_bota_alta', '#3E5C86', '#2B456C', .15, chapeu='elmo', extras=['capa'], altura=1.03, pernas__calca_bota_alta=dict(pano1='#5C616C', couro='#322C2C'))
pessoa('guarda_do_portao', 'guarda', 'moca', 'escura', 'repartido', 'preto', 'couraca', 'calca_bota_alta', '#34507A', '#34507A', .0, chapeu='elmo', altura=1.0, pernas__calca_bota_alta=dict(pano1='#4A4E5A', couro='#322C2C'))
pessoa('sargento', 'guarda', 'velho', 'media', 'raspado', 'grisalho', 'couraca', 'calca', '#3E5C86', '#2B456C', .80, barba='bigode', extras=['cachecol'], altura=1.01, pernas__calca=dict(pano1='#5C616C', couro='#322C2C'), extra__cachecol=dict(pano2='#8FA3BD'))

for p in P:             # as tabelas valem para as prontas também
    d = {}
    for x in p['pecas']:
        d.setdefault(x.split('__')[0], []).append(x.split('__')[1])
    t, ch = d['tronco'][0], d.get('chapeu', ['nenhum'])[0]
    assert d['cabelo'][0] in CHAPEUS[ch], (p['nome'], ch, d['cabelo'])
    assert d['pernas'][0] in PERNAS[t], (p['nome'], t, d['pernas'])
    assert all(t in EXTRAS[x] for x in d.get('extra', [])), (p['nome'], d['extra'])

saida = dict(
    leia='Cores em sRGB: o jogo multiplica a cor do material (base_color) pela cor da região. `por_peca` troca a cor de uma região só naquela peça; sem ele, a pessoa ainda fica certa com `cores`. `altura` e `cabeca` são a escala do boneco e do osso cabeca. `fixo` nunca muda.',
    regioes=['pele', 'cabelo', 'pano1', 'pano2', 'couro', 'metal', 'fixo'],
    cores=dict(pele=PELE, cabelo=CABELO, pano={g: dict(**c, calca=CALCAS[g]) for g, c in C.items()}),
    combina=dict(
        cabelo_por_chapeu=CHAPEUS, pernas_por_tronco=PERNAS, tronco_por_extra=EXTRAS, pernas_por_extra={'avental_pano': ['saia']},
        barba_por_rosto={'moco': ['cheia', 'bigode', 'cavanhaque'], 'velho': ['cheia', 'bigode', 'cavanhaque'], 'moca': [], 'velha': []},
        chapeu_por_tronco={'capuz': ['tunica']}, extra_com_chapeu_capuz=[], extras_que_nao_vao_juntos=[['cachecol', 'xale'], ['cachecol', 'capa'], ['xale', 'bolsa'], ['cachecol', 'bolsa']],
        barba_cheia_com_cachecol=True,
        tronco_por_grupo={'morador': ['camisa', 'casaco', 'sueter'], 'ordem': ['avental', 'camisa', 'sueter'], 'conclave': ['tunica'], 'guarda': ['couraca']},
        chapeu_por_grupo={'morador': ['nenhum', 'gorro', 'lenco', 'boina'], 'ordem': ['nenhum', 'oculos', 'boina'], 'conclave': ['nenhum', 'capuz'], 'guarda': ['elmo', 'nenhum']},
        braco_abre_por_extra={'extra__bolsa': [1.5, 0.]},      # o mesmo de ABRE_EXTRA em medidas.py: soma a `largo`, lados E e D
        so_no_movimento={'extra__sopa': ['sentada_comer']}),
    pessoas=P)
with open(os.path.join(AQUI, 'combos.json'), 'w') as f:
    f.write(json.dumps(saida, ensure_ascii=False, indent=1))
print(len(P), 'pessoas')
