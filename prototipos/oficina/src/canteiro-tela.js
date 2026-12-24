// A sala: Rudeus monta, Mine lança, e um pode pedir ao outro sem trocar de herói.
const OBJ_OBRA = [
  ['Passe o rio', 'Congele com o Quebra-gelo, estenda uma Passarela ou afunde os caixotes no trecho estreito, à esquerda.'],
  ['Abra a muralha', 'O portão quer giro na tomada ao lado. A rocha rachada quer Broca, ou uma Fornalha estourando.'],
  ['Salte o abismo', 'Entre no vento de um Ventilador e ele arremessa você. Uma Passarela também alcança.'],
  ['Segure a praça', 'Os autômatos quebram peça por peça. Se a Fornalha cair, tudo cai.'],
  ['Obra concluída', 'Continue experimentando ou aperte Backspace para recomeçar.'],
];
const sala = {
  iniciar() { this.recomecar(true); },
  recomecar(nova) {
    this.m = new Canteiro(OBRA_SALA); this.quem = this.m.rudeus; this.ordem = null; this.pedido = null; this.etapa = 0; this.acc = 0; this.espera = 0; this.plano = []; this.mao = null; this.giro = 0; this.kAuto = 0; this.longe = 0;
    if (nova) this.v = new VistaObra(this.m, { altura: 12, giro: .42, rotulos: $('#rotSala') }); else this.v.trocar(this.m);
    this.v.pontoCamera = () => [this.quem.x, this.quem.z - 1.6]; const [x, z] = this.v.pontoCamera(); this.v.alvo.set(x, 0, z); this.hud(true);
  },
  teclas: new Set(), mouse: [0, .3], botoes: new Set(),
  get mine() { return this.quem === this.m.mine; },
  avisar(t) { const a = $('#aviso'); a.textContent = t; a.classList.add('on'); clearTimeout(this.ta); this.ta = setTimeout(() => a.classList.remove('on'), 2400); },

  // ---------- Mine ----------
  lancar(i, em = this.mira) {
    const c = feiticos[i], m = this.m; if (m.mine.queda > 0 || this.espera > 0) return;
    if (!c.valido) return this.avisar('Esta magia está incompleta. Abra o Grimório com Tab.'); if (m.mana < c.mana) return this.avisar('Mine está sem mana');
    m.mana -= c.mana; this.espera = .34; this.v.lancou = 1; m.conjurar(c, m.mine, ...em); this.pisca(`[data-slot="${i}"]`);
  },
  /** Rudeus pede uma magia: Mine chega perto o bastante e lança. */
  pedir(i) { const n = feiticos[i].raizes[0]; if (!feiticos[i].valido) return this.lancar(i); const o = this.obraPerto(1.2); this.pedido = { i, em: [...this.mira], t: 3.5, perto: { onda: 1.7, sopro: 3.6, muro: 2.6, selo: 6, orbita: 2, elo: 7 }[n.forma] || 8, o }; },
  atender(r, dt) {
    const p = this.pedido, m = this.m, d = Math.hypot(p.em[0] - r.x, p.em[1] - r.z); if ((p.t -= dt) <= 0 || r.queda > 0) { this.pedido = null; return this.avisar('Mine não alcança'); }
    if (d < p.perto || (d < p.perto + 1.6 && p.t < 2)) { r.ix = r.iz = 0; r.dx = (p.em[0] - r.x) / (d || 1); r.dz = (p.em[1] - r.z) / (d || 1); if (this.espera <= 0) { this.pedido = null; this.lancar(p.i, p.em); } return true; }
    return false;
  },
  pisca(s) { const b = $('#sala').querySelector(s); if (b) { b.classList.add('usou'); setTimeout(() => b.classList.remove('usou'), 160); } },

  // ---------- Rudeus ----------
  pegar(i) { const o = lidas[i]; if (!o.valido) return this.avisar(Object.keys(o.blocos).length ? o.problemas[0].texto : 'Projeto vazio. Abra a Oficina com Tab.'); this.mao = this.mao === i ? null : i; this.giro = 0; this.hud(true); },
  holo(i, k = null) {
    const m = this.m, r = m.rudeus; let [x, z] = this.mira; const dx = x - r.x, dz = z - r.z, l = Math.hypot(dx, dz) || 1, lim = 6; if (l > lim) { x = r.x + dx / l * lim; z = r.z + dz / l * lim; }
    const ex = Math.abs(dx), ez = Math.abs(dz), v = this.kAuto % 2; if (l > .5 && (v ? ez > ex * 1.35 : ex > ez * 1.35)) this.kAuto = v ? (dz < 0 ? 0 : 2) : dx > 0 ? 1 : 3; else if (l > .5) this.kAuto = v ? (dx > 0 ? 1 : 3) : dz < 0 ? 0 : 2;
    const g = k ?? (this.kAuto + this.giro) % 4, o = lidas[i];
    const prova = (ci, cj) => { const c = m.checar(o, ci, cj, g), alcances = c.ps.filter(b => BLOCOS[b.tipo].boca && b.tipo !== 'rodas').map(b => m.alcance(b)); return { id: i, o, ci, cj, k: g, ...c, alcances, nota: (c.ok ? .5 : 0) + alcances.reduce((s, a) => s + (a.bom ? 1 : a.bom === false ? -1 : 0), 0) }; };
    // ímã: se uma casa ao lado encaixa na tomada, na água ou na beira, o holograma pula para lá
    const ci = Math.floor(x), cj = Math.floor(z); let melhor = prova(ci, cj);
    if (melhor.alcances.some(a => a.bom === false)) for (const [dx, dz] of [[0, -1], [1, 0], [0, 1], [-1, 0], [1, -1], [1, 1], [-1, 1], [-1, -1]]) { const h = prova(ci + dx, cj + dz); if (h.ok && h.nota > melhor.nota + .6) melhor = h; }
    return melhor;
  },
  implantar(i) {
    const h = this.holo(i); if (!h.ok) return this.avisar(h.msg + '. Mude de lugar ou gire com R.');
    const r = this.m.implantar(h.o, h.ci, h.cj, h.k); if (r.erro) return this.avisar(r.erro); this.mao = null; this.hud(true); this.pisca(`[data-obra="${i}"]`);
  },
  obraPerto(max = 4) { let m = null, md = max; for (const o of this.m.obras) for (const b of o.blocos) { const d = Math.min(Math.hypot(b.i + .5 - this.mira[0], b.j + .5 - this.mira[1]) - 1.2, Math.hypot(b.i + .5 - this.quem.x, b.j + .5 - this.quem.z)); if (d < md) { md = d; m = o; } } return m; },
  valvula() { const o = this.obraPerto(); if (!o) return this.avisar('Nenhuma construção por perto'); o.ligada = !o.ligada; o.tf = 0; this.m.ev('texto', { x: o.cx, z: o.cz, texto: o.ligada ? 'Válvula aberta' : 'Válvula fechada' }); },
  desmontar() { const o = this.obraPerto(); if (o) this.m.desmontar(o); else this.avisar('Nenhuma construção por perto'); },

  apertar(b) {
    if (this.mine) { if (b !== 1) this.lancar(b ? 1 : 0); return; }
    if (this.mao !== null) return; if (!b && !this.botoes.has(2)) this.m.martelo(this.quem);
  },
  clicar(b) { if (!this.mine && this.mao !== null) { if (b === 2) { this.mao = null; this.hud(true); } else if (!b) { this.implantar(this.mao); this.trava = true; } this.botoes.delete(b); return; } this.apertar(b); },
  trocarHeroi() { const m = this.m; this.quem.ix = this.quem.iz = 0; this.quem.escudo = false; this.quem = this.mine ? m.rudeus : m.mine; this.ordem = null; this.pedido = null; this.mao = null; this.hud(true); },
  mandar() { this.ordem = this.ordem ? null : [...this.mira]; this.plano = []; this.avisar(`${this.mine ? 'Rudeus' : 'Mine'} ${this.ordem ? 'vai até a mira e espera' : 'volta a seguir'}`); this.hud(true); },
  tecla(e) {
    const n = /^Digit([1-4])$/.exec(e.code); if (n) { const i = n[1] - 1; if (this.mine) return this.implantar(i); return e.shiftKey ? this.pedir(i) : this.pegar(i); }
    const k = e.key.toLowerCase();
    if (k === 'tab') return ir(this.mine ? 'grimorio' : 'oficina'); if (k === 'f') return this.trocarHeroi(); if (k === 'q') return this.mandar(); if (k === 'backspace') return this.recomecar();
    if (this.mine) { if (k === 'e') this.lancar(2); if (k === 'r') this.lancar(3); return; }
    if (k === 'r') { if (this.mao !== null) this.giro = (this.giro + 1) % 4; return; } if (k === 'e') return this.valvula(); if (k === 'x') return this.desmontar(); if (k === 'escape') { this.mao = null; this.hud(true); }
  },

  /** O parceiro segue, ou espera onde mandaram. Se ficar preso do outro lado, alcança. */
  ia(dt) {
    const m = this.m, l = this.quem, r = this.mine ? m.rudeus : m.mine; r.ix = r.iz = 0; r.escudo = false; if (r.queda > 0) return;
    if (r.noAr) { if (this.ordem) this.ordem = [r.x, r.z]; return; }
    if (this.pedido && !this.mine && this.atender(r, dt)) return;
    const [x, z] = this.pedido ? this.pedido.em : this.ordem || [l.x, l.z], d = Math.hypot(x - r.x, z - r.z), perto = this.pedido ? .6 : this.ordem ? .25 : 1.6;
    this.longe = !this.ordem && !this.pedido && d > 4.5 && !l.noAr && l.queda <= 0 && !this.plano.some(p => Math.hypot(p.x - l.x, p.z - l.z) < 2.2) ? this.longe + dt : 0;
    if (this.longe > 2.2) { const c = m.rota(l, l.x + 1.2, l.z + .6).at(-1) || m.em(l.x, l.z); Object.assign(r, { x: c.x, z: c.z, sx: c.x, sz: c.z, vx: 0, vz: 0 }); m.ev('voltar', { x: c.x, z: c.z }); this.longe = 0; return; }
    if (d < perto) { if (!this.ordem) { r.dx += (this.mira[0] - r.x) * .01; r.dz += (this.mira[1] - r.z) * .01; } return; }
    if ((this.tp = (this.tp || 0) - dt) <= 0) { this.tp = .2; this.plano = m.rota(r, x, z); }
    let p = this.plano[0]; if (p && Math.hypot(p.x - r.x, p.z - r.z) < .22) { this.plano.shift(); p = this.plano[0]; }
    let tx, tz; if (p) [tx, tz] = [p.x, p.z]; else if (this.ordem && m.andavel(m.em(x, z)) && d < 1.2) [tx, tz] = [x, z]; else return;
    const n = Math.hypot(tx - r.x, tz - r.z) || 1; r.ix = (tx - r.x) / n; r.iz = (tz - r.z) / n; r.dx = r.ix; r.dz = r.iz;
  },
  quadro(dt) {
    const m = this.m, q = this.quem, k = this.teclas, v = this.v; this.espera -= dt; const t = $('#tela');
    this.mira = v.w ? v.noChao(this.mouse[0], this.mouse[1]) : [q.x, q.z - 2];
    const ex = (k.has('d') || k.has('arrowright') ? 1 : 0) - (k.has('a') || k.has('arrowleft') ? 1 : 0), ey = (k.has('w') || k.has('arrowup') ? 1 : 0) - (k.has('s') || k.has('arrowdown') ? 1 : 0); [q.ix, q.iz] = ex || ey ? v.relativo(ex, ey) : [0, 0];
    const dx = this.mira[0] - q.x, dz = this.mira[1] - q.z, l = Math.hypot(dx, dz) || 1; if (l > .3) { q.dx = dx / l; q.dz = dz / l; }
    q.escudo = !this.mine && this.mao === null && this.botoes.has(2); for (const b of this.botoes) this.apertar(b);
    this.ia(dt); this.acc = Math.min(.1, this.acc + dt); while (this.acc >= PASSO) { this.acc -= PASSO; m.passo(); }
    const firme = !q.noAr && q.queda <= 0, autos = m.corpos.filter(b => b.auto), limpo = autos.every(b => b.morto), et = limpo ? 4 : q.z < 7 ? 3 : q.z < 16 ? 2 : q.z < 24 ? 1 : 0;
    if (firme && et > this.etapa) { this.etapa = et; this.avisar(et === 4 ? 'Praça segura' : 'Passagem vencida'); this.hud(true); if (et === 4) this.festa = 3; }
    if (this.festa > 0) { this.festa -= dt; if (Math.random() < .3) v.estouro(1.5 + Math.random() * 10, 1.5 + Math.random() * 2, 1 + Math.random() * 6, ['#ff5626', '#369fff', '#8ce440', '#f7c576', '#ff98c5'][Math.random() * 5 | 0], 16, { v: 2.4, vy: 2, g: -4, vida: .9, s: .11 }); }
    v.quem = q; v.raioX = !this.mine; v.mostrarHolo(!this.mine && this.mao !== null && q.queda <= 0 ? this.holo(this.mao) : null);
    this.hud(); v.quadro(dt, render, t.clientWidth, t.clientHeight); this.visor();
  },
  /** O que os óculos do Rudeus mostram sobre a construção mais perto. */
  visor() {
    const e = $('#visor'), o = !this.mine && this.mao === null && this.obraPerto(3.4); e.hidden = !o; if (!o || !o.fl) { e.hidden = true; return; }
    const v = new T.Vector3(o.cx + o.desl.x, Math.max(...o.blocos.map(b => b.y)) + 1.75, o.cz + o.desl.z).project(this.v.cam); e.style.left = Math.max(110, Math.min(1170, (v.x * .5 + .5) * 1280)) + 'px'; e.style.top = Math.max(190, Math.min(610, (-v.y * .5 + .5) * 720)) + 'px';
    const F = o.fl, ls = []; if (!o.ligada) ls.push(['mal', 'Válvula fechada']); else if (o.apagada) ls.push(['mal', 'Fogo apagado. Bata com o martelo']); else if (o.pavio) ls.push(['mal', 'Vai estourar!']); else if (o.calor > 1) ls.push(['mal', 'Pressão no talo: mais um fogo e estoura']); else if (o.calor) ls.push(['', `Vapor em dobro por ${Math.ceil(o.calorT)} s`]);
    if (o.presa) ls.push(['', 'Presa por raízes']); for (const b of o.blocos) { if (b.inf) ls.push(['', `<b style="color:${EFEITOS[b.inf].cor}">${BLOCOS[b.tipo].nome} de ${EFEITOS[b.inf].nome}</b> ${Math.ceil(b.infT)} s`]); if (b.tipo === 'roda' && !b.corre && o.ligada) ls.push(['mal', "Roda sem água corrente"]); if (b.trava > 0 && !ls.some(q => /Travada/.test(q[1]))) ls.push(['', `Travada no gelo ${Math.ceil(b.trava)} s`]); }
    if (o.ligada && !o.apagada && F.pede > F.faz) ls.push(['mal', 'Falta vapor: atice com fogo ou martelo']);
    const giro = !o.lida.fornalha, rot = giro ? 'Giro' : 'Vapor', faz = giro ? o.blocos.filter(b => b.tipo === 'roda' && b.corre).length * 3 : F.faz, pede = giro ? o.lida.maquinas.reduce((s, k) => s + (BLOCOS[o.lida.blocos[k][0]].gasto || 0), 0) : F.pede;
    const h = `<div class="press"><b>${rot}</b><i style="--v:${faz ? Math.min(100, pede / faz * 100) : 0}%;--c:${giro ? '#8fd0ff' : o.calor ? '#ff7a3a' : '#ffb869'}"></i>${pede}/${faz}</div>${ls.slice(0, 4).map(([c, s]) => `<p class="${c}">${s}</p>`).join('')}<p><kbd>E</kbd> válvula &ensp;<kbd>X</kbd> desmontar</p>`; if (h !== this.hv) { this.hv = h; e.innerHTML = h; }
  },
  hud(tudo) {
    const m = this.m, mine = this.mine;
    if (tudo) {
      $('#cRudeus').innerHTML = `<img src="${ICO.rudeus}" alt=""><div><b>Rudeus</b><p id="tRud"></p></div>`; $('#cMine').innerHTML = `<img src="${ICO.mine}" alt=""><div><b>Mine</b><p id="tMana"></p><i id="bMana"></i></div>`;
      $('#cMine').classList.toggle('ativo', mine); $('#cRudeus').classList.toggle('ativo', !mine);
      const [n, d] = OBJ_OBRA[this.etapa]; $('#objetivo').innerHTML = `<small>${this.etapa < 4 ? `Desafio ${this.etapa + 1} de 4` : 'Fim'}</small><h2>${n}</h2><p>${d}</p>`;
      const mao = this.mao !== null;
      const lado = mine ? `<div class="placa pedir"><p>Rudeus monta na mira</p><div>${[0, 1, 2, 3].map(i => `<span title="${lidas[i].nome}"><img src="${fotos[i]}" alt=""><b>${i + 1}</b></span>`).join('')}</div></div>` : mao ? `<div class="placa teclas"><b>Clique esq.</b>Montar aqui<b>R</b>Girar<b>Clique dir.</b>Guardar</div>` : `<div class="placa teclas"><b>Clique esq.</b>Martelo atiça<b>Clique dir.</b>Escudo ancora<b>E</b>Válvula</div>`;
      $('#barra').innerHTML = lado + [0, 1, 2, 3].map(i => (mine ? cartao(i, true) : cartaoObra(i, true))).join('') + (mine ? '' : `<div class="placa pedir"><p><b>Shift</b> Mine lança na mira</p><div>${feiticos.map((c, i) => { const n = c.raizes[0]; return `<span data-slot="${i}" title="${c.nome}"><img src="${n ? ICO[n.forma] : ICO.livro}" alt="">${n && n.efeito !== 'arcano' ? `<img class="mini" src="${iconeDe(n.efeito)}" alt="">` : ''}<b>${i + 1}</b></span>`; }).join('')}</div></div>`) + `<button class="placa teclas" data-ir="1"><b>F</b>Trocar herói<b>Q</b>${mine ? 'Rudeus' : 'Mine'}, ${this.ordem ? 'venha' : 'vá ali'}<b>Tab</b>${mine ? 'Grimório' : 'Oficina'}</button>`;
      if (mao) { const b = $('#barra').querySelector(`[data-obra="${this.mao}"]`); if (b) b.classList.add('usando'); }
    }
    $('#tMana').textContent = `Mana ${Math.floor(m.mana)}`; $('#bMana').style.setProperty('--v', m.mana + '%');
    const usa = m.obras.reduce((s, o) => s + o.lida.carga, 0), r = m.rudeus; $('#tRud').innerHTML = `Carga em campo ${usa} de ${CARGA_CAMPO}<br>` + (r.infusao ? `<span style="color:${EFEITOS[r.infusao].cor}">Martelo de ${EFEITOS[r.infusao].nome}</span>` : mine ? (this.ordem ? 'Esperando na posição' : 'Seguindo Mine') : 'Você está no controle');
    if (mine) for (const b of $('#barra').querySelectorAll('[data-slot]')) b.classList.toggle('sem', m.mana < feiticos[b.dataset.slot].mana);
  },
};
function ligarSala() {
  const t = $('#sala');
  t.addEventListener('pointermove', e => { const q = $('#tela').getBoundingClientRect(); sala.mouse = [(e.clientX - q.left) / q.width * 2 - 1, 1 - (e.clientY - q.top) / q.height * 2]; });
  t.addEventListener('pointerdown', e => { const s = e.target.closest('[data-slot]'), o = e.target.closest('[data-obra]'); if (s) return sala.mine ? sala.lancar(+s.dataset.slot) : sala.pedir(+s.dataset.slot); if (o) return sala.pegar(+o.dataset.obra); if (e.target.closest('[data-ir]')) return ir(sala.mine ? 'grimorio' : 'oficina'); if (e.target.closest('#tela, .rotulos')) { sala.botoes.add(e.button); sala.clicar(e.button); } });
  addEventListener('pointerup', e => sala.botoes.delete(e.button)); addEventListener('blur', () => { sala.teclas.clear(); sala.botoes.clear(); });
}
function ir(aba) {
  if (!sala.v) return;
  est.aba = aba; for (const s of ['oficina', 'grimorio', 'sala']) $('#' + s).hidden = aba !== s; sala.teclas.clear(); sala.botoes.clear(); puxa = null; puxaO = null; modelos(false); modelosObra(false); recompilar(); relerObras();
  (aba === 'sala' ? $('#tela') : aba === 'oficina' ? $('#bancadaO') : $('#bancada')).append(render.domElement); medir();
  if (aba === 'sala') sala.hud(true); else if (aba === 'oficina') { tudoObra(); bancadaO.recomecar(); } else { ultimas = atual(); tudo(); bancada.recomecar(); }
  if (document.activeElement) document.activeElement.blur();
}

// ---------- laço ----------
let render;
function medir() {
  const s = Math.min(innerWidth / 1280, innerHeight / 720), q = $('#quadro'); q.style.transform = `scale(${s}) translate(-50%, -50%)`; if (!render) return;
  const p = est.aba === 'sala' ? $('#tela') : est.aba === 'oficina' ? $('#bancadaO') : $('#bancada'), d = Math.min(1.5, devicePixelRatio || 1) * s; render.setPixelRatio(1);
  render.setSize(Math.max(2, Math.round(p.clientWidth * d)), Math.max(2, Math.round(p.clientHeight * d)), false); const e = Math.min(2, devicePixelRatio || 1) * s; rendEd.setSize(Math.round(536 * e), Math.round(478 * e), false);
}
async function comecar() {
  await fatiar(); recompilar(); est.aba = 'oficina';
  try { render = new T.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' }); rendEd = new T.WebGLRenderer({ antialias: true, alpha: true }); }
  catch { document.body.innerHTML = '<p style="padding:40px">Este visualizador não tem WebGL. Abra o arquivo no navegador.</p>'; return; }
  render.shadowMap.enabled = true; render.shadowMap.type = T.PCFShadowMap; $('#planta').append(rendEd.domElement);
  await carregarTexturas(Object.fromEntries(Object.entries(ARQ).filter(([k]) => k.startsWith('t_')).map(([k, v]) => [k.slice(2, -5), v])));
  for (const t in BLOCOS) { const p = { blocos: { '0,0,0': [t, 0] }, fios: {} }; ICO['b_' + t] = estudio.foto(p.blocos, p.fios, 128); }
  relerObras(); tirarFotos(); planta3d = new Planta(); ligarGrimorio(); ligarOficina(); bancada.iniciar(); bancadaO.iniciar(); sala.iniciar(); ligarSala(); addEventListener('resize', medir);
  addEventListener('keydown', e => {
    if (['Tab', ' ', 'Backspace'].includes(e.key) || e.key.startsWith('Arrow')) e.preventDefault();
    if (est.aba === 'oficina') return teclaOficina(e); if (est.aba === 'grimorio') { if (e.key === 'Tab') return ir('sala'); return teclaGrimorio(e); }
    const k = e.key.toLowerCase(); if (e.repeat && !(sala.mine && ['e', 'r'].includes(k))) return; sala.teclas.add(k); if (!e.ctrlKey) sala.tecla(e);
  });
  addEventListener('keyup', e => { const k = e.key.toLowerCase(); sala.teclas.delete(k); if (k === 'f' && ob.tecla) { ob.tecla = false; if (puxaO) fecharFio(); } });
  const a = location.hash.slice(1); ir(['sala', 'grimorio'].includes(a) ? a : 'oficina');
  let antes = performance.now();
  const laco = agora => {
    const dt = Math.min(.05, (agora - antes) / 1000); antes = agora;
    if (est.aba === 'sala') sala.quadro(dt); else if (est.aba === 'grimorio') bancada.quadro(dt);
    else { const p = planta3d; if (p.alvoGiro !== undefined && Math.abs(p.alvoGiro - p.giro) > .001) { p.giro += (p.alvoGiro - p.giro) * Math.min(1, dt * 12); if (Math.abs(p.alvoGiro - p.giro) < .01) p.giro = p.alvoGiro; p.rot = 0; p.refazer(lidas[ob.slot], ob.andares); marcarPlanta(); } p.quadro(dt, rendEd, 536, 478); if (p.rot !== p.giro + ob.andares) { p.rot = p.giro + ob.andares; rotulosPlanta(); } bancadaO.quadro(dt); }
    requestAnimationFrame(laco);
  };
  requestAnimationFrame(laco);
}
comecar();
