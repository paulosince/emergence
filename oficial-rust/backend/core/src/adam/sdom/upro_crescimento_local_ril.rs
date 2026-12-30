//! S188: guarda de avanço local da Upro na malha regional.
//! Um trecho só é livre quanto às Ustrs se a cápsula inteira estiver
//! separada de seus corpos e envelopes de prolongamentos. Quando o
//! envelope toca, não confundir com colisão: procurar testemunho de
//! centro de voxel real, senão indeterminado. Outros tipos de matéria
//! ainda não estão incluídos aqui.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva,medidas::DistanciaEntreVoxels};
use super::{malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},ustr_morfologia::{Extremidade,ErroForma},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::OcupacaoCandidata,upro_geometria::{TrechoUpro,Espessura,ErroUproGeom},
    separacao_upro::{separar,EnvelopeSegmento,SeparacaoMaterial},
    parametros::{UPRO_DIAMETRO_INICIAL_PM,USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_BASE_DIAM_PM}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuardaTrecho{LivreQuantoUstr,ColisaoCertificada{ustr:u64,voxel:Voxel},Indeterminado{ustr:u64}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroGuarda{Malha(ErroMalha),Forma(ErroForma),Geometria(ErroUproGeom),Capacidade,Passo}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a.into_iter().zip(b).map(|(a,b)|a*b).sum()}
fn soma_separado(a:Voxel,b:Voxel,c:Voxel,raio:i128)->bool{
    let n=delta(a,b);let w=delta(a,c);let nn=dot(n,n);let h=dot(w,n);
    if h<=0{dot(w,w)>raio*raio}
    else if h>=nn{let w=delta(b,c);dot(w,w)>raio*raio}
    else{dot(w,w)*nn-h*h>raio*raio*nn}
}
fn dobro(v:Voxel)->Result<Voxel,ErroGuarda>{
    Ok(Voxel::novo(v.x.checked_mul(2).ok_or(ErroGuarda::Capacidade)?,v.y.checked_mul(2).ok_or(ErroGuarda::Capacidade)?,v.z.checked_mul(2).ok_or(ErroGuarda::Capacidade)?))
}
pub fn guardar_passo(m:&MalhaInicialCandidata,lado:UtrdAuditiva,a:Voxel,b:Voxel)->Result<GuardaTrecho,ErroGuarda>{
    let d=DistanciaEntreVoxels::medir(a,b).ok_or(ErroGuarda::Capacidade)?.quadrado_pm2();
    if d==0||d>2_000_000u128.pow(2){return Err(ErroGuarda::Passo);}
    let meio=Voxel::novo(i64::try_from((i128::from(a.x)+i128::from(b.x))/2).map_err(|_|ErroGuarda::Capacidade)?,
        i64::try_from((i128::from(a.y)+i128::from(b.y))/2).map_err(|_|ErroGuarda::Capacidade)?,
        i64::try_from((i128::from(a.z)+i128::from(b.z))/2).map_err(|_|ErroGuarda::Capacidade)?);
    let ru=UPRO_DIAMETRO_INICIAL_PM/2;
    // Distância da linha ao meio <=1µm, erro de centro <2pm.
    let cs=m.centros_locais_para_esfera(lado,meio,ru+1_000_002).map_err(ErroGuarda::Malha)?;
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroGuarda::Geometria)?;
    let a2=dobro(a)?;let b2=dobro(b)?;
    let seg=EnvelopeSegmento{inicio:a2,fim:b2,raio2_pm2:(2*ru as u128).pow(2)};
    let mut pendente=None;
    for u in cs{
        let f=m.forma(u.id).map_err(ErroGuarda::Malha)?;
        let c=f.centro();
        let mut inc=!soma_separado(a,b,c,i128::from(ru+USTR_DIAMETRO_PM/2));
        let c2=dobro(c)?;
        for p in f.prolongamentos(){
            let z=match p.extremidade{Extremidade::Livre{ponta}=>dobro(ponta)?,Extremidade::ContatoCandidato{vizinho}=>c.deslocar(vizinho.x,vizinho.y,vizinho.z).ok_or(ErroGuarda::Capacidade)?};
            let env=EnvelopeSegmento{inicio:c2,fim:z,raio2_pm2:(USTR_PROTUBERANCIA_BASE_DIAM_PM as u128).pow(2)};
            if !matches!(separar(seg,env),SeparacaoMaterial::SeparadaPorCaixas|SeparacaoMaterial::SeparadaPorCapsulas){inc=true;}
        }
        if !inc{continue;}
        // Testemunho suficiente: pontos reais do eixo e vizinhos
        // imediatos. Falhar em achá-lo NÃO é prova de liberdade.
        for p in [a,meio,b]{for x in -1..=1{for y in -1..=1{for z in -1..=1{
            let q=p.deslocar(x,y,z).ok_or(ErroGuarda::Capacidade)?;
            if !tubo.contem(q).map_err(ErroGuarda::Geometria)?{continue;}
            let(soma,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
            if soma==OcupacaoCandidata::Dentro||ps.iter().any(|(_,o)|*o==OcupacaoCandidata::Dentro){
                return Ok(GuardaTrecho::ColisaoCertificada{ustr:u.id,voxel:q});
            }
        }}}}if pendente.is_none(){pendente=Some(u.id);}
    }
    Ok(match pendente{Some(ustr)=>GuardaTrecho::Indeterminado{ustr},None=>GuardaTrecho::LivreQuantoUstr})
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas};
    #[test]
    fn s188_primeiros_passos_locais_na_malha_regional(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let(mut livres,mut col,mut inc,mut completos,mut min,mut max)=(0,0,0,0,100,0);
        let mut tr=String::new();use std::fmt::Write;
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=crate::adam::transducao::transdutor_candidato::OrigemTransdutiva{utrd:lado,faixa,ponto:0};
            let a=aproximacao(&c,&s,o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let mut p=a.primeiro_centro_no_nucleo;
            let mut n=0;
            // Observação da hipótese de continuação cega, sem escolher
            // direção por um receptor; stop ao primeiro caso não livre.
            for _ in 0..100{
                let q=p.deslocar(0,sg*1_000_000,0).unwrap();
                match guardar_passo(&m,lado,p,q).unwrap(){
                    GuardaTrecho::LivreQuantoUstr=>{livres+=1;n+=1;p=q;},
                    GuardaTrecho::ColisaoCertificada{..}=>{col+=1;break;},
                    GuardaTrecho::Indeterminado{..}=>{inc+=1;break;}
                }
            }
            if n==100{completos+=1;}
            min=min.min(n);max=max.max(n);writeln!(tr,"{:?}\t{}\t{}",lado,faixa,n).unwrap();
        }}
        assert_eq!(col+inc+completos,128);
        println!("S188 passos_1um_livres={} raias_100um_livres={} colisoes_certificadas={} indeterminados={} alcance_um={}..{} (não criar desvio automaticamente)",livres,completos,col,inc,min,max);
        if let Ok(p)=std::env::var("V21_GUARDA_LOCAL_TRACE"){std::fs::write(p,tr).unwrap();}
    }
}
