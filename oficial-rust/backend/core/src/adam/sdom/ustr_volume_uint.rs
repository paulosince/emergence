//! S120: certificado conservador de volume de soma Uint contra formas
//! materiais candidatas de Ustr. Não confunde ownership, capacidade e
//! espaço livre. Conflito exige um VOXEL INTEIRO testemunhado como ocupado
//! por ambas as formas; não inferir colisão discreta de mera tangência
//! analítica. Se a prova de afastamento falhar e não houver testemunho,
//! retornar Indeterminado, não permitir nascimento.
use crate::Voxel;
use super::{parametros::{UINT_DIAMETRO_PM,USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_BASE_DIAM_PM,USTR_CREATION_RADIUS_PM},
    ustr_mapa_formas::MapaFormasCandidato,ustr_morfologia::{FormaUstr,Extremidade,ErroForma},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::{classificar_soma,OcupacaoCandidata}};
const RU:i128=(UINT_DIAMETRO_PM/2) as i128;
const RS:i128=(USTR_DIAMETRO_PM/2) as i128;
const RB:i128=(USTR_PROTUBERANCIA_BASE_DIAM_PM/2) as i128;
const AL:i128=USTR_CREATION_RADIUS_PM as i128;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ParteUstr{Soma,Prolongamento(u8)}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum VolumeCandidato{
    LivreQuantoAsUstrsCandidatas,
    ColisaoCertificada{ustr:u64,parte:ParteUstr,voxel:Voxel},
    Indeterminado{ustrs:Vec<u64>},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroVolume{Forma(ErroForma),Limite}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn uint_ocupa(c:Voxel,p:Voxel)->bool{
    let d=delta(c,p);d.iter().all(|x|x.abs()<=RU)&&dot(d,d)<=RU*RU
}
fn vizinhanca(base:[i128;3])->impl Iterator<Item=Voxel>{
    (-1i128..=1).flat_map(move|x|(-1i128..=1).flat_map(move|y|(-1i128..=1).filter_map(move|z|{
        Some(Voxel::novo(i64::try_from(base[0]+x).ok()?,i64::try_from(base[1]+y).ok()?,i64::try_from(base[2]+z).ok()?))
    })))
}
fn coords(c:Voxel)->[i128;3]{[i128::from(c.x),i128::from(c.y),i128::from(c.z)]}
fn eixo(c:Voxel,e:Extremidade)->[i128;3]{
    match e{Extremidade::Livre{ponta}=>delta(c,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)}
}
/// Distância² do centro da Uint (em coordenadas dobradas) ao segmento
/// radial 0..n, como fração numerador/denominador. Projeção exata.
/// A cápsula de raio RB contém todo frusto, inclusive a base; se a
/// esfera de raio RU não alcança nem a cápsula, não há colisão com
/// material discreto daquele frusto. Não usar cápsula para afirmar
/// colisão: procurar testemunho inteiro com o classificador S103/S112.
fn segmento(w:[i128;3],n:[i128;3])->(i128,i128,i128){
    let nn=dot(n,n);let h=dot(w,n);
    if h<=0{(dot(w,w),1,0)}
    else if h>=nn{let d=std::array::from_fn::<_,3,_>(|i|w[i]-n[i]);(dot(d,d),1,nn)}
    else{(dot(w,w)*nn-h*h,nn,h)}
}
fn colisao_forma(f:&FormaUstr,c:Voxel)->Result<(Option<(ParteUstr,Voxel)>,bool),ErroVolume>{
    let a=f.centro();let d=delta(a,c);
    if d.iter().any(|x|x.abs()>AL+RU)||dot(d,d)>(AL+RU)*(AL+RU){return Ok((None,false));}
    let mut inc=false;
    if dot(d,d)<=(RS+RU)*(RS+RU){
        // Ponto ponderado entre centros + pequena vizinhança, depois
        // pertença EXATA ao voxel de ambas as esferas. Não usar ponto
        // fracionário como célula material.
        let base=std::array::from_fn::<_,3,_>(|i|coords(a)[i]+(d[i]*RS).div_euclid(RS+RU));
        for v in vizinhanca(base){
            if uint_ocupa(c,v)&&classificar_soma(a,v)==OcupacaoCandidata::Dentro{return Ok((Some((ParteUstr::Soma,v)),false));}
        }
        inc=true;
    }
    let w=d.map(|x|2*x);
    for p in f.prolongamentos(){
        let n=eixo(a,p.extremidade);let nn=dot(n,n);
        let (num,den,h)=segmento(w,n);
        if num>4*(RU+RB)*(RU+RB)*den{continue;}
        // Procurar célula da forma perto do ponto mais próximo do eixo
        // (a forma interna radial inclui soma/frusto). Só se classificador
        // confirmar ESTA identidade de prolongamento há testemunho.
        let base=std::array::from_fn::<_,3,_>(|i|coords(a)[i]+(n[i]*h).div_euclid(2*nn));
        for v in vizinhanca(base){
            if !uint_ocupa(c,v){continue;}
            let (_,ps)=f.material(v,USTR_FRONTEIRA_INICIAL).map_err(ErroVolume::Forma)?;
            if ps.iter().any(|(id,r)|*id==p.id&&*r==OcupacaoCandidata::Dentro){
                return Ok((Some((ParteUstr::Prolongamento(p.id),v)),false));
            }
        }
        inc=true;
    }
    Ok((None,inc))
}
/// Verificar todas as formas presentes no mapa candidato. O retorno livre
/// é relativo APENAS às Ustrs incluídas; outros Uints, Upros, fronteiras
/// do Sdom e criação real exigem seus próprios predicados.
pub fn consultar_volume_uint(mapa:&MapaFormasCandidato,centro:Voxel)->Result<VolumeCandidato,ErroVolume>{
    let mut inc=Vec::new();
    for id in mapa.ids(){
        let f=mapa.forma(id).ok_or(ErroVolume::Limite)?;
        let (col,duvida)=colisao_forma(f,centro)?;
        if let Some((parte,voxel))=col{return Ok(VolumeCandidato::ColisaoCertificada{ustr:id,parte,voxel});}
        if duvida{inc.push(id);}
    }
    Ok(if inc.is_empty(){VolumeCandidato::LivreQuantoAsUstrsCandidatas}else{VolumeCandidato::Indeterminado{ustrs:inc}})
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_morfologia::Prolongamento;
    fn forma(c:Voxel)->FormaUstr{
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:c.deslocar(v[0],v[1],v[2]).unwrap()}}).collect()).unwrap()
    }
    #[test]
    fn volume_fisico_separado_da_posicao_do_owner(){
        let f=forma(Voxel::novo(0,0,0));let mapa=MapaFormasCandidato::novo(vec![(7,f)],25_000_000,1000).unwrap();
        let c=Voxel::novo(0,0,0);
        assert!(matches!(consultar_volume_uint(&mapa,c).unwrap(),VolumeCandidato::ColisaoCertificada{ustr:7,parte:ParteUstr::Soma,..}));
        let p=Voxel::novo(20_000_000,0,0);
        let VolumeCandidato::ColisaoCertificada{ustr:7,parte:ParteUstr::Prolongamento(0),voxel}=consultar_volume_uint(&mapa,p).unwrap()else{panic!("sem testemunho");};
        assert!(uint_ocupa(p,voxel));assert_eq!(mapa.consultar(voxel).unwrap().unico().unwrap().unidade,7);
        assert_eq!(consultar_volume_uint(&mapa,Voxel::novo(100_000_000,0,0)),Ok(VolumeCandidato::LivreQuantoAsUstrsCandidatas));
        assert_eq!(consultar_volume_uint(&mapa,Voxel::novo(i64::MAX,i64::MIN,0)),Ok(VolumeCandidato::LivreQuantoAsUstrsCandidatas));
        println!("S120 colisao_soma_e_prolongamento_com_voxel_testemunhado");
    }
    #[test]
    fn fronteira_da_capsula_nao_e_afirmacao_de_colisao(){
        let f=forma(Voxel::novo(0,0,0));
        let c=Voxel::novo(21_000_000,7_625_001,0);
        // Um pm além do raio Uint + raio da ponta não basta para provar
        // disjunção da cápsula de RAIO BASE; a forma real pode estar livre.
        let (w,inc)=colisao_forma(&f,c).unwrap();
        assert!(w.is_none()&&inc);
    }
}
