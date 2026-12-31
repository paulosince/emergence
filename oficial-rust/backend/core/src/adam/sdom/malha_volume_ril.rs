//! S173: volume de Uint em relação à malha Ustr de referência.
//! Não varrer todas as Ustrs do núcleo em cada demanda. Buscar todos
//! os centros cujas formas podem alcançar a esfera, inclusive
//! fronteiras pendentes, e aplicar o predicado material S120.
//! Não escolhe Ustr criadora, posição, ownership nem cria Uint.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva};
use super::{malha_snapshot_indice::{FonteMaterialUstr,ErroFonteMaterial},malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},ustr_mapa_formas::{MapaFormasCandidato,ErroMapaFormas},
    ustr_volume_uint::{consultar_volume_uint,VolumeCandidato,ErroVolume},parametros::{UINT_DIAMETRO_PM,USTR_CREATION_RADIUS_PM}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroVolumeMalha{Fonte(ErroFonteMaterial),Malha(ErroMalha),Mapa(ErroMapaFormas),Volume(ErroVolume)}
pub fn volume_uint_local(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,p:Voxel)->Result<VolumeCandidato,ErroVolumeMalha>{
    let formas=m.formas_relevantes(lado,p,UINT_DIAMETRO_PM/2).map_err(ErroVolumeMalha::Fonte)?;
    let mapa=MapaFormasCandidato::novo(formas,USTR_CREATION_RADIUS_PM,1024).map_err(ErroVolumeMalha::Mapa)?;
    consultar_volume_uint(&mapa,p).map_err(ErroVolumeMalha::Volume)
}

/// S428: mantém a resposta já decidida de S173/S120, e só
/// refina Indeterminado por voxel. Não troca índice, geometria
/// nem classificação; falha/orçamento mantém a pendência.
pub(crate) fn volume_uint_local_refinado(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,p:Voxel,max:u64)->Result<VolumeCandidato,ErroVolumeMalha>{
    let formas=m.formas_relevantes(lado,p,UINT_DIAMETRO_PM/2).map_err(ErroVolumeMalha::Fonte)?;
    let mapa=MapaFormasCandidato::novo(formas,USTR_CREATION_RADIUS_PM,1024).map_err(ErroVolumeMalha::Mapa)?;
    let original=consultar_volume_uint(&mapa,p).map_err(ErroVolumeMalha::Volume)?;
    if max==0||!matches!(original,VolumeCandidato::Indeterminado{..}){return Ok(original);}
    super::ustr_volume_uint::consultar_volume_uint_refinado(&mapa,p,max).map_err(ErroVolumeMalha::Volume)
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ril_configuracao::carregar_fixture;
    use std::collections::BTreeMap;
    #[test]
    fn s173_volume_local_vs_catalogo_exaustivo_128_lugares(){
        let c=carregar_fixture();let m=if std::env::var_os("V21_MALHA_REGIONAL").is_some(){MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap()}else{MalhaInicialCandidata::nova(&c,[0x53444f45,0x53444f44],1_000_000).unwrap()};
        let mut amostras=BTreeMap::new();
        for u in m.centros(){
            if let Some(r)=c.regiao(u.chave.lado,u.centro).unwrap(){
                let score=(u8::abs_diff(r.i,31) as u16+u8::abs_diff(r.l,31) as u16,u.id);
                let a=amostras.entry((u.chave.lado,r.r)).or_insert(score);if score<*a{*a=score;}
            }
        }
        assert_eq!(amostras.len(),128);
        let r=i128::from(USTR_CREATION_RADIUS_PM+UINT_DIAMETRO_PM/2);
        let(mut verificados,mut livres,mut colisao,mut indeterminados,mut pendente)=(0,0,0,0,0);
        let mut trace=String::new();use std::fmt::Write;
        for (&(lado,faixa),&(_,id)) in &amostras{
            let u=m.centro(id).unwrap();
            // Dois pontos geométricos predefinidos por estação: soma
            // (deve haver colisão) e posição adjacente, sem escolher pelo
            // resultado nem converter ponto livre em nascimento.
            let d=if faixa%2==0{14_000_000}else{-14_000_000};
            for p in [u.centro,u.centro.deslocar(d,d,0).unwrap()]{
                let a=match m.centros_locais_para_esfera(lado,p,UINT_DIAMETRO_PM/2){
                    Ok(a)=>a,Err(ErroMalha::FronteiraPendente)=>{pendente+=1;continue;},Err(e)=>panic!("{e:?}")};
                let mut b=m.centros().filter(|v|v.chave.lado==lado&&{
                    let d=[i128::from(v.centro.x)-i128::from(p.x),i128::from(v.centro.y)-i128::from(p.y),i128::from(v.centro.z)-i128::from(p.z)];
                    d.iter().all(|x|x.abs()<=r)&&d.iter().map(|x|x*x).sum::<i128>()<=r*r
                }).collect::<Vec<_>>();
                b.sort_unstable_by_key(|u|u.id);assert_eq!(a,b);
                let r=match volume_uint_local(&m,lado,p){Ok(r)=>r,Err(ErroVolumeMalha::Fonte(ErroFonteMaterial::Referencia(ErroMalha::FronteiraPendente)))=>{pendente+=1;continue;},Err(e)=>panic!("{e:?}")};
                let mapa=MapaFormasCandidato::novo(b.into_iter().map(|u|(u.id,m.forma(u.id).unwrap())).collect(),USTR_CREATION_RADIUS_PM,1024).unwrap();
                assert_eq!(r,consultar_volume_uint(&mapa,p).unwrap());verificados+=1;
                if p==u.centro{assert!(matches!(r,VolumeCandidato::ColisaoCertificada{..}));}
                match r{VolumeCandidato::LivreQuantoAsUstrsCandidatas=>livres+=1,VolumeCandidato::ColisaoCertificada{..}=>colisao+=1,VolumeCandidato::Indeterminado{..}=>indeterminados+=1,}
                writeln!(trace,"{:?}\t{}\t{}\t{:?}\t{:?}",lado,faixa,id,p,r).unwrap();
            }
        }
        println!("S173 consultas={} livres_quanto_ustr={} colisoes_certificadas={} indeterminadas={} fronteira_pendente={} (não criar Uint)",verificados,livres,colisao,indeterminados,pendente);
        if let Ok(path)=std::env::var("V21_UINT_VOLUME_TRACE"){std::fs::write(path,trace).unwrap();}
    }

    #[test]
    fn s428_refino_local_preserva_respostas_decididas(){
        use super::super::ustr_morfologia::{FormaUstr,Prolongamento,Extremidade};
        struct Fonte(FormaUstr);
        impl FonteMaterialUstr for Fonte{
            fn formas_relevantes(&self,_:UtrdAuditiva,_:Voxel,_:i64)->Result<Vec<(u64,FormaUstr)>,ErroFonteMaterial>{
                Ok(vec![(7,self.0.clone())])
            }
        }
        let o=Voxel::novo(0,0,0);
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        let m=Fonte(FormaUstr::nova(o,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:Voxel::novo(v[0],v[1],v[2])}}).collect()).unwrap());
        let lado=UtrdAuditiva::Esquerda;
        for p in [o,Voxel::novo(20_000_000,0,0),Voxel::novo(100_000_000,0,0)]{
            let old=volume_uint_local(&m,lado,p).unwrap();
            assert!(!matches!(old,VolumeCandidato::Indeterminado{..}));
            assert_eq!(volume_uint_local_refinado(&m,lado,p,512).unwrap(),old);
        }
        let p=Voxel::novo(28_600_000,0,0);let old=volume_uint_local(&m,lado,p).unwrap();
        assert!(matches!(old,VolumeCandidato::Indeterminado{..}));
        assert_eq!(volume_uint_local_refinado(&m,lado,p,0).unwrap(),old);
        assert_eq!(volume_uint_local_refinado(&m,lado,p,512).unwrap(),VolumeCandidato::LivreQuantoAsUstrsCandidatas);
        println!("S428 3 respostas previamente decididas idênticas; refino de pendência pela forma real, orçamento zero não decide");
    }

}
