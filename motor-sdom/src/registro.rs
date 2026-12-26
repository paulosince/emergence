//! Módulo 14 · Registro: só grava; não decide nada. Uma pasta por orelha, arquivos CSV.
use crate::quanta::*;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};

pub struct Registro {
    dir: String,
    arq: BTreeMap<&'static str, BufWriter<File>>,
    pub contagem: BTreeMap<&'static str, u64>,
    contato_pend: BTreeMap<u32, u32>,
}

impl Registro {
    pub fn novo(dir: &str) -> Registro {
        std::fs::create_dir_all(dir).unwrap();
        Registro { dir: dir.to_string(), arq: BTreeMap::new(), contagem: BTreeMap::new(), contato_pend: BTreeMap::new() }
    }
    fn linha(&mut self, nome: &'static str, cab: &str, l: String) {
        *self.contagem.entry(nome).or_insert(0) += 1;
        let dir = self.dir.clone();
        let w = self.arq.entry(nome).or_insert_with(|| {
            let mut w = BufWriter::with_capacity(1 << 20, File::create(format!("{}/{}.csv", dir, nome)).unwrap());
            writeln!(w, "{}", cab).unwrap();
            w
        });
        writeln!(w, "{}", l).unwrap();
    }
    pub fn ramo_nasce(&mut self, t: Tick, b: u32, o: u32, pai: Option<u32>, p: P3, r: i64) {
        self.linha("ramos", "t_ns,ramo,origem,pai,x,y,z,raio_q", format!("{},{},{},{},{},{},{},{}", t, b, o, pai.map_or(-1, |x| x as i64), p[0], p[1], p[2], r));
    }
    pub fn trajeto(&mut self, b: u32, t: Tick, p: P3) {
        self.linha("trajetoria", "ramo,t_ns,x,y,z", format!("{},{},{},{},{}", b, t, p[0], p[1], p[2]));
    }
    pub fn captacao(&mut self, t: Tick, b: u32, u: u32) {
        self.linha("captacao", "t_ns,ramo,ustr", format!("{},{},{}", t, b, u));
    }
    pub fn evento(&mut self, t: Tick, tipo: &'static str, a: u32, b: u32, p: P3, extra: &str) {
        self.linha("eventos", "t_ns,tipo,a,b,x,y,z,extra", format!("{},{},{},{},{},{},{},{}", t, tipo, a, b as i64, p[0], p[1], p[2], extra));
        *self.contagem.entry(tipo).or_insert(0) += 1;
    }
    pub fn uint_nasce(&mut self, t: Tick, u: u32, ustr: u32, c: P3, marca: Tick, grupo: usize, comp: usize) {
        self.linha("uints", "t_ns,uint,ustr_criadora,x,y,z,marca_ns,origens_no_grupo,ustrs_na_regiao", format!("{},{},{},{},{},{},{},{},{}", t, u, ustr, c[0], c[1], c[2], marca, grupo, comp));
    }
    pub fn resposta(&mut self, t: Tick, b: u32, u: u32, s: u32, dist: i64, tpu: i64) {
        self.linha("respostas", "t_ns,ramo,uint,ustr,dist_rede_q,ticks_por_quantum", format!("{},{},{},{},{},{}", t, b, u, s, dist, tpu));
    }
    pub fn contato(&mut self, t: Tick, b: u32, u: u32, p: P3, com: &str) {
        self.linha("contatos", "t_ns,ramo,uint,x,y,z,com", format!("{},{},{},{},{},{},{}", t, b, if u == u32::MAX { -1 } else { u as i64 }, p[0], p[1], p[2], com));
    }
    pub fn pendente_contato(&mut self, b: u32, u: u32) { self.contato_pend.insert(b, u); }
    pub fn tirar_pendente_contato(&mut self, b: u32) -> u32 { self.contato_pend.remove(&b).unwrap() }
    pub fn disputa(&mut self, t: Tick, a: u32, b: u32, v: u32, criterio: &str) {
        self.linha("disputas", "t_ns,ramo_a,ramo_b,vencedor,criterio", format!("{},{},{},{},{}", t, a, b, v, criterio));
    }
    pub fn desvio(&mut self, t: Tick, b: u32, p: P3, graus: i64, tentativas: u32, livre: bool) {
        self.linha("desvios", "t_ns,ramo,x,y,z,angulo_graus,tentativas,livrou", format!("{},{},{},{},{},{},{},{}", t, b, p[0], p[1], p[2], graus, tentativas, livre as u8));
    }
    pub fn filopodio(&mut self, t: Tick, b: u32, p: P3, f: P3, vida: i64, toque: Option<u32>) {
        self.linha("filopodios", "t_ns,ramo,x0,y0,z0,x1,y1,z1,vida_ns,tocou_uint", format!("{},{},{},{},{},{},{},{},{},{}", t, b, p[0], p[1], p[2], f[0], f[1], f[2], vida, toque.map_or(-1, |x| x as i64)));
    }
    pub fn aceite(&mut self, t: Tick, b: u32, u: u32, dif: i64, s: i64, comp: i64, atraso: i64, l: u32) {
        self.linha("aceites", "t_ns,ramo,uint,dif_marcas_ns,estab_inicial,comprimento_q,atraso_ns,ligacao", format!("{},{},{},{},{},{},{},{}", t, b, u, dif, s, comp, atraso, l));
    }
    pub fn recusa(&mut self, t: Tick, b: u32, u: u32, dif: i64) {
        self.linha("recusas", "t_ns,ramo,uint,dif_marcas_ns", format!("{},{},{},{}", t, b, u, dif));
    }
    pub fn disparo(&mut self, t: Tick, u: u32, origens: usize, soma: i64) {
        self.linha("disparos", "t_ns,uint,origens,soma", format!("{},{},{},{}", t, u, origens, soma));
    }
    pub fn reforco(&mut self, t: Tick, l: u32, e: i64, c: i64) {
        self.linha("reforcos", "t_ns,ligacao,estab,conf", format!("{},{},{},{}", t, l, e, c));
    }
    pub fn tabela(&mut self, nome: &'static str, cab: &str, l: String) { self.linha(nome, cab, l); }
    pub fn fechar(&mut self) { for w in self.arq.values_mut() { w.flush().unwrap(); } }
}
