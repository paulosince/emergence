//! S111: guarda causal de lacuna residual (S96–98), separada de
//! escolha de posição, ocupação e nascimento. Usa apenas Ustrs PRESENTES,
//! não sementes, sítios nominais, pares conectados ou vizinhos do observador.
//! Estados territoriais devem provir da consulta real de cobertura/expansão;
//! a contenção no raio máximo sozinha não prova nenhuma dessas condições.
use std::collections::{BTreeMap,BTreeSet};
use crate::Voxel;
use super::ustr_semeadura::dentro_alcance_maximo;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct UstrPresente{pub id:u64,pub centro:Voxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EstadoLocal {
    ApoioEfetivo,
    ExpansaoTerritorialPossivel,
    /// Demanda em território já coberto, mas com insuficiência de capacidade.
    /// Não é uma lacuna espacial.
    CobertaSemCapacidade,
    /// Evidência de ausência de cobertura e IMPOSSIBILIDADE de ampliar
    /// o território no setor da demanda dentro das regras aprovadas.
    LacunaComExpansaoEsgotada,
    Indeterminado,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EvidenciaLocal{pub id:u64,pub estado:EstadoLocal}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Avaliacao{
    SemDemanda,
    ApoioExistente,
    TentarExpansao,
    InvestigarSuporte,
    InvestigarCapacidade,
    /// Nenhuma Ustr presente alcança sequer radialmente o ponto COM demanda.
    LacunaRadial,
    /// Todos os centros que alcançam radialmente têm evidência local
    /// de lacuna e expansão esgotada. Ainda não autoriza nascimento:
    /// falta localização/volume material, acomodação e regra temporal.
    LacunaResidual,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroLacuna{IdDuplicado,EvidenciaDuplicada,EvidenciaSemCentro,EvidenciaForaDoAlcance}
/// Operação de leitura: retorna estado da demanda, nunca cria unidades.
/// Evidências omitidas são indeterminadas; nunca se interpreta ausência
/// de registro de suporte como prova de lacuna. A capacidade é distinta
/// da expansão geométrica. O chamador deve fornecer TODOS os centros locais
/// presentes; a auditoria compara contra busca exaustiva, não só A/B.
pub fn avaliar(demanda:Option<Voxel>,presentes:&[UstrPresente],evidencias:&[EvidenciaLocal])->Result<Avaliacao,ErroLacuna>{
    use EstadoLocal::*;
    let Some(q)=demanda else{return Ok(Avaliacao::SemDemanda);};
    let mut ids=BTreeSet::new();let mut alc=BTreeSet::new();
    for u in presentes{
        if !ids.insert(u.id){return Err(ErroLacuna::IdDuplicado);}
        if dentro_alcance_maximo(u.centro,q){alc.insert(u.id);}
    }
    let mut ev=BTreeMap::new();
    for e in evidencias{
        if !ids.contains(&e.id){return Err(ErroLacuna::EvidenciaSemCentro);}
        if !alc.contains(&e.id){return Err(ErroLacuna::EvidenciaForaDoAlcance);}
        if ev.insert(e.id,e.estado).is_some(){return Err(ErroLacuna::EvidenciaDuplicada);}
    }
    if alc.is_empty(){return Ok(Avaliacao::LacunaRadial);}
    if ev.values().any(|s|*s==ApoioEfetivo){return Ok(Avaliacao::ApoioExistente);}
    if ev.values().any(|s|*s==ExpansaoTerritorialPossivel){return Ok(Avaliacao::TentarExpansao);}
    if ev.len()!=alc.len()||ev.values().any(|s|*s==Indeterminado){return Ok(Avaliacao::InvestigarSuporte);}
    if ev.values().any(|s|*s==CobertaSemCapacidade){return Ok(Avaliacao::InvestigarCapacidade);}
    // Toda evidência restante é lacuna espacial com expansão esgotada.
    Ok(Avaliacao::LacunaResidual)
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_semeadura::semear;
    #[test]
    fn terceiro_fora_do_eixo_nao_pode_ser_ignorado(){
        let us=[UstrPresente{id:1,centro:Voxel::novo(0,0,0)},UstrPresente{id:2,centro:Voxel::novo(52_000_000,0,0)},
            UstrPresente{id:3,centro:Voxel::novo(26_000_000,20_000_000,0)}];
        let q=Voxel::novo(26_000_000,0,0);
        assert_eq!(avaliar(None,&us,&[]),Ok(Avaliacao::SemDemanda));
        assert_eq!(avaliar(Some(q),&us[..2],&[]),Ok(Avaliacao::LacunaRadial));
        assert_eq!(avaliar(Some(q),&us,&[]),Ok(Avaliacao::InvestigarSuporte));
        let ev=|estado|[EvidenciaLocal{id:3,estado}];
        assert_eq!(avaliar(Some(q),&us,&ev(EstadoLocal::ApoioEfetivo)),Ok(Avaliacao::ApoioExistente));
        assert_eq!(avaliar(Some(q),&us,&ev(EstadoLocal::ExpansaoTerritorialPossivel)),Ok(Avaliacao::TentarExpansao));
        assert_eq!(avaliar(Some(q),&us,&ev(EstadoLocal::CobertaSemCapacidade)),Ok(Avaliacao::InvestigarCapacidade));
        assert_eq!(avaliar(Some(q),&us,&ev(EstadoLocal::LacunaComExpansaoEsgotada)),Ok(Avaliacao::LacunaResidual));
        assert_eq!(avaliar(Some(q),&us[..2],&ev(EstadoLocal::ApoioEfetivo)),Err(ErroLacuna::EvidenciaSemCentro));
    }
    #[test]
    fn controle_bcc_pareado_com_e_sem_centro_presente(){
        let q=Voxel::novo(21_000_000,21_000_000,21_000_000);
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let mut us:Vec<_>=pts.iter().enumerate().map(|(i,p)|UstrPresente{id:i as u64,centro:p.centro}).collect();
            let centro=pts.iter().position(|s|s.nominal==q).unwrap() as u64;
            assert_eq!(avaliar(Some(q),&us,&[]),Ok(Avaliacao::InvestigarSuporte));
            assert_eq!(avaliar(Some(q),&us,&[EvidenciaLocal{id:centro,estado:EstadoLocal::ApoioEfetivo}]),Ok(Avaliacao::ApoioExistente));
            us.retain(|u|u.id!=centro);
            assert_eq!(avaliar(Some(q),&us,&[]),Ok(Avaliacao::LacunaRadial));
        }
        println!("S111 controles_pareados=5 terceiro_fora_do_eixo=1");
    }
    #[test]
    fn dois_centros_requerem_evidencia_completa(){
        let q=Voxel::novo(0,0,0);
        let us=[UstrPresente{id:1,centro:Voxel::novo(-20_000_000,0,0)},UstrPresente{id:2,centro:Voxel::novo(20_000_000,0,0)}];
        let a=EvidenciaLocal{id:1,estado:EstadoLocal::LacunaComExpansaoEsgotada};
        let b=EvidenciaLocal{id:2,estado:EstadoLocal::LacunaComExpansaoEsgotada};
        assert_eq!(avaliar(Some(q),&us,&[a]),Ok(Avaliacao::InvestigarSuporte));
        assert_eq!(avaliar(Some(q),&us,&[a,b]),Ok(Avaliacao::LacunaResidual));
        assert_eq!(avaliar(Some(q),&us,&[a,a]),Err(ErroLacuna::EvidenciaDuplicada));
    }
}
