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


/// S110: alternativas de leitura da régua sobre um segmento entre
/// posições efetivas. Não assegura que o sinal percorra esse segmento.
/// A distância quadrática é exata; o teto em pm é uma leitura distinta
/// do teto do tempo calculado diretamente da distância algébrica.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MedidaSegmento{
    pub distancia:crate::medidas::DistanciaEntreVoxels,
    pub atraso_geometrico_direto:Duracao,
    pub atraso_geometrico_teto_pm:Duracao,
    pub atraso_ortogonal:Duracao,
}
/// S238: a mesma régua em distância² inferior comprovada.
pub fn atraso_geometrico_quadrado(d2:u128)->Result<Duracao,ErroAtraso>{
    let (num,den)=VelocidadeLimite::SINAL_USTR.razao_pm_fs();let(num,den)=(u128::from(num),u128::from(den));
    let esc=d2.checked_mul(den.checked_mul(den).ok_or(ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?;
    let r=crate::medidas::raiz_inteira_teto(esc);Ok(Duracao::de_femtossegundos(r/num+u128::from(r%num!=0)))
}
pub fn medir_segmento(a:crate::Voxel,b:crate::Voxel)->Result<MedidaSegmento,ErroAtraso>{
    use crate::medidas::{DistanciaEntreVoxels,raiz_inteira_teto};
    let d=DistanciaEntreVoxels::medir(a,b).ok_or(ErroAtraso::Capacidade)?;
    let (num,den)=VelocidadeLimite::SINAL_USTR.razao_pm_fs();
    let (num,den)=(u128::from(num),u128::from(den));
    // ceil(sqrt(D²)*den/num) = ceil(ceil(sqrt(D²*den²))/num).
    // Se exceder capacidade, não inferir chegada a partir de truncamento.
    let esc=d.quadrado_pm2().checked_mul(den.checked_mul(den).ok_or(ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?;
    let r=raiz_inteira_teto(esc);
    let t=r/num+u128::from(r%num!=0);
    let (_,hi)=d.limites_euclidianos_pm();
    Ok(MedidaSegmento{distancia:d,atraso_geometrico_direto:Duracao::de_femtossegundos(t),
        atraso_geometrico_teto_pm:atraso(hi,ConvencaoAtraso::PorQuantum)?,
        atraso_ortogonal:atraso(d.ortogonal_pm(),ConvencaoAtraso::PorQuantum)?})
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
    fn regua_do_segmento_nao_e_contagem_de_faces(){
        use super::super::{ustr_semeadura::semear,ustr_material_rede::{RedeMaterialCandidata,ResultadoContato}};
        use crate::Voxel;
        use std::fmt::Write;
        let mut trace=String::from("USTR_REGUA_SEGMENTOS_REF/1\n");
        let mut n=0usize;
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
            let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
            let m=RedeMaterialCandidata::nova_inicial(&refs,&us,25_000_000,1000).unwrap();
            for (i,&(a,ca)) in us.iter().enumerate(){for &(b,cb) in &us[i+1..]{
                if let ResultadoContato::Candidato(w)=m.contato_candidato(a,b).unwrap(){
                    let (ca,cb)=if w.menor==a{(ca,cb)}else{(cb,ca)};
                    for (x,y) in [(ca,w.voxel_menor),(w.voxel_menor,w.voxel_maior),(w.voxel_maior,cb)]{
                        let d=medir_segmento(x,y).unwrap();
                        let q=d.distancia.quadrado_pm2();let (l,h)=d.distancia.limites_euclidianos_pm();
                        assert_eq!(d,medir_segmento(y,x).unwrap());
                        assert!(d.atraso_geometrico_direto<=d.atraso_geometrico_teto_pm);
                        assert!(d.atraso_geometrico_teto_pm<=d.atraso_ortogonal);
                        writeln!(trace,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            x.x,x.y,x.z,y.x,y.y,y.z,q,l,h,d.distancia.ortogonal_pm(),
                            d.atraso_geometrico_direto.femtossegundos(),d.atraso_geometrico_teto_pm.femtossegundos(),d.atraso_ortogonal.femtossegundos()).unwrap();n+=1;
                    }
                }
            }}
        }
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(21_000_000,21_000_000,21_000_000);
        let d=medir_segmento(a,b).unwrap();assert_eq!(d.distancia.ortogonal_pm(),63_000_000);
        assert_eq!(medir_segmento(Voxel::novo(i64::MIN,0,0),Voxel::novo(i64::MAX,0,0)),Err(ErroAtraso::Capacidade));
        assert_eq!(n,3495);
        if let Ok(path)=std::env::var("USTR_REGUA_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S110 segmentos={}",n);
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
