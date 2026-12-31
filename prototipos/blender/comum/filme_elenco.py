"""Junta os vídeos já entregues num só: os oito personagens lado a lado, fazendo a mesma coisa e depois o gesto de cada um.
python3 filme_elenco.py [saida.mp4]     precisa de fotos/movimentos.mp4 e prototipos/tripo/<nome>/clipes.json de cada um; não abre o jogo."""
import json, os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
ATELIE, TRIPO = os.path.join(AQUI, '..'), os.path.join(AQUI, '../../tripo')
QUEM = [('brasa', 'Brasa', 'martelar'), ('varga', 'Varga', 'continencia'), ('selenio', 'Selênio', 'conjurar'), ('odete', 'Odete', 'servir'),
        ('tico', 'Tico', 'pular'), ('nilo', 'Nilo', 'pescar'), ('aurelia', 'Aurélia', 'tecer'), ('faisca', 'Faísca', 'sacudir')]
TRECHOS = [('conversa', 4.0), ('andar', 3.0), ('proprio', 4.0), ('correr', 2.4), ('comemorar', 2.6), ('triste', 3.0)]
TROCA = {('aurelia', 'comemorar'): 'erguer'}
L, A = 360, 420                                                       # cada quadro
letra = subprocess.check_output(['fc-match', '-f', '%{file}', 'sans:bold'], text=True)


def onde(nome):
    t, o = 0, {}
    for c in json.load(open(f'{TRIPO}/{nome}/clipes.json')):           # as mesmas contas de filmar.sh
        n = max(1, min(4, round(2.2 / c['dura']))) if c['laco'] else 1
        q = max(20, round(c['dura'] * 30 * n) + (0 if c['laco'] else 8))
        o[c['nome']] = (t, q, c['laco'])
        t += q
    return o


def trecho(a):
    pasta, i, mov, dura, nome, rotulo, proprio = a
    clipes = onde(nome)
    m = proprio if mov == 'proprio' else TROCA.get((nome, mov), mov)
    t, q, laco = clipes[m]
    larg = int(subprocess.check_output(['ffprobe', '-v', 'error', '-show_entries', 'stream=width', '-of', 'csv=p=0', f'{ATELIE}/{nome}/fotos/movimentos.mp4'], text=True))
    assert larg in (480, 960)
    n = round(dura * 30)
    volta = f'loop=loop=-1:size={q}:start=0' if laco else f'tpad=stop_mode=clone:stop_duration={dura}'
    s = f'{pasta}/{i}_{nome}.mp4'
    texto = rotulo if mov != 'proprio' else f'{rotulo} · {m.replace("_", " ")}'
    subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-y', '-threads', '2', '-ss', f'{max(0, t - .5) / 30:.4f}', '-i', f'{ATELIE}/{nome}/fotos/movimentos.mp4', '-vf',
                    f'trim=end_frame={q},setpts=PTS-STARTPTS,crop=480:560:0:30,scale={L}:{A},{volta},'
                    f"trim=end_frame={n},setpts=N/30/TB,drawtext=fontfile={letra}:text='{texto}':x=(w-tw)/2:y=h-34:fontsize=20:fontcolor=white:box=1:boxcolor=black@0.45:boxborderw=6",
                    '-frames:v', str(n), '-r', '30', '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', '12', '-pix_fmt', 'yuv420p', s], check=True)
    return s


if __name__ == '__main__':
    saida = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else f'{ATELIE}/fotos/elenco_animado.mp4')
    with tempfile.TemporaryDirectory() as p, ThreadPoolExecutor(3) as fila:
        ps = list(fila.map(trecho, [(p, i, m, d, *q) for i, (m, d) in enumerate(TRECHOS) for q in QUEM]))
        with open(f'{p}/lista', 'w') as f:
            for i in range(len(TRECHOS)):
                e = ps[i * 8:i * 8 + 8]
                pos = '|'.join(f'{k % 4 * L}_{k // 4 * A}' for k in range(8))
                subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-y', *sum((['-i', x] for x in e), []), '-filter_complex', f'xstack=inputs=8:layout={pos}',
                                '-c:v', 'libx264', '-preset', 'fast', '-crf', '20', '-pix_fmt', 'yuv420p', f'{p}/t{i}.mp4'], check=True)
                f.write(f'file {p}/t{i}.mp4\n')
        subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-y', '-f', 'concat', '-safe', '0', '-i', f'{p}/lista', '-c', 'copy', saida], check=True)
    print('vídeo:', saida)
