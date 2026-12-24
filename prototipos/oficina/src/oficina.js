// Interface da Oficina: planta explodida, paleta, ligações e bancada.
const VALVULA = { v: `<svg viewBox="0 0 16 16"><path d="M1 6h14v5H1z" fill="#d9824a"/><path d="M3 5h3v7H3zM10 5h3v7h-3z" fill="#ffc65f"/></svg>`, g: `<svg viewBox="0 0 16 16"><path d="M8 1l1.4 2.2 2.6-.6.1 2.6 2.4 1L13 8.4l1.5 2.2-2.4 1-.1 2.6-2.6-.6L8 15l-1.4-1.4-2.6.6-.1-2.6-2.4-1L3 8.4 1.5 6.2l2.4-1L4 2.6l2.6.6z" fill="#c3d0e6"/><circle cx="8" cy="8.2" r="2.3" fill="#101a2b"/></svg>` };
const FASES_OBRA = [['Prólogo', 1, 9], ['Campanha', 3, 27]];
const PADRAO_OBRA = ['Soprador', 'Quebra-gelo', 'Tatu', 'Roda do rio'].map(n => PROJETOS.find(p => p.nome === n).p);
const ob = { slot: 1, andares: 3, livro: PADRAO_OBRA.map(clonar), peca: null, info: null, sobre: null, dir: null, volta: [], recado: null, tecla: false };
try {
  const s = JSON.parse(localStorage.getItem('oficina')); if (s && s.livro.length === 4 && s.livro.every(p => Object.values(p.blocos).every(b => BLOCOS[b[0]]))) { ob.livro = s.livro; ob.andares = s.andares; }
  if (!localStorage.getItem('grimorio')) est.livro = [MODELOS[0].pecas, MODELOS[1].pecas, MODELOS[2].pecas, { '1,0': 'dardo', '0,1': 'fogo', '1,1': 'ar' }].map(p => ({ ...p }));
} catch { }
const guardarObra = () => { try { localStorage.setItem('oficina', JSON.stringify({ livro: ob.livro, andares: ob.andares })); } catch { } };
const cortar = p => { const q = clonar(p); for (const k of Object.keys(q.blocos)) if (!dentro(k, ob.andares)) tirarBloco(q, k, true); return q; };
const projeto = () => ob.livro[ob.slot];
let lidas = [], fotos = [], planta3d, rendEd;

function relerObras() { lidas = ob.livro.map(p => lerObra(cortar(p))); }
function tirarFotos(so) { ob.livro.forEach((p, i) => { if (so === undefined || so === i) fotos[i] = Object.keys(p.blocos).length ? estudio.foto(cortar(p).blocos, p.fios) : ICO.martelo; }); }

// ---------- o que se vê ----------
const abas = () => [['oficina', ICO.rudeus, 'Oficina'], ['grimorio', ICO.mine, 'Grimório'], ['sala', ICO.mira, 'Sala']].map(([a, i, n]) => `<button class="aba placa ${est.aba === a ? 'on ' + (a === 'oficina' ? 'obra' : '') : ''}" data-ir="${a}"><img src="${i}" alt="">${n}</button>`).join('');
function topo() { $('#topo').innerHTML = abas() + [0, 1, 2, 3].map(i => cartao(i)).join(''); }
function cartaoObra(i, sala) {
  const o = lidas[i];
  return `<button class="magia placa obra ${!sala && i === ob.slot ? 'on' : ''} ${o.valido ? '' : 'ruim'}" data-obra="${i}"><img class="foto" src="${fotos[i]}" alt=""><div><b>${sala === 'mine' ? '' : ''}${i + 1}</b><span>${o.valido ? o.nome : Object.keys(o.blocos).length ? 'Incompleta' : 'Vazio'}</span></div>${sala ? `<small class="carga">${o.carga}</small>` : ''}</button>`;
}
function topoObra() { $('#topoO').innerHTML = abas() + [0, 1, 2, 3].map(i => cartaoObra(i)).join(''); }
function paletaObra() {
  $('#paletaO').innerHTML = GRUPOS.map(([g, n, q]) => `<h3><span>${VALVULA[g[0]] && (g === 'vapor' || g === 'giro') ? VALVULA[g[0]] : ''}${n}</span><small>${q}</small></h3><div>${Object.entries(BLOCOS).filter(([, b]) => b.grupo === g).map(([id, b]) => `<button class="peca placa ${ob.peca === id ? 'on' : ''}" data-bloco="${id}" data-g="${g}" aria-pressed="${ob.peca === id}"><img src="${ICO['b_' + id]}" alt="" draggable="false"><span>${b.nome}</span><i>${b.carga}</i></button>`).join('')}</div>`).join('');
}
function faseObra() { $('#faseO').innerHTML = FASES_OBRA.map(([n, a, q]) => `<button class="${ob.andares === a ? 'on' : ''}" data-andares="${a}" title="${q} casas"><b>${q}</b>${n}</button>`).join(''); }
function rotulosPlanta() {
  const p = planta3d, w = 536, h = 478, tela = v => { v.project(p.cam); return [(v.x * .5 + .5) * w, (-v.y * .5 + .5) * h]; }; if (!p.passo) return; const nomes = ['Andar 1', 'Andar 2', 'Andar 3'];
  let s = ''; if (ob.andares > 1) for (let y = 0; y < ob.andares; y++) { const v = p.andar(y), c = [[-1.5, -1.5], [1.5, -1.5], [-1.5, 1.5], [1.5, 1.5]].map(([a, b]) => tela(v.clone().add(new T.Vector3(a, 0, b)))).sort((a, b) => a[0] - b[0])[0]; s += `<span style="left:${Math.max(12, c[0] - 8)}px;top:${c[1] + 20}px">${nomes[y]}</span>`; }
  const perto = -Math.cos(p.giro) > 0, f = tela(new T.Vector3(0, 0, perto ? -2.1 : -3)); s += `<span class="frente" style="left:${Math.max(28, Math.min(500, f[0]))}px;top:${f[1] + (perto ? 24 : -8)}px">Frente</span>`; $('#andares').innerHTML = s;
}
const dirMao = k => ob.dir ?? dirBoa(projeto(), k, ob.peca);
function marcarPlanta() {
  const o = lidas[ob.slot], k = ob.sobre, tem = k && o.blocos[k], f = k && !tem && ob.peca && !puxaO, d = f ? dirMao(k) : 0, v = f && preverBloco(cortar(projeto()), k, ob.peca, d);
  planta3d.marcar({ casa: k, sobre: tem ? k : null, fantasma: f ? ob.peca : null, dir: d, ruim: v && v.ruim, culpas: o.problemas.map(x => x.key) });
  $('#planta').classList.toggle('liga', !!tem || !!puxaO);
}
function tiraObra() {
  const t = $('#tiraO'), o = lidas[ob.slot], k = ob.sobre; let cls = '', a, b = '';
  if (ob.recado) { a = ob.recado.texto; cls = ob.recado.ruim ? 'erro' : ''; b = ob.recado.b || ''; }
  else if (k && o.blocos[k]) { const [tp] = o.blocos[k], av = [...o.problemas, ...o.avisos].find(x => x.key === k), q = o.fl.r[k]; a = BLOCOS[tp].nome + (q.forca && BLOCOS[tp].gasto ? ` a ${Math.round(q.forca * 100)}%` : ''); b = BLOCOS[tp].desc; if (av) { cls = o.problemas.includes(av) ? 'erro' : 'aviso'; a = av.texto; } }
  else if (k && ob.peca) { const v = preverBloco(cortar(projeto()), k, ob.peca, dirMao(k)); a = v.texto; b = BLOCOS[ob.peca].desc; cls = v.ruim ? 'erro' : v.neutro ? 'aviso' : ''; }
  else if (ob.info) { a = BLOCOS[ob.info].nome; b = BLOCOS[ob.info].desc; }
  else if (o.problemas.length) { cls = 'erro'; a = o.problemas[0].texto; } else if (o.avisos.length) { cls = 'aviso'; a = o.avisos[0].texto; }
  else if (ob.peca) { a = `${BLOCOS[ob.peca].nome} na mão`; b = BLOCOS[ob.peca].desc; }
  else { a = 'Encostar prende. Para funcionar, a energia precisa de caminho.'; b = 'Arraste da Fornalha, por dentro dos blocos, até a máquina.'; }
  t.className = cls; t.innerHTML = `<b>${a}</b>${b ? `<span>${b}</span>` : ''}`;
}
function textoMaquina(o, k) {
  const [t] = o.blocos[k], f = o.fl.r[k].forca, casas = Math.round(5 * Math.max(.5, Math.min(1.6, f))) + (ler(k)[1] ? 2 : 0), alto = ler(k)[1] > 0;
  return { ventilador: `Sopra ${casas} casas. ${alto ? 'No alto, passa por cima de obstáculo.' : 'Quem entra no vento é arremessado.'}`, broca: `Fura uma rocha a cada ${(1 / Math.max(.3, f)).toFixed(1).replace('.0', '').replace('.', ',')} s.`, rodas: `Anda ${(1.7 * Math.min(1.8, f)).toFixed(1).replace('.0', '').replace('.', ',')} casas por segundo e freia na beira.`, passarela: 'Estende 4 casas de ponte. Fechar a válvula recolhe.', acoplador: 'Gira o que estiver encostado na frente.', pistao: 'Soca, segura meio segundo e volta.', bocal: `Leque de ${f > 1.2 ? 4 : 3} casas. Tempere com o Frasco.`, canhao: `Um tiro a cada ${(1 / Math.max(.3, f)).toFixed(1).replace('.0', '').replace('.', ',')} s.${alto ? ' Passa por cima de parede.' : ''}` }[t];
}
function leituraObra() {
  const o = lidas[ob.slot], pede = o.fl.pede, giro = !o.fornalha && o.rodas.length;
  $('#medidas').innerHTML = `<span><b>${o.carga}</b> de Carga</span><i class="${o.carga > CARGA ? 'cheio' : ''}" style="--v:${Math.min(100, o.carga / CARGA * 100)}%;--c:#f7c576"></i><span>limite ${CARGA}</span>`
    + (giro ? `<span><b>${o.rodas.length * 3}</b> de giro</span><i style="--v:100%;--c:#8fd0ff"></i><span>vem do rio</span>` : `<span><b>${pede}</b> de vapor</span><i class="${pede > VAPOR ? 'cheio' : ''}" style="--v:${Math.min(100, pede / VAPOR * 100)}%;--c:#ffa869"></i><span>${pede > VAPOR ? `faz ${o.fornalha ? VAPOR : 0}, falta fogo` : `faz ${o.fornalha ? VAPOR : 0}`}</span>`);
  const junta = {}; for (const k of o.maquinas) { const r = rotaDe(o, k).filter(n => n !== 'Ferro' && n !== 'Engrenagem'), id = o.blocos[k][0] + r.join(); (junta[id] ||= { k, r, n: 0, viva: o.fl.r[k].forca > 0, tem: o.fl.r[k].tem }).n++; }
  $('#passosO').innerHTML = Object.values(junta).map(({ k, r, n, viva, tem }) => { const t = o.blocos[k][0], B = BLOCOS[t]; return `<div class="passo ${viva ? '' : 'morta'}" style="--n:0"><img src="${ICO['b_' + t]}" alt=""><h4>${n > 1 ? n + '× ' : ''}${B.nome}${viva && o.fl.r[k].forca !== 1 ? ` <small>${Math.round(o.fl.r[k].forca * 100)}%</small>` : ''}</h4><p>${viva ? `<span class="rota">${r.map(x => `${x}<s>›</s>`).join('')}${B.nome}</span>${textoMaquina(o, k)}` : tem ? 'A energia chega fraca demais.' : B.fam === 'v' ? 'Sem vapor. Arraste um tubo até aqui.' : 'Sem giro. Arraste um eixo até aqui.'}</p></div>`; }).join('') || `<p style="color:var(--mudo)">${o.fornalha ? 'Uma Fornalha sozinha é uma panela de pressão: três fogos da Mine e ela estoura.' : 'Nada montado ainda.'}</p>`;
  const cen = [...new Set(Object.values(o.blocos).flatMap(([t]) => CENARIO[t] || []))].slice(0, 5); $('#cenarioO').hidden = !cen.length;
  $('#cenarioO').innerHTML = cen.length ? '<b>No cenário</b>' + cen.map(t => `<span>${t}</span>`).join('') : '';
}
function lancarNela() { $('#lancarNela').innerHTML = 'Mine lança' + feiticos.map((c, i) => { const n = c.raizes[0]; return n && c.valido ? `<button data-lanca="${i}" title="${c.nome}"><img src="${ICO[n.forma]}" alt="${c.nome}">${n.efeito !== 'arcano' ? `<img src="${iconeDe(n.efeito)}" alt="">` : ''}</button>` : ''; }).join(''); }
function tudoObra(leve) {
  relerObras(); if (!leve) tirarFotos(ob.slot); planta3d.refazer(lidas[ob.slot], ob.andares); topoObra(); marcarPlanta(); tiraObra(); leituraObra();
  if (!leve) { paletaObra(); faseObra(); lancarNela(); $('#bDesfazerO').disabled = !ob.volta.length; $('#bLimparO').disabled = !Object.keys(projeto().blocos).length; }
}

// ---------- mudar o projeto ----------
const anotar = () => { ob.volta.push([ob.slot, clonar(projeto())]); if (ob.volta.length > 80) ob.volta.shift(); };
function trocarProjeto(p, semVolta) { if (!semVolta) anotar(); ob.livro[ob.slot] = p; ob.recado = null; guardarObra(); tudoObra(); bancadaO.recomecar(); }
function encaixarBloco(k) {
  const t = ob.peca; if (!t || !k || projeto().blocos[k]) return; const d = dirMao(k), v = preverBloco(cortar(projeto()), k, t, d);
  if (v.ruim && !/tampa/.test(v.texto)) return dizer(v.texto, true); trocarProjeto(porBloco(projeto(), k, t, d));
}
function dizer(texto, ruim, b) { ob.recado = { texto, ruim, b }; tiraObra(); clearTimeout(ob.tr); ob.tr = setTimeout(() => { ob.recado = null; tiraObra(); }, ruim ? 3600 : 2200); }
function desfazerObra() { const v = ob.volta.pop(); if (!v) return; ob.slot = v[0]; trocarProjeto(v[1], true); }
function escolherObra(i) { ob.slot = i; ob.sobre = null; ob.recado = null; tudoObra(); bancadaO.recomecar(); }
function girarAqui() {
  const k = ob.sobre; if (k && projeto().blocos[k]) { const q = girarBloco(projeto(), k); return q ? trocarProjeto(q) : dizer('Esta peça não tem frente para girar.', true); }
  if (ob.peca) { ob.dir = ((ob.dir ?? (k ? dirMao(k) : 0)) + 1) % 4; marcarPlanta(); tiraObra(); }
}

// ---------- passar ligação ----------
let puxaO = null; // { trilha: [casas], fotos: [projetos], apaga, tipo }
function comecarFio(k) { puxaO = { trilha: [k], fotos: [clonar(projeto())], apaga: null, tipo: null, x: 0, y: 0 }; }
function andarFio(k) {
  const f = puxaO, u = f.trilha.at(-1); if (!k || k === u) return;
  if (f.trilha.length > 1 && k === f.trilha.at(-2)) { f.trilha.pop(); f.fotos.pop(); ob.livro[ob.slot] = clonar(f.fotos.at(-1)); f.mudou = f.fotos.length > 1; ob.recado = null; return tudoObra(true); }
  if (!dentro(k, ob.andares)) return;
  if (ler(k)[1] !== ler(u)[1]) { // o cursor cruzou outras casas no caminho para o andar de cima: volta até a coluna certa
    const i = f.trilha.findLastIndex(q => entre(q, k) > 3); if (i < 0) return;
    if (i < f.trilha.length - 1) { f.trilha.length = f.fotos.length = i + 1; ob.livro[ob.slot] = clonar(f.fotos[i]); if (!i) f.apaga = null; }
  } else if (entre(u, k) < 0) return;
  const p = projeto(), de = f.trilha.at(-1); ja = p.fios[fio(de, k)]; if (f.apaga === null) f.apaga = !!ja;
  let q, nota;
  if (f.apaga) { if (!ja) return; q = desligar(p, de, k); nota = 'Ligação tirada.'; }
  else if (ja) { q = clonar(p); f.tipo = ja; } else { const r = ligar(p, de, k, f.tipo); if (r.erro !== undefined) { if (r.erro) dizer(r.erro, true); return; } if (lerObra(r.p).carga > CARGA) return dizer('Passou da Carga.', true); q = r.p; f.tipo = r.tipo; nota = r.nota || (r.tipo === 'v' ? 'Tubo de vapor' : 'Eixo de giro'); }
  f.trilha.push(k); f.fotos.push(clonar(q)); f.mudou = true; ob.livro[ob.slot] = q; ob.sobre = k; if (nota) dizer(nota); tudoObra(true);
}
function fecharFio() { const f = puxaO; puxaO = null; if (f && f.mudou) { ob.volta.push([ob.slot, f.fotos[0]]); guardarObra(); tudoObra(); bancadaO.recomecar(); } else marcarPlanta(); return f && f.mudou; }

function ligarOficina() {
  const casaEmPlanta = e => { const q = $('#planta').getBoundingClientRect(); if (e.clientX < q.left || e.clientX > q.right || e.clientY < q.top || e.clientY > q.bottom) return null; const s = escala(); return planta3d.casa((e.clientX - q.left) / s, (e.clientY - q.top) / s, 536, 478); };
  let leva = null, ult = null;
  addEventListener('pointerdown', e => {
    if (est.aba !== 'oficina' || e.button) return; const t = e.target.closest('[data-bloco]');
    if (t) { leva = { peca: t.dataset.bloco, x: e.clientX, y: e.clientY }; return; }
    if (!e.target.closest('#planta')) return; const k = casaEmPlanta(e); ob.sobre = k; ult = e;
    if (k && projeto().blocos[k]) comecarFio(k); else if (k) encaixarBloco(k);
  });
  addEventListener('pointermove', e => {
    if (est.aba !== 'oficina') return;
    if (leva && !leva.indo && Math.hypot(e.clientX - leva.x, e.clientY - leva.y) > 6) { leva.indo = true; leva.antes = ob.peca; ob.peca = leva.peca; ob.dir = null; $('#arrasto').src = ICO['b_' + leva.peca]; paletaObra(); }
    if (leva && leva.indo) { const q = $('#quadro').getBoundingClientRect(), s = escala(), a = $('#arrasto'); a.hidden = !!casaEmPlanta(e); a.style.left = (e.clientX - q.left) / s + 'px'; a.style.top = (e.clientY - q.top) / s + 'px'; }
    if (puxaO && ult) { const n = Math.ceil(Math.hypot(e.clientX - ult.clientX, e.clientY - ult.clientY) / 8), a = ult; for (let i = 1; i <= n; i++) andarFio(casaEmPlanta({ clientX: a.clientX + (e.clientX - a.clientX) * i / n, clientY: a.clientY + (e.clientY - a.clientY) * i / n })); ult = { clientX: e.clientX, clientY: e.clientY }; return; }
    const k = e.target.closest && (leva || e.target.closest('#planta')) ? casaEmPlanta(e) : null, inf = e.target.closest && e.target.closest('[data-bloco]'), ni = inf ? inf.dataset.bloco : null;
    if (k !== ob.sobre || ni !== ob.info) { ob.sobre = k; ob.info = ni; marcarPlanta(); tiraObra(); }
  });
  addEventListener('pointerup', e => {
    if (est.aba !== 'oficina') return; $('#arrasto').hidden = true;
    if (leva) { const l = leva; leva = null; if (l.indo) { const k = casaEmPlanta(e); if (k) encaixarBloco(k); ob.peca = l.antes; } else { ob.peca = ob.peca === l.peca ? null : l.peca; } ob.dir = null; paletaObra(); marcarPlanta(); return tiraObra(); }
    if (puxaO) { const k = puxaO.trilha[0]; if (!fecharFio() && k === ob.sobre) { const t = projeto().blocos[k][0]; ob.peca = ob.peca === t ? null : t; ob.dir = null; paletaObra(); tiraObra(); } }
  });
  addEventListener('contextmenu', e => { if (est.aba !== 'oficina') return; const k = e.target.closest('#planta') && casaEmPlanta(e); if (k && projeto().blocos[k]) trocarProjeto(tirarBloco(projeto(), k)); else { ob.peca = null; ob.dir = null; paletaObra(); marcarPlanta(); tiraObra(); } });
  $('#planta').addEventListener('wheel', e => { e.preventDefault(); if (Math.abs(e.deltaY) > 3 && !(ob.tw > performance.now())) { ob.tw = performance.now() + 160; girarAqui(); } }, { passive: false });
  $('#faseO').onclick = e => { const b = e.target.closest('[data-andares]'); if (b) { ob.andares = +b.dataset.andares; guardarObra(); relerObras(); tirarFotos(); tudoObra(); bancadaO.recomecar(); } };
  const navega = e => { const a = e.target.closest('[data-ir]'); if (a) return ir(a.dataset.ir); const o = e.target.closest('[data-obra]'); if (o) return escolherObra(+o.dataset.obra); const s = e.target.closest('[data-slot]'); if (s) escolher(+s.dataset.slot); };
  $('#topoO').onclick = navega; $('#topo').onclick = navega;
  $('#lancarNela').onclick = e => { const b = e.target.closest('[data-lanca]'); if (b) bancadaO.lancar(+b.dataset.lanca); };
  $('#bModelosO').onclick = () => modelosObra(); $('#bDesfazerO').onclick = desfazerObra; $('#bTestarO').onclick = () => ir('sala'); $('#virar').onclick = () => virarPlanta();
  $('#bLimparO').onclick = () => trocarProjeto({ blocos: {}, fios: {} });
  $('#modelosO').onclick = e => { const b = e.target.closest('[data-m]'); if (!b) return; const m = PROJETOS[b.dataset.m]; if (Object.keys(m.p.blocos).some(k => !dentro(k, ob.andares))) ob.andares = 3; modelosObra(false); trocarProjeto(clonar(m.p)); };
}
function virarPlanta() { planta3d.alvoGiro = (planta3d.alvoGiro ?? planta3d.giro) + Math.PI / 2; }
function modelosObra(abre = $('#modelosO').hidden) {
  const m = $('#modelosO'); m.hidden = !abre;
  if (abre && !m.children.length) m.innerHTML = PROJETOS.map((x, i) => `<button class="placa" data-m="${i}"><img class="foto" src="${estudio.foto(x.p.blocos, x.p.fios, 236)}" alt=""><div><b>${x.nome}</b><span>${x.nota}</span><br><small>${lerObra(x.p).carga} de Carga</small></div></button>`).join('');
}
function teclaOficina(e) {
  const k = e.key.toLowerCase(), lista = Object.keys(BLOCOS);
  if (k === 'z' && (e.ctrlKey || e.metaKey) || k === 'u') return desfazerObra(); if (e.ctrlKey || e.metaKey) return;
  if (k === 'escape') { if (!$('#modelosO').hidden) return modelosObra(false); ob.peca = null; ob.dir = null; paletaObra(); marcarPlanta(); return tiraObra(); }
  if ('1234'.includes(k)) return escolherObra(+k - 1); if (k === 'm') return modelosObra(); if (k === 't') return ir('sala'); if (k === 'tab') return ir('grimorio'); if (k === 'r') return girarAqui(); if (k === 'v') return virarPlanta();
  if (k === 'q' || k === 'e') { const i = lista.indexOf(ob.peca); ob.peca = lista[(i + (k === 'e' ? 1 : lista.length - (i < 0 ? 0 : 1))) % lista.length]; ob.dir = null; paletaObra(); marcarPlanta(); return tiraObra(); }
  if (k === 'f' && !e.repeat) { ob.tecla = true; if (ob.sobre && projeto().blocos[ob.sobre]) comecarFio(ob.sobre); return; }
  const tela = { a: [-1, 0], arrowleft: [-1, 0], d: [1, 0], arrowright: [1, 0], w: [0, -1], arrowup: [0, -1], s: [0, 1], arrowdown: [0, 1] }[k], sobe = { c: 1, z: -1, pageup: 1, pagedown: -1 }[k];
  if (tela || sobe) {
    const q = Math.round(((planta3d.alvoGiro ?? planta3d.giro) - .62) / RETO), [dx, dz] = tela ? gira4(tela[0], tela[1], ((-q % 4) + 4) % 4) : [0, 0];
    const [x, y, z] = ob.sobre ? ler(ob.sobre) : [1, 0, 1], n = ob.sobre ? `${x + dx},${y + (sobe || 0)},${z + dz}` : '1,0,1'; if (!dentro(n, ob.andares)) return;
    if (puxaO) { andarFio(n); return; } ob.sobre = n; marcarPlanta(); return tiraObra();
  }
  if (k === ' ' && ob.sobre) return encaixarBloco(ob.sobre);
  if ((k === 'x' || k === 'delete') && ob.sobre && projeto().blocos[ob.sobre]) return trocarProjeto(tirarBloco(projeto(), ob.sobre));
}

// ---------- bancada ----------
const bancadaO = {
  iniciar() { this.v = new VistaObra(this.mundo(), { altura: 8.3, giro: -.42, foco: [6.2, 3.7], fundo: 0x0d1b2f, rotulos: $('#rotBancadaO') }); this.v.raioX = true; this.recomecar(); },
  mundo() {
    const o = lidas[ob.slot], tem = t => o.maquinas.some(k => o.blocos[k][0] === t), nome = tem('passarela') ? 'ponte' : tem('rodas') ? (tem('broca') || !tem('ventilador') ? 'tunel' : 'gelo') : 'padrao';
    const m = new Canteiro(OBRA_BANCADA[nome]); m.marca = nome; this.o = null; if (!o.valido) return m;
    for (const b of planta(o, 2, 3, 1)) {
      const [dx, dz] = RETOS[b.dir], c = m.at(b.i + dx, b.j + dz); if (!c || c.b !== '.') continue;
      if (b.tipo === 'acoplador') { c.tomada = true; c.caixa = null; m.tomada = c; m.marca += c.i + ',' + c.j; }
      if (b.tipo === 'roda') { for (const q of m.casas) if (dx ? q.i === c.i : q.j === c.j) if (q.b === '.' && !q.tomada) { q.b = '~'; if (q.caixa) { m.caixas.splice(m.caixas.indexOf(q.caixa), 1); q.caixa = null; } } m.marca += 'r' + c.i + ',' + c.j; }
    }
    for (const b of m.corpos) if (!m.andavel(m.em(b.x, b.z))) m.desviar(b);
    this.o = m.implantar(o, 2, 3, 1).obra || null; return m;
  },
  recomecar() { if (!this.v) return; this.m = this.mundo(); if (this.m.marca !== this.marca) this.v.trocar(this.m); else this.v.religar(this.m); this.marca = this.m.marca; this.v.quem = this.o ? { x: this.o.cx, z: this.o.cz } : null; this.acc = 0; $('#rotBancadaO').textContent = ''; },
  lancar(i) {
    const c = feiticos[i], m = this.m, o = this.o; if (!o || o.fim || !c.valido) return; const n = c.raizes[0], ef = n.efeito;
    const quer = { fogo: ['fornalha', ...BOCAS], magma: ['fornalha', ...BOCAS], explosao: ['fornalha'], agua: ['roda', ...BOCAS, 'fornalha'], ar: ['ventilador', ...BOCAS] }[ef] || BOCAS;
    const b = quer.map(t => o.blocos.find(q => q.tipo === t)).find(Boolean) || o.blocos.find(q => !q.y) || o.blocos[0], x = b.i + .5, z = b.j + .5; let lugar = [x - .2, 6.5];
    for (const l of [2, 1.6]) for (const [dx, dz] of [[0, 1], [0, -1], [-1, 0], [1, 0]]) { const p = [x + dx * l, z + dz * l]; if (m.andavel(m.em(...p)) && m.livre(p[0], p[1], x, z, false)) { lugar = p; break; } }
    Object.assign(m.mine, { x: lugar[0], z: lugar[1], sx: lugar[0], sz: lugar[1], vx: 0, vz: 0, queda: 0 }); m.conjurar(c, m.mine, x, z); this.v.lancou = 1; this.espera = m.t + 9;
  },
  quadro(dt) {
    const m = this.m; this.acc = Math.min(.1, this.acc + dt); while (this.acc >= PASSO) { this.acc -= PASSO; m.passo(); }
    if (m.t > 11 && !(this.espera > m.t) || (this.o && this.o.fim && m.t > 2 && !(this.fim ||= m.t + 2.2))) { this.fim = 0; this.espera = 0; return this.recomecar(); }
    if (this.fim && m.t > this.fim) { this.fim = 0; this.espera = 0; return this.recomecar(); }
    if (this.o && !this.o.fim) this.v.quem = { x: this.o.cx, z: this.o.cz };
    const r = $('#bancadaO'); this.v.quadro(dt, render, r.clientWidth, r.clientHeight);
  },
};
