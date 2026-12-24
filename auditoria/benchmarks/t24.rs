//! T24 — caixas de presença (AABB). PROTOCOLO-T24-AABB-PRESENCA.md (22/12/2026) e T24-RODADA-2-DESENHO.md.
//! Bancada de auditoria: não altera motor, `uint.rs`, predicados T21/T22 nem versões publicadas.
//! Inteiros com aritmética verificada; não há ponto flutuante (o tempo medido em `bench` é só custo).
//! Tamanhos lidos de `settings.rs` (S-62, S-68 a S-72).
//!
//! Rodada 2: separa a caixa de BUSCA (envelope: o trecho inteiro do avanço desde o início) da caixa de
//! OCUPAÇÃO (só o trecho que a ponta já percorreu no instante consultado). A ponta avança em passos de no
//! máximo uma unidade de espaço, um a cada k ticks; N = teto do comprimento; posição racional exata
//! a + (b - a) * s / N, com s = min(N, piso((t - t0) / k)) (decisões de Paulo, 22/12/2026).
//! Cada caixa lida é registrada pela identidade (linhas R).
//!
//! Modos:
//!   run FX [defeito=ponta|raio|fantasma|ocupacao]  -> traço por evento (stdout)
//!   bench FX ORDEM                                  -> custo por tipo de evento (stdout, CSV)
#[path = "../nucleo-local/uint.rs"]
#[allow(dead_code)]
mod uint;
#[path = "../nucleo-local/settings.rs"]
#[allow(dead_code)]
mod settings;

use settings::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::time::Instant;

type Pt = [i64; 3];
type Bx = [i64; 6]; // lo x,y,z, hi x,y,z (intervalos fechados, em unidades de 100 pm)

const R_UINT: u64 = UINT_SOMA_DIAMETER / 2;
const R_TERR: u64 = USTR_TERRITORY_DIAMETER / 2;
const R0_UPRO: u64 = UPRO_INITIAL_DIAMETER / 2;
const RMIN_UPRO: u64 = UPRO_MIN_DIAMETER / 2;
const R_FILO: u64 = FILOPODIUM_DIAMETER / 2;
const _: () = assert!(USTR_SOMA_DIAMETER / 2 <= R_TERR); // corpo da Ustr dentro do território

#[derive(Clone, Copy, PartialEq)]
enum Defeito { Nenhum, Ponta, Raio, Fantasma, Ocupacao }

/// Raiz inteira exata: maior inteiro r com r² <= s (Newton em inteiros, sem ponto flutuante).
fn isqrt(s: u64) -> u64 {
    if s < 2 { return s; }
    let s = s as u128;
    let mut x = s;
    let mut y = (x + 1) / 2;
    while y < x { x = y; y = (x + s / x) / 2; }
    x as u64
}
fn ceil_sqrt(s: u64) -> u64 { let r = isqrt(s); if r * r == s { r } else { r + 1 } }
/// Raio usado na caixa: menor inteiro >= raiz exata de s, para a caixa nunca ficar menor que o corpo.
/// Defeito `raio`: piso da raiz (arredonda para dentro), plantado para o verificador reprovar.
fn raio_caixa(s: u64, d: Defeito) -> u64 { if d == Defeito::Raio { isqrt(s) } else { ceil_sqrt(s) } }

fn caixa(a: Pt, b: Pt, r: u64) -> Option<Bx> {
    let r: i64 = i64::try_from(r).ok()?;
    let mut o = [0i64; 6];
    for k in 0..3 {
        o[k] = a[k].min(b[k]).checked_sub(r)?;
        o[k + 3] = a[k].max(b[k]).checked_add(r)?;
    }
    Some(o)
}
fn uniao(acc: &mut Option<Bx>, b: &Bx) {
    match acc {
        None => *acc = Some(*b),
        Some(a) => for k in 0..3 { a[k] = a[k].min(b[k]); a[k + 3] = a[k + 3].max(b[k + 3]); },
    }
}
fn fdiv(n: i128, d: i128) -> i128 { let q = n / d; if (n % d != 0) && ((n < 0) != (d < 0)) { q - 1 } else { q } }
fn cdiv(n: i128, d: i128) -> i128 { -fdiv(-n, d) }
/// Maior inteiro L com L <= n/d - raiz(s) (d > 0), em inteiros exatos.
fn piso_menos(n: i128, d: i128, s: u64) -> Option<i128> {
    let sd2 = (s as i128).checked_mul(d.checked_mul(d)?)?;
    let l0 = fdiv(n, d) - ceil_sqrt(s) as i128; // sempre satisfaz
    let x = n.checked_sub((l0 + 1).checked_mul(d)?)?;
    Some(if x >= 0 && x.checked_mul(x)? >= sd2 { l0 + 1 } else { l0 })
}
/// Menor inteiro H com H >= n/d + raiz(s) (d > 0).
fn teto_mais(n: i128, d: i128, s: u64) -> Option<i128> {
    let sd2 = (s as i128).checked_mul(d.checked_mul(d)?)?;
    let h0 = cdiv(n, d) + ceil_sqrt(s) as i128;
    let x = (h0 - 1).checked_mul(d)?.checked_sub(n)?;
    Some(if x >= 0 && x.checked_mul(x)? >= sd2 { h0 - 1 } else { h0 })
}

/// Segmento que cresce: de a até b, raio² s2; início t0; k ticks por passo; N passos.
#[derive(Clone, Copy)]
struct Seg { a: Pt, b: Pt, s2: u64, t0: u64, k: u64, n: u64 }
impl Seg {
    fn novo(a: Pt, b: Pt, s2: u64, t0: u64, k: u64) -> Option<Self> {
        let mut d2: u64 = 0;
        for i in 0..3 { let d = u64::try_from((b[i] as i128 - a[i] as i128).abs()).ok()?; d2 = d2.checked_add(d.checked_mul(d)?)?; }
        Some(Seg { a, b, s2, t0, k, n: ceil_sqrt(d2) })
    }
    /// Caixa da ocupação no tick t: cápsula de a até a ponta a + (b - a) * s / N.
    fn ocupacao(&self, t: u64, def: Defeito) -> Option<Bx> {
        if def == Defeito::Ocupacao || self.n == 0 { return caixa(self.a, self.b, ceil_sqrt(self.s2)); }
        let s = if t < self.t0 { 0 } else { ((t - self.t0) / self.k).min(self.n) } as i128;
        let n = self.n as i128;
        let mut o = [0i64; 6];
        for i in 0..3 {
            let na = self.a[i] as i128 * n;
            let np = na.checked_add((self.b[i] as i128 - self.a[i] as i128).checked_mul(s)?)?;
            o[i] = i64::try_from(piso_menos(na.min(np), n, self.s2)?).ok()?;
            o[i + 3] = i64::try_from(teto_mais(na.max(np), n, self.s2)?).ok()?;
        }
        Some(o)
    }
}

struct Ramo { upro: u64, pai: Option<u64>, filhos: Vec<u64>, segs: Vec<u32>, ponta: Pt, r2: u64, filos: BTreeSet<u64> }
struct Upro { cpro: u64 }

struct Mundo {
    def: Defeito,
    caixas: BTreeMap<String, Bx>,
    segs: BTreeMap<String, Seg>, // segmentos vivos de Upro (para a ocupação)
    ramos: BTreeMap<u64, Ramo>,
    upros: BTreeMap<u64, Upro>,
    cpros: BTreeMap<u64, BTreeSet<u64>>,
    filo_ramo: BTreeMap<u64, u64>,
    uints: BTreeSet<u64>,
    ustrs: BTreeSet<u64>,
    lidas: Vec<String>,
    escritas: Vec<(String, Option<Bx>)>,
}

fn kseg(b: u64, i: u32) -> String { format!("G:{b}:{i}") }

impl Mundo {
    fn novo(def: Defeito) -> Self {
        Mundo { def, caixas: BTreeMap::new(), segs: BTreeMap::new(), ramos: BTreeMap::new(), upros: BTreeMap::new(),
            cpros: BTreeMap::new(), filo_ramo: BTreeMap::new(), uints: BTreeSet::new(), ustrs: BTreeSet::new(),
            lidas: vec![], escritas: vec![] }
    }
    fn ler(&mut self, k: &str) -> Option<Bx> { self.lidas.push(k.to_string()); self.caixas.get(k).copied() }
    fn gravar(&mut self, k: String, b: Option<Bx>) {
        match b { Some(x) => { self.caixas.insert(k.clone(), x); } None => { self.caixas.remove(&k); self.segs.remove(&k); } }
        self.escritas.push((k, b));
    }
    /// Recalcula a caixa do ramo a partir das partes diretas e sobe pelos ancestrais até a Cpro.
    fn subir(&mut self, mut b: u64) {
        loop {
            let (segs, filos, filhos, pai, upro) = {
                let r = &self.ramos[&b];
                (r.segs.clone(), r.filos.iter().copied().collect::<Vec<_>>(), r.filhos.clone(), r.pai, r.upro)
            };
            let mut acc = None;
            for i in segs { if let Some(x) = self.ler(&kseg(b, i)) { uniao(&mut acc, &x); } }
            for f in filos { if let Some(x) = self.ler(&format!("F:{f}")) { uniao(&mut acc, &x); } }
            for c in filhos { if let Some(x) = self.ler(&format!("B:{c}")) { uniao(&mut acc, &x); } }
            self.gravar(format!("B:{b}"), acc);
            match pai {
                Some(p) => b = p,
                None => {
                    let x = self.ler(&format!("B:{b}"));
                    self.gravar(format!("P:{upro}"), x);
                    let c = self.upros[&upro].cpro;
                    self.refazer_cpro(c);
                    return;
                }
            }
        }
    }
    fn refazer_cpro(&mut self, c: u64) {
        let membros: Vec<u64> = self.cpros.get(&c).map(|s| s.iter().copied().collect()).unwrap_or_default();
        let mut acc = None;
        for u in membros { if let Some(x) = self.ler(&format!("P:{u}")) { uniao(&mut acc, &x); } }
        if acc.is_none() { self.cpros.remove(&c); }
        self.gravar(format!("C:{c}"), acc);
    }
    fn remover_subarvore(&mut self, b: u64) {
        let r = self.ramos.remove(&b).unwrap();
        for i in r.segs { self.gravar(kseg(b, i), None); }
        for f in r.filos { self.filo_ramo.remove(&f); self.gravar(format!("F:{f}"), None); }
        for c in r.filhos { self.remover_subarvore(c); }
        self.gravar(format!("B:{b}"), None);
    }
    /// Envelope de um segmento novo: o trecho inteiro, desde o início do avanço.
    fn novo_seg(&self, a: Pt, z: Pt, s2: u64, t0: u64, k: u64) -> Result<(Seg, Bx), String> {
        let sg = Seg::novo(a, z, s2, t0, k).ok_or("estouro")?;
        let bx = caixa(a, z, raio_caixa(s2, self.def)).ok_or("estouro")?;
        sg.ocupacao(t0, Defeito::Nenhum).ok_or("estouro")?; // a ocupação precisa ser representável
        Ok((sg, bx))
    }

    /// Aplica um evento no tick t. Erro = recusa explícita, sem mutação.
    fn aplicar(&mut self, t: u64, c: &[&str]) -> Result<(), String> {
        let n = |i: usize| -> u64 { c[i].parse().unwrap() };
        let p = |i: usize| -> Pt { [c[i].parse().unwrap(), c[i + 1].parse().unwrap(), c[i + 2].parse().unwrap()] };
        match c[0] {
            "UINT" | "USTR" => {
                let (id, x) = (n(1), p(2));
                let r = if c[0] == "UINT" { R_UINT } else { R_TERR };
                let bx = caixa(x, x, r).ok_or("estouro")?;
                let k = if c[0] == "UINT" { self.uints.insert(id); format!("U:{id}") } else { self.ustrs.insert(id); format!("S:{id}") };
                self.gravar(k, Some(bx));
            }
            "SOME" => {
                let id = n(1);
                if !self.uints.remove(&id) { return Err("uint inexistente".into()); }
                if self.def != Defeito::Fantasma { self.gravar(format!("U:{id}"), None); }
            }
            "UPRO" => {
                let (id, cp, b, a, z, k) = (n(1), n(2), n(3), p(4), p(7), n(10));
                let r2 = R0_UPRO * R0_UPRO;
                let (sg, bx) = self.novo_seg(a, z, r2, t, k)?;
                self.upros.insert(id, Upro { cpro: cp });
                self.cpros.entry(cp).or_default().insert(id);
                self.ramos.insert(b, Ramo { upro: id, pai: None, filhos: vec![], segs: vec![0], ponta: z, r2, filos: BTreeSet::new() });
                self.segs.insert(kseg(b, 0), sg);
                self.gravar(kseg(b, 0), Some(bx));
                self.subir(b);
            }
            "CRESCE" => {
                let (b, z, k) = (n(1), p(2), n(5));
                let (a, r2, i) = { let r = &self.ramos[&b]; (r.ponta, r.r2, r.segs.len() as u32) };
                let (sg, bx) = self.novo_seg(a, z, r2, t, k)?;
                let r = self.ramos.get_mut(&b).unwrap();
                r.segs.push(i); r.ponta = z;
                if self.def != Defeito::Ponta { self.segs.insert(kseg(b, i), sg); self.gravar(kseg(b, i), Some(bx)); }
                self.subir(b);
            }
            "DIVIDE" => {
                let (b, c1, z1, c2, z2, k) = (n(1), n(2), p(3), n(6), p(7), n(10));
                let (a, r2p, up) = { let r = &self.ramos[&b]; (r.ponta, r.r2, r.upro) };
                let rmin2 = RMIN_UPRO * RMIN_UPRO;
                // S-70: cada filho recebe metade da área do pai, sem descer abaixo do mínimo.
                let r2 = if r2p / 2 <= rmin2 { rmin2 } else { if r2p % 2 != 0 { return Err("raio2 impar".into()); } r2p / 2 };
                let n1 = self.novo_seg(a, z1, r2, t, k)?;
                let n2 = self.novo_seg(a, z2, r2, t, k)?;
                for (cid, z, (sg, bx)) in [(c1, z1, n1), (c2, z2, n2)] {
                    self.ramos.insert(cid, Ramo { upro: up, pai: Some(b), filhos: vec![], segs: vec![0], ponta: z, r2, filos: BTreeSet::new() });
                    self.ramos.get_mut(&b).unwrap().filhos.push(cid);
                    self.segs.insert(kseg(cid, 0), sg);
                    self.gravar(kseg(cid, 0), Some(bx));
                    let mut acc = None;
                    let x = self.ler(&kseg(cid, 0)).unwrap(); uniao(&mut acc, &x);
                    self.gravar(format!("B:{cid}"), acc);
                }
                self.subir(b);
            }
            "PODA" => {
                let b = n(1);
                let (pai, up) = { let r = &self.ramos[&b]; (r.pai, r.upro) };
                self.remover_subarvore(b);
                match pai {
                    Some(pp) => { self.ramos.get_mut(&pp).unwrap().filhos.retain(|&x| x != b); self.subir(pp); }
                    None => {
                        let cp = self.upros.remove(&up).unwrap().cpro;
                        self.cpros.get_mut(&cp).unwrap().remove(&up);
                        self.gravar(format!("P:{up}"), None);
                        self.refazer_cpro(cp);
                    }
                }
            }
            "FILO" => {
                let (f, b, z) = (n(1), n(2), p(3));
                let a = self.ramos[&b].ponta;
                let bx = caixa(a, z, raio_caixa(R_FILO * R_FILO, self.def)).ok_or("estouro")?;
                self.ramos.get_mut(&b).unwrap().filos.insert(f);
                self.filo_ramo.insert(f, b);
                self.gravar(format!("F:{f}"), Some(bx));
                self.subir(b);
            }
            "FRECOLHE" => {
                let f = n(1);
                let b = self.filo_ramo.remove(&f).ok_or("filopodio inexistente")?;
                self.ramos.get_mut(&b).unwrap().filos.remove(&f);
                self.gravar(format!("F:{f}"), None);
                self.subir(b);
            }
            "FTODOS" => {
                let b = n(1);
                let fs: Vec<u64> = self.ramos[&b].filos.iter().copied().collect();
                for f in fs { self.filo_ramo.remove(&f); self.gravar(format!("F:{f}"), None); }
                self.ramos.get_mut(&b).unwrap().filos.clear();
                self.subir(b);
            }
            x => panic!("evento desconhecido {x}"),
        }
        Ok(())
    }
    /// Caixa de ocupação de uma folha no tick t (consulta; não muda o estado).
    fn ocupacao(&self, key: &str, t: u64) -> Option<Option<Bx>> {
        if let Some(sg) = self.segs.get(key) { return Some(sg.ocupacao(t, self.def)); }
        self.caixas.get(key).map(|b| Some(*b)) // esferas e filopódios: ocupação = corpo inteiro desde o evento
    }
}

/// Lê o arquivo de casos: linhas "CASO,nome" seguidas de "t,TIPO,args...".
fn ler(path: &str) -> Vec<(String, Vec<String>)> {
    let mut v: Vec<(String, Vec<String>)> = vec![];
    for l in fs::read_to_string(path).unwrap().lines() {
        if l.is_empty() { continue; }
        if let Some(nm) = l.strip_prefix("CASO,") { v.push((nm.to_string(), vec![])); } else { v.last_mut().unwrap().1.push(l.to_string()); }
    }
    v
}
fn fmt(o: &mut String, b: &Bx) { write!(o, "{},{},{},{},{},{}", b[0], b[1], b[2], b[3], b[4], b[5]).unwrap(); }

fn run(path: &str, def: Defeito) {
    let mut o = String::new();
    for (nome, evs) in ler(path) {
        writeln!(o, "CASO,{nome}").unwrap();
        let mut m = Mundo::novo(def);
        for (i, l) in evs.iter().enumerate() {
            let c: Vec<&str> = l.split(',').collect();
            let t: u64 = c[0].parse().unwrap();
            if c[1] == "OCUP" {
                write!(o, "O,{i},{t},{},", c[2]).unwrap();
                match m.ocupacao(c[2], t) {
                    None => writeln!(o, "-").unwrap(),
                    Some(None) => writeln!(o, "estouro").unwrap(),
                    Some(Some(b)) => { fmt(&mut o, &b); writeln!(o).unwrap(); }
                }
                continue;
            }
            m.lidas.clear(); m.escritas.clear();
            // Recusa atômica: as caixas novas são calculadas antes de qualquer mutação.
            match m.aplicar(t, &c[1..]) {
                Ok(()) => {
                    writeln!(o, "E,{i},{t},{},{},{}", c[1], m.lidas.len(), m.escritas.len()).unwrap();
                    for k in &m.lidas { writeln!(o, "R,{k}").unwrap(); }
                    for (k, b) in &m.escritas {
                        match b { Some(x) => { write!(o, "W,{k},").unwrap(); fmt(&mut o, x); writeln!(o).unwrap(); }
                                  None => writeln!(o, "D,{k}").unwrap() }
                    }
                }
                Err(e) => writeln!(o, "X,{i},{t},{},{e}", c[1]).unwrap(),
            }
        }
    }
    print!("{o}");
}

fn bench(path: &str, ordem: &str) {
    // Mede o custo de cada evento (tempo de máquina). Repete a história inteira; ordem forward/reverse alterna as repetições.
    let casos = ler(path);
    let mut amostras: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let reps = 7;
    for rep in 0..reps {
        let idx: Vec<usize> = if (ordem == "reverse") ^ (rep % 2 == 1) { (0..casos.len()).rev().collect() } else { (0..casos.len()).collect() };
        for ci in idx {
            let (_, evs) = &casos[ci];
            let mut m = Mundo::novo(Defeito::Nenhum);
            for l in evs {
                let c: Vec<&str> = l.split(',').collect();
                let t: u64 = c[0].parse().unwrap();
                m.lidas.clear(); m.escritas.clear();
                let t0 = Instant::now();
                if c[1] == "OCUP" { std::hint::black_box(m.ocupacao(c[2], t)); } else { std::hint::black_box(m.aplicar(t, &c[1..]).is_ok()); }
                let dt = t0.elapsed().as_nanos() as u64;
                if rep > 0 { amostras.entry(c[1].to_string()).or_default().push(dt); } // a primeira repetição aquece
            }
        }
    }
    println!("tipo,n,p10_ns,mediana_ns,p90_ns");
    for (k, mut v) in amostras {
        v.sort_unstable();
        let q = |f: usize| v[(v.len() - 1) * f / 100];
        println!("{k},{},{},{},{}", v.len(), q(10), q(50), q(90));
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "run" => {
            let def = match a.get(3).map(|s| s.as_str()) {
                None => Defeito::Nenhum, Some("defeito=ponta") => Defeito::Ponta, Some("defeito=raio") => Defeito::Raio,
                Some("defeito=fantasma") => Defeito::Fantasma, Some("defeito=ocupacao") => Defeito::Ocupacao, Some(x) => panic!("{x}"),
            };
            run(&a[2], def)
        }
        "bench" => bench(&a[2], &a[3]),
        x => panic!("modo {x}"),
    }
}
