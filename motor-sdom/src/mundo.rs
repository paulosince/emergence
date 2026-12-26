//! Módulos 3 (espaço do núcleo coclear) e 4 (Ustr e rede): geometria fixa e índice espacial.
//! O índice só acelera a busca de vizinhos; ele não muda nenhum resultado.
use crate::quanta::*;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Função de espalhamento simples (como a FxHash do compilador Rust) para o índice espacial. Só velocidade:
/// a ordem dos objetos em cada célula é a de inscrição, e nada percorre o mapa em ordem de chave.
#[derive(Default)]
pub struct Fx(u64);
impl Hasher for Fx {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, b: &[u8]) { for &x in b { self.0 = (self.0.rotate_left(5) ^ x as u64).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95); } }
    fn write_i32(&mut self, x: i32) { self.0 = (self.0.rotate_left(5) ^ x as u32 as u64).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95); }
    fn write_u32(&mut self, x: u32) { self.write_i32(x as i32); }
}
pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

pub const CEL: i64 = 20_000; // 2 µm: tamanho da célula do índice espacial (engenharia, sem efeito no resultado)
pub const CEL_USTR: i64 = 500_000; // 50 µm: índice dos centros de Ustr
/// Margem do índice: cada corpo é inscrito em todas as células a menos de INFL da sua superfície.
/// Assim a busca olha só a célula do ponto, e nada fora dela está a menos de INFL (exato, sem efeito no resultado).
pub const INFL: i64 = 10_000; // 1 µm

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obj { Ustr(u32), Tubo(u32), Uint(u32), Seg(u32, u32) }

pub type Cel = (i32, i32, i32);
pub fn cel_de(p: P3, t: i64) -> Cel { (p[0].div_euclid(t) as i32, p[1].div_euclid(t) as i32, p[2].div_euclid(t) as i32) }

pub struct Indice { pub m: FxMap<Cel, Vec<Obj>>, pub versao: u64, pub remocoes: u64 }
impl Indice {
    pub fn novo() -> Indice { Indice { m: FxMap::default(), versao: 0, remocoes: 0 } }
    pub fn por(&mut self, c: Cel, o: Obj) {
        let v = self.m.entry(c).or_default();
        if !v.contains(&o) { v.push(o); self.versao += 1; }
    }
    pub fn tirar(&mut self, c: Cel, o: Obj) { if let Some(v) = self.m.get_mut(&c) { v.retain(|x| *x != o); } self.versao += 1; self.remocoes += 1; }
    /// Insere uma esfera em todas as células que sua caixa toca.
    pub fn por_esfera(&mut self, c: P3, r: i64, o: Obj) {
        let r = r + INFL;
        let a = cel_de(sub(c, [r, r, r]), CEL);
        let b = cel_de(add(c, [r, r, r]), CEL);
        for x in a.0..=b.0 { for y in a.1..=b.1 { for z in a.2..=b.2 { self.m.entry((x, y, z)).or_default().push(o); } } }
        self.versao += 1;
    }
    pub fn tirar_esfera(&mut self, c: P3, r: i64, o: Obj) {
        let r = r + INFL;
        let a = cel_de(sub(c, [r, r, r]), CEL);
        let b = cel_de(add(c, [r, r, r]), CEL);
        for x in a.0..=b.0 { for y in a.1..=b.1 { for z in a.2..=b.2 { self.tirar((x, y, z), o); } } }
    }
    /// Insere um segmento nas células percorridas (passos de meia célula) e vizinhas.
    /// Inscreve o segmento; `ja` guarda as células onde este mesmo objeto já está (sem repetir).
    pub fn por_segmento(&mut self, a: P3, b: P3, r: i64, o: Obj, ja: &mut Vec<Cel>) {
        let v = sub(b, a);
        let l = isqrt(dot(v, v) as u128) as i64;
        let n = (l / (CEL / 8)).max(1);
        let r = r + INFL + CEL / 16 + 1; // pontos do eixo entre amostras ficam a menos de CEL/16 de uma amostra
        for i in 0..=n {
            let p = [a[0] + v[0] * i / n, a[1] + v[1] * i / n, a[2] + v[2] * i / n];
            let c0 = cel_de(sub(p, [r, r, r]), CEL);
            let c1 = cel_de(add(p, [r, r, r]), CEL);
            for x in c0.0..=c1.0 { for y in c0.1..=c1.1 { for z in c0.2..=c1.2 {
                if !ja.contains(&(x, y, z)) { ja.push((x, y, z)); self.m.entry((x, y, z)).or_default().push(o); }
            } } }
        }
        self.versao += 1;
    }
    /// Tudo o que está a menos de INFL do ponto (e talvez um pouco mais), na ordem de inscrição (determinística).
    pub fn vizinhos(&self, p: P3, out: &mut Vec<Obj>) {
        out.clear();
        if let Some(v) = self.m.get(&cel_de(p, CEL)) { out.extend_from_slice(v); }
    }
}

pub struct Nucleo { pub a: i64, pub b: i64 } // elipsoide: semieixo longo a em x; b = c em y e z
impl Nucleo {
    /// Dentro (ou na borda), exato: x²·b² + (y²+z²)·a² ≤ a²·b²
    pub fn dentro(&self, p: P3) -> bool {
        let (a2, b2) = ((self.a as i128).pow(2), (self.b as i128).pow(2));
        (p[0] as i128).pow(2) * b2 + ((p[1] as i128).pow(2) + (p[2] as i128).pow(2)) * a2 <= a2 * b2
    }
}

pub struct Ustr { pub c: P3, pub reg: Vec<u32> }

pub struct Rede {
    pub ustr: Vec<Ustr>,
    pub tubos: Vec<(u32, u32)>,
    pub idx_c: HashMap<Cel, Vec<u32>>, // centros por célula de 50 µm
    pub r_corpo: i64,
    pub r_terr: i64,
    pub r_tubo: i64,
}
impl Rede {
    /// Rede inicial: cúbica de corpo centrado (D-08), dentro do núcleo e acima da placa de entrada.
    pub fn nova(nuc: &Nucleo, lado: i64, r_corpo: i64, r_terr: i64, r_tubo: i64, y_placa: i64) -> Rede {
        // D-26: as camadas da rede ficam a um quarto de célula da placa de entrada, acima e abaixo; nenhuma Ustr é retirada
        let off = y_placa + lado / 4;
        let mut ustr = Vec::new();
        let n = nuc.a / lado + 2;
        let m = nuc.b / lado + 3;
        for i in -n..=n { for j in -m..=m { for k in -m..=m {
            for meio in [0i64, 1] {
                let p = [i * lado + meio * lado / 2, j * lado + meio * lado / 2 + off, k * lado + meio * lado / 2];
                if nuc.dentro(p) { ustr.push(Ustr { c: p, reg: vec![] }); }
            }
        } } }
        let mut idx_c: HashMap<Cel, Vec<u32>> = HashMap::new();
        for (i, u) in ustr.iter().enumerate() { idx_c.entry(cel_de(u.c, CEL_USTR)).or_default().push(i as u32); }
        // Registros: sobreposição estrita dos territórios (S-61, S-64, S-65)
        let lim = (2 * r_terr) as i128;
        let mut tubos = Vec::new();
        for i in 0..ustr.len() {
            let c = cel_de(ustr[i].c, CEL_USTR);
            let mut viz: Vec<u32> = Vec::new();
            for x in c.0 - 1..=c.0 + 1 { for y in c.1 - 1..=c.1 + 1 { for z in c.2 - 1..=c.2 + 1 {
                if let Some(v) = idx_c.get(&(x, y, z)) { viz.extend(v.iter().copied()); }
            } } }
            viz.sort();
            for j in viz {
                if (j as usize) <= i { continue; }
                if d2(ustr[i].c, ustr[j as usize].c) < lim * lim { tubos.push((i as u32, j)); }
            }
        }
        for (t, &(a, b)) in tubos.iter().enumerate() {
            let _ = t;
            ustr[a as usize].reg.push(b);
            ustr[b as usize].reg.push(a);
        }
        Rede { ustr, tubos, idx_c, r_corpo, r_terr, r_tubo }
    }
    /// Ustrs cujo território contém p (borda incluída, D-15), em ordem de número.
    pub fn territorios(&self, p: P3) -> Vec<u32> {
        let c = cel_de(p, CEL_USTR);
        let r2 = (self.r_terr as i128).pow(2);
        let mut out = Vec::new();
        for x in c.0 - 1..=c.0 + 1 { for y in c.1 - 1..=c.1 + 1 { for z in c.2 - 1..=c.2 + 1 {
            if let Some(v) = self.idx_c.get(&(x, y, z)) { for &u in v { if d2(self.ustr[u as usize].c, p) <= r2 { out.push(u); } } }
        } } }
        out.sort();
        out
    }
    /// Sinal na rede (S-36, S-37, S-11): menor tempo de cada Ustr até a origem, com predecessora.
    pub fn espalhar(&self, origem: u32, ticks_por_unidade: i64) -> (Vec<i64>, Vec<u32>, Vec<i64>) {
        let n = self.ustr.len();
        let mut t = vec![i64::MAX; n];
        let mut dist = vec![i64::MAX; n];
        let mut pred = vec![u32::MAX; n];
        let mut fila = std::collections::BinaryHeap::new();
        t[origem as usize] = 0; dist[origem as usize] = 0;
        fila.push(std::cmp::Reverse((0i64, origem)));
        while let Some(std::cmp::Reverse((ti, u))) = fila.pop() {
            if ti > t[u as usize] { continue; }
            for &v in &self.ustr[u as usize].reg {
                let l = isqrt_cima(d2(self.ustr[u as usize].c, self.ustr[v as usize].c) as u128) as i64;
                let nt = ti + l * ticks_por_unidade;
                if nt < t[v as usize] || (nt == t[v as usize] && u < pred[v as usize]) {
                    t[v as usize] = nt; pred[v as usize] = u; dist[v as usize] = dist[u as usize] + l;
                    fila.push(std::cmp::Reverse((nt, v)));
                }
            }
        }
        (t, pred, dist)
    }
}
