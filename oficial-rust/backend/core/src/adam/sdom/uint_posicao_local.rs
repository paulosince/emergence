//! S218: busca do centro material livre mais próximo da mediadora,
//! dentro da região RIL efetivamente observada. Não predefine Uint.
//! Busca inteira por caixas ordenadas pela menor distância geométrica
//! possível. Testemunho de voxel ocupado pode excluir TODOS os
//! centros de uma caixa se suas esferas o incluírem. Candidato
//! encontrado sem provar que não há mais próximo é PENDENTE.
use std::{cmp::Reverse,collections::BinaryHeap};
use crate::{Voxel,espaco::influencia::Caixa,adam::transducao::transdutor_candidato::UtrdAuditiva};
use super::{uint_volume_regional::{consultar,ConsultaRegional,ErroVolumeRegional,OwnerCentro,VolumeUpro},ustr_volume_uint::VolumeCandidato,
    malha_snapshot_indice::MalhaRegionalIndexada,upro_material_dinamico::MaterialUprosCandidato,
    uint_material_candidato::{SomaUintCandidata,comparar,Par},ril_campo::{CampoRilCandidato,CelulaRil,ErroCarta},parametros::UINT_DIAMETRO_PM};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPesquisaVolume{Capacidade,Carta(ErroCarta),Volume(ErroVolumeRegional)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AvaliacaoCentro{Livre{owner:u64},Ocupado{voxel:Voxel},Indeterminado}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CentroLivre{pub centro:Voxel,pub owner:u64,pub distancia2_pm:u128}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ResultadoPesquisaVolume{pub mais_proximos:Vec<CentroLivre>,pub exato:bool,pub caixas:u64,pub menor_pendente:Option<u128>}
fn xyz(x:Voxel)->[i64;3]{[x.x,x.y,x.z]}
fn v(x:[i64;3])->Voxel{Voxel::novo(x[0],x[1],x[2])}
fn dist2(a:Voxel,b:Voxel)->Result<u128,ErroPesquisaVolume>{
    xyz(a).into_iter().zip(xyz(b)).try_fold(0u128,|s,(a,b)|s.checked_add(u128::from(a.abs_diff(b)).pow(2)).ok_or(ErroPesquisaVolume::Capacidade))
}
fn vizinho(o:Voxel,l:[i64;3],h:[i64;3])->Voxel{let n=xyz(o);v(std::array::from_fn(|i|n[i].clamp(l[i],h[i])))}
fn exclui_por_voxel(l:[i64;3],h:[i64;3],w:Voxel,r:u64)->bool{
    let a=xyz(w);let d=std::array::from_fn::<_,3,_>(|i|a[i].abs_diff(l[i]).max(a[i].abs_diff(h[i])));
    d.iter().all(|&x|x<=r)&&d.into_iter().map(|x|u128::from(x).pow(2)).sum::<u128>()<=u128::from(r).pow(2)
}
/// 'pode' é predicado conservador de região; 'dentro' é classificador
/// exato de ponto. 'material' deve incluir todos os tipos de unidade
/// presentes no instante. Raio é parâmetro do corpo, não do índice.
pub fn buscar<F,G,H>(origem:Voxel,dominio:Caixa,r:u64,limite:u64,mut pode:F,mut dentro:G,mut material:H)->Result<ResultadoPesquisaVolume,ErroPesquisaVolume>
where F:FnMut(Caixa)->Result<bool,ErroPesquisaVolume>,G:FnMut(Voxel)->Result<bool,ErroPesquisaVolume>,H:FnMut(Voxel)->Result<AvaliacaoCentro,ErroPesquisaVolume>{
    let l=xyz(dominio.min());let h=xyz(dominio.max());let mut fila=BinaryHeap::new();
    fila.push(Reverse((dist2(origem,vizinho(origem,l,h))?,l,h)));
    let(mut melhor,mut mais,mut pendente,mut caixas)=(None::<u128>,Vec::new(),None::<u128>,0u64);
    while let Some(Reverse((d,l,h)))=fila.pop(){
        if melhor.is_some_and(|x|d>x){break;}
        if caixas>=limite{pendente=Some(pendente.map_or(d,|x|x.min(d)));break;}caixas+=1;
        let c=Caixa::nova(v(l),v(h)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        if !pode(c)?{continue;}
        let q=vizinho(origem,l,h);
        if dentro(q)?{
            match material(q)?{
                AvaliacaoCentro::Livre{owner}=>{
                    if melhor.is_none_or(|x|d<x){melhor=Some(d);mais.clear();}
                    mais.push(CentroLivre{centro:q,owner,distancia2_pm:d});
                    // q é o único minimizador inteiro desta caixa:
                    // outros centros da mesma caixa são estritamente mais longe.
                    continue;
                },
                AvaliacaoCentro::Ocupado{voxel}=>{if exclui_por_voxel(l,h,voxel,r){continue;}},
                AvaliacaoCentro::Indeterminado=>{if l==h{pendente=Some(pendente.map_or(d,|x|x.min(d)));continue;}},
            }
        }
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|h[i].abs_diff(l[i])).unwrap();
        let m=i64::try_from(i128::from(l[k])+i128::from(h[k].abs_diff(l[k])/2)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let(mut h1,mut l2)=(h,l);h1[k]=m;l2[k]=m+1;
        for (l,h) in [(l,h1),(l2,h)]{
            let d=dist2(origem,vizinho(origem,l,h))?;
            if melhor.is_none_or(|m|d<=m){fila.push(Reverse((d,l,h)));}
        }
    }
    mais.sort_unstable_by_key(|x|xyz(x.centro));mais.dedup();
    let exato=pendente.is_none_or(|p|melhor.is_some_and(|m|p>m));
    Ok(ResultadoPesquisaVolume{mais_proximos:mais,exato,caixas,menor_pendente:pendente})
}
fn avaliar(c:ConsultaRegional,centro:Voxel,uints:&[SomaUintCandidata])->AvaliacaoCentro{
    if let VolumeCandidato::ColisaoCertificada{voxel,..}=c.ustr{return AvaliacaoCentro::Ocupado{voxel};}
    if let VolumeUpro::Colisao{voxel,..}=c.upro{return AvaliacaoCentro::Ocupado{voxel};}
    let mut inc=false;
    for u in uints{match comparar(centro,u.centro){Par::Colisao(voxel)=>return AvaliacaoCentro::Ocupado{voxel},Par::Indeterminado=>inc=true,Par::Livre=>{}}}
    if inc||c.ustr!=VolumeCandidato::LivreQuantoAsUstrsCandidatas||c.upro!=VolumeUpro::LivreQuantoUpros{return AvaliacaoCentro::Indeterminado;}
    match c.owner{OwnerCentro::Unico{ustr}=>AvaliacaoCentro::Livre{owner:ustr},_=>AvaliacaoCentro::Indeterminado}
}
pub fn pesquisar_ril(m:&MalhaRegionalIndexada,upros:&MaterialUprosCandidato,uints:&[SomaUintCandidata],lado:UtrdAuditiva,mediadora:u64,campo:&CampoRilCandidato,celula:CelulaRil,limite:u64,max_caixas_material:u64)->Result<ResultadoPesquisaVolume,ErroPesquisaVolume>{
    let origem=m.snapshot().centro(mediadora).ok_or(ErroPesquisaVolume::Capacidade)?;
    let Some(dominio)=campo.caixa_celula(celula).map_err(ErroPesquisaVolume::Carta)?else{return Ok(ResultadoPesquisaVolume{mais_proximos:vec![],exato:true,caixas:0,menor_pendente:None});};
    buscar(origem,dominio,(UINT_DIAMETRO_PM/2) as u64,limite,
        |b|campo.caixa_pode_ter_celula(celula,b).map_err(ErroPesquisaVolume::Carta),
        |p|Ok(campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?==Some(celula)),
        |p|Ok(avaliar(consultar(m,upros,lado,p,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?,p,uints)))
}
/// S351: volumes de busca constitutiva leem o mesmo relógio e
/// mapa material misto. Não liberar soma só porque espaço está
/// vazio no índice legado de cilindros confirmados.
#[cfg(feature="certificacao-numerica")]
pub fn pesquisar_ril_misto(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,uints:&[SomaUintCandidata],lado:UtrdAuditiva,mediadora:u64,campo:&CampoRilCandidato,celula:CelulaRil,t:crate::Instante,limite:u64,max_caixas_material:u64)->Result<ResultadoPesquisaVolume,ErroPesquisaVolume>{
    let origem=m.snapshot().centro(mediadora).ok_or(ErroPesquisaVolume::Capacidade)?;
    let Some(dominio)=campo.caixa_celula(celula).map_err(ErroPesquisaVolume::Carta)?else{return Ok(ResultadoPesquisaVolume{mais_proximos:vec![],exato:true,caixas:0,menor_pendente:None});};
    buscar(origem,dominio,(UINT_DIAMETRO_PM/2) as u64,limite,
        |b|campo.caixa_pode_ter_celula(celula,b).map_err(ErroPesquisaVolume::Carta),
        |p|Ok(campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?==Some(celula)),
        |p|Ok(avaliar(super::uint_volume_regional::consultar_misto(m,reg,lado,p,t,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?,p,uints)))
}


/// S421: se a distância dos centros é <= r_ustr+r_uint-2pm,
/// há um voxel compartilhado: escolha racional no segmento
/// entre centros na proporção (r_ustr−1):(r_uint−1);
/// distâncias aos centros <= raios−1; arredondamento a um
/// centro de voxel inteiro desloca no máximo sqrt(3)/2<1pm.
/// Logo as duas esferas discretas têm interseção. Não usar
/// a tangência contínua como prova nem supor a recíproca.
/// A cota vale para TODA caixa se todos os seus vértices
/// estiverem dentro do raio inferior de conflito.
#[cfg(feature="certificacao-numerica")]
fn soma_ustr_impossibilita_caixa(ustr:Voxel,c:Caixa,r_ustr:u64,r_uint:u64)->bool{
    let Some(r)=r_ustr.checked_add(r_uint).and_then(|v|v.checked_sub(2)) else{return false;};
    if r_ustr<1||r_uint<1{return false;}
    exclui_por_voxel(xyz(c.min()),xyz(c.max()),ustr,r)
}
/// S417: consulta exclusivamente material na célula da demanda
/// cujo relógio dependente venceu. O instante inferior é só ponto
/// de LEITURA de matéria, autorizado pela prova de estabilidade de
/// toda a envolvente das esferas possíveis; não é quantum do evento.
#[cfg(feature="certificacao-numerica")]
fn caixa_corpos_possiveis(dominio:Caixa)->Result<Caixa,ErroPesquisaVolume>{
    let r=UINT_DIAMETRO_PM/2;
    let l=dominio.min().deslocar(-r,-r,-r).ok_or(ErroPesquisaVolume::Capacidade)?;
    let h=dominio.max().deslocar(r,r,r).ok_or(ErroPesquisaVolume::Capacidade)?;
    Caixa::nova(l,h).map_err(|_|ErroPesquisaVolume::Capacidade)
}
#[cfg(feature="certificacao-numerica")]
pub(super) fn pesquisar_ril_misto_intervalar(
    m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    lado:UtrdAuditiva,mediadora:u64,campo:&CampoRilCandidato,celula:CelulaRil,
    li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,limite:u64,max_caixas_material:u64
)->Result<Option<ResultadoPesquisaVolume>,ErroPesquisaVolume>{
    if li.minimo>li.maximo{return Err(ErroPesquisaVolume::Capacidade);}
    let Some(c)=campo.caixa_celula(celula).map_err(ErroPesquisaVolume::Carta)?else{
        return Ok(Some(ResultadoPesquisaVolume{mais_proximos:vec![],exato:true,caixas:0,menor_pendente:None}));
    };
    let corpos=caixa_corpos_possiveis(c)?;
    // A primeira consulta não tem outras Uints. A estática das
    // Ustrs e a não existência de efeito material concorrente são
    // guardas adicionais do motor antes de entrar nesta função.
    if !reg.material_estavel_em_caixa(corpos,li.minimo,li.maximo)
        .map_err(|e|ErroPesquisaVolume::Volume(ErroVolumeRegional::Crescimento(e)))?{return Ok(None);}
    let origem=m.snapshot().centro(mediadora).ok_or(ErroPesquisaVolume::Capacidade)?;
    let r=(UINT_DIAMETRO_PM/2) as u64;
    let ru=(super::parametros::USTR_DIAMETRO_PM/2) as u64;
    // O soma real da mediadora ocupa sua esfera pela regra
    // classificar_soma; mesmo que seu voxel tenha outro dono,
    // matéria compartilhada continua impedindo a nova Uint.
    println!("S421 domínio real {:?}, origem {:?}, cota de colisão garantida {}pm",c,origem,ru+r-2);
    buscar(origem,c,r,limite,
        |b|{if soma_ustr_impossibilita_caixa(origem,b,ru,r){Ok(false)}else{campo.caixa_pode_ter_celula(celula,b).map_err(ErroPesquisaVolume::Carta)}},
        |p|Ok(campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?==Some(celula)),
        |p|Ok(avaliar(super::uint_volume_regional::consultar_misto(m,reg,lado,p,li.minimo,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?,p,&[]))).map(Some)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s421_cota_discreta_de_colisao_verificada_por_voxels(){
        let o=Voxel::novo(0,0,0);let mut n=0;
        for a in 1..=4u64{for b in 1..=4u64{
            let r=(a+b-2) as i64;
            for x in -r..=r{for y in -r..=r{for z in -r..=r{
                let p=Voxel::novo(x,y,z);
                if !soma_ustr_impossibilita_caixa(o,Caixa::ponto(p),a,b){continue;}
                // Testemunho discreto independente: varrer a esfera
                // menor. Não usa a fórmula geométrica testada.
                let mut w=false;
                let ai=a as i64;
                'prova:for qx in -ai..=ai{for qy in -ai..=ai{for qz in -ai..=ai{
                    let q=Voxel::novo(qx,qy,qz);
                    if dist2(o,q).unwrap()<=u128::from(a).pow(2)&&dist2(p,q).unwrap()<=u128::from(b).pow(2){w=true;break 'prova;}
                }}}
                assert!(w);n+=1;
            }}}
        }}
        let r=11_499_998i64;
        assert!(soma_ustr_impossibilita_caixa(o,Caixa::ponto(Voxel::novo(r,0,0)),4_000_000,7_500_000));
        assert!(!soma_ustr_impossibilita_caixa(o,Caixa::ponto(Voxel::novo(r+1,0,0)),4_000_000,7_500_000));
        let b=Caixa::nova(Voxel::novo(-1,-1,-1),Voxel::novo(1,1,1)).unwrap();
        assert!(soma_ustr_impossibilita_caixa(o,b,3,3));
        println!("S421 {n} centros com interseção garantida cotejados por busca de voxel independente; cota 2pm segura, não regra de contato");
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s417_dominio_material_inclui_todo_corpo_um_pm(){
        let d=Caixa::nova(Voxel::novo(1,2,3),Voxel::novo(4,5,6)).unwrap();
        let x=caixa_corpos_possiveis(d).unwrap();let r=UINT_DIAMETRO_PM/2;
        assert_eq!(x.min(),Voxel::novo(1-r,2-r,3-r));
        assert_eq!(x.max(),Voxel::novo(4+r,5+r,6+r));
        assert_eq!(caixa_corpos_possiveis(Caixa::nova(Voxel::novo(i64::MIN,0,0),Voxel::novo(i64::MIN,0,0)).unwrap()),Err(ErroPesquisaVolume::Capacidade));
        println!("S417 envolvente completa de corpos possíveis, fronteira de 1pm e overflow");
    }
    #[test]
    fn s218_busca_exata_contra_varredura_sem_eixo_privilegiado(){
        let o=Voxel::novo(0,0,0);let r=3;let dominio=Caixa::nova(Voxel::novo(-5,-5,-5),Voxel::novo(5,5,5)).unwrap();
        let bloqueados=[o,Voxel::novo(0,0,3),Voxel::novo(0,0,-3)];
        let mat=|p:Voxel|->Result<AvaliacaoCentro,ErroPesquisaVolume>{
            for w in bloqueados{if dist2(p,w)?<=u128::from(r).pow(2){return Ok(AvaliacaoCentro::Ocupado{voxel:w});}}
            Ok(AvaliacaoCentro::Livre{owner:1})
        };
        let x=buscar(o,dominio,r,10000,|_|Ok(true),|_|Ok(true),mat).unwrap();assert!(x.exato);
        let mut b=vec![];
        for x in -5..=5{for y in -5..=5{for z in -5..=5{let p=Voxel::novo(x,y,z);if let AvaliacaoCentro::Livre{owner}=mat(p).unwrap(){b.push(CentroLivre{centro:p,owner,distancia2_pm:dist2(o,p).unwrap()});}}}}
        let menor=b.iter().map(|x|x.distancia2_pm).min().unwrap();b.retain(|x|x.distancia2_pm==menor);b.sort_unstable_by_key(|x|xyz(x.centro));assert_eq!(x.mais_proximos,b);
        let y=buscar(o,dominio,r,1,|_|Ok(true),|_|Ok(true),mat).unwrap();assert!(!y.exato);
        // Uma posição indecidida mais próxima não pode ser ignorada
        // para declarar uma candidata mais distante a "mais próxima".
        let z=buscar(o,dominio,r,10000,|_|Ok(true),|_|Ok(true),|p|if p==o{Ok(AvaliacaoCentro::Indeterminado)}else{Ok(AvaliacaoCentro::Livre{owner:1})}).unwrap();assert!(!z.exato);
        println!("S218 {} centros mais próximos empatados, caixa exclui por voxel real, orçamento ou indeterminação não autoriza nascimento",b.len());
    }
}
