//! Módulo 1 · Quanta: tempo e espaço inteiros (S-01, S-02, S-73), geometria exata em inteiros,
//! direções inteiras, giros com tabela inteira e sorteio com semente registrada.
pub type Tick = i64;
pub type Q = i64; // um quantum de espaço = 100 pm
pub type P3 = [Q; 3];

/// Norma das direções inteiras. Um passo ao longo de uma direção mede um quantum.
pub const N: i64 = 1 << 20;

pub fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn add(a: P3, b: P3) -> P3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn dot(a: P3, b: P3) -> i128 { a[0] as i128 * b[0] as i128 + a[1] as i128 * b[1] as i128 + a[2] as i128 * b[2] as i128 }
pub fn cross(a: P3, b: P3) -> [i128; 3] {
    let (a0, a1, a2, b0, b1, b2) = (a[0] as i128, a[1] as i128, a[2] as i128, b[0] as i128, b[1] as i128, b[2] as i128);
    [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0]
}
pub fn d2(a: P3, b: P3) -> i128 { let v = sub(a, b); dot(v, v) }

pub fn isqrt(n: u128) -> u128 {
    if n == 0 { return 0; }
    let mut x = (n as f64).sqrt() as u128; // ponto de partida; o resultado é corrigido em inteiros
    while x * x > n { x -= 1; }
    while (x + 1) * (x + 1) <= n { x += 1; }
    x
}
pub fn isqrt_cima(n: u128) -> u128 { let r = isqrt(n); if r * r == n { r } else { r + 1 } }

/// Contato exato entre um ponto (esfera de raio rp) e um segmento a–b (cápsula de raio rs):
/// distância ≤ rp + rs. Encostar (igual) conta como contato.
pub fn contato_ponto_segmento(p: P3, a: P3, b: P3, r: i64) -> bool {
    let r2 = (r as i128) * (r as i128);
    let ab = sub(b, a);
    let ap = sub(p, a);
    let l2 = dot(ab, ab);
    if l2 == 0 { return dot(ap, ap) <= r2; }
    let t = dot(ap, ab);
    if t <= 0 { return dot(ap, ap) <= r2; }
    if t >= l2 { return d2(p, b) <= r2; }
    // distância² = |ap × ab|² / l2  →  |ap × ab|² ≤ r² · l2
    let c = cross(ap, ab);
    let c2 = c[0] * c[0] + c[1] * c[1] + c[2] * c[2];
    c2 <= r2 * l2
}

/// Distância (arredondada para baixo) entre ponto e segmento, para a folga conservadora.
pub fn dist_ponto_segmento_baixo(p: P3, a: P3, b: P3) -> i64 {
    let ab = sub(b, a);
    let ap = sub(p, a);
    let l2 = dot(ab, ab);
    if l2 == 0 { return isqrt(dot(ap, ap) as u128) as i64; }
    let t = dot(ap, ab);
    if t <= 0 { return isqrt(dot(ap, ap) as u128) as i64; }
    if t >= l2 { return isqrt(d2(p, b) as u128) as i64; }
    let c = cross(ap, ab);
    let c2 = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]) as u128;
    // floor(sqrt(c2 / l2)) ≥ floor(sqrt(c2) / sqrt(l2)) – usamos o menor dos dois para ficar do lado seguro
    let num = isqrt(c2);
    let den = isqrt_cima(l2 as u128);
    (num / den.max(1)) as i64
}

/// Direção inteira de norma ≈ N apontando de a para b.
pub fn direcao(v: P3) -> P3 {
    let n = isqrt(dot(v, v) as u128) as i128;
    if n == 0 { return [0, N, 0]; }
    [(v[0] as i128 * N as i128 / n) as i64, (v[1] as i128 * N as i128 / n) as i64, (v[2] as i128 * N as i128 / n) as i64]
}
pub fn direcao_i128(v: [i128; 3]) -> Option<P3> {
    let n2 = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]) as u128;
    let n = isqrt(n2) as i128;
    if n == 0 { return None; }
    Some([(v[0] * N as i128 / n) as i64, (v[1] * N as i128 / n) as i64, (v[2] * N as i128 / n) as i64])
}

/// Ponto do trecho reto: origem + k passos ao longo da direção d (norma N), divisão para baixo.
/// Ponto k quanta adiante na direção d (norma N), arredondado ao quantum mais próximo em cada eixo
/// (meio quantum vai para cima). Antes arredondava para baixo e o passo de um quantum só andava para o lado negativo.
pub fn ponto_na_linha(o: P3, d: P3, k: i64) -> P3 {
    let f = |a: i64, b: i64| -> i64 { (a as i128 + ((b as i128 * k as i128 + (N as i128) / 2).div_euclid(N as i128))) as i64 };
    [f(o[0], d[0]), f(o[1], d[1]), f(o[2], d[2])]
}

/// Tabela inteira de cosseno e seno em graus inteiros (0..=180), escala N, por série de Taylor em inteiros.
pub struct Trig { pub cos: Vec<i64>, pub sin: Vec<i64> }
impl Trig {
    pub fn nova() -> Trig {
        // π em escala 10^18, inteiro
        const ESC: i128 = 1_000_000_000_000_000_000;
        const PI: i128 = 3_141_592_653_589_793_238;
        let mut cos = vec![0; 181];
        let mut sin = vec![0; 181];
        for g in 0..=180i128 {
            let x = PI * g / 180; // radianos em escala ESC
            // série de Taylor com termos inteiros
            let (mut c, mut s) = (0i128, 0i128);
            let mut termo = ESC; // x^0/0!
            for n in 0..40i128 {
                if n % 4 == 0 { c += termo } else if n % 4 == 1 { s += termo } else if n % 4 == 2 { c -= termo } else { s -= termo }
                termo = termo * x / ESC / (n + 1);
                if termo == 0 { break; }
            }
            cos[g as usize] = (c * N as i128 / ESC) as i64;
            sin[g as usize] = (s * N as i128 / ESC) as i64;
        }
        Trig { cos, sin }
    }
    /// Gira v (norma N) em torno do eixo unitário a (norma N) por g graus (Rodrigues, inteiro).
    pub fn girar(&self, v: P3, a: P3, g: usize) -> P3 {
        let (c, s) = (self.cos[g] as i128, self.sin[g] as i128);
        let n = N as i128;
        let axv = cross(a, v); // escala N²
        let adv = dot(a, v); // escala N²
        let mut r = [0i128; 3];
        for i in 0..3 {
            let t1 = v[i] as i128 * c / n;
            let t2 = axv[i] / n * s / n;
            let t3 = a[i] as i128 * (adv / n) / n * (n - c) / n;
            r[i] = t1 + t2 + t3;
        }
        direcao_i128(r).unwrap_or(v)
    }
}

/// Sorteio inteiro com semente registrada (SplitMix64).
pub struct Sorteio { s: u64, pub usados: u64 }
impl Sorteio {
    pub fn novo(semente: u64) -> Sorteio { Sorteio { s: semente, usados: 0 } }
    pub fn u64(&mut self) -> u64 {
        self.usados += 1;
        self.s = self.s.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    /// Inteiro uniforme em [a, b], por rejeição (sem viés).
    pub fn entre(&mut self, a: i64, b: i64) -> i64 {
        let n = (b - a + 1) as u64;
        let lim = u64::MAX - u64::MAX % n;
        loop { let x = self.u64(); if x < lim { return a + (x % n) as i64; } }
    }
    /// Direção com a mesma chance para qualquer direção (S-40): ponto uniforme na bola, por rejeição.
    pub fn direcao(&mut self) -> P3 {
        loop {
            let v = [self.entre(-N, N), self.entre(-N, N), self.entre(-N, N)];
            let n2 = dot(v, v);
            if n2 > 0 && n2 <= (N as i128) * (N as i128) { return direcao(v); }
        }
    }
}

/// 2^(−num/den) em escala 10^6, inteiro, arredondado para baixo (meia-vida, S-34).
pub fn fator_meia_vida(num: i128, den: i128) -> i64 {
    if den <= 0 { return 1_000_000; }
    let inteiras = num / den;
    if inteiras >= 64 { return 0; }
    let resto = num % den; // fração resto/den de uma meia-vida
    // 2^(−f) = e^(−f ln2), série inteira em escala 10^18
    const ESC: i128 = 1_000_000_000_000_000_000;
    const LN2: i128 = 693_147_180_559_945_309;
    let x = LN2 * resto / den; // em ESC
    let mut soma = 0i128;
    let mut termo = ESC;
    for n in 0..60i128 {
        if n % 2 == 0 { soma += termo } else { soma -= termo }
        termo = termo * x / ESC / (n + 1);
        if termo == 0 { break; }
    }
    ((soma >> inteiras) / 1_000_000_000_000) as i64
}

/// e^(−num/den) em escala ESC (10^18), inteiro, para a exponencial do aceite (S-43, S-48).
pub fn exp_neg(num: i128, den: i128) -> i128 {
    const ESC: i128 = 1_000_000_000_000_000_000;
    // e^(−x) = (e^(−x/2^k))^(2^k); divide x até ficar < 1
    let mut k = 0u32;
    let mut d = den;
    while num > d { d *= 2; k += 1; }
    let x = ESC * num / d;
    let mut soma = 0i128;
    let mut termo = ESC;
    for n in 0..60i128 {
        if n % 2 == 0 { soma += termo } else { soma -= termo }
        termo = termo * x / ESC / (n + 1);
        if termo == 0 { break; }
    }
    for _ in 0..k { soma = soma * soma / ESC; }
    soma
}
