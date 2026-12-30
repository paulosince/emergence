//! S109: aritmética de atraso da Ustr em pm/fs, não escolha de trajeto.
//! S36 60 µm/s -> 3 pm/50.000.000 fs. S37 aprovou arredondamento
//! para cima POR quantum em V20; auditar a tradução aos novos quanta,
//! sem confundi-la com arredondamento único ao fim de um percurso.
//! Comprimentos devem provir de um trajeto material efetivamente medido.
use crate::{Duracao,Instante};
use crate::espaco::influencia::VelocidadeLimite;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ConvencaoAtraso{PorQuantum,PorPercurso}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAtraso{Capacidade}

/// S37 candidato atual: o mesmo princípio do teto por unidade,
/// não o mesmo valor de tempo da implementação antiga.
pub fn atraso(distancia_pm:u128,regra:ConvencaoAtraso)->Result<Duracao,ErroAtraso>{
    let v=VelocidadeLimite::SINAL_USTR;
    let t=match regra{
        ConvencaoAtraso::PorQuantum=>distancia_pm.checked_mul(v.atraso_minimo_fs(1).map_err(|_|ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?,
        ConvencaoAtraso::PorPercurso=>v.atraso_minimo_fs(distancia_pm).map_err(|_|ErroAtraso::Capacidade)?,
    };
    Ok(Duracao::de_femtossegundos(t))
}
/// Acúmulo de um MESMO percurso: não introduz atraso adicional de bloco
/// ou consulta. O instante de um revezamento em outra Ustr exige evento
/// próprio, não reaproveitamento deste acumulador para garantir entrega.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PercursoCandidato{
    origem:Instante,distancia_pm:u128,regra:ConvencaoAtraso,agora:Instante,
}
impl PercursoCandidato{
    pub fn novo(origem:Instante,regra:ConvencaoAtraso)->Self{Self{origem,distancia_pm:0,regra,agora:origem}}
    pub fn instante(&self)->Instante{self.agora}
    pub fn distancia_pm(&self)->u128{self.distancia_pm}
    /// Atualização atômica. Em caso de overflow, não desloca o relógio
    /// nem perde resíduo; o resultado não pode autorizar uma chegada.
    pub fn avancar(&mut self,segmento_pm:u128)->Result<Instante,ErroAtraso>{
        let total=self.distancia_pm.checked_add(segmento_pm).ok_or(ErroAtraso::Capacidade)?;
        let t=self.origem.somar(atraso(total,self.regra)?).ok_or(ErroAtraso::Capacidade)?;
        self.distancia_pm=total;self.agora=t;Ok(t)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn arredondamento_de_unitario_nao_e_equivalencia_de_percurso(){
        let d=|n,f|atraso(n,f).unwrap().femtossegundos();
        assert_eq!(d(1,ConvencaoAtraso::PorQuantum),16_666_667);
        assert_eq!(d(3,ConvencaoAtraso::PorQuantum),50_000_001);
        assert_eq!(d(3,ConvencaoAtraso::PorPercurso),50_000_000);
        assert_eq!(d(1_000_000_000,ConvencaoAtraso::PorQuantum)-d(1_000_000_000,ConvencaoAtraso::PorPercurso),333_333_333);
        assert_eq!(atraso(u128::MAX,ConvencaoAtraso::PorQuantum),Err(ErroAtraso::Capacidade));
        assert_eq!(atraso(u128::MAX,ConvencaoAtraso::PorPercurso),Err(ErroAtraso::Capacidade));
    }
    #[test]
    fn percurso_nao_depende_de_segmentacao(){
        let origin=Instante::de_femtossegundos((1u128<<64)+1);
        for regra in [ConvencaoAtraso::PorQuantum,ConvencaoAtraso::PorPercurso]{
            let mut p=PercursoCandidato::novo(origin,regra);
            for n in [1,2,3,42_000_001,0,1_000_000_000]{
                p.avancar(n).unwrap();
                assert_eq!(p.instante(),origin.somar(atraso(p.distancia_pm(),regra).unwrap()).unwrap());
            }
            let old=p;assert_eq!(p.avancar(u128::MAX),Err(ErroAtraso::Capacidade));assert_eq!(p,old);
            let mut q=PercursoCandidato::novo(Instante::de_femtossegundos(u128::MAX),regra);
            let old=q;assert_eq!(q.avancar(1),Err(ErroAtraso::Capacidade));assert_eq!(q,old);
        }
    }
    #[test]
    fn traço_de_arredondamento(){
        use std::fmt::Write;
        let mut s=String::from("USTR_ATRASO_REF/1\n");let mut casos=0;
        for d in (0..1000u128).chain([10_000_000,25_000_000,42_000_000,50_000_000,1_000_000_000,1u128<<64]){
            let a=atraso(d,ConvencaoAtraso::PorQuantum).unwrap().femtossegundos();
            let b=atraso(d,ConvencaoAtraso::PorPercurso).unwrap().femtossegundos();
            assert!(a>=b);
            writeln!(s,"{}\t{}\t{}",d,a,b).unwrap();casos+=1;
        }
        if let Ok(path)=std::env::var("USTR_ATRASO_TRACE"){std::fs::write(path,s).unwrap();}
        println!("S109 atrasos_casos={}",casos);
    }
}
