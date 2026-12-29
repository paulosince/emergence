//! S-81..83: geometria autoritativa da Ustr e registro canônico.
//! Não cria unidade, conecta, emite ou determina ocupação de cone.
//! Somente o backend amostra. A leitura/serialização nunca sorteia novamente.
use crate::Voxel;
use super::parametros::*;
use std::collections::BTreeSet;
use std::fmt::Write;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroGeometriaUstr { Capacidade, Amostragem, RegistroInvalido }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Protuberancia { id:u32, ponta:Voxel, base_diam_pm:i64, ponta_diam_pm:i64 }
impl Protuberancia {
    pub const fn id(&self)->u32{self.id}
    pub const fn ponta(&self)->Voxel{self.ponta}
    pub const fn base_diam_pm(&self)->i64{self.base_diam_pm}
    pub const fn ponta_diam_pm(&self)->i64{self.ponta_diam_pm}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct GeometriaUstr {
    id:u64, centro:Voxel, soma_diam_pm:i64, territorio_diam_pm:i64,
    semente:u64, protuberancias:Vec<Protuberancia>,
}

/// PRNG SplitMix64 instrumental, semente explícita. Wrapping pertence
/// exclusivamente ao algoritmo de sorteio, não à aritmética constitutiva.
struct Sorteio(u64);
impl Sorteio {
    fn proximo(&mut self)->u64{
        self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z=self.0;
        z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);
        z^(z>>31)
    }
    fn abaixo(&mut self,n:u64)->u64{
        let range=1u128<<64;let m=u128::from(n);let limite=range-(range%m);
        loop{let v=u128::from(self.proximo());if v<limite{return (v%m) as u64;}}
    }
}

impl GeometriaUstr {
    /// Sorteia uma vez, em coordenadas inteiras, uniformemente na casca
    /// discreta admissível (não distribuição uniforme do comprimento radial).
    /// A ponta é o centro de um disco perpendicular ao eixo radial.
    /// A especificação retém o disco terminal inteiro dentro do território.
    pub fn sortear(id:u64,centro:Voxel,semente:u64)->Result<Self,ErroGeometriaUstr>{
        let raio=USTR_PONTA_DIST_MAX_PM;
        // Não enviesar direções rejeitando seletivamente a fronteira i64.
        centro.deslocar(-raio,-raio,-raio).ok_or(ErroGeometriaUstr::Capacidade)?;
        centro.deslocar(raio,raio,raio).ok_or(ErroGeometriaUstr::Capacidade)?;
        let mut rng=Sorteio(semente);
        let n=USTR_PROTUBERANCIAS_MIN+rng.abaixo(u64::from(USTR_PROTUBERANCIAS_MAX-USTR_PROTUBERANCIAS_MIN+1)) as u32;
        let largura=u64::try_from(2*raio+1).map_err(|_|ErroGeometriaUstr::Capacidade)?;
        let mut vistas=BTreeSet::new();
        let mut pontas=Vec::with_capacity(n as usize);
        for i in 0..n {
            let mut aceita=None;
            // Limite operacional declarado; erro explícito, nunca substituir a geometria.
            for _ in 0..1_000_000 {
                let dx=rng.abaixo(largura) as i64-raio;
                let dy=rng.abaixo(largura) as i64-raio;
                let dz=rng.abaixo(largura) as i64-raio;
                let ponta=centro.deslocar(dx,dy,dz).ok_or(ErroGeometriaUstr::Capacidade)?;
                if Self::ponta_valida(centro,ponta) && vistas.insert((ponta.x,ponta.y,ponta.z)){
                    aceita=Some(ponta);break;
                }
            }
            let ponta=aceita.ok_or(ErroGeometriaUstr::Amostragem)?;
            pontas.push(Protuberancia{id:i,ponta,base_diam_pm:USTR_PROTUBERANCIA_BASE_DIAM_PM,ponta_diam_pm:USTR_PROTUBERANCIA_PONTA_DIAM_PM});
        }
        Ok(Self{id,centro,soma_diam_pm:USTR_DIAMETRO_PM,territorio_diam_pm:USTR_TERRITORIO_DIAMETRO_PM,semente,protuberancias:pontas})
    }
    fn ponta_valida(c:Voxel,p:Voxel)->bool{
        let dif=[i128::from(p.x)-i128::from(c.x),i128::from(p.y)-i128::from(c.y),i128::from(p.z)-i128::from(c.z)];
        let r=i128::from(USTR_PONTA_DIST_MAX_PM);
        if dif.iter().any(|x|x.abs()>r){return false;}
        // Limites comprovados: três quadrados de até 25 milhões pm,
        // muito abaixo de i128::MAX; diâmetros aprovados são inteiros pares.
        let d2=dif.iter().map(|x|x*x).sum::<i128>();
        let m=i128::from(USTR_PONTA_DIST_MIN_PM);
        let rt=i128::from(USTR_PROTUBERANCIA_PONTA_DIAM_PM/2);
        d2>=m*m && d2+rt*rt<=r*r
    }
    pub const fn id(&self)->u64{self.id}
    pub const fn centro(&self)->Voxel{self.centro}
    pub const fn semente(&self)->u64{self.semente}
    pub fn protuberancias(&self)->&[Protuberancia]{&self.protuberancias}

    /// Registro canônico de dados de geometria, não autorização de restauração de Sdom.
    /// Campos inteiros, versão explícita; não depende de novo sorteio.
    pub fn registro(&self)->String{
        let c=self.centro;
        let mut s=format!("USTR_GEOMETRIA/1\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",self.id,c.x,c.y,c.z,self.soma_diam_pm,self.territorio_diam_pm,self.semente);
        for p in &self.protuberancias{
            let x=p.ponta;
            writeln!(s,"P\t{}\t{}\t{}\t{}\t{}\t{}",p.id,x.x,x.y,x.z,p.base_diam_pm,p.ponta_diam_pm).expect("escrita em String");
        }s
    }
    pub fn ler_registro(s:&str)->Result<Self,ErroGeometriaUstr>{
        fn num<T:std::str::FromStr>(f:&str)->Result<T,ErroGeometriaUstr>{f.parse().map_err(|_|ErroGeometriaUstr::RegistroInvalido)}
        let mut linhas=s.lines();let h:Vec<_>=linhas.next().ok_or(ErroGeometriaUstr::RegistroInvalido)?.split('\t').collect();
        if h.len()!=8 || h[0]!="USTR_GEOMETRIA/1"{return Err(ErroGeometriaUstr::RegistroInvalido);}
        let id=num(h[1])?;let centro=Voxel::novo(num(h[2])?,num(h[3])?,num(h[4])?);
        let soma_diam_pm=num(h[5])?;let territorio_diam_pm=num(h[6])?;let semente=num(h[7])?;
        // Versão 1 corresponde a S-82/S-83; futuros modelos exigem versão própria.
        if soma_diam_pm!=USTR_DIAMETRO_PM || territorio_diam_pm!=USTR_TERRITORIO_DIAMETRO_PM{return Err(ErroGeometriaUstr::RegistroInvalido);}
        let r=USTR_PONTA_DIST_MAX_PM;
        centro.deslocar(-r,-r,-r).ok_or(ErroGeometriaUstr::Capacidade)?;
        centro.deslocar(r,r,r).ok_or(ErroGeometriaUstr::Capacidade)?;
        let mut vistas=BTreeSet::new();let mut protuberancias=Vec::new();
        for l in linhas{
            let f:Vec<_>=l.split('\t').collect();
            if f.len()!=7 || f[0]!="P" || protuberancias.len()>=USTR_PROTUBERANCIAS_MAX as usize{return Err(ErroGeometriaUstr::RegistroInvalido);}
            let pid:u32=num(f[1])?;let ponta=Voxel::novo(num(f[2])?,num(f[3])?,num(f[4])?);
            let base_diam_pm=num(f[5])?;let ponta_diam_pm=num(f[6])?;
            if pid!=protuberancias.len() as u32 || base_diam_pm!=USTR_PROTUBERANCIA_BASE_DIAM_PM || ponta_diam_pm!=USTR_PROTUBERANCIA_PONTA_DIAM_PM || !Self::ponta_valida(centro,ponta) || !vistas.insert((ponta.x,ponta.y,ponta.z)){
                return Err(ErroGeometriaUstr::RegistroInvalido);
            }
            protuberancias.push(Protuberancia{id:pid,ponta,base_diam_pm,ponta_diam_pm});
        }
        if protuberancias.len()<USTR_PROTUBERANCIAS_MIN as usize{return Err(ErroGeometriaUstr::RegistroInvalido);}
        let g=Self{id,centro,soma_diam_pm,territorio_diam_pm,semente,protuberancias};
        // Não aceitar representações textuais ambiguamente distintas.
        if g.registro()!=s{return Err(ErroGeometriaUstr::RegistroInvalido);}
        Ok(g)
    }

    /// Projeção somente leitura para frontend; strings decimais conservam
    /// inteiros além do limite seguro do Number JS. Sem seed exigida para desenhar.
    pub fn json_observacao(&self)->String{
        let c=self.centro;
        let mut s=format!("{{\"schema\":\"ustr-geometria/1\",\"ustr_id\":\"{}\",\"centro_pm\":[\"{}\",\"{}\",\"{}\"],\"soma_diam_pm\":\"{}\",\"territorio_diam_pm\":\"{}\",\"protuberancias\":[",self.id,c.x,c.y,c.z,self.soma_diam_pm,self.territorio_diam_pm);
        for (j,p) in self.protuberancias.iter().enumerate(){
            if j>0{s.push(',');}let x=p.ponta;
            write!(s,"{{\"id\":\"{}\",\"ponta_pm\":[\"{}\",\"{}\",\"{}\"],\"base_diam_pm\":\"{}\",\"ponta_diam_pm\":\"{}\"}}",p.id,x.x,x.y,x.z,p.base_diam_pm,p.ponta_diam_pm).expect("escrita em String");
        }
        s.push_str("]}");s
    }
}
