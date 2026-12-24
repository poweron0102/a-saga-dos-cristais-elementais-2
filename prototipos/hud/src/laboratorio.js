// Laboratório: compara a HUD antiga com a nova, provoca cada situação e mede. Não faz parte do jogo.
const LAB = (() => {
  const FAIXAS = [['titulo', 'Título na tela', 1.5, 6, .25], ['recolher', 'Kits somem após a luta', 1, 16, 1], ['facanha', 'Façanha na tela', 1.5, 6, .5], ['barra', 'Vida do inimigo após o golpe', 1, 5, .5]];
  const OPCOES = [['modo', 'Quando os kits aparecem', [['auto', 'Automática'], ['sempre', 'Sempre'], ['minima', 'Mínima']]], ['numeros', 'Números de dano', [['todos', 'Todos'], ['fortes', 'Só os fortes'], ['nenhum', 'Nenhum']]], ['tam', 'Tamanho', [[.85, '85%'], [1, '100%'], [1.25, '125%'], [1.5, '150%']]], ['dupla', 'Quem joga', [[false, 'Um jogador'], [true, 'Dupla local']]]];
  const num = v => String(v).replace('.', ','), limpa = () => { const m = sala.m; m.filaMobs = []; m.tiros = []; for (const b of m.mobs) if (b.mob !== 'barril') b.morto = 1; };
  const garante = () => { const m = sala.m; if (!m.maqs.length) { const q = m.rudeus; m.invocar(lidas[1].p, q.x + 2.5, q.z - 2.5, 0, 1); for (let i = 0; i < 70; i++) m.passo(); } return m.maqs[0]; };
  const CENAS = {
    'Título da onda': () => HUD.tituloDaFase(), Façanha: () => { const k = Object.values(FACANHAS); HUD.medalha(k[Math.random() * k.length | 0][0]); },
    'Vida baixa': () => { sala.quem.vida = 24; }, 'Parceiro caído': () => { const h = sala.mine ? sala.m.rudeus : sala.m.mine; Object.assign(h, { vida: 0, caiu: 6 }); sala.m.ev('heroiCaiu', { h, x: h.x, z: h.z }); },
    'Máquina em pane': () => { const o = garante(); sala.m.entrarEmPane(o, o.blocos.find(b => b.tipo === 'fornalha')); }, 'Sem mana': () => { sala.m.mana = 2; sala.avisar('Mine está sem mana'); },
    Golem: () => sala.m.chamar([['golem', 1]]), 'Últimos inimigos': () => { const m = sala.m, v = m.vivos(), R = ROTEIRO[m.fase]; if (R.onda === undefined) return; m.filaMobs = []; m.leva = ONDAS[R.onda].levas.length - 1; m.tLeva = 2; if (v.length < 3) m.chamar([['automato', 3]]); for (const b of v.slice(4)) b.morto = 1; },
    'Fim da onda': () => { const m = sala.m, R = ROTEIRO[m.fase]; limpa(); if (R.onda !== undefined) { m.leva = ONDAS[R.onda].levas.length - 1; m.tLeva = 2; } }, 'Calma, sem luta': () => { const m = sala.m; limpa(); if (ROTEIRO[m.fase].onda !== undefined) { m.leva = -1; m.espera = 25; } m.mana = 100; for (const h of m.herois) h.vida = 100; HUD.ultimo = HUD.uso = -99; },
    'Passagem': () => { const m = sala.m; limpa(); m.fase = 3; m.leva = -1; m.herois.forEach((h, i) => { if (h.monta) m.descerDa(h); Object.assign(h, { x: 12.5 + i * 1.6, z: 29.5, sx: 12.5, sz: 29.5, vx: 0, vz: 0, queda: 0 }); }); },
  };
  const FAIXA_TEMPO = 24, LINHAS = [['titulo', 'Título', '#f7c576'], ['kits', 'Kits', '#7dffb0'], ['chao', 'Vida no chão', '#ffd25a'], ['dica', 'Dicas', '#8fd0ff'], ['facanha', 'Façanha', '#ff98c5'], ['chefe', 'Chefe', '#ff6a4a']], hist = Object.fromEntries(LINHAS.map(([k]) => [k, []]));
  let e, tMede = 0, conta = {};

  /** Parte da tela coberta por painel ou texto fixo, e quantas palavras há para ler. */
  function medir2() {
    const Q = $('#quadro').getBoundingClientRect(), W = 128, H = 72, g = new Uint8Array(W * H); let palavras = 0; const seletor = cfgHud.nova ? '.rosto, .vaga, #titulo > *, .chefe, #restam img, .medalha, #dica span, #fala, #mirando, #tudo > div' : '.heroi, #objetivo, #feitos, #aviso, #barra > *';
    for (const q of document.querySelectorAll(seletor.split(', ').map(s => '#sala ' + s).join(', '))) {
      let op = 1; for (let p = q; p && p.id !== 'sala'; p = p.parentElement) { const s = getComputedStyle(p); op *= s.display === 'none' ? 0 : +s.opacity; } if (op < .15) continue; let r = q.getBoundingClientRect(); if (q.classList.contains('rosto')) { const f = r.width * .1; r = { left: r.left - f, right: r.right + f, top: r.top - f, bottom: r.bottom, width: r.width, height: r.height }; } if (!r.width || !r.height) continue; const tx = (q.innerText || '').trim(); if (tx) palavras += tx.split(/\s+/).length; else if (q.parentElement.id === 'titulo' && q.tagName !== 'IMG' && !q.children.length) continue;
      for (let y = Math.max(0, Math.floor((r.top - Q.top) / Q.height * H)); y < Math.min(H, (r.bottom - Q.top) / Q.height * H); y++) for (let x = Math.max(0, Math.floor((r.left - Q.left) / Q.width * W)); x < Math.min(W, (r.right - Q.left) / Q.width * W); x++) g[y * W + x] = 1;
    }
    return { area: g.reduce((a, b) => a + b, 0) / g.length * 100, palavras };
  }
  function linhaDoTempo() {
    const c = e.querySelector('canvas'); if (!c) return; const s = 2; if (c.width !== 288 * s) { c.width = 288 * s; c.height = 128 * s; } const g = c.getContext('2d'), t = HUD.t, X = q => 82 + (q - t + FAIXA_TEMPO) / FAIXA_TEMPO * 206; g.setTransform(s, 0, 0, s, 0, 0); g.clearRect(0, 0, 288, 128); g.font = '500 11.5px Grotesk'; g.textBaseline = 'middle';
    LINHAS.forEach(([k, n, cor], i) => { const y = 10 + i * 18; g.fillStyle = '#b9c9dc'; g.textAlign = 'left'; g.fillText(n, 0, y); g.fillStyle = '#1a2a42'; g.fillRect(82, y - 5, 206, 10); g.fillStyle = cor; for (const [a, b] of hist[k]) { const x0 = Math.max(82, X(a)), x1 = X(b ?? t); if (x1 > 82) g.fillRect(x0, y - 5, Math.max(1.5, x1 - x0), 10); if (x1 - x0 > 30) { g.fillStyle = '#101a2b'; g.textAlign = 'center'; g.fillText(num(((b ?? t) - a).toFixed(1)) + ' s', (x0 + x1) / 2, y + .5); g.fillStyle = cor; } } });
    g.fillStyle = '#8295ad'; for (const q of [-20, -10, 0]) { g.textAlign = q ? 'center' : 'right'; g.fillText(q ? `${-q} s atrás` : 'agora', X(t + q), 120); }
  }
  function desenhar() {
    e.innerHTML = `<header><h2>Laboratório</h2><button data-a="fecha">Fechar</button></header>
      <h3>Comparar no meio da luta (tecla J)</h3><div class="grade"><button data-nova="0" class="${cfgHud.nova ? '' : 'on'}">HUD do arsenal</button><button data-nova="1" class="${cfgHud.nova ? 'on' : ''}">HUD nova</button></div>
      <div class="conta" style="margin-top:9px"><span></span><small>Antiga</small><small>Nova</small><span>Tela coberta agora</span><b id="aA"></b><b id="aN"></b><span>Palavras para ler agora</span><b id="pA"></b><b id="pN"></b></div><p>Conta a HUD que está na tela. Troque com J para medir a outra no mesmo momento.</p>
      <h3>Provocar uma situação</h3><div class="grade">${Object.keys(CENAS).map(k => `<button data-cena="${k}">${k}</button>`).join('')}</div>
      <h3>O que esteve na tela</h3><canvas></canvas>
      <h3>Tempos</h3>${FAIXAS.map(([k, n, a, b, p]) => `<label>${n}<b data-v="${k}">${num(cfgHud[k])} s</b><input type="range" data-t="${k}" min="${a}" max="${b}" step="${p}" value="${cfgHud[k]}"></label>`).join('')}
      ${OPCOES.map(([k, n, os]) => `<h3>${n}</h3><div class="grade">${os.map(([v, t]) => `<button data-o="${k}" data-val='${JSON.stringify(v)}' class="${cfgHud[k] === v ? 'on' : ''}">${t}</button>`).join('')}</div>`).join('')}
      <h3>Chamar inimigos</h3><div class="grade">${CHAMADAS.map(([k, n], i) => `<button class="mob" data-mob="${i}" title="${n} × ${MOBS[k].nome}"><img src="${ICO['m_' + k]}" alt="${MOBS[k].nome}"></button>`).join('')}</div>
      <h3>Levar embora</h3><div class="grade"><button data-a="copia">Copiar meus ajustes</button><button data-a="padrao">Voltar ao padrão</button><button data-a="dicas">Ver as dicas de novo</button></div><p id="copiado"></p>`;
    contas();
  }
  function contas() { const f = (id, v) => { const q = $(id); if (q) q.textContent = v ?? '–'; }; const A = conta.antiga, N = conta.nova, p = v => v && num(v.area.toFixed(1)) + '%'; f('#aA', p(A)); f('#aN', p(N)); f('#pA', A && A.palavras); f('#pN', N && N.palavras); }
  const resumo = () => 'Ajustes da HUD: ' + [...FAIXAS.map(([k, n]) => `${n.toLowerCase()} ${num(cfgHud[k])} s`), ...OPCOES.map(([k, n, os]) => `${n.toLowerCase()}: ${os.find(([v]) => v === cfgHud[k])[1].toLowerCase()}`)].join('; ') + '.';
  async function copiar2() { const t = resumo(), q = $('#copiado'); try { await navigator.clipboard.writeText(t); q.textContent = 'Copiado. Cole na conversa.'; } catch { q.textContent = t; const r = document.createRange(); r.selectNodeContents(q); getSelection().removeAllRanges(); getSelection().addRange(r); } }
  const muda = () => { guardarHud(); HUD.aplicar(); desenhar(); };

  return {
    ligar() {
      e = $('#lab'); const E = $('#entrada'); HUD.parado = true; E.innerHTML = `<h1>HUD nova na arena</h1><p>É a mesma batalha do arsenal, com as máquinas do Rudeus e as magias da Mine. Só a interface mudou.</p><ul><li><kbd>1 a 4</kbd><span>Segure para mirar uma máquina, solte para montar</span></li><li><kbd>Q</kbd><span>Segure para ver tudo o que saiu da tela</span></li><li><kbd>J</kbd><span>Trocar entre a HUD do arsenal e a nova</span></li><li><kbd>L</kbd><span>Laboratório: provocar situações e ajustar os tempos</span></li></ul><button id="bJogar">Jogar</button>`; $('#bJogar').onclick = () => this.jogar(); $('#abreLab').onclick = () => this.abrir();
      e.addEventListener('click', ev => { const b = ev.target.closest('button'); if (!b) return; const d = b.dataset; b.blur(); if (d.a === 'fecha') return this.abrir(false); if (d.a === 'copia') return copiar2(); if (d.a === 'padrao') { Object.assign(cfgHud, CFG_PADRAO); return muda(); } if (d.a === 'dicas') { HUD.esquecer(); return sala.recomecar(); } if (d.nova) return this.trocar(d.nova === '1'); if (d.cena) return CENAS[d.cena](); if (d.mob) return sala.m.chamar([CHAMADAS[d.mob]]); if (d.o) { cfgHud[d.o] = JSON.parse(d.val); muda(); } });
      e.addEventListener('input', ev => { const k = ev.target.dataset.t; if (!k) return; cfgHud[k] = +ev.target.value; e.querySelector(`[data-v="${k}"]`).textContent = num(cfgHud[k]) + ' s'; guardarHud(); }); e.addEventListener('keydown', ev => ev.target.blur && ev.target.type === 'range' && !/Arrow/.test(ev.key) && ev.target.blur());
    },
    jogar() { $('#entrada').hidden = true; HUD.parado = false; sala.recomecar(); if (document.activeElement) document.activeElement.blur(); },
    abrir(sim = e.hidden) { e.hidden = !sim; $('#abreLab').classList.toggle('aberto', sim); $('#sala').classList.toggle('lab', sim); if (sim) desenhar(); },
    trocar(nova = !cfgHud.nova) { cfgHud.nova = nova; muda(); },
    medir: medir2, cenas: CENAS, resumo,
    quadro() {
      if (HUD.parado) return; const s = HUD.estado(), t = HUD.t; for (const [k] of LINHAS) { const L = hist[k], u = L[L.length - 1]; if (s[k] && (!u || u[1] !== undefined)) L.push([t]); else if (!s[k] && u && u[1] === undefined) u[1] = t; while (L.length && L[0][1] !== undefined && L[0][1] < t - FAIXA_TEMPO) L.shift(); }
      if (e.hidden) return; linhaDoTempo(); if (performance.now() - tMede > 400) { tMede = performance.now(); conta[cfgHud.nova ? 'nova' : 'antiga'] = medir2(); contas(); }
    },
  };
})();
