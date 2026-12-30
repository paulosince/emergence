//! S194: plano de trilhos da malha inicial arquivada, consultável
//! por região material sem construir milhões de objetos no motor.
//! O snapshot já contém todas as identidades/contatos. Cache de
//! leitura não cria enlace nem altera dinâmica, e não re-sorteia.
use std::{cell::RefCell,collections::BTreeMap};
use crate::{Voxel,Duracao};
use super::{malha_snapshot_ril::{SnapshotMalhaCandidata,ErroSnapshot},ustr_morfologia::{FormaUstr,Extremidade},
    ustr_trilhos::PontaRef,ustr_transporte_candidato::{TrilhoMedido,RegraTempo},
    ustr_trilho_material::{certificar,ErroCertificado},ustr_tempo::{medir_segmento,MedidaSegmento,ErroAtraso},
    ustr_captacao_material::{certificar as certificar_captacao,ChegadaAoSomaCertificada,SuperficieUstr,ErroCaptacao}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPlanoRegional{Snapshot(ErroSnapshot),Ausente,Incompativel,Trilho(ErroCertificado),Atraso(ErroAtraso),Captacao(ErroCaptacao)}
fn tempo(m:MedidaSegmento,r:RegraTempo)->Duracao{match r{RegraTempo::TetoGeometricoDiretoFs=>m.atraso_geometrico_direto,RegraTempo::TetoPorPmS37=>m.atraso_geometrico_teto_pm}}
pub struct PlanoRegionalCandidato{malha:SnapshotMalhaCandidata,regra:RegraTempo,cache:RefCell<BTreeMap<PontaRef,TrilhoMedido>>}
impl PlanoRegionalCandidato{
    pub fn novo(malha:SnapshotMalhaCandidata,regra:RegraTempo)->Self{Self{malha,regra,cache:RefCell::new(BTreeMap::new())}}
    pub fn quantidade(&self)->usize{self.malha.quantidade()}
    pub fn existe(&self,id:u64)->bool{self.malha.centro(id).is_some()}
    pub fn forma(&self,id:u64)->Result<FormaUstr,ErroPlanoRegional>{self.malha.forma(id).map_err(ErroPlanoRegional::Snapshot)}
    pub fn pontas(&self,id:u64)->Result<Vec<PontaRef>,ErroPlanoRegional>{
        if !self.existe(id){return Err(ErroPlanoRegional::Ausente);}
        Ok((0..14).map(|p|PontaRef{ustr:id,prolongamento:p}).collect())
    }
    pub fn trilho(&self,p:PontaRef)->Result<TrilhoMedido,ErroPlanoRegional>{
        if let Some(&t)=self.cache.borrow().get(&p){return Ok(t);}
        let f=self.forma(p.ustr)?;
        let ext=f.prolongamentos().iter().find(|x|x.id==p.prolongamento).ok_or(ErroPlanoRegional::Ausente)?.extremidade;
        let j=self.malha.ligacao(p.ustr,p.prolongamento).map_err(ErroPlanoRegional::Snapshot)?;
        let (terminal,juncao)=match(ext,j){
            (Extremidade::Livre{ponta},None)=>(ponta,None),
            (Extremidade::ContatoCandidato{vizinho},Some(l))=>{
                if self.malha.centro(l.b)!=Some(vizinho){return Err(ErroPlanoRegional::Incompativel);}
                let t=tempo(medir_segmento(l.va,l.vb).map_err(ErroPlanoRegional::Atraso)?,self.regra);
                (l.va,Some((PontaRef{ustr:l.b,prolongamento:l.pb},t)))
            },
            _=>return Err(ErroPlanoRegional::Incompativel),
        };
        certificar(&f,p.prolongamento,terminal).map_err(ErroPlanoRegional::Trilho)?;
        let t=TrilhoMedido{ponta:p,terminal,centro_soma:f.centro(),geometria_terminal:ext,
            duracao:tempo(medir_segmento(f.centro(),terminal).map_err(ErroPlanoRegional::Atraso)?,self.regra),juncao};
        self.cache.borrow_mut().insert(p,t);Ok(t)
    }
    /// Trajeto da superfície física até o soma pela mesma régua
    /// aprovada; não declara que pacote extracelular a alcançou.
    pub fn caminho_captacao(&self,id:u64,p:Voxel,parte:SuperficieUstr)->Result<ChegadaAoSomaCertificada,ErroPlanoRegional>{
        let f=self.forma(id)?;let mut c=certificar_captacao(&f,p,parte).map_err(ErroPlanoRegional::Captacao)?;
        c.atraso=tempo(medir_segmento(c.receptor,c.soma).map_err(ErroPlanoRegional::Atraso)?,self.regra);Ok(c)
    }
    pub fn cache_len(&self)->usize{self.cache.borrow().len()}
}
