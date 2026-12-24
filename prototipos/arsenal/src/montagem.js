// Oficina: escolher a peça, encostar numa face e pronto. A máquina já briga na bancada ao lado.
const jogo4 = ns => ns.map(n => PROJETOS.find(p => p.nome === n).p), PADRAO_ARSENAL = jogo4(['Bombarda rúnica', 'Punho rúnico', 'Carrossel', 'Muralha móvel']), PADRAO_ANTIGO = jogo4(['Torre rastreadora', 'Fatiador', 'Tanque dragão', 'Pinball']);
const of = { slot: 1, livro: PADRAO_ARSENAL.map(copiar), peca: null, info: null, sobre: null, dir: null, espelho: true, estrago: 1, volta: [], recado: null, nosMobs: false };
try {
  const s = JSON.parse(localStorage.getItem('arsenal')); if (s && s.estrago > 0) of.estrago = s.estrago; if (s && s.livro.length === 4 && s.livro.every(p => p[NUCLEO] && Object.values(p).every(b => PARTES[b[0]]))) { of.livro = s.livro; if (!s.v) { if (s.livro.every((p, i) => igual3(p, PADRAO_ANTIGO[i]))) of.livro = PADRAO_ARSENAL.map(copiar); else of.novidade = true; } }
  if (!localStorage.getItem('grimorio')) est.livro = [MODELOS[0].pecas, MODELOS[1].pecas, { '1,0': 'sopro', '0,1': 'fogo', '1,-1': 'fogo' }, { '1,0': 'muro', '0,1': 'agua', '1,-1': 'ar', '1,1': 'ampliar' }].map(p => ({ ...p }));
} catch { }
const guardarArsenal = () => { try { localStorage.setItem('arsenal', JSON.stringify({ v: 2, livro: of.livro, estrago: of.estrago })); } catch { } };
const projeto = () => of.livro[of.slot];
let lidas = [], fotos = [], mesa, rendMesa;
const reler = () => { lidas = of.livro.map(lerMaquina); }, fotografar = so => of.livro.forEach((p, i) => { if (so === undefined || so === i) fotos[i] = estudio.maquina(p); });

const abas = () => [['oficina', ICO.rudeus, 'Oficina'], ['grimorio', ICO.mine, 'Grimório'], ['sala', ICO.mira, 'Arena']].map(([a, i, n]) => `<button class="aba placa ${est.aba === a ? 'on ' + (a === 'oficina' ? 'obra' : '') : ''}" data-ir="${a}"><img src="${i}" alt="">${n}</button>`).join('');
function topo() { $('#topo').innerHTML = abas() + [0, 1, 2, 3].map(i => cartao(i)).join(''); }
function cartaoObra(i, sala) { const m = lidas[i]; return `<button class="magia placa obra ${!sala && i === of.slot ? 'on' : ''}" data-obra="${i}"><img class="foto" src="${fotos[i]}" alt=""><div><b>${i + 1}</b><span>${m.nome}</span></div>${sala ? `<small class="carga">${m.carga}</small><i class="hp"></i>${m.n.relicario ? '<em class="rel"></em>' : ''}<em class="falta"></em><em class="seg"></em>` : ''}</button>`; }
const topoObra = () => { $('#topoO').innerHTML = abas() + [0, 1, 2, 3].map(i => cartaoObra(i)).join(''); };
function paletaObra() { const c = lidas[of.slot].carga; $('#paletaO').innerHTML = GRUPOS_P.map(([g, n, q]) => `<h3>${n}<small>${q}</small></h3><div>${Object.entries(PARTES).filter(([, b]) => b.grupo === g).map(([id, b]) => `<button class="peca placa ${of.peca === id ? 'on' : ''} ${c + b.carga > LIMITE_CARGA ? 'caro' : ''}" data-parte="${id}" data-g="${g}" aria-pressed="${of.peca === id}"><img src="${ICO['p_' + id]}" alt="" draggable="false"><span>${b.nome}</span><i>${b.carga}</i></button>`).join('')}</div>`).join(''); }
const ajustes = () => { $('#ajustes').innerHTML = `<div><button data-a="espelho" class="${of.espelho ? 'on' : ''}"><kbd>X</kbd>Espelho ${of.espelho ? 'ligado' : 'desligado'}</button></div><div>${of.peca ? '<button data-a="solta"><kbd>Esc</kbd>Largar peça</button>' : ''}</div>`; };

/** O que aconteceria com um clique agora. */
function previa() {
  const s = of.sobre; if (!s || !of.peca) return null; if (s.d === 5) return { erro: 'Nada cabe embaixo. Use os lados ou o topo.' };
  const r = prender(projeto(), s.k, s.d, of.peca, of.dir, of.espelho), k = passo3(s.k, s.d); if (r.erro) return { erro: r.erro, fantasmas: cabe3(k) && !projeto()[k] ? [{ k, tipo: of.peca, dir: of.dir ?? (s.d < 4 ? s.d : 0) }] : [] };
  return { ...r, fantasmas: r.postas.map(q => ({ k: q, tipo: of.peca, dir: r.p[q][1] })) };
}
function marcarMesa() { const v = previa(), s = of.sobre, par = s && of.espelho && projeto()[espelhar(s.k)] && projeto()[espelhar(s.k)][0] === projeto()[s.k][0] ? [espelhar(s.k)] : []; mesa.marcar(v ? { fantasmas: v.fantasmas, ruim: !!v.erro } : s && !of.peca ? { sobre: [s.k, ...par] } : null); const c = $('#mesa').classList; c.toggle('mira', !!v && !v.erro); c.toggle('pega', !!s && !of.peca && s.k !== NUCLEO); }
function tiraObra() {
  const t = $('#tiraO'), m = lidas[of.slot], s = of.sobre, v = previa(); let cls = '', a, b = '';
  if (of.recado) { a = of.recado.texto; cls = of.recado.ruim ? 'erro' : ''; } else if (v) { if (v.erro) { a = v.erro; cls = 'erro'; } else { const g = giraCom(v.p, v.postas[0]); a = `${v.postas.length > 1 ? 'Duas de uma vez: ' : ''}${PARTES[of.peca].nome}${g ? (v.p[g][0] === 'cabeca' ? ', mira com a Cabeça' : ', gira com o Rotor') : ''}`; const L = of.peca === 'relicario' ? leRelicario(v.p, v.postas[0]).texto : PASSA_MAGIA[of.peca] && Object.keys(v.p).some(k => v.p[k][0] === 'relicario' && ligasDe(v.p, k).includes(v.postas[0])) ? 'Encostada no Relicário: ' + PASSA_MAGIA[of.peca] + '.' : null; b = L || PARTES[of.peca].faz; } }
  else if (s) { const P = PARTES[projeto()[s.k][0]]; a = P.nome; b = projeto()[s.k][0] === 'relicario' ? leRelicario(projeto(), s.k).texto : P.faz; } else if (of.info) { a = PARTES[of.info].nome; b = PARTES[of.info].faz; } else if (m.avisos.length) { a = m.avisos[0].texto; cls = 'aviso'; } else if (of.peca) { a = `${PARTES[of.peca].nome} na mão`; b = PARTES[of.peca].faz; } else if (of.novidade) { a = 'Novo: Relicário e três máquinas rúnicas.'; b = 'Seus projetos continuam aqui. Aperte M para ver os novos modelos.'; } else if (m.valido && fornalhaExposta(projeto()) > 1) { a = `Fornalha exposta em ${fornalhaExposta(projeto())} lados`; b = 'Se ela quebrar, a máquina explode. Encoste Bloco ou Blindagem para proteger.'; } else { a = 'Encaixou, funciona.'; b = 'Não há cano nem eixo para ligar. Escolha uma peça e clique em uma face.'; }
  t.className = cls; t.innerHTML = `<b>${a}</b>${b ? `<span>${b}</span>` : ''}`;
}
function leituraObra() {
  const m = lidas[of.slot], n1 = v => v.toFixed(1).replace('.0', '').replace('.', ',');
  $('#medidas').innerHTML = `<span><b>${m.carga}</b> de Carga</span><i style="--v:${m.carga / LIMITE_CARGA * 100}%;--c:#f7c576"></i><span>limite ${LIMITE_CARGA}</span><span><b>${m.vida}</b> de vida</span><i style="--v:${Math.min(100, m.vida / 1800 * 100)}%;--c:#7ddc6a"></i><span>${m.rodas ? n1(m.vel) + ' casas/s' : 'fica parada'}</span>`;
  const ks = Object.keys(m.p), arm = Object.entries(m.n).filter(([t]) => !['fornalha', 'bloco'].includes(t)).sort((a, b) => (ATIRAM.includes(b[0]) || CORPO_A_CORPO.includes(b[0])) - (ATIRAM.includes(a[0]) || CORPO_A_CORPO.includes(a[0])) || PARTES[b[0]].carga * b[1] - PARTES[a[0]].carga * a[1]);
  $('#passosO').innerHTML = arm.map(([t, q]) => { const g = ks.filter(k => m.p[k][0] === t).map(k => giraCom(m.p, k)).filter(Boolean).map(k => m.p[k][0]); return `<div class="tem" data-info="${t}"><img src="${ICO['p_' + t]}" alt=""><b>${q > 1 ? q + '× ' : ''}${PARTES[t].nome}</b><small>${t === 'relicario' ? leRelicario(m.p, ks.find(k => m.p[k][0] === t)).curto : g.length ? (g[0] === 'cabeca' ? 'mira sozinha' : 'girando') : CORPO_A_CORPO.includes(t) ? 'ao encostar' : ATIRAM.includes(t) ? 'atira em frente' : t === 'cabeca' ? 'segue o alvo' : t === 'rotor' ? 'gira sem parar' : GRUPOS_P.find(z => z[0] === PARTES[t].grupo)[2]}</small></div>`; }).join('') || '<p style="color:var(--mudo);grid-column:1/-1;font-size:13px;line-height:1.4">Só a Fornalha por enquanto. Abra os Modelos com M se quiser um ponto de partida.</p>';
  const c = ks.length > 1 ? combosDe(m) : []; $('#cenarioO').hidden = !c.length; $('#cenarioO').innerHTML = c.length ? '<b>Com a magia da Mine</b>' + c.slice(0, arm.length > 6 ? 2 : arm.length > 4 ? 3 : 4).map(q => `<span><img src="${q.rel ? ICO.p_relicario : q.forma ? ICO[q.forma] : iconeDe(q.ef)}" alt="${q.rel ? 'Relicário' : q.forma ? PECAS[q.forma].nome : EFEITOS[q.ef].nome}">${q.texto}</span>`).join('') : '';
}
function lancarNela() { $('#lancarNela').innerHTML = 'Mine lança' + feiticos.map((c, i) => { const n = c.raizes[0]; return n && c.valido ? `<button data-lanca="${i}" title="${c.nome}"><img src="${ICO[n.forma]}" alt="${c.nome}">${n.efeito !== 'arcano' ? `<img src="${iconeDe(n.efeito)}" alt="">` : ''}</button>` : ''; }).join('') + `<button class="onde" data-onde="1">${of.nosMobs ? 'nos inimigos' : 'na máquina'}</button>`; }
function tudoObra(novas) { reler(); fotografar(of.slot); mesa.refazer(projeto(), novas); topoObra(); paletaObra(); ajustes(); lancarNela(); marcarMesa(); tiraObra(); leituraObra(); $('#bDesfazerO').disabled = !of.volta.length; $('#bLimparO').disabled = !lidas[of.slot].valido; }

function mudarProjeto(p, { novas, semVolta } = {}) { if (!semVolta) { of.volta.push([of.slot, copiar(projeto())]); if (of.volta.length > 80) of.volta.shift(); } of.livro[of.slot] = p; of.recado = null; guardarArsenal(); tudoObra(novas); bancadaO.recomecar(); }
const falar = (texto, ruim) => { of.recado = { texto, ruim }; tiraObra(); clearTimeout(of.tr); of.tr = setTimeout(() => { of.recado = null; tiraObra(); }, 2600); if (ruim) SOM.tocar('aviso', .3, 1.5); };
function encaixarAqui() { const v = previa(); if (!v) return; if (v.erro) return falar(v.erro, true); SOM.tocar('metal', .5, 1 + Math.random() * .3); mudarProjeto(v.p, { novas: v.postas }); }
function tirarAqui(pega) { const s = of.sobre; if (!s) return; if (s.k === NUCLEO) return falar('A Fornalha é o coração. Ela fica.', true); const t = projeto()[s.k][0]; SOM.tocar('vapor', .25, 1.6); if (pega) { of.peca = t; of.dir = null; } of.sobre = null; mudarProjeto(soltar3(projeto(), s.k, of.espelho)); }
function apontar() { const s = of.sobre; if (of.peca && s) { const ds = direcoes(projeto(), passo3(s.k, s.d), s.d, of.peca); if (ds.length < 2) return falar('Esta peça não tem frente para apontar.'); of.dir = ds[(Math.max(0, ds.indexOf(of.dir ?? ds[0])) + 1) % ds.length]; marcarMesa(); return tiraObra(); } if (s) { const q = virar(projeto(), s.k, of.espelho); return q ? mudarProjeto(q, { novas: [s.k] }) : falar('Esta peça não tem frente para apontar.'); } }
const pegarPeca = t => { of.peca = of.peca === t ? null : t; of.dir = null; paletaObra(); ajustes(); marcarMesa(); tiraObra(); }, escolherObra = i => { of.slot = i; of.sobre = null; of.recado = null; tudoObra(); bancadaO.recomecar(); }, desfazerObra = () => { const v = of.volta.pop(); if (v) { of.slot = v[0]; mudarProjeto(v[1], { semVolta: true }); } };

function ligarOficina() {
  let pux = null, leva = null; const tela = $('#mesa'), olhar = e => { const q = tela.getBoundingClientRect(); if (e.clientX < q.left || e.clientX > q.right || e.clientY < q.top || e.clientY > q.bottom) return null; return mesa.sob((e.clientX - q.left) / q.width * 2 - 1, 1 - (e.clientY - q.top) / q.height * 2); };
  const mirar = e => { const s = olhar(e), a = of.sobre; if ((s && s.k) !== (a && a.k) || (s && s.d) !== (a && a.d)) { if (!s || !a || s.d !== a.d) of.dir = null; of.sobre = s; marcarMesa(); tiraObra(); } };
  addEventListener('pointerdown', e => { if (est.aba !== 'oficina') return; const t = e.target.closest('[data-parte]'); if (t && !e.button) { leva = { t: t.dataset.parte, x: e.clientX, y: e.clientY }; return; } if (e.target.closest('#mesa')) pux = { x: e.clientX, y: e.clientY, b: e.button, foi: false }; });
  addEventListener('pointermove', e => {
    if (est.aba !== 'oficina') return;
    if (leva) { if (!leva.indo && Math.hypot(e.clientX - leva.x, e.clientY - leva.y) > 6) { leva.indo = true; of.peca = leva.t; of.dir = null; $('#arrasto').src = ICO['p_' + leva.t]; paletaObra(); } if (leva.indo) { const q = $('#quadro').getBoundingClientRect(), s = escala(), a = $('#arrasto'); mirar(e); a.hidden = !!of.sobre; a.style.left = (e.clientX - q.left) / s + 'px'; a.style.top = (e.clientY - q.top) / s + 'px'; } return; }
    if (pux) { const dx = e.clientX - pux.x, dy = e.clientY - pux.y; if (pux.foi || Math.hypot(dx, dy) > 5) { pux.foi = true; tela.classList.add('gira'); mesa.az -= dx * .009; mesa.el = limita(mesa.el + dy * .007, .06, 1.35); pux.x = e.clientX; pux.y = e.clientY; if (of.sobre) { of.sobre = null; marcarMesa(); tiraObra(); } } return; }
    const inf = e.target.closest && e.target.closest('[data-parte], [data-info]'), ni = inf ? inf.dataset.parte || inf.dataset.info : null; if (ni !== of.info) { of.info = ni; tiraObra(); } mirar(e.target.closest && e.target.closest('#mesa') ? e : { clientX: -1, clientY: -1 });
  });
  addEventListener('pointerup', e => {
    if (est.aba !== 'oficina') return; $('#arrasto').hidden = true; tela.classList.remove('gira');
    if (leva) { const l = leva; leva = null; if (l.indo) { if (of.sobre) encaixarAqui(); of.sobre = null; paletaObra(); ajustes(); marcarMesa(); tiraObra(); } else pegarPeca(l.t); return; }
    if (pux) { const p = pux; pux = null; if (p.foi) return mirar(e); mirar(e); if (p.b === 2) return of.sobre ? tirarAqui() : of.peca && pegarPeca(of.peca); if (p.b) return; if (of.peca) encaixarAqui(); else if (of.sobre && of.sobre.k !== NUCLEO) tirarAqui(true); }
  });
  tela.addEventListener('wheel', e => { e.preventDefault(); mesa.dist = limita(mesa.dist * (1 + Math.sign(e.deltaY) * .08), 7, 19); }, { passive: false });
  const navega = e => { const a = e.target.closest('[data-ir]'); if (a) return ir(a.dataset.ir); const o = e.target.closest('[data-obra]'); if (o) return escolherObra(+o.dataset.obra); const s = e.target.closest('[data-slot]'); if (s) escolher(+s.dataset.slot); }; $('#topoO').onclick = navega; $('#topo').onclick = navega;
  $('#ajustes').onclick = e => { const b = e.target.closest('[data-a]'); if (!b) return; if (b.dataset.a === 'espelho') alternarEspelho(); else pegarPeca(of.peca); };
  $('#lancarNela').onclick = e => { const b = e.target.closest('[data-lanca]'); if (b) return bancadaO.lancar(+b.dataset.lanca); if (e.target.closest('[data-onde]')) { of.nosMobs = !of.nosMobs; lancarNela(); } };
  $('#bModelosO').onclick = () => modelosObra(); $('#bDesfazerO').onclick = desfazerObra; $('#bTestarO').onclick = () => ir('sala'); $('#bLimparO').onclick = () => mudarProjeto(novoProjeto());
  $('#modelosO').onclick = e => { const b = e.target.closest('[data-m]'); if (!b) return; modelosObra(false); mudarProjeto(copiar(PROJETOS[b.dataset.m].p)); };
}
const alternarEspelho = () => { of.espelho = !of.espelho; ajustes(); marcarMesa(); tiraObra(); };
function modelosObra(abre = $('#modelosO').hidden) { const m = $('#modelosO'); m.hidden = !abre; if (abre && !m.children.length) m.innerHTML = PROJETOS.map((x, i) => `<button class="placa ${Object.values(x.p).some(b => b[0] === 'relicario') ? 'runa' : ''}" data-m="${i}"><img class="foto" src="${estudio.maquina(x.p, 224)}" alt=""><div><b>${x.nome}</b><span>${x.nota}</span><small>${cargaDe(x.p)} de Carga</small></div></button>`).join(''); }
function teclaOficina(e) {
  const k = e.key.toLowerCase(), lista = Object.keys(PARTES).slice(1); if (k === 'z' && (e.ctrlKey || e.metaKey) || k === 'u') return desfazerObra(); if (e.ctrlKey || e.metaKey) return;
  if (k === 'escape') { if (!$('#modelosO').hidden) return modelosObra(false); return of.peca && pegarPeca(of.peca); } if ('1234'.includes(k)) return escolherObra(+k - 1); if (k === 'm') return modelosObra(); if (k === 't') return ir('sala'); if (k === 'tab') return ir('grimorio'); if (k === 'r') return apontar(); if (k === 'x') return alternarEspelho(); if (k === 'delete') return tirarAqui();
  if (k === 'q' || k === 'e') { const i = lista.indexOf(of.peca); of.peca = null; return pegarPeca(lista[(i + (k === 'e' ? 1 : lista.length - (i < 0 ? 0 : 1))) % lista.length]); }
  const g = { a: [-.2, 0], arrowleft: [-.2, 0], d: [.2, 0], arrowright: [.2, 0], w: [0, .12], arrowup: [0, .12], s: [0, -.12], arrowdown: [0, -.12] }[k]; if (g) { mesa.az += g[0]; mesa.el = limita(mesa.el + g[1], .06, 1.35); }
}

// ---------- bancada: a máquina brigando em laço ----------
const magiaServe = c => c && c.valido && !soElo(c), magiaPadrao = () => { for (const f of ['onda', 'dardo', 'sopro', 'orbita', 'selo', 'muro']) { const i = feiticos.findIndex(c => magiaServe(c) && c.raizes[0].forma === f); if (i >= 0) return i; } return -1; };
const FILA_BANCADA = [[['automato', 7]], [['rato', 12]], [['escudeiro', 2], ['automato', 3]], [['lancador', 2], ['vespa', 4]], [['golem', 1]]];
const bancadaO = {
  iniciar() { this.v = new VistaArena(this.mundo(), { altura: 8.4, giro: -.32, foco: [7.4, 4.1], fundo: 0x0d1b2f, rotulos: $('#rotBancadaO') }); this.recomecar(); },
  mundo() { const m = this.m = new Batalha(MAPA_BANCADA); m.imortal = true; this.fila = 0; this.pausa = 1.1; this.fim = 0; this.o = null; if (lidas[of.slot].valido) this.o = m.invocar(projeto(), 4, 3.6, angDe(1, 0), 0).m || null; return m; },
  recomecar() { if (!this.v) return; const m = this.mundo(); this.v.trocar(m); this.acc = 0; $('#rotBancadaO').textContent = ''; },
  lancar(i) {
    const c = feiticos[i], m = this.m, o = this.o; if (!c.valido) return; of.magia = i; const n = c.raizes[0], vivos = m.vivos(), a = of.nosMobs && vivos.length ? vivos.sort((p, q) => p.x - q.x)[0] : o && !o.fim ? o : null; if (!a) return; const perto = { onda: 1.5, sopro: 2.6, muro: 2.4 }[n.forma] || 3; let l = null, md = 99;
    for (const q of m.casas) { if (!m.firme(q) || m.solida(q)) continue; const d = Math.hypot(q.x - a.x, q.z - a.z), e = Math.abs(d - perto) + q.x * .02; if (d > (o === a ? o.raio + .4 : .8) && e < md && m.livre(q.x, q.z, a.x, a.z, false)) { md = e; l = q; } } if (l) Object.assign(m.mine, { x: l.x, z: l.z, sx: l.x, sz: l.z, vx: 0, vz: 0, queda: 0 }); m.conjurar(c, m.mine, a.x, a.z); this.v.lancou = 1;
  },
  /** Sem magia, o Relicário não mostra nada. Aqui a Mine enche sozinha com a última que você pediu. */
  encher(dt) { const o = this.o; if (!o || o.fase !== 'viva' || !this.m.temRelicario(o) || this.m.blocosVazios(o) === 0) { this.tRel = .7; return; } if ((this.tRel -= dt) > 0) return; this.tRel = 1; const i = feiticos[of.magia] && magiaServe(feiticos[of.magia]) ? of.magia : magiaPadrao(); if (i >= 0) { this.m.conjurar(feiticos[i], this.m.mine, o.x, o.z); this.v.lancou = 1; } },
  quadro(dt) {
    const m = this.m; if (this.v.pausa > 0) { this.v.pausa -= dt; dt *= .15; } this.acc = Math.min(.1, this.acc + dt); while (this.acc >= PASSO) { this.acc -= PASSO; m.passo(); this.encher(PASSO); if (!this.o) continue; if (this.o.fim) { if ((this.fim += PASSO) > 2) return this.recomecar(); } else if (!m.vivos().length && !m.filaMobs.length && (this.pausa -= PASSO) <= 0) { this.pausa = 1.4; for (const [t, n] of FILA_BANCADA[this.fila++ % FILA_BANCADA.length]) for (let i = 0; i < n; i++) m.filaMobs.push({ t: i * .05, mob: t, x: 11.5, z: 3.6 }); if (m.t > 60) return this.recomecar(); } }
    const r = $('#bancadaO'); this.v.quadro(dt, render, r.clientWidth, r.clientHeight);
  },
};
