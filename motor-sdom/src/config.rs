//! Leitura dos arquivos de configuração. Cada linha: CHAVE = valor  # fonte.
//! O motor recusa rodar se faltar chave, sobrar chave ou uma linha vier sem fonte.
use std::collections::BTreeMap;
use std::fs;

pub struct Modulo {
    pub nome: String,
    valores: BTreeMap<String, String>,
    usadas: std::cell::RefCell<std::collections::BTreeSet<String>>,
}

impl Modulo {
    pub fn ler(dir: &str, nome: &str) -> Modulo {
        let caminho = format!("{}/{}.conf", dir, nome);
        let texto = fs::read_to_string(&caminho).unwrap_or_else(|_| panic!("config ausente: {}", caminho));
        let mut valores = BTreeMap::new();
        for (n, linha) in texto.lines().enumerate() {
            let l = linha.trim();
            if l.is_empty() || l.starts_with('#') { continue; }
            let (corpo, fonte) = match l.split_once('#') {
                Some((c, f)) => (c.trim(), f.trim()),
                None => panic!("{}:{}: linha sem fonte", caminho, n + 1),
            };
            if fonte.is_empty() { panic!("{}:{}: fonte vazia", caminho, n + 1); }
            let (k, v) = corpo.split_once('=').unwrap_or_else(|| panic!("{}:{}: falta '='", caminho, n + 1));
            let k = k.trim().to_string();
            if valores.insert(k.clone(), v.trim().to_string()).is_some() {
                panic!("{}:{}: chave repetida {}", caminho, n + 1, k);
            }
        }
        Modulo { nome: nome.to_string(), valores, usadas: Default::default() }
    }
    fn bruto(&self, k: &str) -> &str {
        self.usadas.borrow_mut().insert(k.to_string());
        self.valores.get(k).unwrap_or_else(|| panic!("{}.conf: falta a chave {}", self.nome, k))
    }
    pub fn int(&self, k: &str) -> i64 {
        self.bruto(k).parse().unwrap_or_else(|_| panic!("{}.conf: {} não é inteiro", self.nome, k))
    }
    pub fn texto(&self, k: &str) -> String { self.bruto(k).to_string() }
    pub fn exige(&self, k: &str, esperado: &str) {
        let v = self.bruto(k);
        if v != esperado { panic!("{}.conf: {} = {} não é implementado (só {})", self.nome, k, v, esperado); }
    }
    /// Decimal em µm convertido para quanta (100 pm) sem ponto flutuante.
    pub fn um_em_quanta(&self, k: &str, unidades_por_um: i64) -> i64 {
        decimal_vezes(self.bruto(k), unidades_por_um).unwrap_or_else(|| panic!("{}.conf: {} não vira inteiro exato", self.nome, k))
    }
    /// Decimal multiplicado por um fator inteiro; recusa se não for exato.
    pub fn decimal(&self, k: &str, fator: i64) -> i64 {
        decimal_vezes(self.bruto(k), fator).unwrap_or_else(|| panic!("{}.conf: {} não vira inteiro exato", self.nome, k))
    }
    pub fn conferir_sobras(&self) {
        let usadas = self.usadas.borrow();
        for k in self.valores.keys() {
            if !usadas.contains(k) { panic!("{}.conf: chave {} sobrando (não lida pelo motor)", self.nome, k); }
        }
    }
}

/// "947.5" × 10000 = 9475000, exato, só com inteiros.
pub fn decimal_vezes(s: &str, fator: i64) -> Option<i64> {
    let (int, frac) = match s.split_once('.') { Some((a, b)) => (a, b), None => (s, "") };
    let mut den: i64 = 1;
    for _ in 0..frac.len() { den = den.checked_mul(10)?; }
    let num: i64 = format!("{}{}", int, frac).parse().ok()?;
    let p = num.checked_mul(fator)?;
    if p % den != 0 { return None; }
    Some(p / den)
}

pub struct Config {
    pub modulos: Vec<Modulo>,
}

impl Config {
    pub fn ler(dir: &str) -> Config {
        let nomes = ["quanta", "entrada", "espaco", "ustr", "upro", "filopodio", "sinais", "criacao",
                     "aceite", "uint", "conducao", "estabilidade", "protocolo", "registro"];
        Config { modulos: nomes.iter().map(|n| Modulo::ler(dir, n)).collect() }
    }
    pub fn m(&self, nome: &str) -> &Modulo { self.modulos.iter().find(|m| m.nome == nome).unwrap() }
    pub fn conferir_sobras(&self) { for m in &self.modulos { m.conferir_sobras(); } }
}
