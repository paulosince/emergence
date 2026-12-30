//! S114: topologia candidata de percorrimento material da rede Ustr.
//! Prolongamentos são trilhos, somas são estações, contatos são junções
//! explícitas. A influência NÃO é trecho, atalho ou meio de propagação.
//! Ainda não agenda eventos nem escolhe ponto/tempo de entrada na estação.
use std::collections::BTreeMap;
use crate::Voxel;
use super::{ustr_mapa_formas::{MapaFormasCandidato,ErroMapaFormas},
    ustr_enlaces_candidatos::{EnlacesCandidatos,EnlaceCandidato},
    ustr_material_rede::{ResultadoContato,ContatoCandidato},
    ustr_morfologia::Extremidade};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct PontaRef{pub ustr:u64,pub prolongamento:u8}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum NoTrilho{Soma(u64),Ponta(PontaRef)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Trecho{
    /// O centro identifica a estação; a passagem temporal pelo soma
    /// ainda precisa ser operacionalizada, não é instantânea por decreto.
    Prolongamento{ponta:PontaRef,centro_soma:Voxel,extremidade:Extremidade},
    /// Junção derivada SOMENTE de enlace explicitamente constituído.
    Juncao{enlace:EnlaceCandidato},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Passagem{pub destino:NoTrilho,pub trecho:Trecho}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroTrilho{Mapa(ErroMapaFormas),EnlaceIncompativel,JuncaoDuplicada,NoAusente}
pub struct RedeTrilhosCandidata<'a,'b>{
    mapa:&'a MapaFormasCandidato,
    _enlaces:&'a EnlacesCandidatos<'b>,
    juncoes:BTreeMap<PontaRef,(PontaRef,EnlaceCandidato)>,
}
fn pontas(w:ContatoCandidato)->(PontaRef,PontaRef){
    (PontaRef{ustr:w.menor,prolongamento:w.prolong_menor},PontaRef{ustr:w.maior,prolongamento:w.prolong_maior})
}
impl<'a,'b> RedeTrilhosCandidata<'a,'b>{
    /// A leitura não cria enlaces. Mesmo se os registros vierem de outro
    /// snapshot candidato, todos os testemunhos têm de coincidir com o
    /// mapa geral usado nesta vista, sem reaproveitar geometria incompatível.
    pub fn nova(mapa:&'a MapaFormasCandidato,enlaces:&'a EnlacesCandidatos<'b>)->Result<Self,ErroTrilho>{
        let mut j=BTreeMap::new();
        for &e in enlaces.registros(){
            let w=e.contato;
            let r=mapa.contato_candidato(w.menor,w.maior).map_err(ErroTrilho::Mapa)?;
            if r!=ResultadoContato::Candidato(w){return Err(ErroTrilho::EnlaceIncompativel);}
            let (a,b)=pontas(w);
            if j.contains_key(&a)||j.contains_key(&b){return Err(ErroTrilho::JuncaoDuplicada);}
            j.insert(a,(b,e));j.insert(b,(a,e));
        }
        Ok(Self{mapa,_enlaces:enlaces,juncoes:j})
    }
    fn trilho(&self,p:PontaRef)->Result<Trecho,ErroTrilho>{
        let f=self.mapa.forma(p.ustr).ok_or(ErroTrilho::NoAusente)?;
        let ext=f.prolongamentos().iter().find(|x|x.id==p.prolongamento).ok_or(ErroTrilho::NoAusente)?.extremidade;
        Ok(Trecho::Prolongamento{ponta:p,centro_soma:f.centro(),extremidade:ext})
    }
    /// Somente topologia material: estação ↔ seus 14 trilhos;
    /// ponta ↔ sua estação, e se houver registro, ponta da outra estação.
    /// Ponta livre pode liberar sinal ao ambiente conforme outro mecanismo,
    /// mas não recebe um destino inventado nesta topologia.
    pub fn passagens(&self,n:NoTrilho)->Result<Vec<Passagem>,ErroTrilho>{
        let mut v=Vec::new();
        match n{
            NoTrilho::Soma(id)=>{
                let f=self.mapa.forma(id).ok_or(ErroTrilho::NoAusente)?;
                for p in f.prolongamentos(){
                    let p=PontaRef{ustr:id,prolongamento:p.id};
                    v.push(Passagem{destino:NoTrilho::Ponta(p),trecho:self.trilho(p)?});
                }
            },
            NoTrilho::Ponta(p)=>{
                v.push(Passagem{destino:NoTrilho::Soma(p.ustr),trecho:self.trilho(p)?});
                if let Some(&(q,e))=self.juncoes.get(&p){
                    v.push(Passagem{destino:NoTrilho::Ponta(q),trecho:Trecho::Juncao{enlace:e}});
                }
            }
        }
        Ok(v)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::Instante;
    use super::super::{ustr_semeadura::semear,ustr_prolongamentos::certificar_interior,
        ustr_morfologia::{FormaUstr,Prolongamento},ustr_material_rede::RedeMaterialCandidata,
        ustr_enlaces_candidatos::Constituicao};
    #[test]
    fn estações_trilhos_e_juncoes_sem_atalhos(){
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1701,250).unwrap();
        let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
        let material=RedeMaterialCandidata::nova_inicial(&refs,&us,25_000_000,1000).unwrap();
        let formas=us.iter().map(|&(id,c)|{
            let ps=certificar_interior(c,&refs).unwrap().into_iter().enumerate().map(|(i,p)|Prolongamento{id:i as u8,extremidade:Extremidade::ContatoCandidato{vizinho:p.vizinho}}).collect();
            (id,FormaUstr::nova(c,ps).unwrap())
        }).collect();
        let mapa=MapaFormasCandidato::novo(formas,25_000_000,1000).unwrap();
        let mut registros=EnlacesCandidatos::novo(&material);
        let mut pares=Vec::new();
        for (i,&(a,_)) in us.iter().enumerate(){for &(b,_) in &us[i+1..]{
            if let ResultadoContato::Candidato(w)=material.contato_candidato(a,b).unwrap(){pares.push((a,b,w));}
        }}
        assert_eq!(pares.len(),233);
        for &(a,b,_) in pares.iter().take(3){
            assert!(matches!(registros.constituir(a,b,Instante::ZERO).unwrap(),Constituicao::Criado(_)));
        }
        let g=RedeTrilhosCandidata::nova(&mapa,&registros).unwrap();
        for &(id,_) in &us{
            let v=g.passagens(NoTrilho::Soma(id)).unwrap();
            assert_eq!(v.len(),14);
            assert!(v.iter().all(|e|matches!(e.destino,NoTrilho::Ponta(p) if p.ustr==id)));
        }
        let mut juncoes=0;
        for (i,&(_,_,w)) in pares.iter().enumerate(){
            let (a,b)=pontas(w);
            for (x,y) in [(a,b),(b,a)]{
                let v=g.passagens(NoTrilho::Ponta(x)).unwrap();
                assert_eq!(v[0].destino,NoTrilho::Soma(x.ustr));
                if i<3{assert_eq!(v.len(),2);assert_eq!(v[1].destino,NoTrilho::Ponta(y));assert!(matches!(v[1].trecho,Trecho::Juncao{..}));juncoes+=1;}
                else{assert_eq!(v.len(),1);}
            }
        }
        assert_eq!(juncoes,6);
        assert_eq!(g.passagens(NoTrilho::Soma(999999)),Err(ErroTrilho::NoAusente));
        println!("S114 estacoes=54 trilhos=756 juncoes_registradas=3 pares_geometricos_nao_registrados=230");
    }
}
