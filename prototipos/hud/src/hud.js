// A HUD nova. Só lê a batalha: nada aqui muda regra de jogo.
// Três lugares: no chão (vida, estrago, setas), nos cantos (um kit por herói) e no meio (só por alguns segundos).
const CFG_PADRAO = { nova: true, modo: 'auto', titulo: 2.75, recolher: 6, facanha: 3, barra: 2, numeros: 'fortes', tam: 1, dupla: false };
const cfgHud = { ...CFG_PADRAO }; try { Object.assign(cfgHud, JSON.parse(localStorage.getItem('hud'))); } catch { /* sem armazenamento, vale o padrão */ }
const guardarHud = () => { try { localStorage.setItem('hud', JSON.stringify(cfgHud)); } catch { /* segue sem guardar */ } };

const HUD = (() => {
  const tec = t => `<kbd>${t}</kbd>`, rato = dir => `<kbd><svg viewBox="0 0 12 15"><rect x="1" y="1" width="10" height="13" rx="5" fill="none" stroke="#101a2b" stroke-width="1.6"/><path d="${dir ? 'M6 1h1a4 4 0 0 1 4 4v2H6z' : 'M6 1H5a4 4 0 0 0-4 4v2h5z'}" fill="#c0392b"/></svg></kbd>`;
  const ESTRELA = () => `<img src="${ARQ['estrela.webp']}" alt="">`;
  const GIRO = 78, corVida = f => (f < .35 ? '#ff5a45' : f < .6 ? '#ffd25a' : '#7ddc6a'), corMaq = f => (f < .4 ? '#ff6a4a' : f < .75 ? '#ffd25a' : '#7dffb0');
  /** Tempo de leitura: 0,34 s por palavra, o ritmo de legenda de TV. Nunca menos que o mínimo. */
  const leitura = (base, texto) => Math.max(base, .8 + texto.split(/\s+/).filter(Boolean).length * .34);

  // ---------- o que o jogador já aprendeu ----------
  let visto = {}; try { visto = JSON.parse(localStorage.getItem('hud-visto')) || {}; } catch { /* começa do zero */ }
  const aprender = (k, n = 1) => { visto[k] = (visto[k] || 0) + n; try { localStorage.setItem('hud-visto', JSON.stringify(visto)); } catch { /* idem */ } };
  /** Ícone com a tecla embaixo, e ícone com um número dentro. É assim que a HUD fala, sem palavras. */
  const ic = n => ARQ[n + '.webp'], acao = (src, tecla, alt) => `<span class="acao"><img src="${src}" alt="${alt}">${tecla}</span>`, selo = (tipo, n) => `<span class="selo"><img src="${ic('s_' + tipo)}" alt="${tipo}"><var>${n}</var></span>`;
  const ESPACO = '<kbd class="longa"><svg viewBox="0 0 22 9"><path d="M2 1v6h18V1" fill="none" stroke="#101a2b" stroke-width="2.4"/></svg></kbd>';
  // em: o kit que mostra as próprias teclas enquanto a dica está na tela
  const DICAS = {
    montar: { vezes: 1, seg: 60, em: 'R', h: () => `<span class="ensaio">${tec(1)}<i><img src="${ICO.mira}" alt="segure para mirar"><img src="${fotos[0]}" alt="solte para montar"></i></span>` },
    mirar: { vezes: 2, seg: 5, h: () => acao(ic('i_gira'), tec('R'), 'Girar') + acao(ic('i_cancela'), rato(1), 'Cancelar') },
    pilotar: { vezes: 2, seg: 6, h: () => acao(ICO.mira, rato(0), 'Atirar') + acao(ICO.p_rojao, ESPACO, 'Rojão') + acao(ic('i_sair'), tec('E'), 'Descer') },
    pe: { vezes: 1, seg: 6, em: 'M', h: () => acao(ICO.martelo, rato(0), 'Martelo') + acao(ICO.escudo, rato(1), 'Escudo') + acao(ic('i_esquiva'), ESPACO, 'Esquiva') + acao(ic('i_olho'), tec('Q'), 'Ver tudo') },
    mine: { vezes: 1, seg: 6, em: 'M', h: () => acao(ic('i_esquiva'), ESPACO, 'Esquiva') + acao(ic('i_trocar'), tec('F'), 'Trocar de herói') + acao(ic('i_olho'), tec('Q'), 'Ver tudo') },
    relicario: { vezes: 2, seg: 6, em: 'M', h: () => `<span class="acao"><img src="${ICO.mira}" alt="Mire na máquina"></span><span class="acao"><img src="${ICO.p_relicario}" alt="para encher o Relicário"></span>` },
  };
  const PASSES = { parede: ['Derrube a parede rachada', 'Qualquer pancada forte serve.', 13, 1.5, 23], vao: ['Passe o vão', 'Rojão, mola ou ventilador levam você.', 13, .4, 17] };

  const H = { t: 0, ver: false, parado: false, ultimo: -99, uso: -99, visto };
  let antes = 0, m = null, grupo = null, chave = '', agenda = null, fimTitulo = -1, dica = null, falaFim = -1, falaQuem = null, assina = '', aponta = 0;
  let arcos = new Map(), mostra = new Map(), valor = new Map(), barras = new Map(), chefes = new Map(), restam = new Map(), prontas = [0, 0, 0, 0], imagens = {};
  const el = {}, ctx = () => el.tela.getContext('2d');

  // ---------- montar os kits ----------
  /** O anel fica por fora da moldura e nunca encosta no rosto. A abertura embaixo é a do manômetro. */
  const ANEL = [['leito', 60.5, 20], ['trilho', 64, 8.5], ['perdida', 64, 8.5], ['vida', 64, 8.5], ['luz', 66, 2], ['trilho', 55.2, 4], ['recurso', 55.2, 4]];
  const rosto = (n, rec) => `<div class="rosto"><svg viewBox="0 0 120 120" style="--ini:${90 + (100 - GIRO) * 1.8}deg">${ANEL.map(([c, r, w]) => `<circle class="${c}" cx="60" cy="60" r="${n === 'rudeus' ? r + 3.4 : r}" pathLength="100" stroke-width="${w}" stroke-dasharray="${c === 'leito' ? GIRO + 1.6 : GIRO} 100"${c === 'leito' ? ' stroke-dashoffset="0.8"' : ''}/>`).join('')}</svg><img class="cara" src="${ARQ['r_' + n + '.webp']}" alt=""><img class="aro" src="${ARQ['m_' + n + '.webp']}" alt=""><b></b><em>${selo('vida', 100)}${selo(rec, 0)}</em></div>`;
  function erguerKits() {
    const mine = sala.mine, teclasM = mine ? [rato(0), rato(1), tec('E'), tec('R')] : TECLAS_MINE.map(tec);
    el.R.innerHTML = rosto('rudeus', 'carga') + `<div class="vagas">${lidas.map((q, i) => `<div class="vaga" data-obra="${i}"><i class="chao"></i><img class="foto" src="${fotos[i]}" alt="${q.nome}"><i class="cd"></i><img class="aro" src="${ARQ['m_maquina.webp']}" alt=""><i class="corpo"></i><span class="usos"></span><span class="seg"></span>${tec(i + 1)}${selo('carga', q.carga)}</div>`).join('')}</div>`;
    el.M.innerHTML = rosto('mine', 'mana') + `<div class="vagas">${feiticos.map((c, i) => { const n = c.raizes[0], ef = n ? n.efeito : 'arcano'; return `<div class="vaga" data-slot="${i}" style="--c:${EFEITOS[ef].cor}"><i class="chao"></i><img class="foto" src="${n ? ICO[n.forma] : ICO.livro}" alt="${c.nome}">${ef !== 'arcano' ? `<img class="mini" src="${iconeDe(ef)}" alt="">` : ''}<img class="aro" src="${ARQ['m_magia.webp']}" alt="">${teclasM[i]}${selo('mana', c.mana)}</div>`; }).join('')}</div>`;
  }
  const pisca = (e, c, ms) => { if (!e) return; e.classList.remove(c); void e.offsetWidth; e.classList.add(c); setTimeout(() => e.classList.remove(c), ms); };
  const vaga = (k, i) => el[k].querySelector(`[data-${k === 'R' ? 'obra' : 'slot'}="${i}"]`);

  // ---------- meio da tela: aparece, informa e sai ----------
  function titulo({ sobre = '', nome, texto = '', ondas = -1, ruim = false }) {
    el.titulo.querySelector('.ondas').innerHTML = ondas < 0 ? '' : ONDAS.map((_, i) => `<i class="${i < ondas ? 'foi' : i === ondas ? 'esta' : ''}"></i>`).join('');
    el.titulo.querySelector('small').textContent = sobre; el.titulo.querySelector('h2').textContent = nome; el.titulo.querySelector('p').textContent = texto; el.titulo.classList.toggle('ruim', ruim);
    el.titulo.classList.remove('on'); void el.titulo.offsetWidth; el.titulo.classList.add('on'); fimTitulo = H.t + .3 + leitura(cfgHud.titulo, `${nome} ${texto}`); if (dica) largarDica();
  }
  function tituloDaFase() {
    const R = ROTEIRO[m.fase]; if (R.fim) return titulo({ nome: 'Pátio limpo', texto: 'Todas as ondas vencidas.', ondas: ONDAS.length }); if (R.passe) return titulo({ nome: PASSES[R.passe][0], texto: PASSES[R.passe][1] });
    if (chave === 'ir') return titulo({ nome: 'Siga para o norte' }); titulo({ nome: ONDAS[R.onda].nome, ondas: R.onda });
  }
  const chaveDaFase = () => { const R = ROTEIRO[m.fase]; return R.fim ? 'fim' : R.passe || (m.leva < 0 && ONDAS[R.onda].onde === 'norte' && !m.herois.some(q => q.z < 15) ? 'ir' : 'o' + R.onda); };
  function medalha(nome) { const d = document.createElement('div'); d.className = 'medalha'; d.innerHTML = `<b>${nome}</b>${ESTRELA()}`; el.medalhas.append(d); while (el.medalhas.children.length > 3) el.medalhas.firstChild.remove(); d.fim = H.t + cfgHud.facanha; }
  function darDica(k, livre) { const D = DICAS[k]; if (!D || dica && dica.k === k || !livre && (visto[k] || 0) >= D.vezes || H.t < fimTitulo) return; el.dica.innerHTML = D.h(); for (const q of ['R', 'M']) el[q].classList.toggle('ensina', D.em === q); el.dica.classList.add('on'); dica = { k, fim: H.t + D.seg }; if (k !== 'montar') aprender(k); }
  function largarDica(k) { if (dica && (!k || dica.k === k)) { dica = null; el.dica.classList.remove('on'); for (const q of ['R', 'M']) el[q].classList.remove('ensina'); } }
  /** Sinal curto em cima de quem ele interessa: um selo, ou o que não deu para fazer, riscado. */
  function sinal(h, quem = sala.quem) { el.fala.innerHTML = h; el.fala.classList.remove('on'); void el.fala.offsetWidth; el.fala.classList.add('on'); falaQuem = quem; falaFim = H.t + 1.3; }
  const riscado = src => `<span class="riscado"><img src="${src}" alt=""><img src="${ic('i_cancela')}" alt="não dá"></span>`;

  // ---------- avisos antigos viram gesto no lugar certo ----------
  function avisar(t) {
    const i = lidas.findIndex(q => t.startsWith(q.nome + ' volta')); if (i >= 0) return pisca(vaga('R', i), 'nega', 300);
    if (/sem mana/.test(t)) { pisca(el.M, 'seco', 420); H.uso = H.t; return sinal(selo('mana', Math.floor(m.mana)), m.mine); }
    if (/^(Façanha|Onda|Fornalha em pane)/.test(t)) return; if (/^A dupla caiu/.test(t)) return titulo({ nome: 'A dupla caiu', texto: 'A onda recomeça.', ruim: true });
    const p = /^(?:O abismo levou|Você perdeu) (.+?)\. Refazer/.exec(t); if (p) { const k = lidas.findIndex(q => q.nome === p[1]); H.ultimo = H.uso = H.t; return pisca(vaga('R', k), 'quebrou', 620); }
    if (/^Relicário vazio/.test(t)) return darDica(sala.mine ? 'mine' : 'relicario'); if (/^Magia incompleta/.test(t)) return sinal(riscado(ICO.livro), m.mine);
    if (/^Som/.test(t)) return sinal(/desl/.test(t) ? riscado(ic('i_som')) : `<img src="${ic('i_som')}" alt="Som ligado">`); if (/recolher/.test(t)) return sinal(riscado(ic('i_mochila'))); if (/subir|por perto/.test(t)) return sinal(riscado(ic('i_volante'))); if (/máquina em campo|^Projeto/.test(t)) return sinal(riscado(ic('i_oficina'))); if (/^Horda/.test(t)) return; sinal(`<img src="${ic('i_cancela')}" alt="${t}">`);
  }
  /** Texto solto na arena vira só o número, e só se a pancada for forte. O resto a cor e o arco no chão já contam. */
  function deixa(t) { const n = /^(-?\d+)/.exec(t); if (!n || cfgHud.numeros === 'nenhum') return ''; return cfgHud.numeros === 'todos' || +n[1] >= 25 ? n[1] : ''; }

  function evento(e) {
    m = sala.m; const t = H.t;
    if (e.type === 'invocar') { visto.montar || aprender('montar'); largarDica('montar'); H.ultimo = H.uso = t; }
    if (e.type === 'conjurar' || e.type === 'subiu') H.ultimo = H.uso = t; if (e.type === 'subiu') { darDica('pilotar'); aprender('subiu'); }
    if (e.type === 'dorHeroi') { H.ultimo = H.uso = t; pisca(e.h === m.rudeus ? el.R : el.M, 'apanhou', 300); }
    if (e.type === 'ferido' && !e.morreu && e.b.mob !== 'golem' && e.b.vidaMax >= 90) barras.set(e.b, t + cfgHud.barra);
    if (e.type === 'facanha') medalha(FACANHAS[e.k][0]); if (e.type === 'onda' && visto.montar) setTimeout(() => m && !sala.quem.monta && darDica(sala.mine ? 'mine' : 'pe'), 900);
    if (e.type === 'ondaVencida') { H.ultimo = H.uso = -99; sala.v.pausa = .3; }
  }

  // ---------- no chão: arcos de vida em volta de quem apanhou ----------
  /** O que resta de vida fica de frente para a câmera, senão o herói esconde o arco quando ele está curto. */
  function arco(k, x, z, r, larg, v, cor, op) {
    let a = arcos.get(k); if (!a) { const mat = c => new T.MeshBasicMaterial({ color: c, transparent: true, depthWrite: false }), g = new T.Group(); a = { g, r: 0, b: -1, op: 0, fundo: new T.Mesh(new T.RingGeometry(r, r + larg, 44), mat(0x070f1e)), cheio: new T.Mesh(new T.BufferGeometry(), mat(0xffffff)) }; g.rotation.x = -Math.PI / 2; a.cheio.position.z = .012; a.fundo.renderOrder = 2; a.cheio.renderOrder = 3; g.add(a.fundo, a.cheio); grupo.add(g); arcos.set(k, a); }
    const b = Math.max(0, Math.round(v * 44)); if (b !== a.b) { a.b = b; a.cheio.geometry.dispose(); a.cheio.geometry = new T.RingGeometry(r + .015, r + larg - .015, Math.max(2, b), 1, sala.v.giro - Math.PI / 2 - b / 44 * Math.PI, Math.max(.001, b / 44 * Math.PI * 2)); }
    a.g.position.set(x, .05, z); a.cheio.material.color.set(cor); a.op += ((op ? 1 : 0) - a.op) * (op ? .4 : .07); a.fundo.material.opacity = a.op * .62; a.cheio.material.opacity = a.op; a.g.visible = a.op > .02; a.usado = H.t;
  }
  /** Mostra por alguns segundos sempre que o número muda. */
  const mudou = (k, v, seg, folga = .004) => { const a = valor.get(k); if (a !== undefined && Math.abs(a - v) > folga) mostra.set(k, H.t + seg); valor.set(k, v); return (mostra.get(k) || 0) > H.t; };
  function noChao() {
    for (const h of m.herois) { const f = h.vida / 100, k = h.tipo, viu = mudou(k, f, 2.5); if (h.caiu) arco(k, h.x, h.z, .6, .14, 1 - h.caiu / 6, '#fff2d8', true); else arco(k, h.x, h.z, .6, .12, f, corVida(f), !h.monta && !(h.queda > 0) && (viu || f < .35 || H.ver)); }
    for (const o of m.maqs) { const k = 'm' + o.id, f = m.inteireza(o), viu = mudou(k, f, 3), r = m.rudeus, d = Math.hypot(o.x - r.x, o.z - r.z) - o.raio; if (o.pane > 0) arco(k, o.x, o.z, o.raio + .3, .13, o.pane / 2.4, '#ff4a2a', true); else arco(k, o.x, o.z, o.raio + .3, .13, f, corMaq(f), o.fase === 'viva' && (viu || H.ver || f < .85 && d < 1.8 && !r.monta)); }
    for (const [k, a] of arcos) if (a.usado < H.t) { grupo.remove(a.g); for (const q of [a.fundo, a.cheio]) { q.geometry.dispose(); q.material.dispose(); } arcos.delete(k); valor.delete(k); }
  }

  // ---------- por cima da arena ----------
  const V3 = () => (H.v3 ||= new T.Vector3()), pt = (x, y, z) => { const v = V3().set(x, y, z).project(sala.v.cam); return [(v.x * .5 + .5) * 1280, (-v.y * .5 + .5) * 720]; };
  const img = src => { if (!imagens[src]) { imagens[src] = new Image(); imagens[src].src = src; } return imagens[src]; };
  function tecla(g, x, y, t, dep = '') { g.font = '700 14px Grotesk'; const w = Math.max(24, g.measureText(t).width + 14), W = w + (dep ? 36 : 0); x -= W / 2; g.fillStyle = '#101a2b'; g.beginPath(); g.roundRect(x - 2, y - 14, w + 4, 29, 8); g.fill(); g.fillStyle = '#b98d4c'; g.beginPath(); g.roundRect(x, y - 12, w, 25, 6); g.fill(); g.fillStyle = '#fff2d8'; g.beginPath(); g.roundRect(x, y - 12, w, 22, 6); g.fill(); g.fillStyle = '#101a2b'; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(t, x + w / 2, y); if (dep) { const i = img(dep); if (i.complete && i.width) g.drawImage(i, x + w + 6, y - 16, 32, 32); } }
  /** Seta na borda para o que importa e está fora da tela. */
  function beirada(g, x, y, src, cor, sempre) {
    const [L, C, R, B] = [54, 60, 1226, 578]; if (x > 12 && x < 1268 && y > 12 && y < 708) { if (!sempre) return; const s = Math.sin(H.t * 3.5) * 5; losango(g, x, y - 18 + s, cor, 1.45); return; }
    const a = Math.atan2(y - 340, x - 640), k = Math.min(Math.abs((x < 640 ? 640 - L : R - 640) / Math.cos(a) || 1e9), Math.abs((y < 340 ? 340 - C : B - 340) / Math.sin(a) || 1e9)), X = 640 + Math.cos(a) * k, Y = 340 + Math.sin(a) * k;
    g.save(); g.translate(X, Y); g.fillStyle = '#0b1424'; g.strokeStyle = cor; g.lineWidth = 3; g.beginPath(); g.arc(0, 0, 21, 0, 7); g.fill(); g.stroke(); g.save(); g.rotate(a); g.fillStyle = cor; g.beginPath(); g.moveTo(37, 0); g.lineTo(25, -9); g.lineTo(25, 9); g.fill(); g.restore(); if (src) { g.beginPath(); g.arc(0, 0, 19.5, 0, 7); g.clip(); const i = img(src); if (i.complete && i.width) g.drawImage(i, -19, -19, 38, 38); } else losango(g, 0, 0, cor, .8); g.restore();
  }
  function losango(g, x, y, cor, s = 1) { g.fillStyle = cor; g.strokeStyle = '#070f1e'; g.lineWidth = 3; g.beginPath(); g.moveTo(x, y - 14 * s); g.lineTo(x + 9 * s, y); g.lineTo(x, y + 14 * s); g.lineTo(x - 9 * s, y); g.closePath(); g.stroke(); g.fill(); }
  function porCima() {
    const s = Math.min(innerWidth / 1280, innerHeight / 720) * Math.min(2, devicePixelRatio || 1), w = Math.round(1280 * s), h = Math.round(720 * s), c = el.tela; if (c.width !== w || c.height !== h) { c.width = w; c.height = h; } const g = ctx(); g.setTransform(s, 0, 0, s, 0, 0); g.clearRect(0, 0, 1280, 720);
    for (const [b, fim] of barras) { if (b.morto || fim < H.t || b.vida <= 0) { barras.delete(b); continue; } const [x, y] = pt(b.x, b.y + b.alt + .35, b.z); g.globalAlpha = Math.min(1, (fim - H.t) * 3); g.fillStyle = '#070f1e'; g.fillRect(x - 19, y - 3.5, 38, 7); g.fillStyle = '#ff6a4a'; g.fillRect(x - 17, y - 1.5, 34 * Math.max(0, b.vida / b.vidaMax), 3); g.globalAlpha = 1; }
    const q = sala.quem, outro = sala.mine ? m.rudeus : m.mine, vivos = m.vivos(); if (!(outro.queda > 0)) beirada(g, ...pt(outro.x, .6, outro.z), ARQ[`r_${outro.tipo}.webp`], outro.caiu || outro.vida < 35 ? '#ff5a45' : sala.mine ? '#f7c576' : '#ff98c5');
    if (vivos.length && vivos.length <= 3 && !m.filaMobs.length) for (const b of vivos) beirada(g, ...pt(b.x, b.y + .5, b.z), ICO['m_' + b.mob], '#ff6a4a'); for (const o of m.maqs) if (o.pane > 0) { const [x, y] = pt(o.x, 2.9, o.z); beirada(g, x, y, fotos[o.slot], '#ff4a2a'); if (x > 0 && x < 1280 && y > 0) { if (q.monta === o) tecla(g, x, y, 'E', ic('i_sair')); else if (!sala.mine) { const i = img(ICO.martelo); if (i.complete) g.drawImage(i, x - 17, y - 17, 34, 34); } } }
    const R = ROTEIRO[m.fase]; if (H.t > aponta) { if (R.passe) beirada(g, ...pt(PASSES[R.passe][2], PASSES[R.passe][3], PASSES[R.passe][4]), null, '#ffcf7f', true); else if (chave === 'ir') beirada(g, ...pt(13, .5, 10), null, '#ffcf7f', true); }
    if (!sala.mine && !q.monta && !q.caiu && sala.mao === null) { const o = sala.maqPerto(); if (o && !(o.pane > 0) && Math.hypot(o.x - q.x, o.z - q.z) - o.raio <= 1.8) { const [x, y] = pt(o.x, 2.5, o.z); tecla(g, x, y, 'E', (visto.subiu || 0) < 2 ? ic('i_volante') : ''); } }
  }

  // ---------- mira da máquina: a única hora em que a Carga importa ----------
  function mirando() {
    const i = sala.mao, h = sala.v.holo; el.mirando.classList.toggle('on', i !== null && !!h); if (i === null || !h) { H.contaDe = ''; return; }
    const l = m.maqs.filter(o => o.slot !== i), voltam = []; while (l.length && l.reduce((s, o) => s + o.carga, 0) + lidas[i].carga > CARGA_CAMPO) voltam.push(l.shift()); const ja = l.reduce((s, o) => s + o.carga, 0), n = lidas[i].carga, id = [i, ja, voltam.map(o => o.id)].join();
    if (id !== H.contaDe) { H.contaDe = id; el.mirando.innerHTML = `<div class="linha">${selo('carga', n)}<div class="carga">${Array.from({ length: 20 }, (_, k) => `<i class="${(k + .5) * 3 < ja ? 'ja' : (k + .5) * 3 < ja + n ? 'nova' : ''}"></i>`).join('')}</div></div>${voltam.length ? `<div class="volta">${voltam.map(o => `<img src="${fotos[o.slot]}" alt="">`).join('')}<img src="${ic('i_mochila')}" alt="volta para a mochila"></div>` : ''}`; }
    const [x, y] = pt(h.g.position.x, 0, h.g.position.z + 2.3); el.mirando.style.left = limita(x, 120, 1160) + 'px'; el.mirando.style.top = Math.min(y + 14, 520) + 'px'; darDica('mirar');
  }

  function estadoDosKits(dt) {
    const mine = sala.mine, r = m.rudeus, n = m.mine, ass = [mine, ...lidas.map(q => q.nome + q.carga), ...feiticos.map(c => c.nome + c.mana), fotos.map(f => f && f.length)].join(); if (ass !== assina) { assina = ass; erguerKits(); }
    const soma = m.maqs.reduce((s, o) => s + o.carga, 0);
    for (const [k, h, rec, num] of [['R', r, soma / CARGA_CAMPO, soma], ['M', n, m.mana / 100, Math.floor(m.mana)]]) {
      const e = el[k], f = h.vida / 100, enche = (c, v) => { const p = Math.max(0, Math.min(1, v)); for (const q of e.querySelectorAll(c)) q.style.strokeDasharray = `${p * GIRO} 100`; }; e.style.setProperty('--v', corVida(f)); enche('.vida, .perdida, .luz', f); enche('.recurso', rec);
      e.classList.toggle('parceiro', !cfgHud.dupla && h !== sala.quem); e.classList.toggle('caido', h.caiu > 0); e.classList.toggle('pulsa', !h.caiu && f < .35); const b = e.querySelector('b'), s = h.caiu > 0 ? String(Math.ceil(h.caiu)) : ''; if (b.textContent !== s) b.textContent = s; if (H.ver) e.querySelectorAll('.rosto var').forEach((q, i) => { const t = String(i ? num : Math.ceil(h.vida)); if (q.textContent !== t) q.textContent = t; });
    }
    for (let i = 0; i < 4; i++) {
      const e = vaga('R', i), o = m.maqs.find(q => q.slot === i), cd = sala.cds[i], esp = cd > .05 && !o; e.classList.toggle('espera', esp); e.style.setProperty('--cd', (cd / sala.cdMax[i]).toFixed(3)); const tx = esp && cd > .4 ? String(Math.ceil(cd)) : '', sg = e.querySelector('.seg'); if (sg.textContent !== tx) sg.textContent = tx; if (prontas[i] && !esp && !o) pisca(e, 'pronta', 520); prontas[i] = esp;
      e.classList.toggle('campo', !!o); e.classList.toggle('pane', !!o && o.pane > 0); e.classList.toggle('na-mao', sala.mao === i); if (o) { const f = m.inteireza(o); e.style.setProperty('--hp', (f * 100).toFixed(0) + '%'); e.style.setProperty('--hc', corMaq(f)); }
      const c = o && o.blocos.find(q => q.tipo === 'relicario' && q.carga), u = e.querySelector('.usos'), k = c ? EFEITOS[c.carga.ef].cor + Math.ceil(c.carga.resta - .05) : ''; if (u.dataset.k !== k) { u.dataset.k = k; u.innerHTML = c ? `<i style="background:${EFEITOS[c.carga.ef].cor}"></i>`.repeat(Math.ceil(c.carga.resta - .05)) : ''; }
      vaga('M', i).classList.toggle('sem', m.mana < feiticos[i].mana);
    }
    // quando cada kit fica na tela
    const luta = m.vivos().length + m.filaMobs.length > 0, t = H.t; if (luta) H.ultimo = t; const pane = m.maqs.some(o => o.pane > 0);
    const on = cfgHud.modo === 'sempre' || H.ver || sala.mao !== null || pane || (cfgHud.modo === 'auto' ? t - H.ultimo < cfgHud.recolher || dica && dica.k === 'montar' : t - H.uso < 2.5);
    for (const [k, h] of [['R', r], ['M', n]]) { const mal = h.caiu > 0 || h.vida < 60 && cfgHud.modo === 'auto' || h.vida < 35; el[k].classList.toggle('fora', !on && !mal); el[k].classList.toggle('so-rosto', !on && mal); }
    el.R.classList.toggle('mirando', sala.mao !== null); el.M.classList.toggle('longe', sala.mao !== null); el.M.classList.toggle('alvo', !!sala.v.alvoMagia && !mine); el.vinheta.classList.toggle('on', !sala.quem.caiu && sala.quem.vida < 35); H.kits = on;
  }

  function chefesERestos() {
    const g = m.mobs.filter(b => b.mob === 'golem' && !b.morto); for (const b of g) if (!chefes.has(b)) { const d = document.createElement('div'); d.className = 'chefe'; d.innerHTML = `<div class="poco"><i class="perdida"></i><i></i></div><img src="${ARQ['orn_chefe.webp']}" alt=""><img class="cabeca" src="${ARQ['r_golem.webp']}" alt="Golem">`; el.chefes.append(d); chefes.set(b, d); fimTitulo = Math.min(fimTitulo, H.t); }
    for (const [b, d] of chefes) { const v = Math.max(0, b.vida / b.vidaMax) * 100 + '%'; if (d.dataset.v !== v) { d.dataset.v = v; d.style.setProperty('--v', v); } if (!g.includes(b)) { d.classList.add('sai'); setTimeout(() => d.remove(), 600); chefes.delete(b); } } el.chefes.classList.toggle('dois', el.chefes.children.length > 1);
    const R = ROTEIRO[m.fase], v = m.vivos(), poucos = R.onda !== undefined && m.leva === ONDAS[R.onda].levas.length - 1 && !m.filaMobs.length && v.length <= 5 && !chefes.size && H.t > fimTitulo ? v : [];
    for (const b of poucos) if (!restam.has(b)) { const i = new Image(); i.src = ICO['m_' + b.mob]; i.alt = MOBS[b.mob].nome; el.restam.append(i); restam.set(b, i); } for (const [b, i] of restam) if (!poucos.includes(b)) { i.classList.add('foi'); setTimeout(() => i.remove(), 300); restam.delete(b); }
  }

  /** Segurar Q: tudo o que saiu da tela continua a um toque de distância. */
  function verTudo() {
    el.hud.classList.toggle('ver', H.ver); if (!H.ver) { H.tudo = ''; return; } const R = ROTEIRO[m.fase], mine = sala.mine, sobe = !!sala.quem.monta, f = Object.keys(FACANHAS), quantos = {}; for (const b of [...m.vivos(), ...m.filaMobs]) quantos[b.mob] = (quantos[b.mob] || 0) + 1; const id = [m.fase, JSON.stringify(quantos), mine, sobe, m.facanhas.size].join(); if (id === H.tudo) return; H.tudo = id;
    const ondas = R.onda ?? (R.fim ? ONDAS.length : 3), L = sobe ? [[tec('W') + tec('A') + tec('S') + tec('D'), 'Dirigir'], [rato(0), 'Atirar'], [tec('Espaço'), 'Rojão'], [tec('E'), 'Descer']] : mine ? [[tec('Espaço'), 'Esquiva']] : [[rato(0), 'Martelo'], [rato(1), 'Escudo'], [tec('Espaço'), 'Esquiva'], [tec('E'), 'Subir na máquina']];
    el.tudo.innerHTML = `<div class="teclado"><h3>${mine ? 'Mine' : 'Rudeus'}</h3>${[...L, [tec('G'), 'Recolher máquina'], [tec('F'), 'Trocar de herói'], [tec('Tab'), mine ? 'Grimório' : 'Oficina'], [tec('M'), 'Som']].map(([a, b]) => `<span>${a}</span><span>${b}</span>`).join('')}</div><div class="meio"><div class="ondas">${ONDAS.map((_, i) => `<i class="${i < ondas ? 'foi' : i === ondas && !R.passe ? 'esta' : ''}"></i>`).join('')}</div><div class="quantos">${Object.entries(quantos).map(([k, n]) => `<span><img src="${ICO['m_' + k]}" alt="${MOBS[k].nome}"><var>${n}</var></span>`).join('')}</div></div><div class="feitos">${f.map(k => `<img class="${m.facanhas.has(k) ? 'ok' : ''}" src="${ic('estrela')}" alt="${FACANHAS[k][0]}">`).join('')}</div>`;
  }

  function quadro() {
    const agora = performance.now() / 1000, dt = Math.min(.25, agora - antes); antes = agora; if (H.parado) return; H.t += dt; m = sala.m;
    if (grupo !== sala.v.grupo) { grupo = sala.v.grupo; arcos = new Map(); valor = new Map(); mostra = new Map(); barras = new Map(); chave = ''; for (const M of [chefes, restam]) { for (const d of M.values()) d.remove(); M.clear(); } }
    const k = chaveDaFase(); if (k !== chave) { chave = k; aponta = H.t + 4.6; agenda = H.t + .9; } if (agenda && H.t >= agenda) { agenda = null; tituloDaFase(); }
    if (fimTitulo > 0 && H.t > fimTitulo) { el.titulo.classList.remove('on'); fimTitulo = -1; } if (!agenda && fimTitulo < 0 && !visto.montar && !sala.mine && ROTEIRO[m.fase].onda !== undefined && sala.mao === null) darDica('montar', true);
    if (dica && H.t > dica.fim) largarDica(); if (dica && dica.k === 'mirar' && sala.mao === null || dica && dica.k === 'pilotar' && !sala.quem.monta) largarDica(); if (H.t > falaFim) el.fala.classList.remove('on'); else if (falaQuem) { const [x, y] = pt(falaQuem.x, 2, falaQuem.z); el.fala.style.left = limita(x, 90, 1190) + 'px'; el.fala.style.top = Math.max(30, y) + 'px'; }
    for (const d of el.medalhas.children) if (H.t > d.fim && !d.classList.contains('sai')) { d.classList.add('sai'); setTimeout(() => d.remove(), 420); }
    estadoDosKits(dt); chefesERestos(); verTudo(); mirando(); noChao(); porCima();
  }
  function ligar() {
    for (const [k, s] of Object.entries({ hud: '#hud', tela: '#noMundo', titulo: '#titulo', chefes: '#chefes', restam: '#restam', medalhas: '#medalhas', R: '#kitR', M: '#kitM', dica: '#dica', mirando: '#mirando', fala: '#fala', tudo: '#tudo', vinheta: '#vinheta' })) el[k] = $(s); el.titulo.querySelector('img').src = ARQ['orn_titulo.webp']; aplicar();
  }
  function aplicar() { $('#sala').classList.toggle('nova', cfgHud.nova); for (const k of ['R', 'M']) el[k].style.zoom = cfgHud.tam; assina = ''; }
  const esquecer = () => { for (const k in visto) delete visto[k]; try { localStorage.removeItem('hud-visto'); } catch { /* nada guardado */ } };
  return Object.assign(H, { ligar, aplicar, quadro, evento, avisar, deixa, titulo, tituloDaFase, medalha, esquecer, pisca: i => pisca(vaga('M', i), 'usou', 150), estado: () => ({ titulo: fimTitulo > 0, kits: H.kits, dica: !!dica, facanha: el.medalhas.children.length > 0, chefe: chefes.size > 0, chao: [...arcos.values()].some(a => a.op > .3) }), reiniciar() { chave = ''; agenda = null; fimTitulo = -1; el.titulo.classList.remove('on'); largarDica(); H.ultimo = H.uso = -99; el.medalhas.innerHTML = ''; } });
})();

// ---------- encaixe na arena do arsenal ----------
{
  const de = { quadro: sala.quadro, avisar: sala.avisar, pisca: sala.pisca, recomecar: sala.recomecar, iniciar: sala.iniciar, tecla: sala.tecla, soltou: sala.soltou };
  sala.iniciar = function () { HUD.ligar(); de.iniciar.call(this); const v = this.v, som = v.som, rotulo = v.rotulo; v.som = e => { som(e); HUD.evento(e); }; v.rotulo = function (x, y, z, t, c) { const s = cfgHud.nova ? HUD.deixa(t) : t; if (s) rotulo.call(this, x, y, z, s, c); }; LAB.ligar(); };
  sala.recomecar = function (nova) { de.recomecar.call(this, nova); this.m.espera = 6.5; HUD.reiniciar(); };
  sala.quadro = function (dt) { if (HUD.parado) { this.teclas.clear(); this.botoes.clear(); dt = 0; } de.quadro.call(this, dt); HUD.quadro(); LAB.quadro(); };
  sala.avisar = function (t, feito) { de.avisar.call(this, t, feito); if (cfgHud.nova) HUD.avisar(t); };
  sala.pisca = function (s) { de.pisca.call(this, s); const i = /data-slot="(\d)"/.exec(s); if (i) HUD.pisca(+i[1]); };
  sala.tecla = function (e) { const k = e.key.toLowerCase(); if (HUD.parado) { if (k === 'enter' || k === ' ') LAB.jogar(); return; } if (k === 'q') { HUD.ver = true; return; } if (k === 'l') return LAB.abrir(); if (k === 'j') return LAB.trocar(); if (/^[zxcvf]$/.test(k)) HUD.ultimo = HUD.uso = HUD.t; return de.tecla.call(this, e); };
  sala.soltou = function (e) { if (e.key.toLowerCase() === 'q') HUD.ver = false; return de.soltou.call(this, e); }; addEventListener('blur', () => { HUD.ver = false; });
}
