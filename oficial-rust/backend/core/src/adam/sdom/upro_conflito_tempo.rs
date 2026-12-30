//! S204: primeiro conflito MATERIAL de dois avanços simultâneos.
//! Um trecho planejado não ocupa o espaço inteiro antes do crescimento.
//! Dentro de um horizonte em que os dois movimentos foram preparados,
//! prefixos de cilindros com direção fixa são monótonos. A primeira
//! colisão é observada no primeiro quantum comum em que ambos ocupam
//! um mesmo voxel, sem desempate por ID/ordem de processamento.
use crate::{Instante,Voxel};
use super::{upro_avanco_tempo::{AvancoLocalGuardado,ErroAvanco},
    upro_geometria::{TrechoUpro,Espessura,ErroUproGeom},upro_material_dinamico::{intersecao,Intersecao,ErroMapaUpro}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroConflitoTempo{Avanco(ErroAvanco),Material(ErroMapaUpro),Geometria(ErroUproGeom),Causalidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ConflitoTempo{SemHorizonteComum,LivreAte{instante:Instante},Primeiro{instante:Instante,voxel:Voxel},Indeterminado{desde:Instante}}
fn prefixo(a:&AvancoLocalGuardado,t:Instante,e:Espessura)->Result<Option<TrechoUpro>,ErroConflitoTempo>{
    if t<a.inicio().map_err(ErroConflitoTempo::Avanco)?||t>a.fim().map_err(ErroConflitoTempo::Avanco)?{return Err(ErroConflitoTempo::Causalidade);}
    let k=a.ponta_em(t).map_err(ErroConflitoTempo::Avanco)?;
    if k==0{return Ok(None);}
    let p=a.posicao(k).map_err(ErroConflitoTempo::Avanco)?;
    Ok(Some(TrechoUpro::novo(a.origem(),p,e).map_err(ErroConflitoTempo::Geometria)?))
}
fn encontro(a:&AvancoLocalGuardado,b:&AvancoLocalGuardado,t:Instante,ea:Espessura,eb:Espessura,max:u64)->Result<Intersecao,ErroConflitoTempo>{
    let (Some(a),Some(b))=(prefixo(a,t,ea)?,prefixo(b,t,eb)?)else{return Ok(Intersecao::Separados);};
    Ok(intersecao(a,b,max).map_err(ErroConflitoTempo::Material)?.0)
}
pub fn primeiro_conflito(a:&AvancoLocalGuardado,b:&AvancoLocalGuardado,ea:Espessura,eb:Espessura,max:u64)->Result<ConflitoTempo,ErroConflitoTempo>{
    let inicio=a.inicio().map_err(ErroConflitoTempo::Avanco)?.max(b.inicio().map_err(ErroConflitoTempo::Avanco)?);
    let fim=a.fim().map_err(ErroConflitoTempo::Avanco)?.min(b.fim().map_err(ErroConflitoTempo::Avanco)?);
    if inicio>fim{return Ok(ConflitoTempo::SemHorizonteComum);}
    match encontro(a,b,fim,ea,eb,max)?{
        Intersecao::Separados=>return Ok(ConflitoTempo::LivreAte{instante:fim}),
        Intersecao::Indeterminada=>return Ok(ConflitoTempo::Indeterminado{desde:inicio}),
        Intersecao::Colisao(_)=>{},
    }
    let(mut l,mut h)=(inicio.femtossegundos(),fim.femtossegundos());
    while l<h{
        let m=l+(h-l)/2;let t=Instante::de_femtossegundos(m);
        match encontro(a,b,t,ea,eb,max)?{
            Intersecao::Separados=>l=m+1,
            Intersecao::Colisao(_)=>h=m,
            Intersecao::Indeterminada=>return Ok(ConflitoTempo::Indeterminado{desde:Instante::de_femtossegundos(l)}),
        }
    }
    let t=Instante::de_femtossegundos(l);
    let Intersecao::Colisao(voxel)=encontro(a,b,t,ea,eb,max)?else{return Ok(ConflitoTempo::Indeterminado{desde:t});};
    Ok(ConflitoTempo::Primeiro{instante:t,voxel})
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{upro_avanco_tempo::DirecaoLocal,upro_crescimento_tempo::FS_PM_BASAL,upro_tempo::LimitesComprimento};
    fn av(a:Voxel,d:[i8;3],t:Instante)->AvancoLocalGuardado{
        AvancoLocalGuardado::novo(a,DirecaoLocal::nova(d).unwrap(),10,t,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&[]),FS_PM_BASAL).unwrap()
    }
    #[test]
    fn s204_conflito_so_no_quantum_da_matéria_compartilhada(){
        let e=Espessura::inicial();
        let a=av(Voxel::novo(0,0,0),[1,0,0],Instante::ZERO);
        let t0=Instante::de_femtossegundos(2*FS_PM_BASAL);
        let b=av(Voxel::novo(5,400005,0),[0,-1,0],t0);
        let mut ts=(0..=10).flat_map(|k|[a.nascimento(k).unwrap(),b.nascimento(k).unwrap()]).filter(|&t|t>=b.inicio().unwrap()&&t<=a.fim().unwrap()).collect::<Vec<_>>();
        ts.sort_unstable();ts.dedup();
        let esperado=ts.into_iter().find(|&t|matches!(encontro(&a,&b,t,e,e,100000).unwrap(),Intersecao::Colisao(_))).unwrap();
        assert_eq!(esperado,b.nascimento(5).unwrap());
        let x=primeiro_conflito(&a,&b,e,e,100000).unwrap();
        let ConflitoTempo::Primeiro{instante,voxel}=x else{panic!("{x:?}")};assert_eq!(instante,esperado);
        let antes=Instante::de_femtossegundos(instante.femtossegundos()-1);
        assert_eq!(encontro(&a,&b,antes,e,e,100000).unwrap(),Intersecao::Separados);
        assert!(prefixo(&a,instante,e).unwrap().unwrap().contem(voxel).unwrap());
        assert!(prefixo(&b,instante,e).unwrap().unwrap().contem(voxel).unwrap());
        let rev=primeiro_conflito(&b,&a,e,e,100000).unwrap();assert_eq!(rev,x);
        let c=av(Voxel::novo(5,500000,0),[0,-1,0],t0);
        assert_eq!(primeiro_conflito(&a,&c,e,e,100000).unwrap(),ConflitoTempo::LivreAte{instante:a.fim().unwrap()});
        println!("S204 colisão somente em fs={} voxel={:?}, quantum imediatamente anterior livre; ordem da consulta irrelevante",instante.femtossegundos(),voxel);
    }
}
