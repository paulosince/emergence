//! S191: testemunho de caminho extracelular direto entre a fonte
//! e a face receptora. Caixas só são declaradas vazias por predicado
//! de SEPARAÇÃO (cantos fora não bastam); subdividir e testar voxels
//! locais caso a prova falhe. Não certifica todas as trajetórias de
//! difusão nem crescimento posterior. Consulta relativa às Ustrs
//! iniciais e aos segmentos de Upro EXPLICITAMENTE fornecidos.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva};
use crate::adam::pcrt::dispersao::{FaceMaterial,RAIO_OPERACIONAL_PM};
use super::{malha_snapshot_indice::{FonteMaterialUstr,ErroFonteMaterial},malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},ustr_morfologia::{FormaUstr,Extremidade,ErroForma},
    ustr_ocupacao::{caixa_fora_soma,caixa_fora_frusto,OcupacaoCandidata},ustr_material_rede::USTR_FRONTEIRA_INICIAL,
    upro_geometria::{TrechoUpro,ErroUproGeom}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAcesso{Material(ErroFonteMaterial),Malha(ErroMalha),Forma(ErroForma),Upro(ErroUproGeom),Capacidade,Raio}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AcessoExtracelular{DiretoCertificado{caixas:u64},DiretoNaoCertificado}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn caixa_livre(fs:&[FormaUstr],upros:&[TrechoUpro],a:Voxel,b:Voxel)->bool{
    if !upros.iter().all(|t|t.caixa_fora(a,b)){return false;}
    for f in fs{
        let c=f.centro();if !caixa_fora_soma(c,a,b){return false;}
        for p in f.prolongamentos(){
            let n=match p.extremidade{Extremidade::Livre{ponta}=>delta(c,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)};
            if !caixa_fora_frusto(c,n,a,b){return false;}
        }
    }true
}
fn livre(fs:&[FormaUstr],upros:&[TrechoUpro],p:Voxel)->Result<bool,ErroAcesso>{
    for t in upros{if t.contem(p).map_err(ErroAcesso::Upro)?{return Ok(false);}}
    for f in fs{
        let(s,t)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroAcesso::Forma)?;
        if s!=OcupacaoCandidata::Fora||t.iter().any(|v|v.1!=OcupacaoCandidata::Fora){return Ok(false);}
    }Ok(true)
}
fn folha(fs:&[FormaUstr],upros:&[TrechoUpro],a:Voxel,b:Voxel)->Result<bool,ErroAcesso>{
    let mut pts=vec![];for x in a.x.min(b.x)..=a.x.max(b.x){for y in a.y.min(b.y)..=a.y.max(b.y){for z in a.z.min(b.z)..=a.z.max(b.z){
        let p=Voxel::novo(x,y,z);if livre(fs,upros,p)?{pts.push(p);}
    }}}
    let mut vistos=vec![a];let mut i=0;while i<vistos.len(){let p=vistos[i];i+=1;if p==b{return Ok(true);}
        for &q in &pts{if !vistos.contains(&q)&&p.x.abs_diff(q.x)+p.y.abs_diff(q.y)+p.z.abs_diff(q.z)==1{vistos.push(q);}}
    }Ok(false)
}
pub fn certificar_direto(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,fonte:FaceMaterial,receptor:FaceMaterial,upros:&[TrechoUpro])->Result<AcessoExtracelular,ErroAcesso>{
    let a=fonte.exterior;let b=receptor.exterior;
    let d=delta(a,b);if d.iter().map(|x|x*x).sum::<i128>()>(RAIO_OPERACIONAL_PM as i128).pow(2){return Err(ErroAcesso::Raio);}
    // Todo centro do caminho digital fica na caixa a..b, a <= r
    // da fonte (cada componente permanece entre extremos). Busca
    // de matéria conservadora, não uma região de influência.
    let fs=m.formas_relevantes(lado,a,RAIO_OPERACIONAL_PM as i64+2).map_err(ErroAcesso::Material)?.into_iter().map(|(_,f)|f).collect::<Vec<_>>();
    if !livre(&fs,upros,a)?||!livre(&fs,upros,b)?{return Ok(AcessoExtracelular::DiretoNaoCertificado);}
    let mut pilha=vec![(a,b)];let mut caixas=0;
    while let Some((a,b))=pilha.pop(){
        caixas+=1;if caixas>1_000_000{return Ok(AcessoExtracelular::DiretoNaoCertificado);}
        if caixa_livre(&fs,upros,a,b){continue;}
        if a.x.abs_diff(b.x).max(a.y.abs_diff(b.y)).max(a.z.abs_diff(b.z))<=1{
            if !folha(&fs,upros,a,b)?{return Ok(AcessoExtracelular::DiretoNaoCertificado);}continue;
        }
        let m=|x:i64,y:i64|i64::try_from((i128::from(x)+i128::from(y))/2).unwrap();
        let p=Voxel::novo(m(a.x,b.x),m(a.y,b.y),m(a.z,b.z));
        if p==a||p==b||!livre(&fs,upros,p)?{return Ok(AcessoExtracelular::DiretoNaoCertificado);}
        pilha.push((a,p));pilha.push((p,b));
    }Ok(AcessoExtracelular::DiretoCertificado{caixas})
}
