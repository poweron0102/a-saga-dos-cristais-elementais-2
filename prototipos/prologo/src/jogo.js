// Liga tudo: o laço da sala, os dois no carro, a troca de salas, os menus e o que fica salvo.
const ORDEM_BANCOS = { rudeus: 'piloto', mine: 'carona' }, $el = (s, h) => { const e = $(s); if (e.innerHTML !== h) e.innerHTML = h; };
PRO.vistos = new Set();

// ---------- a sala ----------
Object.assign(sala, {
  hud() {}, objetivo() {},
  avisar(t) { HUD.avisar(t); }, pisca(s) { const i = /data-slot="(\d)"/.exec(s); if (i) HUD.pisca(+i[1]); },
  iniciar() { this.m = new BatalhaPrologo(SALAS[0].mapa, SALAS[0]); this.v = new VistaPrologo(this.m, { altura: 17, giro: .32, rotulos: $('#rotSala') }); HUD.ligar(); this.v.som = e => { SOM.evento(e); HUD.evento(e); }; const rotulo = this.v.rotulo; this.v.rotulo = function (x, y, z, t, c) { if (/^[!\d+-]/.test(t) || /estilha/i.test(t)) { const s = t === '!' ? t : HUD.deixa(t); if (s) rotulo.call(this, x, y, z, s, c); } }; this.zerar(); },
  zerar() { const m = this.m; Object.assign(this, { quem: this.quem && this.quem.tipo === 'mine' ? m.mine : m.rudeus, ordem: null, pedido: null, acc: 0, espera: 0, plano: [], mao: null, giro: 0, longe: 0, lento: 1, auto: 2, cds: [0, 0, 0, 0], festa: 0, favorita: {}, mira: [m.rudeus.x, m.rudeus.z - 3] }); this.v.pontoCamera = () => this.camera(); },
  camera() {
    const m = this.m, q = this.quem.monta || this.quem, f = PRO.foco; if (f) return [f.x, f.z - 1]; let sx = 0, sz = 0, n = 0; for (const b of m.mobs) if (!b.morto && !b.dorme && b.mob !== 'barril') { const d = Math.hypot(b.x - q.x, b.z - q.z), a = m.chefe ? 15 : 11; if (d < a) { const p = 1 - d / a; sx += (b.x - q.x) * p; sz += (b.z - q.z) * p; n += p; } }
    if (n < 1) n = 1; const M = this.mira || [q.x, q.z], larg = m.w > 30 ? m.w - 6 : m.w - 7; return [limita(q.x + sx / n * .32 + limita((M[0] - q.x) * .12, -1.2, 1.2), 7, larg), limita(q.z - 1.8 + sz / n * .32, 4, m.h - 6)];
  },
  /** Com a Mine na carona e a máquina sem gatilho, o clique é dela. */
  caronaAtira() { const o = this.m && this.m.rudeus.monta; return !!o && this.m.mine.monta === o && !o.blocos.some(b => ['punho', 'canhao', 'repetidora', 'emissor'].includes(b.tipo)); },
  lancar(i, em = this.mira, calado) { const c = feiticos[i], m = this.m, q = m.mine; if (!c || !c.valido) return false; if (q.queda > 0 || q.caiu || this.espera > 0) return false; if (m.mana < c.mana) return calado || this.avisar('Mine está sem mana'); m.mana -= c.mana; this.espera = .34; this.v.lancou = 1; m.magiaSolta = !!calado; if (!calado) m.mandou = m.t; m.conjurar(c, q, ...em); m.magiaSolta = false; HUD.pisca(i); return true; },
  montaria() {
    const q = this.quem, m = this.m; if (m.fuga) return; if (q.monta) return m.descerDa(q); const o = this.maqPerto(); if (!o || Math.hypot(o.x - q.x, o.z - q.z) - o.raio > 1.8) return this.avisar('Nenhuma máquina por perto'); if (!m.subir(q, o)) this.avisar('subir'); else SOM.tocar('metal', .4, .8);
  },
  trocarHeroi() { const m = this.m; if (m.fuga) return; const o = this.quem; o.ix = o.iz = 0; o.escudo = false; if (o.monta && o === m.rudeus) o.monta.comando = null; this.quem = this.mine ? m.rudeus : m.mine; if (this.quem.monta && this.quem === m.rudeus) this.quem.monta.comando = { dx: 0, dz: 0, fogo: false, jato: false, mira: null }; this.pedido = null; this.mao = null; SOM.tocar('runa', .3, this.mine ? 1.5 : 1); },
  pegar(i) { if (!PRO.tem.oficina || PRO.cena || this.m.fuga || !lidas[i].valido) return; if (this.cds[i] > 0) return this.avisar(`${lidas[i].nome} volta em ${Math.ceil(this.cds[i])} s`); if (this.m.rudeus.caiu || this.m.rudeus.monta) return; this.mao = i; this.giro = 0; },
  recolher() { const o = this.quem.monta || this.maqPerto(3); if (!o || this.m.fuga || !PRO.tem.oficina) return; if (o.pane > 0) return; this.m.recolher(o); },
  apertar(b) { const q = this.quem; if (PRO.cena) return; if (this.mine || this.m.fuga || q.monta && this.caronaAtira()) { if (b !== 1) this.lancar(b ? 1 : 0); return; } if (q.monta) return; if (!b && !this.botoes.has(2)) this.m.martelo(q); },
  tecla(e) {
    const k = e.key.toLowerCase(), n = /^Digit([1-4])$/.exec(e.code), m = this.m; if (k === 'enter') return PRO.pularFala(); if (k === 'l') return PRO.menuSalas(); if (k === 'm') { SOM.mudo = !SOM.mudo; SOM.volume(); return this.avisar(SOM.mudo ? 'Som desligado' : 'Som ligado'); } if (k === 'q') { HUD.ver = true; return; } if (PRO.cena) return;
    if (n) return this.pegar(n[1] - 1); if (k === 'tab') return ir(this.mine ? 'grimorio' : 'oficina'); if (k === 'escape') { this.mao = null; return; } if (k === 'f') return this.trocarHeroi(); if (k === 'g') return this.recolher(); if (k === ' ') return !this.quem.monta && m.esquivar(this.quem);
    const f = ['z', 'x', 'c', 'v'].indexOf(k), solta = this.mine || m.fuga || this.quem.monta && this.caronaAtira(); if (solta && (k === 'e' && (this.mine || m.fuga) || k === 'r')) return this.lancar(k === 'e' ? 2 : 3); if (this.mine) { if (k === 'c') this.montaria(); return; } if (k === 'r') { if (this.mao !== null) this.giro++; return; } if (k === 'e') return this.montaria();
    if (f >= 0 && feiticos[f].valido) { HUD.ultimo = HUD.uso = HUD.t; if (m.mine.monta) this.lancar(f); else this.pedir(f, e.shiftKey); }
  },
  soltou(e) { if (e.key.toLowerCase() === 'q') HUD.ver = false; const n = /^Digit([1-4])$/.exec(e.code); if (n) this.soltarMao(n[1] - 1); },

  // ---------- quem você não controla ----------
  ia(dt) {
    const m = this.m, l = this.quem, r = this.mine ? m.rudeus : m.mine, mina = r === m.mine; r.ix = r.iz = 0; r.escudo = false; if (r.queda > 0 || r.caiu || PRO.cena) return; let perto = null, md = 1e9; for (const b of m.mobs) if (!b.morto && !b.dorme && b.mob !== 'barril' && b.nasce <= 0) { const d = Math.hypot(b.x - r.x, b.z - r.z); if (d < md) { md = d; perto = b; } }
    if (!r.monta && !r.noAr && this.sairDaMarca(r)) return;
    if (mina) { this.manter(dt); if (this.pedido && !r.monta && this.atender(r, dt)) return; if ((this.auto -= dt) <= 0 && perto && md < 7.5 && m.mana > 50 && !this.pedido && !m.fuga) this.sozinha(r, perto, md); }
    if (r.monta) { const o = r.monta; if (mina && !m.fuga && l === m.rudeus && l.monta !== o) m.descerDa(r); return; } if (r.noAr) return;
    // O carro com lugar vago chama: quem não é você sobe no banco que é dele.
    const carro = l.monta || (mina ? null : m.maqs.find(o => o.passageira === l)); if (carro && m.banco(carro, ORDEM_BANCOS[r.tipo]) && carro.fase === 'viva') { const d = Math.hypot(carro.x - r.x, carro.z - r.z); if (d < carro.raio + 1.1) return void m.subir(r, carro); return this.irAte(r, carro.x, carro.z, .4, dt); }
    if (PRO.tarefa && !mina) { const p = PRO.tarefa(r); if (p) return this.irAte(r, p.x, p.z, .15, dt); }
    const L = l.monta || l; let x = L.x, z = L.z, chega = l.monta ? 4.2 : 2.1; if (mina && perto && md < 2.3 && !this.pedido) { r.ix = (r.x - perto.x) / md; r.iz = (r.z - perto.z) / md; const c = m.em(r.x + r.ix * .9, r.z + r.iz * .9); if (m.andavel(c)) return; r.ix = r.iz = 0; }
    if (!mina) { if ((!perto || md > 3.2) && this.consertoPerto(r, dt)) return; if (perto && Math.hypot(perto.x - L.x, perto.z - L.z) < 6.5) { r.dx = (perto.x - r.x) / (md || 1); r.dz = (perto.z - r.z) / (md || 1); if (md < 1.25 + perto.r) return void m.martelo(r); x = perto.x; z = perto.z; chega = 1; } }
    if (this.pedido && mina) { [x, z] = this.pedido.em; chega = .6; } this.irAte(r, x, z, chega, dt); if (!perto || md > 6) { if (r.ix || r.iz) { r.dx = r.ix; r.dz = r.iz; } }
    // Separados de verdade por muito tempo: o parceiro dá um jeito e aparece.
    this.longe = Math.hypot(L.x - r.x, L.z - r.z) > 6 && !l.noAr && !(l.queda > 0) && !this.plano.some(p => Math.hypot(p.x - L.x, p.z - L.z) < 3) ? this.longe + dt : 0; if (this.longe > 7) { const c = m.casas.filter(q => m.andavel(q) && m.firme(q) && Math.hypot(q.x - L.x, q.z - L.z) > 1).sort((a, b) => Math.hypot(a.x - L.x, a.z - L.z) - Math.hypot(b.x - L.x, b.z - L.z))[0]; if (c) { Object.assign(r, { x: c.x, z: c.z, sx: c.x, sz: c.z, vx: 0, vz: 0 }); m.ev('voltar', { x: c.x, z: c.z }); } this.longe = 0; }
  },
  /** O parceiro vê a marca vermelha no chão e sai dela, com um instante de atraso. */
  sairDaMarca(r) {
    const m = this.m, pega = (x, z, f) => m.avisos.some(a => { if (a.t < .3) return false; const dx = x - a.x, dz = z - a.z, d = Math.hypot(dx, dz); if (a.tipo === 'circulo') return d < a.r + f; const fx = -Math.sin(a.ang), fz = -Math.cos(a.ang), fr = dx * fx + dz * fz; return a.tipo === 'faixa' ? fr > -1 && fr < a.r + f && Math.abs(dx * fz - dz * fx) < a.larg / 2 + f : d < a.r + f && fr / (d || 1) > Math.cos(a.meia + .12); });
    if (!m.avisos.length || !pega(r.x, r.z, .4)) return false; let c = null, md = 1e9; for (let i = 0; i < 16; i++) for (const R of [1.5, 3, 4.5]) { const x = r.x + Math.cos(i * .393) * R, z = r.z + Math.sin(i * .393) * R, q = m.em(x, z); if (R < md && m.andavel(q) && m.firme(q) && !pega(x, z, .6) && m.livre(r.x, r.z, x, z, false)) { md = R; c = [x, z]; } }
    if (!c) return false; r.ix = (c[0] - r.x) / md; r.iz = (c[1] - r.z) / md; return true;
  },
  irAte(r, x, z, chega, dt) { const m = this.m; if (Math.hypot(x - r.x, z - r.z) < chega) return; if ((this.tp = (this.tp || 0) - dt) <= 0) { this.tp = .3; this.plano = m.rota(r, x, z); } let p = this.plano[0]; if (p && Math.hypot(p.x - r.x, p.z - r.z) < .3) { this.plano.shift(); p = this.plano[0]; } if (!p) return; const n = Math.hypot(p.x - r.x, p.z - r.z) || 1; r.ix = (p.x - r.x) / n; r.iz = (p.z - r.z) / n; if (r.tipo === 'rudeus') { r.dx = r.ix; r.dz = r.iz; } },
  /** Tiro por conta própria: só magia que fere, com a linha livre, e nunca vento. */
  sozinha(r, q, md) { const m = this.m, i = feiticos.findIndex(c => c.valido && ['dardo', 'sopro'].includes(c.raizes[0].forma) && !['ar', 'explosao', 'arcano', 'vapor'].includes(c.raizes[0].efeito)); if (i < 0 || !m.livre(r.x, r.z, q.x, q.z, false) || m.maqs.some(o => o !== r.monta && Math.hypot(o.x - (r.x + q.x) / 2, o.z - (r.z + q.z) / 2) < o.raio)) return; r.dx = (q.x - r.x) / md; r.dz = (q.z - r.z) / md; this.lancar(i, [q.x, q.z], true); this.auto = 1.9; },

  // ---------- quadro ----------
  passos(dt) { this.acc = Math.min(.1, this.acc + dt); while (this.acc >= PASSO) { this.acc -= PASSO; this.m.passo(); PRO.passoRotas(PASSO); } },
  comandar(dt) {
    const m = this.m, q = this.quem, k = this.teclas, v = this.v, ex = (k.has('d') || k.has('arrowright') ? 1 : 0) - (k.has('a') || k.has('arrowleft') ? 1 : 0), ey = (k.has('w') || k.has('arrowup') ? 1 : 0) - (k.has('s') || k.has('arrowdown') ? 1 : 0), an = ex || ey ? v.relativo(ex, ey) : [0, 0]; this.mira = v.w ? v.noChao(this.mouse[0], this.mouse[1]) : [q.x, q.z - 2]; const M = this.mira, olha = h => { const dx = M[0] - h.x, dz = M[1] - h.z, l = Math.hypot(dx, dz) || 1; if (l > .3) { h.dx = dx / l; h.dz = dz / l; } };
    if (PRO.cena) { for (const h of m.herois) { h.ix = h.iz = 0; h.escudo = false; } if (q.monta && q.monta.comando) Object.assign(q.monta.comando, { dx: 0, dz: 0 }); return; }
    if (m.fuga) { const c = m.rudeus.monta; if (c && c.comando) { const lado = v.relativo(ex, 0)[0]; Object.assign(c.comando, { dx: lado * .95, dz: -1, fogo: false, jato: false, mira: M }); } olha(m.mine); m.mana = Math.min(100, m.mana + dt * 13); }
    else if (q.monta) { q.ix = q.iz = 0; if (q === m.rudeus) Object.assign(q.monta.comando ||= {}, { dx: an[0], dz: an[1], fogo: this.botoes.has(0) && !this.caronaAtira(), jato: k.has(' '), mira: M }); if (m.mine.monta) olha(m.mine); }
    else { [q.ix, q.iz] = q.caiu ? [0, 0] : an; olha(q); q.escudo = !this.mine && this.mao === null && this.botoes.has(2) && !(q.dash > 0); }
    for (const b of this.botoes) this.apertar(b);
  },
  quadro(dtReal) {
    const v = this.v, t = $('#tela'); if (PRO.parado) { this.teclas.clear(); this.botoes.clear(); dtReal = 0; } PRO.tempo += dtReal; this.lento += ((this.mao !== null ? .16 : 1) - this.lento) * Math.min(1, dtReal * 16); let dt = dtReal * this.lento; if (v.pausa > 0) { v.pausa -= dtReal; dt *= .08; } this.espera -= dt; for (let i = 0; i < 4; i++) this.cds[i] = Math.max(0, this.cds[i] - dt);
    this.comandar(dt); this.ia(dt); this.passos(dt); PRO.passoFala(dtReal); const m = this.m; this.ouvir(); PRO.vigiar(dt); $('#conversa').classList.toggle('alto', !!m.fuga);
    const alvo = this.mao === null && !m.fuga ? m.maqEm(...this.mira) : null, q = this.quem; v.alvoMagia = alvo && (!q.monta || q.monta !== alvo) && (this.mine || this.teclas.size) ? alvo : null; v.mostrarHolo(this.mao !== null ? this.holo(this.mao) : null); $('#lento').classList.toggle('on', this.mao !== null); v.altura += ((SALAS[PRO.n].altura || (q.monta ? 19 : 17)) - v.altura) * Math.min(1, dtReal * 2); v.quadro(dt, render, t.clientWidth, t.clientHeight); HUD.quadro();
  },
  ouvir() {
    const m = this.m; for (const e of m.fx) {
      if (e.type === 'recolher' && !e.troca) this.espera2(e.m.slot, 1.2 + 9 * (1 - m.inteireza(e.m))); if (e.type === 'maquinaMorreu' || e.type === 'maquinaCaiu') { if (!m.fuga) this.espera2(e.m.slot, 10); this.avisar(`${e.type === 'maquinaCaiu' ? 'O abismo levou' : 'Você perdeu'} ${e.m.nome}. Refazer leva 10 s`); }
      if (e.type === 'carregou') { const i = feiticos.indexOf(e.F); e.m.jaTeve = true; if (i >= 0 && e.m.slot !== null) this.favorita[e.m.slot] = i; } if (e.type === 'pegou') PRO.pegar(e.item); if (e.type === 'portao') SOM.tocar('portao', .8, .9);
    }
  },
});

// ---------- salas ----------
Object.assign(PRO, {
  entrar(n) {
    const S = SALAS[n], mapa = S.mapa || mapaDaFuga(); Object.assign(this, { n, chaveSala: S.nome + this.tempo, rotas: [], falas: [], fala: null, marca: null, foco: null, tarefa: null, podeSair: null, refazer: null, guardas: [], volta: null, aoCair: null, esperaMontar: false, ultimaLeva: false, saindo: false, fimDoPrologo: false, derrota: 0, cena: false }); this.faixas(false); $('#achados').innerHTML = '';
    const m = sala.m = new BatalhaPrologo(mapa, S); m.marcaInicio = { x: (m.rudeus.x + m.mine.x) / 2, z: m.rudeus.z }; m.mudou(); sala.zerar(); if (m.fuga) sala.quem = m.rudeus; sala.v.altura = S.altura || 17; sala.v.trocar(m); const [x, z] = sala.camera(); sala.v.alvo.set(x, 0, z); HUD.reiniciar(); recompilar(); reler(); fotografar(); this.salvar(); this.tocar(S.musica);
    if (n === 3 || n === 5) this.tarefa = null; if (n === 3) this.tarefa = r => (r.z < 5.95 + .1 && !m.ponte && r.z < 6 ? m.casas.find(c => c.b === 'P') : null);
    if (S.roteiro) this.junto(S.roteiro(this, m)); if (S.fuga) sala.quem = m.rudeus;
  },
  proxima() { if (this.saindo) return; this.saindo = true; this.cortina(() => this.entrar(this.n + 1), .45); },
  /** O que não é roteiro: sair pela porta, a dupla cair, a música da luta e as partes do chefe. */
  vigiar(dt) {
    const m = sala.m; if (m.herois.every(h => h.caiu)) { if ((this.derrota = (this.derrota || 0) + dt) > 1.4) { this.derrota = 0; HUD.titulo({ nome: 'A dupla caiu', ruim: true }); this.caiuTudo(); } } else this.derrota = 0;
    const q = sala.quem.monta || sala.quem; if (!m.fuga && !this.saindo && !this.fechando && q.z < 1.3 + (q.raio || 0) * .7 && !(sala.quem.queda > 0) && (!this.podeSair || this.podeSair())) { if (this.fimDoPrologo) { this.saindo = true; this.fim(); } else this.proxima(); }
    const S = SALAS[this.n]; if (S.musica === 'aventura' && !m.chefe) this.tocar(m.vivos().length + m.filaMobs.length ? 'combate' : 'aventura'); this.partesDoChefe();
  },
  partesDoChefe() {
    const C = sala.m.chefe, e = $('#partes'); e.classList.toggle('on', !!C && !C.fim && !C.fuga && !this.cena); if (!C || C.fim || C.fuga) return; const L = [...C.maos.map(o => ['p_punho', o.viva ? o.parte.vida / o.parte.vidaMax : 0, o.estado === 'presa' ? 'fria' : o.estado === 'cravada' ? 'alvo' : '']), ['p_emissor', C.boca.viva ? C.boca.n / VIDA_CALDEIRA.boca : 0, C.boca.aberta > 0 ? 'alvo' : '']]; L.push(['p_placa', C.placa.vida / C.placa.vidaMax, ''], ['p_fornalha', C.modo === 'pane' ? 0 : C.fornalha.vida / C.fornalha.vidaMax, C.exposta ? 'alvo' : '']);
    if (e.children.length !== L.length) e.innerHTML = L.map(([i]) => `<span><img src="${ICO[i]}" alt=""><i></i></span>`).join(''); L.forEach(([, v, c], k) => { const s = e.children[k]; s.className = v > 0 ? c : 'foi'; s.querySelector('i').style.setProperty('--v', Math.max(0, v * 100).toFixed(0) + '%'); });
  },
  tocar(nome) { if (this.musica === nome) return; this.musica = nome; SOM.musica(nome); },
  salvar() { try { localStorage.setItem('jogo', JSON.stringify({ n: this.n, tem: ESTOQUE.tem, obra: of.livro, livro: est.livro, abre: this.tem, segredos: [...this.segredos], vistos: [...this.vistos], disse: [...this.jaDisse], tempo: this.tempo, quedas: this.quedas })); } catch { /* sem armazenamento, joga sem salvar */ } },
  salvo() { try { return JSON.parse(localStorage.getItem('jogo')); } catch { return null; } },

  // ---------- começar, continuar e pular ----------
  equipar(n) { ESTOQUE.tem = {}; of.livro = [0, 1, 2, 3].map(novoProjeto); est.livro = [{}, {}, {}, {}]; est.raio = 1; est.slot = of.slot = 0; est.volta = []; of.volta = []; Object.assign(this, { tem: { oficina: false, grimorio: false }, segredos: new Set(), vistos: new Set(), jaDisse: new Set(), quedas: 0, tempo: 0, abriuLivro: false }); for (const c of CHEGADA.slice(0, n + 1)) { for (const [k, v] of Object.entries(c.tem)) ESTOQUE.tem[k] = semLimite(k) || k === 'fornalha' ? v : temDe(k) + v; (c.livro || []).forEach((p, i) => (est.livro[i] = { ...p })); (c.obra || []).forEach((p, i) => (of.livro[i] = copiar(p))); for (const a of c.abre || []) this.tem[a] = true; } },
  novo(n = 0) { this.equipar(n); HUD.esquecer(); this.comecarEm(n); },
  continuar() { const s = this.salvo(); ESTOQUE.tem = s.tem; of.livro = s.obra; est.livro = s.livro; est.raio = 1; est.slot = of.slot = 0; Object.assign(this, { tem: s.abre, segredos: new Set(s.segredos), vistos: new Set(s.vistos), jaDisse: new Set(s.disse), tempo: s.tempo, quedas: s.quedas }); this.comecarEm(s.n); },
  comecarEm(n) { $('#entrada').hidden = true; this.parado = false; this.entrar(n); if (document.activeElement) document.activeElement.blur(); },
  entrada() {
    const s = this.salvo(), E = $('#entrada'); this.parado = true; E.hidden = false; E.innerHTML = `<small>Prólogo jogável</small><h1>Antecâmara da Forja</h1><div class="linha">${s && s.n > 0 ? `<button id="bContinuar">Continuar: ${SALAS[s.n].nome}</button><button class="leve" id="bNovo">Do começo</button>` : '<button id="bNovo">Jogar</button>'}</div>`;
    $('#bNovo').onclick = () => { E.hidden = true; this.abertura(() => this.novo()); }; if (s && s.n > 0) $('#bContinuar').onclick = () => this.continuar();
  },
  menuSalas() {
    const E = $('#entrada'); if (!E.hidden) { if (this.menu) { E.hidden = true; this.parado = this.menu = false; } return; } this.menu = this.parado = true; E.hidden = false; E.innerHTML = `<small>Para testar</small><h1>Salas</h1><div class="salas">${SALAS.map((s, i) => `<button data-n="${i}" class="${i === this.n ? 'on' : ''}"><b>${i + 1}</b>${s.nome}</button>`).join('')}</div><div class="linha"><button class="leve" id="bVoltar">Voltar</button></div>`;
    E.querySelector('.salas').onclick = e => { const b = e.target.closest('[data-n]'); if (b) { this.menu = false; this.novo(+b.dataset.n); } }; $('#bVoltar').onclick = () => this.menuSalas();
  },
  abertura(fim) {
    const L = [['cidade', 'A Cidadela-Forja nasceu sobre quatro Veios de cristal: Fogo, Água, Terra e Ar.'], ['colapso', 'Numa única noite, os quatro se apagaram. Ninguém nas duas guildas soube dizer por quê.'], ['dupla', 'A Ordem mandou seu melhor artífice. O Conclave, sua melhor tecelã. Nenhum dos dois pediu companhia.']], h = $('#historia'); let i = -1, t = 0;
    const passa = () => { clearTimeout(t); if (++i >= L.length) { h.hidden = true; removeEventListener('keydown', tecla); return fim(); } h.innerHTML = `<div class="quadro" style="background-image:url(${ARQ[`cena-${L[i][0]}.webp`]})"></div><p>${L[i][1]}</p><kbd>Enter</kbd>`; t = setTimeout(passa, 6500); }, tecla = e => { if (['Enter', ' ', 'Escape'].includes(e.key)) passa(); }; h.hidden = false; h.onclick = passa; addEventListener('keydown', tecla); passa();
  },
  fim() {
    const E = $('#entrada'), s = Math.round(this.tempo), todos = ['Canto das raízes', 'Nicho rachado', 'Ilhota', 'Atrás da parede']; this.cortina(() => {
      this.parado = true; this.tocar('aventura'); E.hidden = false; E.innerHTML = `<small>Fim do prólogo</small><h1>A caminho da vila</h1><div class="contas"><span>Tempo</span><span>${Math.floor(s / 60)} min ${s % 60} s</span><span>Quedas</span><span>${this.quedas}</span><span>Segredos</span><span>${this.segredos.size} de ${todos.length}</span><span>Para voltar um dia</span><span>${this.vistos.size ? [...this.vistos].join(', ') : 'Há dois lugares que vocês não viram'}</span></div><div class="linha"><button id="bNovo">Jogar de novo</button><button class="leve" id="bSalas">Escolher sala</button></div>`;
      try { localStorage.removeItem('jogo'); } catch { /* nada salvo */ } $('#bNovo').onclick = () => this.novo(); $('#bSalas').onclick = () => { E.hidden = true; this.menuSalas(); };
    }, .8);
  },
});

// ---------- som ----------
Object.assign(SOM, {
  volume() { if (this.gm) this.gm.gain.value = this.mudo ? 0 : .2; },
  musica(nome) { this.quer = nome; if (!this.c || !this.bufs.m_aventura) return; if (!this.gm) { this.gm = this.c.createGain(); this.gm.connect(this.c.destination); this.volume(); } const v = this.toca, t = this.c.currentTime; if (v) { v.g.gain.setTargetAtTime(0, t, .4); v.s.stop(t + 2); this.toca = null; } if (!nome) return; const s = this.c.createBufferSource(), g = this.c.createGain(); s.buffer = this.bufs['m_' + nome]; s.loop = true; g.gain.value = 0; g.gain.setTargetAtTime(1, t, .5); s.connect(g); g.connect(this.gm); s.start(); this.toca = { s, g }; },
});
{
  const evento = SOM.evento, abrir = SOM.abrir, NOVOS = { perdeuParte: ['explosao', 1, .7], prendeuMao: ['gelo', 1, .7], engasgou: ['explosao', .8, 1.2], tinido: ['metal', .35, 1.8, .15], feriuChefe: ['impacto', .4, 1.2, .08], chefePane: ['rugido', 1, .8], chefeCaiu: ['explosao', 1, .5], gole: ['queda', .5, 1.5], bebeu: ['vapor', 1, .7], vaporzao: ['vapor', 1, .8], bocaAbriu: ['rugido', .7, 1.1], maquinaAcordou: ['rugido', .7, 1.5], acordou: ['aviso', .35, 1.5, .1], labaredaPista: ['vento', .8, .8, .3], poeira: ['queda', .35, .7, .2], cortar: ['esquiva', .5, .7, .08], acender: ['vento', .3, 1.6, .06], ponte: ['gelo', .15, 1.4, .08], mergulho: ['queda', .7, 1.4], subiu: ['metal', .4, .8] };
  SOM.evento = function (e) { evento.call(this, e); const n = NOVOS[e.type]; if (n) this.tocar(...n); }; SOM.abrir = async function () { if (this.c) return; await abrir.call(this); this.musica(this.quer); };
  const eventos = VistaPrologo.prototype.eventos; VistaPrologo.prototype.eventos = function (f) { for (const e of this.m.fx) if (e.type === 'labaredaPista') { const n = 16; for (let i = 0; i < n; i++) { const z = e.z - (e.z - e.ate) * i / n; for (let k = 0; k < 3; k++) this.p(e.x + (Math.random() - .5) * 3, .3 + Math.random() * .7, z, [0xffe07a, 0xffa23a, 0xff5626][k], { v: .5, vy: 1.6, vz: -7, vida: .5, s: .26, arr: 1 }); } this.brilho(e.x, 1.4, (e.z + e.ate) / 2, 0xff7a2a, 40); this.tremor = Math.max(this.tremor, .2); } eventos.call(this, f); };
}

// ---------- menus ----------
function abas() { return [['oficina', ICO.rudeus, 'Oficina', PRO.tem.oficina], ['grimorio', ICO.mine, 'Grimório', PRO.tem.grimorio], ['sala', ICO.mira, 'Voltar', true]].filter(a => a[3]).map(([a, i, n]) => `<button class="aba placa ${est.aba === a ? 'on ' + (a === 'oficina' ? 'obra' : '') : ''}" data-ir="${a}"><img src="${i}" alt="">${n}</button>`).join(''); }
/** Oficina e Grimório abrem em qualquer lugar, menos no meio da luta. */
function ir(aba) {
  if (!sala.v) return; const de = est.aba, m = sala.m; if (aba !== 'sala' && !PRO.tem[aba]) aba = 'sala'; if (de === 'sala' && aba !== 'sala' && (m.vivos().length || m.filaMobs.length || m.fuga || PRO.cena || (m.chefe && !m.chefe.fim && m.chefe.modo !== 'parada'))) return HUD.avisar('Projeto fechado'); if (de === 'sala' && aba === 'sala' && $('#sala').hidden === false && PRO.jaAbriu) return; PRO.jaAbriu = true;
  est.aba = aba; for (const s of ['oficina', 'grimorio', 'sala']) $('#' + s).hidden = aba !== s; sala.teclas.clear(); sala.botoes.clear(); sala.mao = null; HUD.ver = false; puxa = null; if (aba === 'grimorio') { PRO.abriuLivro = true; PRO.novaMagia = false; } if (aba === 'oficina') PRO.novaObra = false; recompilar(); reler();
  if (aba === 'sala' && de !== 'sala') { fotografar(); PRO.salvar(); HUD.largarDica('oficina'); HUD.largarDica('grimorio'); if (de === 'grimorio' && !sala.mine) HUD.darDica('pedir', true); for (const o of m.maqs.slice()) if (o.fase === 'viva' && o.slot !== null && !igual3(o.p0, of.livro[o.slot])) { m.recolher(o); } m.passo(0.0001); sala.cds = sala.cds.map(v => Math.min(v, .3)); setTimeout(() => (sala.cds = sala.cds.map(v => Math.min(v, .3))), 60); }
  (aba === 'sala' ? $('#tela') : aba === 'oficina' ? $('#bancadaO') : $('#bancada')).append(render.domElement); medir(); if (aba === 'oficina') { tudoObra(); bancadaO.recomecar(); } else if (aba === 'grimorio') { ultimas = atual(); tudo(); bancada.recomecar(); } if (document.activeElement) document.activeElement.blur();
}
async function comecar() {
  await fatiar(); LIMITE_CARGA = 16; CARGA_CAMPO = 32; est.aba = 'sala';
  try { render = new T.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' }); rendMesa = new T.WebGLRenderer({ antialias: true, alpha: true }); } catch { document.body.innerHTML = '<p style="padding:40px">Este visualizador não tem WebGL. Abra o arquivo no navegador.</p>'; return; }
  for (const r of [render, rendMesa]) { r.shadowMap.enabled = true; r.shadowMap.type = T.PCFShadowMap; } $('#mesa').append(rendMesa.domElement); await carregarTexturas(Object.fromEntries(Object.entries(ARQ).filter(([k]) => k.startsWith('t_')).map(([k, v]) => [k.slice(2, -5), v])));
  for (const t in PARTES) ICO['p_' + t] = estudio.peca(t); for (const t in MOBS) if (t !== 'parte') ICO['m_' + t] = estudio.mob(t); PRO.equipar(0); ESTOQUE.ligado = true; reler(); recompilar(); fotografar(); FILA_BANCADA.splice(0, 9, [['automato', 5]], [['rato', 10]], [['automato', 4], ['lancador', 1]]);
  mesa = new Mesa(); ligarGrimorio(); ligarOficina(); bancada.iniciar(); bancadaO.iniciar(); sala.iniciar(); ligarSala(); $('#bTestar').innerHTML = $('#bTestarO').innerHTML = '<kbd>T</kbd>&ensp;Pronto'; $('#conversa').onpointerdown = e => { e.stopPropagation(); PRO.pularFala(); }; addEventListener('resize', medir); for (const n of ['pointerdown', 'keydown']) addEventListener(n, () => SOM.abrir(), { once: true });
  addEventListener('keydown', e => {
    if (['Tab', ' ', 'Backspace'].includes(e.key) || e.key.startsWith('Arrow')) e.preventDefault(); if (!$('#historia').hidden) return; if (est.aba === 'oficina') return e.key === 'Escape' && !of.peca ? ir('sala') : e.key === 'Tab' ? ir('sala') : teclaOficina(e); if (est.aba === 'grimorio') return e.key === 'Escape' && !est.peca || e.key === 'Tab' ? ir('sala') : teclaGrimorio(e);
    if (PRO.parado) { if (e.key.toLowerCase() === 'l' || e.key === 'Escape') { if (PRO.menu) PRO.menuSalas(); } else if (e.key === 'Enter' && $('#entrada .linha button') && !PRO.menu) $('#entrada .linha button').click(); return; } const k = e.key.toLowerCase(); if (e.repeat && !['e', 'r'].includes(k)) return; sala.teclas.add(k); if (!e.ctrlKey) sala.tecla(e);
  });
  addEventListener('keyup', e => { sala.teclas.delete(e.key.toLowerCase()); if (est.aba === 'sala') sala.soltou(e); }); addEventListener('blur', () => { HUD.ver = false; }); ir('sala'); PRO.entrada(); let antes = performance.now();
  const laco = agora => { const dt = limita((agora - antes) / 1000, 0, .05); antes = agora; if (PRO.semDesenho) { requestAnimationFrame(laco); return; } if (est.aba === 'sala') sala.quadro(dt); else if (est.aba === 'grimorio') bancada.quadro(dt); else { mesa.quadro(dt, rendMesa, 536, 478, !!of.peca || !!of.sobre); bancadaO.quadro(dt); } requestAnimationFrame(laco); }; requestAnimationFrame(laco);
}
