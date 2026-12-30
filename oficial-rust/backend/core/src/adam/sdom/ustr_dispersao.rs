//! S119: contrato entre transporte material e dispersão extrarrede.
//! Atingir o terminal permite requisitar liberação; não gera quantidade,
//! molécula, velocidade exterior, destino Uint ou raio de influência.
//! S81/S114: superfície exposta da extremidade e ambiente são outro
//! mecanismo. O voxel de referência do trilho não é automaticamente
//! o ponto de emissão, sobretudo quando há uma junção.
use crate::{Instante,Voxel};
use super::{ustr_trilhos::PontaRef,ustr_morfologia::Extremidade,ustr_encaminhamento::Sinal,
    ustr_mapa_formas::{MapaFormasCandidato,ErroMapaFormas}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RequisicaoDispersao{
    pub fonte:PontaRef,
    pub sinal:Sinal,
    pub instante:Instante,
    pub centro_soma:Voxel,
    pub geometria_terminal:Extremidade,
    pub voxel_referencia:Voxel,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceCandidata{pub material:Voxel,pub exterior:Voxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSuperficie{Mapa(ErroMapaFormas),FonteNaoExclusiva,LimiteEspacial}
/// Consulta LOCAL de faces de uma célula candidata da fonte. Ainda não
/// classifica toda a área terminal, nem é emissão. O modelo de material
/// Ustr não contém outros corpos (Uint/Upro), portanto "sem Ustr" é só
/// candidato de espaço extracelular, jamais uma autorização de dispersão.
pub fn faces_sem_material_ustr(mapa:&MapaFormasCandidato,fonte:PontaRef,p:Voxel)->Result<Vec<FaceCandidata>,ErroSuperficie>{
    let r=mapa.consultar(p).map_err(ErroSuperficie::Mapa)?;
    if !r.unico().is_some_and(|u|u.unidade==fonte.ustr&&u.prolongamentos.contains(&fonte.prolongamento)){return Err(ErroSuperficie::FonteNaoExclusiva);}
    let mut f=Vec::new();
    for (x,y,z) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
        let q=p.deslocar(x,y,z).ok_or(ErroSuperficie::LimiteEspacial)?;
        let n=mapa.consultar(q).map_err(ErroSuperficie::Mapa)?;
        if n.certos.is_empty()&&n.indeterminados.is_empty(){f.push(FaceCandidata{material:p,exterior:q});}
    }
    Ok(f)
}
