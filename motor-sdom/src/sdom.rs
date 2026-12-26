//! Núcleo da rodada: módulos 2 (entrada), 5 (Upro), 6 (filopódios), 7 (sinais de plasticidade),
//! 8 (criação de Uint), 9 (aceite), 10 (Uint), 11 (condução) e 12 (estabilidade).
//! Nada aqui conhece notas, faixas como "nomes" ou representações: só incidências, corpos e regras.
use crate::mundo::*;
use crate::quanta::*;
use crate::registro::Registro;
use std::cmp::Reverse;
pub const BLOCO: usize = 64;
/// Raio da vizinhança guardada por ponta (engenharia; o contato continua conferido peça a peça, exato)
pub const RAIO_CACHE: i64 = 1000;

/// Vizinhança guardada de uma ponta: as peças imóveis (corpos, trechos já fechados) a menos de RAIO_CACHE do alcance,
/// e, para cada bloco de trechos da célula, a partir de qual trecho ele ainda pode ter mudado (trechos novos e o aberto).
pub struct Cache { pub p: P3, pub cel: Cel, pub ncel: usize, pub r: i64, pub remocoes: u64,
    pub pecas: Vec<(P3, P3, i64, Obj)>, pub blocos: Vec<(u32, u32, usize)> }

/// D-30: um episódio de desvio = os encostos seguidos de uma ponta no mesmo obstáculo, do primeiro até o passo livre.
/// Cada tentativa é contada (tentativas, ângulos que livraram, vezes sem saída); a lista fica por episódio.
pub struct Episodio { pub chave: (u8, u32), pub t0: Tick, pub t1: Tick, pub p0: P3, pub p1: P3, pub encostos: u32, pub presos: u32,
    pub tentativas: u64, pub hist: [u32; 13] }
use std::collections::{BinaryHeap, BTreeMap, VecDeque};
use std::time::Instant;

pub struct Par {
    pub upu: i64, // quanta por µm
    pub tms: i64, // ticks por ms
    pub r_upro: i64, pub r_min: i64, pub r_uint: i64, pub r_filo: i64,
    pub l_filo: i64, pub filo_vida: (i64, i64), pub filo_n: (i64, i64),
    pub basal: i64, pub teto: i64, pub explora: i64, pub contato: i64, pub vida_marca: i64,
    pub procura_ini: i64, pub janela: i64, pub tau_aceite: i64,
    pub s_min: i64, pub s_max: i64, pub conf_ini: i64,
    pub x_uint: i64, pub limiar: i64, pub refr: i64,
    pub cond_u: i64, pub cond_t: i64, pub sinal_tpu: i64,
    pub desvio_passo: usize, pub desvio_max: usize,
    pub orig_min: usize,
    pub ganho: (i64, i64), pub refr_reforco: i64, pub sat_n: u32, pub sat_janela: i64, pub meia_vida: i64,
    pub amostra: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fase { Procura, Guiada, Contato, Ligada, Morta }

pub struct Ramo {
    pub origem: u32, pub pai: Option<u32>, pub fase: Fase,
    pub segs: Vec<(P3, P3, i64)>,
    pub o: P3, pub d: P3, pub k: i64, pub ponta: P3,
    pub rota: P3, pub r: i64, pub base: i64, pub fechado: i64,
    pub marca: Tick, pub fim_procura: Tick, pub tpu: i64, pub versao: u32,
    pub alvo: Option<u32>, pub caminho: Vec<u32>, pub wp: usize,
    pub recusados: Vec<u32>, pub alvos_filhos: Vec<u32>, pub explora: bool, pub filhos: u32,
    pub ultima_amostra: i64, pub fora: bool, pub celula: Cel, pub cels: Vec<Cel>, pub caixas: Vec<[i64; 6]>, pub fuga: Option<((u8, u32), P3)>, pub ep: Option<Box<Episodio>>, pub viz_cache: Option<Box<Cache>>,
}
impl Ramo {
    pub fn comprimento(&self) -> i64 { self.base + self.fechado + self.k }
}

pub struct Upro { pub entrada: P3, pub ramos: Vec<u32>, pub captado: Vec<u32>, pub ligacoes: Vec<u32> }

pub struct Ligacao { pub ramo: u32, pub origem: u32, pub uint: u32, pub atraso: i64, pub comp: i64,
    pub estab: i64, pub conf: i64, pub t_estab: Tick, pub reforcos: VecDeque<Tick> }

pub struct Uint {
    pub c: P3, pub marca: Tick, pub criadora: u32, pub nasceu: Tick, pub viva: bool,
    pub grupo: Vec<u32>, pub no_grupo: Vec<bool>, pub ligacoes: u32, pub alvos: u32, pub chegou: Vec<i64>, pub pred: Vec<u32>, pub dist: Vec<i64>,
    // integração (módulo 10): uma contribuição por origem
    pub vivas: VecDeque<(Tick, u32, i64, u32)>, pub por_origem: BTreeMap<u32, (u32, i64)>, pub soma: i64,
    pub refr_ate: Tick, pub disparos: u64, pub serial: u32,
}

#[derive(Default)]
pub struct Pendente { pub itens: Vec<(u32, Tick, u32)>, pub respostas: Vec<u32> } // (origem, marca, ramo)

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ev { Resposta = 1, Passo = 2, FimContato = 3, FimProcura = 4, Filopodios = 5 }

pub struct Sdom {
    pub p: Par, pub nuc: Nucleo, pub rede: Rede, pub idx: Indice, pub trig: Trig, pub sorteio: Sorteio,
    pub upros: Vec<Upro>, pub ramos: Vec<Ramo>, pub uints: Vec<Uint>, pub lig: Vec<Ligacao>,
    pub pend: Vec<Pendente>,
    pub capt_por_ustr: Vec<Vec<(u32, u32)>>,
    pub viz_chave: (Cel, u64),
    pub fila: BinaryHeap<Reverse<(Tick, Ev, u64, u32, u32)>>, pub seq: u64,
    pub chegadas: BinaryHeap<Reverse<(Tick, u32, u32, u32, i64)>>, // (t, uint, origem, ligação, magnitude)
    pub reg: Registro, pub tempos: BTreeMap<&'static str, u128>, pub congelado: bool,
    viz: Vec<Obj>,
    pub propostas_criacao: Vec<u32>,
}

macro_rules! cronometro { ($s:expr, $nome:expr, $corpo:expr) => {{ let _t0 = Instant::now(); let r = $corpo; *$s.tempos.entry($nome).or_insert(0) += _t0.elapsed().as_nanos(); r }}; }

impl Sdom {
    pub fn novo(p: Par, nuc: Nucleo, rede: Rede, entradas: Vec<P3>, semente: u64, reg: Registro) -> Sdom {
        let mut idx = Indice::novo();
        for (i, u) in rede.ustr.iter().enumerate() { idx.por_esfera(u.c, rede.r_corpo, Obj::Ustr(i as u32)); }
        for (i, &(a, b)) in rede.tubos.iter().enumerate() {
            idx.por_segmento(rede.ustr[a as usize].c, rede.ustr[b as usize].c, rede.r_tubo, Obj::Tubo(i as u32), &mut Vec::new());
        }
        let pend = (0..rede.ustr.len()).map(|_| Pendente::default()).collect();
        let capt_por_ustr = (0..rede.ustr.len()).map(|_| vec![]).collect();
        let upros = entradas.into_iter().map(|e| Upro { entrada: e, ramos: vec![], captado: vec![], ligacoes: vec![] }).collect();
        Sdom { p, nuc, rede, idx, trig: Trig::nova(), sorteio: Sorteio::novo(semente), upros, ramos: vec![], uints: vec![], lig: vec![],
            capt_por_ustr, viz_chave: ((i32::MIN, 0, 0), u64::MAX), pend, fila: BinaryHeap::new(), seq: 0, chegadas: BinaryHeap::new(), reg, tempos: BTreeMap::new(), congelado: false, viz: vec![], propostas_criacao: vec![] }
    }

    fn agenda(&mut self, t: Tick, e: Ev, a: u32, b: u32) {
        // D-31: com o crescimento congelado, passos, filopódios e fim de procura não são mais agendados (o resto segue igual)
        if self.congelado && matches!(e, Ev::Passo | Ev::Filopodios | Ev::FimProcura) { *self.reg.contagem.entry("evento_nao_agendado_congelado").or_insert(0) += 1; return; }
        self.seq += 1; self.fila.push(Reverse((t, e, self.seq, a, b)));
    }
    /// D-31: congela o crescimento no instante t: as pontas ficam onde estão, como obstáculos, e os eventos de crescimento já marcados deixam de valer.
    pub fn congelar(&mut self, t: Tick) {
        self.congelado = true;
        for b in 0..self.ramos.len() {
            let f = self.ramos[b].fase;
            if f == Fase::Procura || f == Fase::Guiada {
                self.ramos[b].versao += 1;
                let p = self.ramos[b].ponta;
                self.reg.evento(t, "congelado", b as u32, self.ramos[b].alvo.unwrap_or(u32::MAX), p, "");
            }
        }
    }

    // ---------------- Módulo 2 · Entrada ----------------
    /// Uma incidência chega à Upro do ponto `o` no instante t (já em ticks) com magnitude inteira m.
    pub fn incidencia(&mut self, t: Tick, o: u32, m: i64) {
        let up = &self.upros[o as usize];
        // Ligações já formadas: a incidência segue até a Uint com o atraso da ligação (módulo 11)
        for &l in &up.ligacoes.clone() {
            let li = &self.lig[l as usize];
            if self.uints[li.uint as usize].viva {
                self.chegadas.push(Reverse((t + li.atraso, li.uint, o, l, m)));
            }
        }
        // Ramos em procura ou guiados não mudam com repetições (S-15, S-46)
        let tem_vivo = up.ramos.iter().any(|&r| { let f = self.ramos[r as usize].fase; f != Fase::Morta && f != Fase::Ligada });
        if tem_vivo || !up.ligacoes.is_empty() { return; }
        // Primeira emissão de um ramo novo: nasce a ponta na entrada, com marca fixa (S-14, S-49)
        let e = up.entrada;
        let b = self.ramos.len() as u32;
        let r = Ramo { origem: o, pai: None, fase: Fase::Procura, segs: vec![], o: e, d: [0, N, 0], k: 0, ponta: e,
            rota: [0, N, 0], r: self.p.r_upro, base: 0, fechado: 0, marca: t, fim_procura: t + self.p.procura_ini,
            tpu: self.p.basal, versao: 0, alvo: None, caminho: vec![], wp: 0, recusados: vec![], alvos_filhos: vec![], explora: false, filhos: 0,
            ultima_amostra: 0, fora: false, celula: cel_de(e, CEL), cels: Default::default(), caixas: vec![[e[0], e[1], e[2], e[0], e[1], e[2]]], fuga: None, ep: None, viz_cache: None };
        self.ramos.push(r);
        self.upros[o as usize].ramos.push(b);
        { let mut ja = std::mem::take(&mut self.ramos[b as usize].cels); self.idx.por_segmento(e, e, self.p.r_upro, Obj::Seg(b, 0), &mut ja); self.ramos[b as usize].cels = ja; }
        self.reg.ramo_nasce(t, b, o, None, e, self.p.r_upro);
        self.reg.trajeto(b, t, e);
        self.agenda(t + self.p.procura_ini, Ev::FimProcura, b, 0);
        self.agenda(t + self.p.basal, Ev::Passo, b, 0);
        // Módulo 7: o sinal de plasticidade de propagação é captado pelas Ustrs cujo território contém a ponta
        cronometro!(self, "captacao", self.captar(t, b));
    }

    fn captar(&mut self, t: Tick, b: u32) {
        let (p, o, marca) = { let r = &self.ramos[b as usize]; (r.ponta, r.origem, r.marca) };
        let ts = self.rede.territorios(p);
        for &u in &ts {
            self.reg.captacao(t, b, u);
            self.capt_por_ustr[u as usize].push((o, b));
            if !self.upros[o as usize].captado.contains(&u) { self.upros[o as usize].captado.push(u); }
            // Já há resposta compatível nesta Ustr? Então a Uint atende (S-50) e o ramo recebe a resposta agora.
            let resp = self.pend[u as usize].respostas.clone();
            let mut atendido = false;
            for ui in resp {
                let un = &self.uints[ui as usize];
                if un.viva && (marca - un.marca).abs() <= self.p.janela {
                    self.juntar(ui, o);
                    self.entregar_resposta(t, b, ui, u);
                    atendido = true;
                }
            }
            if atendido { continue; }
            let pe = &mut self.pend[u as usize];
            let jan = self.p.janela;
            pe.itens.retain(|&(_, m, _)| marca - m <= jan);
            pe.itens.push((o, marca, b));
            let mut origens: Vec<u32> = pe.itens.iter().map(|x| x.0).collect();
            origens.sort(); origens.dedup();
            if origens.len() >= self.p.orig_min && !self.propostas_criacao.contains(&u) { self.propostas_criacao.push(u); }
        }
    }

    // ---------------- Módulo 8 · Criação de Uint ----------------
    /// Ustrs que propuseram no mesmo instante formam componentes pelos registros; em cada uma, uma só cria (S-54).
    pub fn resolver_criacoes(&mut self, t: Tick) {
        if self.propostas_criacao.is_empty() { return; }
        let mut prop = std::mem::take(&mut self.propostas_criacao);
        prop.sort();
        let mut visto = vec![false; prop.len()];
        for i in 0..prop.len() {
            if visto[i] { continue; }
            let mut comp = vec![prop[i]]; visto[i] = true;
            let mut q = 0;
            while q < comp.len() {
                let u = comp[q]; q += 1;
                for (j, &v) in prop.iter().enumerate() {
                    if !visto[j] && self.rede.ustr[u as usize].reg.contains(&v) { visto[j] = true; comp.push(v); }
                }
            }
            comp.sort();
            let escolhida = comp[self.sorteio.entre(0, comp.len() as i64 - 1) as usize];
            let mut itens: Vec<(u32, Tick, u32)> = Vec::new();
            for &u in &comp { itens.extend(self.pend[u as usize].itens.drain(..)); }
            itens.sort();
            let marca = itens.iter().map(|x| x.1).min().unwrap();
            let grupo: Vec<u32> = { let mut g: Vec<u32> = itens.iter().map(|x| x.0).collect(); g.sort(); g.dedup(); g };
            let ramos: Vec<(u32, u32)> = itens.iter().map(|x| (x.2, x.0)).collect();
            if let Some(ui) = cronometro!(self, "criacao", self.criar_uint(t, escolhida, marca, grupo, &comp)) {
                // Ramos do grupo pendentes nas Ustrs da componente recebem a resposta quando o sinal chega a elas
                let _ = ramos;
            }
        }
    }

    /// D-28: uma entrada que nasceria encostada numa Ustr ou numa ligação entre Ustrs é levada, no plano da placa,
    /// ao ponto livre mais próximo (anéis de 0,1 µm, até 1 µm; ordem fixa). O ajuste fica registrado.
    pub fn ajustar_entradas(&mut self) {
        let r = self.p.r_upro;
        for o in 0..self.upros.len() {
            let e = self.upros[o].entrada;
            if self.livre_esfera(e, r) { continue; }
            let mut achou = None;
            'busca: for anel in 1..=10i64 {
                let d = anel * 1000;
                let mut cand: Vec<P3> = Vec::new();
                for dx in -anel..=anel { for dz in -anel..=anel {
                    if dx.abs().max(dz.abs()) != anel { continue; }
                    cand.push([e[0] + dx * 1000, e[1], e[2] + dz * 1000]);
                } }
                cand.sort_by_key(|c| (d2(*c, e), c[0], c[2]));
                let _ = d;
                for c in cand { if self.livre_esfera(c, r) { achou = Some(c); break 'busca; } }
            }
            match achou {
                Some(c) => { self.upros[o].entrada = c; self.reg.tabela("entradas_ajustadas", "origem,x0,z0,x,z", format!("{},{},{},{},{}", o, e[0], e[2], c[0], c[2])); }
                None => { self.reg.tabela("entradas_ajustadas", "origem,x0,z0,x,z", format!("{},{},{},sem_lugar,sem_lugar", o, e[0], e[2])); }
            }
        }
    }

    fn livre_esfera(&mut self, c: P3, r: i64) -> bool {
        let mut viz = std::mem::take(&mut self.viz);
        let a = cel_de(sub(c, [r, r, r]), CEL);
        let b = cel_de(add(c, [r, r, r]), CEL);
        viz.clear();
        for x in a.0..=b.0 { for y in a.1..=b.1 { for z in a.2..=b.2 {
            if let Some(v) = self.idx.m.get(&(x, y, z)) { for o in v { if !viz.contains(o) { viz.push(*o); } } }
        } } }
        let mut livre = true;
        for &o in &viz { if self.toca(c, r, o, u32::MAX) { livre = false; break; } }
        self.viz = viz;
        livre
    }

    fn criar_uint(&mut self, t: Tick, u: u32, marca: Tick, grupo: Vec<u32>, comp: &[u32]) -> Option<u32> {
        // S-51 × S-52 (D-17): posição livre mais próxima ao longo de uma direção sorteada, a partir do corpo da Ustr
        let c0 = self.rede.ustr[u as usize].c;
        let r = self.p.r_uint;
        let mut pos = None;
        'busca: for _tent in 0..16 {
            let d = self.sorteio.direcao();
            let mut dist = self.rede.r_corpo + r;
            while dist <= self.rede.r_terr {
                let c = ponto_na_linha(c0, d, dist);
                if self.livre_esfera(c, r) { pos = Some(c); break 'busca; }
                dist += self.p.upu; // anda 1 µm
            }
        }
        let c = match pos { Some(c) => c, None => { self.reg.evento(t, "uint_sem_espaco", u, 0, c0, ""); return None; } };
        let ui = self.uints.len() as u32;
        let (chegou, pred, dist) = cronometro!(self, "dispersao", self.rede.espalhar(u, self.p.sinal_tpu));
        self.idx.por_esfera(c, r, Obj::Uint(ui));
        self.reg.uint_nasce(t, ui, u, c, marca, grupo.len(), comp.len());
        let mut no_grupo = vec![false; self.upros.len()];
        for &o in &grupo { no_grupo[o as usize] = true; }
        self.uints.push(Uint { c, marca, criadora: u, nasceu: t, viva: true, grupo, no_grupo, ligacoes: 0, alvos: 0, chegou: chegou.clone(), pred, dist,
            vivas: VecDeque::new(), por_origem: BTreeMap::new(), soma: 0, refr_ate: i64::MIN, disparos: 0, serial: 0 });
        // O sinal de plasticidade de integração percorre a rede (S-58) e chega a cada Ustr no seu tempo
        for (s, &tc) in chegou.iter().enumerate() {
            if tc != i64::MAX { self.agenda(t + tc, Ev::Resposta, ui, s as u32); }
        }
        Some(ui)
    }

    /// A resposta da Uint chega à Ustr s: os pendentes compatíveis passam a ser atendidos por ela.
    fn resposta_chega(&mut self, t: Tick, ui: u32, s: u32) {
        if !self.uints[ui as usize].viva { return; }
        self.pend[s as usize].respostas.push(ui);
        let m = self.uints[ui as usize].marca;
        let jan = self.p.janela;
        let mut atend = Vec::new();
        self.pend[s as usize].itens.retain(|&(o, mk, b)| { if (mk - m).abs() <= jan { atend.push((o, b)); false } else { true } });
        // Ramos do grupo captados por esta Ustr recebem a resposta agora
        for o in atend.iter().map(|x| x.0).collect::<Vec<_>>() { self.juntar(ui, o); }
        let capt = self.capt_por_ustr[s as usize].clone();
        for (o, b) in capt {
            if !self.uints[ui as usize].no_grupo[o as usize] { continue; }
            let f = self.ramos[b as usize].fase;
            if (f == Fase::Procura || f == Fase::Guiada) && self.ramos[b as usize].pai.is_none() { self.entregar_resposta(t, b, ui, s); }
        }
        for (_o, b) in atend {
            let f = self.ramos[b as usize].fase;
            if f == Fase::Procura || f == Fase::Guiada { self.entregar_resposta(t, b, ui, s); }
        }
    }

    fn juntar(&mut self, ui: u32, o: u32) {
        let u = &mut self.uints[ui as usize];
        if !u.no_grupo[o as usize] { u.no_grupo[o as usize] = true; u.grupo.push(o); }
    }

    fn caminho_ate(&self, ui: u32, s: u32) -> Vec<u32> {
        let un = &self.uints[ui as usize];
        let mut c = vec![s];
        let mut x = s;
        while x != un.criadora && un.pred[x as usize] != u32::MAX { x = un.pred[x as usize]; c.push(x); }
        c
    }

    /// Módulo 5: a ponta passa a seguir a resposta; se já seguia outra Uint, divide-se (D-11, S-70).
    fn entregar_resposta(&mut self, t: Tick, b: u32, ui: u32, s: u32) {
        let alvo = self.ramos[b as usize].alvo;
        if alvo == Some(ui) || self.ramos[b as usize].recusados.contains(&ui) { return; }
        // Já seguido por um filho deste ramo?
        if self.ramos[b as usize].alvos_filhos.contains(&ui) { return; }
        let dist = self.uints[ui as usize].dist[s as usize];
        let caminho = self.caminho_ate(ui, s);
        let alvo_b = if alvo.is_none() { b } else { let nb = self.dividir(t, b); self.ramos[b as usize].alvos_filhos.push(ui); nb };
        let r = &mut self.ramos[alvo_b as usize];
        r.alvo = Some(ui); r.fase = Fase::Guiada; r.caminho = caminho; r.wp = 0;
        // Prazo (S-08) e velocidade (S-05, S-10, S-13): chegar deixando exploração e contato dentro da vida da marca
        let fim_marca = r.marca + self.p.vida_marca;
        let disponivel = fim_marca - t - self.p.explora - self.p.contato;
        let tpu = if dist > 0 && disponivel > 0 { (disponivel / dist).clamp(self.p.teto, self.p.basal) } else { self.p.basal };
        r.tpu = tpu;
        let fim = (t + dist * tpu + self.p.explora + self.p.contato).min(fim_marca - 1); // S-12: antes do fim da marca
        r.fim_procura = fim; r.versao += 1;
        let v = r.versao;
        self.uints[ui as usize].alvos += 1;
        self.reg.resposta(t, alvo_b, ui, s, dist, tpu);
        self.agenda(fim, Ev::FimProcura, alvo_b, v);
        self.agenda(t + tpu, Ev::Passo, alvo_b, v);
    }

    fn dividir(&mut self, t: Tick, b: u32) -> u32 {
        self.fechar_trecho(b);
        let (o, p, r, len, marca, rota) = { let x = &self.ramos[b as usize]; (x.origem, x.ponta, x.r, x.comprimento(), x.marca, x.rota) };
        // S-70: área de seção conservada, filhos iguais, piso de 0,2 µm
        let rf = (isqrt((r as u128 * r as u128) / 2) as i64).max(self.p.r_min);
        self.ramos[b as usize].r = rf;
        self.ramos[b as usize].filhos += 1;
        let nb = self.ramos.len() as u32;
        self.ramos.push(Ramo { origem: o, pai: Some(b), fase: Fase::Procura, segs: vec![], o: p, d: rota, k: 0, ponta: p, rota, r: rf,
            base: len, fechado: 0, marca, fim_procura: t, tpu: self.p.basal, versao: 0, alvo: None, caminho: vec![], wp: 0, recusados: vec![], alvos_filhos: vec![],
            explora: false, filhos: 0, ultima_amostra: len, fora: false, celula: cel_de(p, CEL), cels: Default::default(), caixas: vec![[p[0], p[1], p[2], p[0], p[1], p[2]]], fuga: None, ep: None, viz_cache: None });
        self.upros[o as usize].ramos.push(nb);
        { let mut ja = std::mem::take(&mut self.ramos[nb as usize].cels); self.idx.por_segmento(p, p, rf, Obj::Seg(nb, 0), &mut ja); self.ramos[nb as usize].cels = ja; }
        self.reg.ramo_nasce(t, nb, o, Some(b), p, rf);
        self.reg.trajeto(nb, t, p);
        nb
    }

    fn fechar_trecho(&mut self, b: u32) {
        let r = &mut self.ramos[b as usize];
        if r.k == 0 { return; }
        // Trecho colinear e emendado no anterior, do mesmo bloco: a união das duas cápsulas de mesmo raio é a cápsula
        // do começo do anterior ao fim deste (conta exata). Junta os dois em vez de guardar mais um (só memória e tempo).
        let n = r.segs.len();
        let junta = n > 0 && n % BLOCO != 0 && {
            let (a0, e0, _) = r.segs[n - 1];
            let u = sub(e0, a0); let v = sub(r.ponta, r.o);
            e0 == r.o && cross(u, v) == [0, 0, 0] && dot(u, v) > 0
        };
        if junta { let (a0, _, k0) = r.segs[n - 1]; r.segs[n - 1] = (a0, r.ponta, k0 + r.k); }
        else {
            r.segs.push((r.o, r.ponta, r.k));
            if r.segs.len() % BLOCO == 0 { r.cels.clear(); let pt = r.ponta; r.caixas.push([pt[0], pt[1], pt[2], pt[0], pt[1], pt[2]]); }
        }
        r.fechado += r.k;
        r.o = r.ponta; r.k = 0;
        let (i, pt, rr) = (r.segs.len() as u32, r.ponta, r.r);
        let mut ja = std::mem::take(&mut self.ramos[b as usize].cels);
        self.idx.por_segmento(pt, pt, rr, Obj::Seg(b, i / BLOCO as u32), &mut ja);
        self.ramos[b as usize].cels = ja;
    }

    // ---------------- Geometria dos contatos ----------------
    fn geom(&self, o: Obj) -> Option<(P3, P3, i64)> {
        match o {
            Obj::Ustr(i) => { let c = self.rede.ustr[i as usize].c; Some((c, c, self.rede.r_corpo)) }
            Obj::Tubo(i) => { let (a, b) = self.rede.tubos[i as usize]; Some((self.rede.ustr[a as usize].c, self.rede.ustr[b as usize].c, self.rede.r_tubo)) }
            Obj::Uint(i) => { let u = &self.uints[i as usize]; if u.viva { Some((u.c, u.c, self.p.r_uint)) } else { None } }
            Obj::Seg(..) => None,
        }
    }
    /// Trecho s do ramo b (os fechados e o aberto)
    fn trecho(&self, b: u32, s: usize) -> (P3, P3) {
        let r = &self.ramos[b as usize];
        if s < r.segs.len() { (r.segs[s].0, r.segs[s].1) } else { (r.o, r.ponta) }
    }
    /// Os trechos de um ramo entram no índice em blocos de BLOCO trechos seguidos (só engenharia: o contato é conferido trecho a trecho)
    fn bloco(&self, b: u32, j: u32) -> std::ops::RangeInclusive<usize> {
        let r = &self.ramos[b as usize];
        let ini = j as usize * BLOCO;
        ini..=(ini + BLOCO - 1).min(r.segs.len())
    }
    /// Todas as peças (trechos e corpos, com o alcance r + raio da peça) que chegam a menos de `extra` quanta
    /// de tocar a esfera (p, r). Qualquer ponto a até `extra` de p só pode tocar peças desta lista (exato).
    fn pecas_perto_cache(&mut self, b: u32, p: P3, extra: i64) -> Vec<(P3, P3, i64, Obj)> {
        let cel = cel_de(p, CEL);
        let r = self.ramos[b as usize].r;
        let lim = RAIO_CACHE - extra - 2;
        let valido = match &self.ramos[b as usize].viz_cache {
            Some(c) => c.cel == cel && c.r == r && c.remocoes == self.idx.remocoes && d2(c.p, p) <= (lim as i128) * (lim as i128),
            None => false,
        };
        if !valido { let c = self.montar_cache(b, p); self.ramos[b as usize].viz_cache = Some(Box::new(c)); }
        let c = self.ramos[b as usize].viz_cache.take().unwrap();
        let origem = self.ramos[b as usize].origem;
        let mut out = Vec::new();
        // 1) peças imóveis guardadas
        for &(a, e, rr, o) in &c.pecas {
            let viva = match o { Obj::Seg(bb, _) => self.ramos[bb as usize].fase != Fase::Morta, Obj::Uint(u) => self.uints[u as usize].viva, _ => true };
            if viva && Self::toca_peca(p, (a, e, rr + extra)) { out.push((a, e, rr, o)); }
        }
        // 2) trechos que os blocos ganharam desde a montagem (e o trecho aberto)
        for &(bb, j, desde) in &c.blocos {
            let rb = &self.ramos[bb as usize];
            if rb.fase == Fase::Morta { continue; }
            let rr = r + rb.r;
            let alc = rr + extra;
            let cx = rb.caixas[j as usize];
            if (0..3).any(|i| p[i] < cx[i] - alc || p[i] > cx[i + 3] + alc) { continue; }
            let fim = *self.bloco(bb, j).end();
            for s in desde..=fim {
                let (a, e) = self.trecho(bb, s);
                if Self::toca_peca(p, (a, e, alc)) { out.push((a, e, rr, Obj::Seg(bb, j))); }
            }
        }
        // 3) o que entrou na célula depois da montagem
        let novos: Vec<Obj> = self.idx.m.get(&cel).map_or(vec![], |v| v[c.ncel.min(v.len())..].to_vec());
        self.ramos[b as usize].viz_cache = Some(c);
        for o in novos {
            if let Obj::Seg(bb, j) = o {
                let rb = &self.ramos[bb as usize];
                if rb.origem == origem || rb.fase == Fase::Morta { continue; }
                let rr = r + rb.r;
                let alc = rr + extra;
                for s in self.bloco(bb, j) {
                    let (a, e) = self.trecho(bb, s);
                    if Self::toca_peca(p, (a, e, alc)) { out.push((a, e, rr, o)); }
                }
            } else if let Some((a, e, ro)) = self.geom(o) {
                if Self::toca_peca(p, (a, e, r + ro + extra)) { out.push((a, e, r + ro, o)); }
            }
        }
        out
    }

    fn montar_cache(&mut self, b: u32, p: P3) -> Cache {
        let cel = cel_de(p, CEL);
        let (r, origem) = { let x = &self.ramos[b as usize]; (x.r, x.origem) };
        let mut viz = std::mem::take(&mut self.viz);
        self.idx.vizinhos(p, &mut viz); self.viz_chave = ((i32::MIN, 0, 0), u64::MAX);
        let mut pecas = Vec::new();
        let mut blocos = Vec::new();
        let m = RAIO_CACHE;
        for &o in &viz {
            if let Obj::Seg(bb, j) = o {
                let rb = &self.ramos[bb as usize];
                if rb.origem == origem { continue; }
                let rr = r + rb.r;
                let nfech = rb.segs.len();
                let ini = j as usize * BLOCO;
                // trechos fechados deste bloco são imóveis: guardamos os que alcançam; o resto do bloco fica para conferir sempre
                let fim_fechado = (ini + BLOCO).min(nfech); // exclusivo
                let alc = rr + m;
                let cx = rb.caixas[j as usize];
                let perto = !(0..3).any(|i| p[i] < cx[i] - alc || p[i] > cx[i + 3] + alc);
                if perto { for s in ini..fim_fechado { let (a, e) = self.trecho(bb, s); if Self::toca_peca(p, (a, e, alc)) { pecas.push((a, e, rr, o)); } } }
                if fim_fechado < ini + BLOCO { blocos.push((bb, j, fim_fechado.max(ini))); }
            } else if let Some((a, e, ro)) = self.geom(o) {
                if Self::toca_peca(p, (a, e, r + ro + m)) { pecas.push((a, e, r + ro, o)); }
            } else if let Obj::Uint(_) = o {
                // Uint já removida: não volta
            }
        }
        let ncel = viz.len();
        self.viz = viz;
        Cache { p, cel, ncel, r, remocoes: self.idx.remocoes, pecas, blocos }
    }

    #[allow(dead_code)]
    fn pecas_perto(&mut self, b: u32, p: P3, extra: i64) -> Vec<(P3, P3, i64, Obj)> {
        let (r, origem) = { let x = &self.ramos[b as usize]; (x.r, x.origem) };
        let mut viz = std::mem::take(&mut self.viz);
        self.idx.vizinhos(p, &mut viz); self.viz_chave = ((i32::MIN, 0, 0), u64::MAX);
        let mut out = Vec::new();
        for &o in &viz {
            if let Obj::Seg(bb, j) = o {
                let rb = &self.ramos[bb as usize];
                if rb.origem == origem || rb.fase == Fase::Morta { continue; }
                let rr = r + rb.r;
                let c = rb.caixas[j as usize];
                let mut fora = false;
                for i in 0..3 { if p[i] < c[i] - rr - extra || p[i] > c[i + 3] + rr + extra { fora = true; } }
                if fora { continue; }
                let alc = rr + extra;
                for s in self.bloco(bb, j) {
                    let (a, e) = self.trecho(bb, s);
                    if p[0] < a[0].min(e[0]) - alc || p[0] > a[0].max(e[0]) + alc || p[1] < a[1].min(e[1]) - alc || p[1] > a[1].max(e[1]) + alc
                        || p[2] < a[2].min(e[2]) - alc || p[2] > a[2].max(e[2]) + alc { continue; }
                    if contato_ponto_segmento(p, a, e, alc) { out.push((a, e, rr, o)); }
                }
            } else if let Some((a, e, ro)) = self.geom(o) {
                if contato_ponto_segmento(p, a, e, r + ro + extra) { out.push((a, e, r + ro, o)); }
            }
        }
        self.viz = viz;
        out
    }
    fn toca_peca(q: P3, (a, e, rr): (P3, P3, i64)) -> bool {
        for i in 0..3 { if q[i] < a[i].min(e[i]) - rr || q[i] > a[i].max(e[i]) + rr { return false; } }
        contato_ponto_segmento(q, a, e, rr)
    }
    fn toca_pecas(q: P3, pecas: &[(P3, P3, i64, Obj)]) -> bool { pecas.iter().any(|&(a, e, rr, _)| Self::toca_peca(q, (a, e, rr))) }
    /// Esfera em p de raio r toca o objeto? (exato; encostar conta). Ignora a própria Upro (origem).
    fn toca(&self, p: P3, r: i64, o: Obj, origem: u32) -> bool {
        if let Obj::Seg(b, j) = o {
            let rb = &self.ramos[b as usize];
            if rb.origem == origem || rb.fase == Fase::Morta { return false; }
            let rr = r + rb.r;
            let c = rb.caixas[j as usize];
            for i in 0..3 { if p[i] < c[i] - rr || p[i] > c[i + 3] + rr { return false; } }
            for s in self.bloco(b, j) {
                let (a, e) = self.trecho(b, s);
                let mut fora = false;
                for i in 0..3 { if p[i] < a[i].min(e[i]) - rr || p[i] > a[i].max(e[i]) + rr { fora = true; break; } }
                if !fora && contato_ponto_segmento(p, a, e, rr) { return true; }
            }
            return false;
        }
        match self.geom(o) {
            Some((a, b, ro)) => {
                // pré-filtro exato: fora da caixa do segmento ampliada pelo alcance, não há contato
                let rr = r + ro;
                for i in 0..3 { if p[i] < a[i].min(b[i]) - rr || p[i] > a[i].max(b[i]) + rr { return false; } }
                contato_ponto_segmento(p, a, b, rr)
            }
            None => false,
        }
    }
    fn folga(&mut self, b: u32) -> i64 {
        let (p, r, o) = { let x = &self.ramos[b as usize]; (x.ponta, x.r, x.origem) };
        let mut viz = std::mem::take(&mut self.viz);
        self.idx.vizinhos(p, &mut viz); self.viz_chave = ((i32::MIN, 0, 0), u64::MAX);
        let mut f = INFL - r - 1;
        for &ob in &viz {
            if let Obj::Seg(bb, j) = ob {
                let rb = &self.ramos[bb as usize];
                if rb.origem == o || rb.fase == Fase::Morta { continue; }
                let ro = rb.r;
                let c = rb.caixas[j as usize];
                let mut g2: i128 = 0;
                for i in 0..3 { let d = (c[i] - p[i]).max(p[i] - c[i + 3]).max(0) as i128; g2 += d * d; }
                if isqrt(g2 as u128) as i64 - ro - r - 1 >= f { continue; }
                for s in self.bloco(bb, j) { let (a, e) = self.trecho(bb, s); f = f.min(dist_ponto_segmento_baixo(p, a, e) - ro - r - 1); }
                continue;
            }
            if let Some((a, c, ro)) = self.geom(ob) { f = f.min(dist_ponto_segmento_baixo(p, a, c) - ro - r - 1); }
        }
        self.viz = viz;
        f
    }
    fn contatos(&mut self, b: u32, q: P3) -> Vec<Obj> {
        let (r, o) = { let x = &self.ramos[b as usize]; (x.r, x.origem) };
        // Mesma vizinhança do índice (mesma célula, índice sem mudança): reaproveita a lista; o teste de contato é o mesmo, exato
        let cel = cel_de(q, CEL);
        if self.viz_chave != (cel, self.idx.versao) {
            let mut viz = std::mem::take(&mut self.viz);
            self.idx.vizinhos(q, &mut viz);
            self.viz = viz;
            self.viz_chave = (cel, self.idx.versao);
        }
        let viz = std::mem::take(&mut self.viz);
        let out: Vec<Obj> = viz.iter().copied().filter(|&ob| self.toca(q, r, ob, o)).collect();
        self.viz = viz;
        out
    }

    // ---------------- Módulo 5 · Passos da ponta ----------------
    fn rota_desejada(&mut self, t: Tick, b: u32) -> P3 {
        let (fase, p, rota) = { let r = &self.ramos[b as usize]; (r.fase, r.ponta, r.rota) };
        if fase != Fase::Guiada { return rota; }
        let ui = self.ramos[b as usize].alvo.unwrap();
        loop {
            let (wp, n) = { let r = &self.ramos[b as usize]; (r.wp, r.caminho.len()) };
            let s = self.ramos[b as usize].caminho[wp];
            let c = self.rede.ustr[s as usize].c;
            let dentro = d2(p, c) <= (self.rede.r_terr as i128).pow(2);
            if wp + 1 < n {
                // Segue o caminho por onde a resposta chegou (D-12), de território em território
                let prox = self.ramos[b as usize].caminho[wp + 1];
                if d2(p, self.rede.ustr[prox as usize].c) <= (self.rede.r_terr as i128).pow(2) { self.ramos[b as usize].wp += 1; continue; }
                return direcao(sub(self.rede.ustr[prox as usize].c, p));
            }
            // Território da Ustr criadora: a ponta sente o sinal de plasticidade de integração da própria Uint (D-12)
            if dentro {
                if !self.ramos[b as usize].explora {
                    self.ramos[b as usize].explora = true;
                    self.reg.evento(t, "explora", b, ui, p, "");
                    self.agenda(t, Ev::Filopodios, b, self.ramos[b as usize].versao);
                }
                return direcao(sub(self.uints[ui as usize].c, p));
            }
            return direcao(sub(c, p));
        }
    }

    pub fn passos(&mut self, t: Tick, lote: Vec<(u32, u32)>) {
        // "Todos juntos" (decisão de Paulo): cada proposta é avaliada contra o estado de antes do instante.
        let mut props: Vec<(u32, P3, Vec<Obj>)> = Vec::new();
        for (b, v) in lote {
            let r = &self.ramos[b as usize];
            if r.versao != v || !(r.fase == Fase::Procura || r.fase == Fase::Guiada) { continue; }
            let nova = cronometro!(self, "rota", self.rota_desejada(t, b));
            if nova != self.ramos[b as usize].d {
                self.fechar_trecho(b);
                let r = &mut self.ramos[b as usize]; r.d = nova; r.rota = nova; r.o = r.ponta;
            }
            // Primeiro, só o que está a menos de 6 quanta de tocar: se houver algo, o trecho seguro teria menos de 2 quanta
            // (com passo da ponta ≥ teto, S-04 ≥ S-10) e a ponta anda um quantum, conferido contra estas peças (exato).
            let p0 = self.ramos[b as usize].ponta;
            let pecas = cronometro!(self, "vizinhanca", self.pecas_perto(b, p0, 6));
            let f = if pecas.is_empty() { cronometro!(self, "folga", self.folga(b)) } else { -1 };
            let tpu = self.ramos[b as usize].tpu;
            // Trecho seguro: nenhum outro corpo, nem outra ponta no seu passo mais rápido (teto S-10), pode chegar
            let l = (f - 2) * self.p.teto / (tpu + self.p.teto);
            if l >= 2 {
                *self.reg.contagem.entry("trecho_seguro").or_insert(0) += 1;
                self.avancar(t, b, l);
                let v = self.ramos[b as usize].versao;
                self.agenda(t + l * tpu, Ev::Passo, b, v);
                continue;
            }
            *self.reg.contagem.entry(if f < 0 { "passo_unico_folga_neg" } else { "passo_unico" }).or_insert(0) += 1;

            let r = &self.ramos[b as usize];
            let q = ponto_na_linha(r.o, r.d, r.k + 1);
            let mut c: Vec<Obj> = Vec::new();
            for &(a, e, rr, o) in &pecas { if Self::toca_peca(q, (a, e, rr)) && !c.contains(&o) { c.push(o); } }
            props.push((b, q, c));
        }
        // Disputas no mesmo instante entre propostas que se tocariam: desempate de Paulo
        let n = props.len();
        let mut perde = vec![None; n];
        for i in 0..n { for j in i + 1..n {
            let (bi, qi) = (props[i].0, props[i].1);
            let (bj, qj) = (props[j].0, props[j].1);
            if self.ramos[bi as usize].origem == self.ramos[bj as usize].origem { continue; }
            let rr = self.ramos[bi as usize].r + self.ramos[bj as usize].r;
            if d2(qi, qj) <= (rr as i128).pow(2) {
                let (vence, criterio) = self.desempate(bi, bj);
                let perdedor = if vence == bi { j } else { i };
                if perde[perdedor].is_none() { perde[perdedor] = Some(if vence == bi { bi } else { bj }); }
                self.reg.disputa(t, bi, bj, vence, criterio);
            }
        } }
        for (i, (b, q, c)) in props.into_iter().enumerate() {
            let tpu = self.ramos[b as usize].tpu;
            let v = self.ramos[b as usize].versao;
            if c.is_empty() && perde[i].is_none() {
                self.ramos[b as usize].fuga = None;
                if self.ramos[b as usize].ep.is_some() { self.fechar_episodio(b); }
                self.avancar(t, b, 1);
                self.agenda(t + tpu, Ev::Passo, b, v);
                continue;
            }
            // Contato com Uint: primeiro o aceite (Paulo, 26/12); com o resto, só desvio
            let uint = c.iter().filter_map(|o| if let Obj::Uint(u) = o { Some(*u) } else { None })
                .filter(|u| !self.ramos[b as usize].recusados.contains(u)).min();
            if let (Some(u), None) = (uint, perde[i]) {
                self.fechar_trecho(b);
                self.fechar_episodio(b);
                let r = &mut self.ramos[b as usize]; r.fase = Fase::Contato; r.versao += 1;
                let v = r.versao;
                self.reg.contato(t, b, u, q, "ponta");
                self.agenda(t + self.p.contato, Ev::FimContato, b, u * 0 + v);
                self.reg.pendente_contato(b, u);
                continue;
            }
            let alvo_toque = c.first().copied();
            cronometro!(self, "desvio", self.desviar(t, b, alvo_toque));
            let v = self.ramos[b as usize].versao;
            self.agenda(t + tpu, Ev::Passo, b, v);
        }
    }

    fn desempate(&mut self, a: u32, b: u32) -> (u32, &'static str) {
        let (la, lb) = (self.ramos[a as usize].comprimento(), self.ramos[b as usize].comprimento());
        if la != lb { return (if la > lb { a } else { b }, "mais_longa"); }
        let (ma, mb) = (self.ramos[a as usize].marca, self.ramos[b as usize].marca);
        if ma != mb { return (if ma < mb { a } else { b }, "sinal_mais_antigo"); }
        (if self.sorteio.entre(0, 1) == 0 { a } else { b }, "sorteio")
    }

    fn avancar(&mut self, t: Tick, b: u32, l: i64) {
        let (o, d, k0) = { let r = &self.ramos[b as usize]; (r.o, r.d, r.k) };
        let p0 = self.ramos[b as usize].ponta;
        let p1 = ponto_na_linha(o, d, k0 + l);
        {
            let r = &mut self.ramos[b as usize]; r.k = k0 + l; r.ponta = p1;
        }
        let s = self.ramos[b as usize].segs.len() as u32 / BLOCO as u32;
        { let c = self.ramos[b as usize].caixas.last_mut().unwrap(); for i in 0..3 { c[i] = c[i].min(p1[i]); c[i + 3] = c[i + 3].max(p1[i]); } }
        let rr = self.ramos[b as usize].r;
        let mut ja = std::mem::take(&mut self.ramos[b as usize].cels);
        self.idx.por_segmento(p0, p1, rr, Obj::Seg(b, s), &mut ja);
        self.ramos[b as usize].cels = ja;
        let tpu = self.ramos[b as usize].tpu;
        let len = self.ramos[b as usize].comprimento();
        if len - self.ramos[b as usize].ultima_amostra >= self.p.amostra {
            self.ramos[b as usize].ultima_amostra = len;
            self.reg.trajeto(b, t + l * tpu, p1);
        }
        let fora = !self.nuc.dentro(p1);
        if fora != self.ramos[b as usize].fora {
            self.ramos[b as usize].fora = fora;
            self.reg.evento(t + l * tpu, if fora { "extravasa" } else { "volta_ao_nucleo" }, b, 0, p1, "");
        }
    }

    /// Desvio de Paulo: sorteia uma direção de fuga, abre o ângulo até se livrar, avança um quantum
    /// e volta à direção original pelo inverso do ângulo de fuga.
    fn desviar(&mut self, t: Tick, b: u32, toque: Option<Obj>) {
        let rota = self.ramos[b as usize].rota;
        let p = self.ramos[b as usize].ponta;
        *self.reg.contagem.entry("contatos").or_insert(0) += 1;
        // D-29: a direção de fuga é sorteada ao encostar num obstáculo e mantida enquanto a ponta seguir encostando
        // no mesmo obstáculo (é o que faz margear); um passo livre pela rota, ou outro obstáculo, sorteia de novo.
        let chave = match toque { Some(Obj::Ustr(i)) => (0u8, i), Some(Obj::Tubo(i)) => (1, i), Some(Obj::Uint(i)) => (2, i),
            Some(Obj::Seg(bb, _)) => (3, self.ramos[bb as usize].origem), None => (4, 0) };
        let guardado = self.ramos[b as usize].fuga.filter(|f| f.0 == chave && f.0 .0 != 4).map(|f| f.1)
            .filter(|e| dot(*e, rota).abs() < (N as i128) * (N as i128) / 64);
        let eixo = match guardado { Some(e) => e, None => loop {
            let r = self.sorteio.direcao();
            if let Some(e) = direcao_i128(cross(rota, r)) { break e; }
        } };
        self.ramos[b as usize].fuga = Some((chave, eixo));
        if self.ramos[b as usize].ep.as_ref().map_or(true, |e| e.chave != chave) {
            self.fechar_episodio(b);
            self.ramos[b as usize].ep = Some(Box::new(Episodio { chave, t0: t, t1: t, p0: p, p1: p, encostos: 0, presos: 0, tentativas: 0, hist: [0; 13] }));
        }
        let mut g = self.p.desvio_passo;
        let mut tentativas = 0u32;
        // Um passo é de um quantum (no máximo √3 em diagonal): só as peças a menos de 2 quanta podem tocar as tentativas
        let pecas = self.pecas_perto(b, p, 2);
        while g <= self.p.desvio_max {
            tentativas += 1;
            let df = self.trig.girar(rota, eixo, g);
            let q = ponto_na_linha(p, df, 1);
            if q != p && !Self::toca_pecas(q, &pecas) {
                self.fechar_trecho(b);
                { let r = &mut self.ramos[b as usize]; r.d = df; r.o = p; r.k = 0; }
                self.avancar(t, b, 1);
                self.fechar_trecho(b);
                { let r = &mut self.ramos[b as usize]; r.d = rota; r.o = r.ponta; r.k = 0; }
                let pt = self.ramos[b as usize].ponta;
                let e = self.ramos[b as usize].ep.as_mut().unwrap();
                e.encostos += 1; e.tentativas += tentativas as u64; e.t1 = t; e.p1 = pt; e.hist[(g / self.p.desvio_passo).min(12)] += 1;
                *self.reg.contagem.entry("desvios").or_insert(0) += 1;
                return;
            }
            g += self.p.desvio_passo;
        }
        let e = self.ramos[b as usize].ep.as_mut().unwrap();
        e.encostos += 1; e.presos += 1; e.tentativas += tentativas as u64; e.t1 = t; e.hist[0] += 1;
        *self.reg.contagem.entry("desvios").or_insert(0) += 1;
    }

    pub fn fechar_episodio(&mut self, b: u32) {
        let Some(e) = self.ramos[b as usize].ep.take() else { return };
        let obst = match e.chave.0 { 0 => format!("ustr:{}", e.chave.1), 1 => format!("ligacao_ustr:{}", e.chave.1), 2 => format!("uint_recusada:{}", e.chave.1),
            3 => format!("upro:{}", e.chave.1), _ => "disputa".into() };
        let h: Vec<String> = e.hist.iter().map(|x| x.to_string()).collect();
        self.reg.tabela("desvios", "ramo,origem,obstaculo,t_inicio_ns,t_fim_ns,x0,y0,z0,x1,y1,z1,encostos,sem_saida,tentativas,sem_saida_e_angulos_15_a_180",
            format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}", b, self.ramos[b as usize].origem, obst, e.t0, e.t1, e.p0[0], e.p0[1], e.p0[2], e.p1[0], e.p1[1], e.p1[2],
                e.encostos, e.presos, e.tentativas, h.join(";")));
    }

    // ---------------- Módulo 6 · Filopódios ----------------
    fn filopodios(&mut self, t: Tick, b: u32, v: u32) {
        let r = &self.ramos[b as usize];
        if r.versao != v || r.fase != Fase::Guiada || !r.explora || t >= r.fim_procura { return; }
        let p = r.ponta;
        let n = self.sorteio.entre(self.p.filo_n.0, self.p.filo_n.1);
        let mut maior = 0;
        let mut toque: Option<u32> = None;
        for _ in 0..n {
            let d = self.sorteio.direcao();
            let vida = self.sorteio.entre(self.p.filo_vida.0, self.p.filo_vida.1);
            maior = maior.max(vida);
            let fim = ponto_na_linha(p, d, self.p.l_filo);
            let mut tocou = None;
            let alcance = ((self.p.l_filo + self.p.r_uint + self.p.r_filo) as i128).pow(2);
            let perto: Vec<u32> = (0..self.uints.len() as u32).filter(|&u| self.uints[u as usize].viva && d2(self.uints[u as usize].c, p) <= alcance).collect();
            for ui in perto {
                let u = &self.uints[ui as usize];
                if !u.viva || self.ramos[b as usize].recusados.contains(&ui) { continue; }
                if contato_ponto_segmento(u.c, p, fim, self.p.r_uint + self.p.r_filo) { tocou = Some(ui); break; }
            }
            self.reg.filopodio(t, b, p, fim, vida, tocou);
            if toque.is_none() { toque = tocou; }
        }
        if let Some(u) = toque {
            self.fechar_trecho(b);
            let r = &mut self.ramos[b as usize]; r.fase = Fase::Contato; r.versao += 1;
            let v = r.versao;
            self.reg.contato(t, b, u, p, "filopodio");
            self.reg.pendente_contato(b, u);
            self.agenda(t + self.p.contato, Ev::FimContato, b, v);
            return;
        }
        self.agenda(t + maior, Ev::Filopodios, b, v);
    }

    // ---------------- Módulo 9 · Aceite ----------------
    fn fim_contato(&mut self, t: Tick, b: u32, v: u32) {
        if self.ramos[b as usize].versao != v || self.ramos[b as usize].fase != Fase::Contato { return; }
        let u = self.reg.tirar_pendente_contato(b);
        let (marca, origem) = (self.ramos[b as usize].marca, self.ramos[b as usize].origem);
        let un = &self.uints[u as usize];
        let dif = (marca - un.marca).abs();
        let t0 = Instant::now();
        if un.viva && dif <= self.p.janela {
            // S-43, S-47, S-48: estabilidade inicial pela exponencial normalizada; S-44: confiança 0,1
            const ESC: i128 = 1_000_000_000_000_000_000;
            let e_d = exp_neg(dif as i128, self.p.tau_aceite as i128);
            let e_w = exp_neg(self.p.janela as i128, self.p.tau_aceite as i128);
            let frac = (e_d - e_w) * 1_000_000 / (ESC - e_w);
            let s = self.p.s_min + ((self.p.s_max - self.p.s_min) as i128 * frac / 1_000_000) as i64;
            let comp = self.ramos[b as usize].comprimento();
            // Módulo 11: atraso pela S-74, arredondado para cima
            let atraso = (comp * self.p.cond_t + self.p.cond_u - 1) / self.p.cond_u;
            let l = self.lig.len() as u32;
            self.lig.push(Ligacao { ramo: b, origem, uint: u, atraso, comp, estab: s, conf: self.p.conf_ini, t_estab: t, reforcos: VecDeque::new() });
            self.upros[origem as usize].ligacoes.push(l);
            self.uints[u as usize].ligacoes += 1;
            let r = &mut self.ramos[b as usize]; r.fase = Fase::Ligada; r.versao += 1;
            self.reg.aceite(t, b, u, dif, s, comp, atraso, l);
        } else {
            self.ramos[b as usize].recusados.push(u);
            self.reg.recusa(t, b, u, dif);
            let r = &mut self.ramos[b as usize];
            if r.alvo == Some(u) { r.alvo = None; r.fase = Fase::Procura; r.explora = false; }
            else { r.fase = if r.alvo.is_some() { Fase::Guiada } else { Fase::Procura }; }
            r.versao += 1;
            let (v, tpu) = (r.versao, r.tpu);
            let fim = r.fim_procura;
            self.agenda(t + tpu, Ev::Passo, b, v);
            self.agenda(fim.max(t + 1), Ev::FimProcura, b, v);
            self.alvo_perdido(t, u);
        }
        *self.tempos.entry("decisao_aceite").or_insert(0) += t0.elapsed().as_nanos();
    }

    fn fim_procura(&mut self, t: Tick, b: u32, v: u32) {
        let r = &self.ramos[b as usize];
        if r.versao != v || !(r.fase == Fase::Procura || r.fase == Fase::Guiada) || t < r.fim_procura { return; }
        let alvo = r.alvo;
        // Regressão (D-14): o ramo é removido; se tinha alvo, a Uint ficou inalcançável para ele
        if let Some(u) = alvo { self.reg.evento(t, "inalcancavel", b, u, r.ponta, ""); }
        self.reg.evento(t, "regressao", b, alvo.unwrap_or(u32::MAX), r.ponta, "");
        self.fechar_episodio(b);
        let r = &mut self.ramos[b as usize]; r.fase = Fase::Morta; r.versao += 1;
        if let Some(u) = alvo { self.alvo_perdido(t, u); }
    }

    /// S-53: a Uint vive enquanto houver ramos do grupo a caminho; sem ligações e sem ninguém a caminho, é removida.
    fn alvo_perdido(&mut self, t: Tick, u: u32) {
        let un = &mut self.uints[u as usize];
        un.alvos = un.alvos.saturating_sub(1);
        if un.alvos == 0 && un.ligacoes == 0 && un.viva {
            un.viva = false;
            let c = un.c;
            self.idx.tirar_esfera(c, self.p.r_uint, Obj::Uint(u));
            self.reg.evento(t, "uint_removida", u, 0, c, "");
        }
    }

    // ---------------- Módulo 10 · Uint ----------------
    pub fn integrar(&mut self, t: Tick, u: u32, lote: Vec<(u32, u32, i64)>) {
        let x = self.p.x_uint;
        let un = &mut self.uints[u as usize];
        while let Some(&(e, o, m, s)) = un.vivas.front() {
            if e > t { break; }
            un.vivas.pop_front();
            if let Some(&(ss, mm)) = un.por_origem.get(&o) { if ss == s { un.soma -= mm; un.por_origem.remove(&o); } } else { let _ = m; }
        }
        for (o, l, m) in &lote {
            // Uma contribuição por origem (decisão de Paulo, nov/2026): a nova substitui a anterior
            if let Some(&(_, mm)) = un.por_origem.get(o) { un.soma -= mm; }
            un.serial += 1;
            let s = un.serial;
            un.por_origem.insert(*o, (s, *m));
            un.soma += m;
            un.vivas.push_back((t + x, *o, *m, s));
            let _ = l;
        }
        if t >= un.refr_ate && un.soma > self.p.limiar && un.por_origem.len() >= self.p.orig_min {
            un.disparos += 1;
            un.refr_ate = t + self.p.refr;
            let origens: Vec<u32> = un.por_origem.keys().copied().collect();
            let soma = un.soma;
            un.vivas.clear(); un.por_origem.clear(); un.soma = 0;
            self.reg.disparo(t, u, origens.len(), soma);
            // Módulo 12: reforço das ligações percorridas neste disparo
            let ligs: Vec<u32> = lote.iter().map(|x| x.1).collect();
            let _ = ligs;
            for o in origens {
                for &l in &self.upros[o as usize].ligacoes.clone() {
                    if self.lig[l as usize].uint == u { self.reforcar(t, l); }
                }
            }
        }
    }

    fn reforcar(&mut self, t: Tick, l: u32) {
        let p = &self.p;
        let li = &mut self.lig[l as usize];
        // Decaimento desde a última atualização, em meia-vida (S-34; classe efêmera, S-31)
        let dt = (t - li.t_estab) as i128;
        let f = fator_meia_vida(dt, p.meia_vida as i128);
        li.estab = (li.estab as i128 * f as i128 / 1_000_000) as i64;
        li.t_estab = t;
        while let Some(&r) = li.reforcos.front() { if t - r > p.sat_janela { li.reforcos.pop_front(); } else { break; } }
        let ultimo = li.reforcos.back().copied();
        if ultimo.map_or(true, |u| t - u >= p.refr_reforco) && (li.reforcos.len() as u32) < p.sat_n {
            li.estab += (1_000_000 - li.estab) * p.ganho.0 / p.ganho.1;
            li.reforcos.push_back(t);
            let (e, c) = (li.estab, li.conf);
            self.reg.reforco(t, l, e, c);
        }
    }

    // ---------------- Laço de eventos ----------------
    pub fn proximo(&self) -> Option<Tick> {
        let a = self.fila.peek().map(|x| x.0 .0);
        let b = self.chegadas.peek().map(|x| x.0 .0);
        match (a, b) { (Some(a), Some(b)) => Some(a.min(b)), (a, None) => a, (None, b) => b }
    }

    /// Processa tudo o que acontece no instante t (depois que as incidências do instante foram entregues).
    pub fn instante(&mut self, t: Tick) {
        self.resolver_criacoes(t);
        // chegadas às Uints, por Uint, todas juntas
        let mut por_uint: BTreeMap<u32, Vec<(u32, u32, i64)>> = BTreeMap::new();
        while let Some(&Reverse((tc, u, o, l, m))) = self.chegadas.peek() {
            if tc != t { break; }
            self.chegadas.pop();
            por_uint.entry(u).or_default().push((o, l, m));
        }
        for (u, lote) in por_uint { cronometro!(self, "integracao", self.integrar(t, u, lote)); }
        // eventos do instante, por tipo
        let mut passos = Vec::new();
        loop {
            let Some(&Reverse((te, ev, _, a, b))) = self.fila.peek() else { break };
            if te != t { break; }
            self.fila.pop();
            match ev {
                Ev::Resposta => cronometro!(self, "resposta", self.resposta_chega(t, a, b)),
                Ev::Passo => passos.push((a, b)),
                Ev::FimContato => cronometro!(self, "aceite", self.fim_contato(t, a, b)),
                Ev::FimProcura => self.fim_procura(t, a, b),
                Ev::Filopodios => cronometro!(self, "filopodios", self.filopodios(t, a, b)),
            }
            self.resolver_criacoes(t);
        }
        if !passos.is_empty() { self.passos(t, passos); }
    }
}
