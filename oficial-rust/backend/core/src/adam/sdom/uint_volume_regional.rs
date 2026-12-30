//! S210: consulta conjunta para uma proposta de soma Uint em espaço
//! regional congelado. Ownership do CENTRO não é prova de volume.
//! A esfera de 15µm não pode ocupar voxel de outra unidade, inclusive
//! Upro que efetivamente cresceu. Nenhum endereço é escolhido aqui.
use crate::{Voxel,medidas::raiz_inteira_teto,espaco::influencia::Caixa};
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
use super::{malha_snapshot_indice::{MalhaRegionalIndexada,ErroIndiceMaterial},malha_volume_ril::{volume_uint_local,ErroVolumeMalha},
    ustr_volume_uint::VolumeCandidato,upro_material_dinamico::{MaterialUprosCandidato,ErroMapaUpro},
    upro_geometria::{TrechoUpro,ErroUproGeom},parametros::{UINT_DIAMETRO_PM,USTR_CREATION_RADIUS_PM}};
const R:i64=UINT_DIAMETRO_PM/2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroVolumeRegional{Indice(ErroIndiceMaterial),Ustr(ErroVolumeMalha),Upro(ErroMapaUpro),Geometria(ErroUproGeom),Capacidade}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum OwnerCentro{Lacuna,Unico{ustr:u64},Fronteira(Vec<u64>)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VolumeUpro{LivreQuantoUpros,Colisao{segmento:u64,voxel:Voxel},Indeterminado{segmento:u64}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConsultaRegional{pub owner:OwnerCentro,pub ustr:VolumeCandidato,pub upro:VolumeUpro}
fn q(a:Voxel,b:Voxel)->Option<u128>{
    let d=[a.x.abs_diff(b.x),a.y.abs_diff(b.y),a.z.abs_diff(b.z)];
    d.into_iter().try_fold(0u128,|x,k|x.checked_add(u128::from(k).pow(2)))
}
pub fn owner_centro(m:&MalhaRegionalIndexada,p:Voxel)->Result<OwnerCentro,ErroVolumeRegional>{
    // Mesmo alcance inicial de 25µm da definição de território,
    // não uma consulta de ocupação ou captação.
    let mut melhor=None;let mut ids=vec![];
    for (id,c) in m.centros_para_esfera(p,0).map_err(ErroVolumeRegional::Indice)?{
        let d=q(c,p).ok_or(ErroVolumeRegional::Capacidade)?;
        if d> (USTR_CREATION_RADIUS_PM as u128).pow(2){continue;}
        if melhor.is_none_or(|x|d<x){melhor=Some(d);ids.clear();ids.push(id);}else if melhor==Some(d){ids.push(id);}
    }
    Ok(match ids.len(){0=>OwnerCentro::Lacuna,1=>OwnerCentro::Unico{ustr:ids[0]},_=>OwnerCentro::Fronteira(ids)})
}
fn esfera_contem(c:Voxel,p:Voxel)->bool{q(c,p).is_some_and(|v|v<=(R as u128).pow(2))}
fn esfera_fora(c:Voxel,l:[i64;3],h:[i64;3])->bool{
    let v=[c.x,c.y,c.z];let d=std::array::from_fn::<_,3,_>(|k|if v[k]<l[k]{v[k].abs_diff(l[k])}else if v[k]>h[k]{v[k].abs_diff(h[k])}else{0});
    d.iter().any(|&x|x>R as u64)||d.into_iter().map(|x|u128::from(x).pow(2)).sum::<u128>()>(R as u128).pow(2)
}
fn vox(x:[i64;3])->Voxel{Voxel::novo(x[0],x[1],x[2])}
fn coords(x:Voxel)->[i64;3]{[x.x,x.y,x.z]}
/// Prova exata dos centros de voxel compartilhados com o cilindro.
fn intersecao(c:Voxel,t:TrechoUpro,max:u64)->Result<(Option<Voxel>,bool),ErroVolumeRegional>{
    let r=i64::try_from(raiz_inteira_teto(t.espessura().raio2_pm2())).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let (a,b)=(t.inicio(),t.fim());
    let l=coords(Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)).deslocar(-r,-r,-r).ok_or(ErroVolumeRegional::Capacidade)?);
    let h=coords(Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z)).deslocar(r,r,r).ok_or(ErroVolumeRegional::Capacidade)?);
    let c0=coords(c.deslocar(-R,-R,-R).ok_or(ErroVolumeRegional::Capacidade)?);let c1=coords(c.deslocar(R,R,R).ok_or(ErroVolumeRegional::Capacidade)?);
    let l=std::array::from_fn::<_,3,_>(|i|l[i].max(c0[i]));let h=std::array::from_fn::<_,3,_>(|i|h[i].min(c1[i]));
    if (0..3).any(|i|l[i]>h[i]){return Ok((None,false));}
    let mut pilha=vec![(l,h)];let mut n=0;
    while let Some((l,h))=pilha.pop(){
        if n>=max{return Ok((None,true));}n+=1;
        if esfera_fora(c,l,h)||t.caixa_fora(vox(l),vox(h)){continue;}
        let ds=std::array::from_fn::<_,3,_>(|i|h[i].abs_diff(l[i]));
        let m=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(l[i])+i128::from(ds[i]/2)).unwrap());let p=vox(m);
        if esfera_contem(c,p)&&t.contem(p).map_err(ErroVolumeRegional::Geometria)?{return Ok((Some(p),false));}
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|ds[i]).unwrap();let mut he=h;he[k]=m[k];let mut ld=l;ld[k]=m[k]+1;pilha.push((ld,h));pilha.push((l,he));
    }Ok((None,false))
}
pub fn volume_upros(m:&MaterialUprosCandidato,p:Voxel,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{
    let c=Caixa::ponto(p).expandir(R as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let mut pendente=None;
    for t in m.candidatos(c).map_err(ErroVolumeRegional::Upro)?{
        let (v,inc)=intersecao(p,t.trecho,max)?;
        if let Some(voxel)=v{return Ok(VolumeUpro::Colisao{segmento:t.id,voxel});}
        if inc&&pendente.is_none(){pendente=Some(t.id);}
    }
    Ok(match pendente{Some(segmento)=>VolumeUpro::Indeterminado{segmento},None=>VolumeUpro::LivreQuantoUpros})
}
pub fn consultar(m:&MalhaRegionalIndexada,upros:&MaterialUprosCandidato,lado:UtrdAuditiva,p:Voxel,max:u64)->Result<ConsultaRegional,ErroVolumeRegional>{
    Ok(ConsultaRegional{owner:owner_centro(m,p)?,ustr:volume_uint_local(m,lado,p).map_err(ErroVolumeRegional::Ustr)?,upro:volume_upros(upros,p,max)?})
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{upro_material_dinamico::SegmentoMaterial,upro_geometria::Espessura,
        malha_snapshot_ril::SnapshotMalhaCandidata,ustr_territorio_inicial::{TerritorioInicialCandidato,ConsultaTerritorio},ustr_lacuna::UstrPresente};
    #[test]
    fn s210_volume_uint_contra_upro_real(){
        let mut m=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        let tr=TrechoUpro::novo(Voxel::novo(-1_000_000,0,0),Voxel::novo(1_000_000,0,0),Espessura::inicial()).unwrap();
        m.inserir_confirmado(SegmentoMaterial{id:1,upro:2,ramo:0,trecho:tr},100_000).unwrap();
        let p=Voxel::novo(0,0,0);let e=volume_upros(&m,p,100_000).unwrap();
        let VolumeUpro::Colisao{segmento:1,voxel}=e else{panic!()};assert!(esfera_contem(p,voxel)&&tr.contem(voxel).unwrap());
        assert_eq!(volume_upros(&m,Voxel::novo(0,7_900_001,0),100_000).unwrap(),VolumeUpro::LivreQuantoUpros);
        assert_eq!(volume_upros(&m,p,0).unwrap(),VolumeUpro::Indeterminado{segmento:1});
        println!("S210 esfera Uint não ocupa volume da Upro; indeterminação não libera nascimento");
    }
    #[test]
    fn s210_owner_centro_snapshot_contra_territorio(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let t=TerritorioInicialCandidato::novo(z.centros().map(|(id,centro)|UstrPresente{id,centro}).collect()).unwrap();
        let m=MalhaRegionalIndexada::nova(z);let mut n=0;
        for (_,c) in m.snapshot().centros().step_by(4096){for p in [c,c.deslocar(14_000_000,14_000_000,0).unwrap(),c.deslocar(-25_000_000,7_000_000,0).unwrap()]{
            let a=match t.consultar(p){ConsultaTerritorio::Lacuna=>OwnerCentro::Lacuna,ConsultaTerritorio::Fronteira{ustrs}=>OwnerCentro::Fronteira(ustrs),ConsultaTerritorio::CobertoUnico{ustr,..}=>OwnerCentro::Unico{ustr}};
            assert_eq!(owner_centro(&m,p).unwrap(),a);n+=1;
        }}
        println!("S210 ownership do centro: {} posições iguais à referência exaustiva; não atribui dono/nascimento por si",n);
    }
}
