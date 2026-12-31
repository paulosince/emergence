//! S211: carta RIL aplicada a marcas SPP de um receptor físico.
//! A janela é de FONTES; tempo de chegada da marca não é contribuição
//! de integração da Uint. Não inventar intervalo precedente, não
//! colapsar ramos do mesmo ponto transdutivo nem dissociar o grupo.
//! Regiões compatíveis são consulta local, não endereço/ordem de
//! criação; nenhuma Uint é construída por esta função.
use crate::{Duracao,Instante,Voxel};
use crate::adam::sdom::{ril_temporal::{MedidaRil,IntervaloChegada},ril_campo::{EscalasRil,CampoRilCandidato,CelulaRil,RegiaoRelacional,ErroCarta}};
use super::grupos_locais::{RegistroPcrtLocal,GrupoLocalElegivel,IdentidadeMarca,OrigemPcrt,Localidade,BordaJanelaFonte,ErroGrupoLocal};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMarcaRil{Grupo(ErroGrupoLocal),Carta(ErroCarta),Causalidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MedidaMarcaRil{pub id:IdentidadeMarca,pub marca:MedidaRil}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct GrupoMarcaRil{
    pub grupo:GrupoLocalElegivel,pub local:Option<CelulaRil>,pub medidas:Vec<MedidaMarcaRil>,
    /// Índices no vetor de medidas. Relações compatíveis do grupo
    /// inteiro, NÃO ordens independentes de criação por cada par.
    pub relacoes_compativeis:Vec<(usize,usize)>,
    pub marcas_nao_auditivas:usize,
}
fn diff(a:Instante,b:Instante)->Result<Duracao,ErroMarcaRil>{a.femtossegundos().checked_sub(b.femtossegundos()).map(Duracao::de_femtossegundos).ok_or(ErroMarcaRil::Causalidade)}
fn ponto(l:Localidade)->Voxel{match l{Localidade::Ustr{voxel,..}|Localidade::SomaUstr{voxel,..}|Localidade::Uint{voxel,..}=>voxel}}
pub fn projetar_grupos_locais(r:&RegistroPcrtLocal,agora:Instante,borda:BordaJanelaFonte,campo:&CampoRilCandidato,esc:&EscalasRil)->Result<Vec<GrupoMarcaRil>,ErroMarcaRil>{
    let grupos=r.grupos(agora,borda).map_err(ErroMarcaRil::Grupo)?;let mut ret=vec![];
    for g in grupos{
        let l=campo.localizar(ponto(g.local)).map_err(ErroMarcaRil::Carta)?;
        let fonte_min=g.marcas.iter().map(|m|m.fonte).min().ok_or(ErroMarcaRil::Causalidade)?;
        let chegada_min=g.marcas.iter().map(|m|m.chegou).min().ok_or(ErroMarcaRil::Causalidade)?;
        let(mut medidas,mut outras)=(vec![],0);
        for m in &g.marcas{
            let OrigemPcrt::Utrd(origem)=m.id.origem else{outras+=1;continue;};
            let anterior=match m.id.emissao.checked_sub(1){
                Some(emissao)=>r.marca_vigente(IdentidadeMarca{emissao,..m.id},agora).map_err(ErroMarcaRil::Grupo)?,
                None=>None,
            };
            let (i_fonte,i_chegada)=if let Some(a)=anterior{
                (Some(diff(m.fonte,a.fonte)?),Some(if m.chegou>a.chegou{IntervaloChegada::Direto(diff(m.chegou,a.chegou)?)}else if m.chegou==a.chegou{IntervaloChegada::Simultaneo}else{IntervaloChegada::Invertido(diff(a.chegou,m.chegou)?)}))
            }else{(None,None)};
            medidas.push(MedidaMarcaRil{id:m.id,marca:MedidaRil{origem,emissao:m.id.emissao,fonte:m.fonte,chegada:m.chegou,
                atraso:diff(m.chegou,m.fonte)?,i_fonte,i_chegada,l_fonte:diff(m.fonte,fonte_min)?,l_chegada:diff(m.chegou,chegada_min)?}});
        }
        let mut relacoes_compativeis=vec![];
        if let Some(c)=l{for (i,a) in medidas.iter().enumerate(){for (j,b) in medidas.iter().enumerate(){
            if esc.projetar(&a.marca,&b.marca)==RegiaoRelacional::Ril(c){relacoes_compativeis.push((i,j));}
        }}}
        ret.push(GrupoMarcaRil{grupo:g,local:l,medidas,relacoes_compativeis,marcas_nao_auditivas:outras});
    }Ok(ret)
}
/// S377: a decisão de LIBERAR SPP pertence à estação que
/// recebeu as marcas. Não acrescenta endereço ao sinal, não
/// altera os trilhos e não seleciona receptores. O consumidor
/// executa somente as saídas terminais derivadas destas partidas.
/// Cada marca deve ter realmente chegado no lote corrente;
/// uma relação de marcas anteriores não relibera seus SPPs.
pub(crate) fn liberar_spps_locais(r:&RegistroPcrtLocal,agora:Instante,borda:BordaJanelaFonte,campo:&CampoRilCandidato,esc:&EscalasRil,lote:&[IdentidadeMarca])
    ->Result<std::collections::BTreeSet<IdentidadeMarca>,ErroMarcaRil>{
    use std::collections::BTreeSet;
    let mut ids=BTreeSet::new();
    for &id in lote{
        let m=r.marca_vigente(id,agora).map_err(ErroMarcaRil::Grupo)?.ok_or(ErroMarcaRil::Causalidade)?;
        if m.chegou!=agora||!ids.insert(id){return Err(ErroMarcaRil::Causalidade);}
    }
    let mut liberados=BTreeSet::new();
    for g in projetar_grupos_locais(r,agora,borda,campo,esc)?{
        if !matches!(g.grupo.local,Localidade::SomaUstr{..}){return Err(ErroMarcaRil::Causalidade);}
        if g.local.is_none()||g.relacoes_compativeis.is_empty(){continue;}
        for m in &g.grupo.marcas{if ids.contains(&m.id){liberados.insert(m.id);}}
    }
    Ok(liberados)
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::adam::{sdom::ril_configuracao::carregar_fixture,transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
    use super::super::grupos_locais::MarcaLocal;
    #[test]
    fn s211_marcas_locais_ril_sem_colapso_ramos_nem_intervalo_global(){
        let c=carregar_fixture();let lado=UtrdAuditiva::Esquerda;
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let p=c.nucleo(lado).centro();let loc=Localidade::Ustr{id:17,ponta:1,voxel:p};
        let t=|ms:u128|Instante::de_femtossegundos(ms*1_000_000_000_000);
        let id=|faixa,ramo,emissao|IdentidadeMarca{origem:OrigemPcrt::Utrd(OrigemTransdutiva{utrd:lado,faixa,ponto:0}),ramo,emissao};
        let m=|id,fonte,chegou|MarcaLocal{id,fonte:t(fonte),magnitude:1,chegou:t(chegou)};
        let mut r=RegistroPcrtLocal::novo(loc);
        r.receber_lote(loc,t(100),&[m(id(32,0,0),10,100),m(id(32,1,5),10,100)]).unwrap();
        r.receber_lote(loc,t(110),&[m(id(32,0,1),11,110),m(id(32,1,6),12,110),m(id(33,0,9),11,110)]).unwrap();
        let xs=projetar_grupos_locais(&r,t(110),BordaJanelaFonte::AteLimite,c.campo(lado),&esc).unwrap();
        assert_eq!(xs.len(),1);let g=&xs[0];assert_eq!(g.grupo.marcas.len(),5);assert_eq!(g.medidas.len(),5);assert!(g.local.is_some());
        let a=g.medidas.iter().find(|x|x.id==id(32,0,1)).unwrap();
        let b=g.medidas.iter().find(|x|x.id==id(32,1,6)).unwrap();
        let n=g.medidas.iter().find(|x|x.id==id(33,0,9)).unwrap();
        assert_eq!(a.marca.i_fonte,Some(Duracao::de_femtossegundos(1_000_000_000_000)));
        assert_eq!(b.marca.i_fonte,Some(Duracao::de_femtossegundos(2_000_000_000_000)));
        assert_eq!(n.marca.i_fonte,None);assert_ne!(a.id,b.id);
        for &(a,b) in &g.relacoes_compativeis{assert_eq!(esc.projetar(&g.medidas[a].marca,&g.medidas[b].marca),RegiaoRelacional::Ril(g.local.unwrap()));}
        println!("S211 cinco marcas locais preservadas, ramos distintos e intervalo desconhecido mantido; sem contribuição ou nascimento Uint");
    }
}
