//! S220: constituição regional condicionada à busca causal S214
//! e à prova de volume/posição S218. Sem teto numérico de Uints,
//! sem Uint pré-criada e sem sorteio de região fora da observação.
//! A mediadora é sorteada somente entre elegíveis com volume provado;
//! posição mais próxima e empates certificados são resolvidos depois.
use std::collections::BTreeMap;
use crate::{Instante,adam::transducao::transdutor_candidato::UtrdAuditiva};
use crate::adam::pcrt::busca_constitutiva::{BuscaConstitutiva,ResultadoBusca,ErroBusca};
use super::{uint_posicao_local::{pesquisar_ril,CentroLivre,ErroPesquisaVolume},malha_snapshot_indice::MalhaRegionalIndexada,
    upro_material_dinamico::MaterialUprosCandidato,ril_campo::CampoRilCandidato,
    uint_material_candidato::SomaUintCandidata,ustr_ownership::Ownership};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroConstituicaoRegional{Busca(ErroBusca),Pesquisa(ErroPesquisaVolume),Identidade,Inconsistente}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ResultadoConstituicaoRegional{
    BuscaNaoPronta(ResultadoBusca),VolumePendente,SemVolume,
    Candidata{material:SomaUintCandidata,ownership:Ownership,mediadora:u64,semente:u64,sorteio_mediadora:Option<u64>,sorteio_centro:Option<u64>},
}
fn mix(mut x:u64)->u64{x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);x^(x>>31)}
fn sorteio(n:usize,semente:u64)->(usize,Option<u64>){
    if n==1{return (0,None);}
    let n=n as u64;let lim=n.wrapping_neg()%n;let mut i=0u64;
    loop{let x=mix(semente.wrapping_add(i.wrapping_mul(0x9e3779b97f4a7c15)));
        if x>=lim{return ((x%n) as usize,Some(x));}i=i.wrapping_add(1);}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RegistroMediacao{pub mediadora:u64,pub semente:u64,pub sorteio_mediadora:Option<u64>,pub sorteio_centro:Option<u64>}
#[derive(Default)]
pub struct ConstituirUintRegional{materia:BTreeMap<u64,SomaUintCandidata>,owners:BTreeMap<u64,Ownership>,mediacoes:BTreeMap<u64,RegistroMediacao>}
impl ConstituirUintRegional{
    pub fn novo()->Self{Self::default()}
    pub fn soma(&self,id:u64)->Option<&SomaUintCandidata>{self.materia.get(&id)}
    pub fn owner(&self,id:u64)->Option<&Ownership>{self.owners.get(&id)}
    pub fn mediacao(&self,id:u64)->Option<&RegistroMediacao>{self.mediacoes.get(&id)}
    pub fn quantidade(&self)->usize{self.materia.len()}
    pub fn registrar_busca(&mut self,id:u64,agora:Instante,busca:&mut BuscaConstitutiva,malha:&MalhaRegionalIndexada,upros:&MaterialUprosCandidato,
        lado:UtrdAuditiva,campo:&CampoRilCandidato,semente:u64,limite:u64,max_caixas:u64)->Result<ResultadoConstituicaoRegional,ErroConstituicaoRegional>{
        if self.materia.contains_key(&id)||self.owners.contains_key(&id)||self.mediacoes.contains_key(&id){return Err(ErroConstituicaoRegional::Identidade);}
        let r=busca.resultado(agora).map_err(ErroConstituicaoRegional::Busca)?;
        let ResultadoBusca::ProntaParaVolume{ustrs}=r else{return Ok(ResultadoConstituicaoRegional::BuscaNaoPronta(r));};
        let somas=self.materia.values().copied().collect::<Vec<_>>();
        let mut validas=Vec::<(u64,Vec<CentroLivre>)>::new();
        for u in ustrs{
            let cs=busca.celulas_elegiveis(u).ok_or(ErroConstituicaoRegional::Inconsistente)?;
            let mut melhores=Vec::<CentroLivre>::new();let mut menor=None;
            for cel in cs{
                let p=pesquisar_ril(malha,upros,&somas,lado,u,campo,*cel,limite,max_caixas).map_err(ErroConstituicaoRegional::Pesquisa)?;
                // Não escolher entre só parte das mediadoras se alguma
                // elegibilidade ou distância mínima ainda é indecidida.
                if !p.exato{return Ok(ResultadoConstituicaoRegional::VolumePendente);}
                for q in p.mais_proximos{
                    if menor.is_none_or(|v|q.distancia2_pm<v){menor=Some(q.distancia2_pm);melhores.clear();}
                    if menor==Some(q.distancia2_pm){melhores.push(q);}
                }
            }
            melhores.sort_unstable_by_key(|q|(q.centro.x,q.centro.y,q.centro.z,q.owner));melhores.dedup();
            if !melhores.is_empty(){validas.push((u,melhores));}
        }
        if validas.is_empty(){return Ok(ResultadoConstituicaoRegional::SemVolume);}
        let(qual,sorteio_mediadora)=sorteio(validas.len(),semente);
        let (mediadora,centros)=&validas[qual];let (k,sorteio_centro)=sorteio(centros.len(),mix(semente^0x677275706f));
        let q=centros[k];let m=SomaUintCandidata{id,centro:q.centro};
        let w=Ownership{uint:id,centro:q.centro,ustr:q.owner,desde:agora};
        // A busca permanece aberta se qualquer prova falhar. Aqui não
        // houve mutação concorrente de malha/upros/somas durante a consulta.
        if !matches!(busca.fechar(agora).map_err(ErroConstituicaoRegional::Busca)?,ResultadoBusca::ProntaParaVolume{..}){return Err(ErroConstituicaoRegional::Inconsistente);}
        self.materia.insert(id,m);self.owners.insert(id,w);
        self.mediacoes.insert(id,RegistroMediacao{mediadora:*mediadora,semente,sorteio_mediadora,sorteio_centro});
        Ok(ResultadoConstituicaoRegional::Candidata{material:m,ownership:w,mediadora:*mediadora,semente,sorteio_mediadora,sorteio_centro})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s220_sorteio_entre_elegiveis_reprodutivel_sem_veto_densidade(){
        let mut n=[0;5];for s in 0..10000{let a=sorteio(5,s);assert_eq!(a,sorteio(5,s));n[a.0]+=1;}
        assert!(n.into_iter().all(|x|(1800..2200).contains(&x)));
        assert_eq!(sorteio(1,9),(0,None));assert_eq!(ConstituirUintRegional::novo().quantidade(),0);
        println!("S220 sorteio de mediadora em empate reproduzível, nenhum corpo inicial; volume e busca exigidos antes de publicar");
    }
}
