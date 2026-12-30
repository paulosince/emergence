//! S188: guarda de avanço local da Upro na malha regional.
//! Um trecho só é livre quanto às Ustrs se a cápsula inteira estiver
//! separada de seus corpos e envelopes de prolongamentos. Quando o
//! envelope toca, não confundir com colisão: procurar testemunho de
//! centro de voxel real, senão indeterminado. Outros tipos de matéria
//! ainda não estão incluídos aqui.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva,medidas::DistanciaEntreVoxels};
use super::{malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},ustr_morfologia::{Extremidade,ErroForma},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::{OcupacaoCandidata,caixa_fora_frusto,caixa_fora_soma},upro_geometria::{TrechoUpro,Espessura,ErroUproGeom},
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

/// S195: só refinar o que a cápsula ampla não decidiu. A caixa é
/// sobre centros inteiros da matéria do cilindro real, não o seu
/// envelope. A partição em duas caixas cobre cada voxel exatamente.
/// O orçamento é COMPUTACIONAL: esgotá-lo devolve indeterminado,
/// nunca modifica a física ou autoriza ocupação.
pub fn guardar_passo_refinado(m:&MalhaInicialCandidata,lado:UtrdAuditiva,a:Voxel,b:Voxel,max_caixas:u64)->Result<(GuardaTrecho,u64),ErroGuarda>{
    let inicial=guardar_passo(m,lado,a,b)?;
    if !matches!(inicial,GuardaTrecho::Indeterminado{..}){return Ok((inicial,0));}
    let ru=UPRO_DIAMETRO_INICIAL_PM/2;
    let medio=|a:i64,b:i64|((i128::from(a)+i128::from(b))/2) as i64;
    let meio=Voxel::novo(medio(a.x,b.x),medio(a.y,b.y),medio(a.z,b.z));
    let cs=m.centros_locais_para_esfera(lado,meio,ru+1_000_002).map_err(ErroGuarda::Malha)?;
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroGuarda::Geometria)?;
    let lo=Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)).deslocar(-ru,-ru,-ru).ok_or(ErroGuarda::Capacidade)?;
    let hi=Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z)).deslocar(ru,ru,ru).ok_or(ErroGuarda::Capacidade)?;
    let (mut caixas,mut pendente)=(0,None);
    for u in cs{
        let f=m.forma(u.id).map_err(ErroGuarda::Malha)?;let c=f.centro();
        let ns=f.prolongamentos().iter().map(|p|match p.extremidade{
            Extremidade::Livre{ponta}=>delta(c,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)
        }).collect::<Vec<_>>();
        let mut pilha=vec![(lo,hi)];
        while let Some((l,h))=pilha.pop(){
            if caixas>=max_caixas{return Ok((GuardaTrecho::Indeterminado{ustr:u.id},caixas));}caixas+=1;
            if tubo.caixa_fora(l,h){continue;}
            if caixa_fora_soma(c,l,h)&&ns.iter().all(|&n|caixa_fora_frusto(c,n,l,h)){continue;}
            let l0=[l.x,l.y,l.z];let h0=[h.x,h.y,h.z];
            let d=std::array::from_fn::<_,3,_>(|i|h0[i].abs_diff(l0[i]));
            let p0=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(l0[i])+i128::from(d[i]/2)).unwrap());
            let q=Voxel::novo(p0[0],p0[1],p0[2]);
            if tubo.contem(q).map_err(ErroGuarda::Geometria)?{
                let (soma,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
                if soma==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro){
                    return Ok((GuardaTrecho::ColisaoCertificada{ustr:u.id,voxel:q},caixas));
                }
                if l==h&&(soma==OcupacaoCandidata::Indeterminado||ps.iter().any(|x|x.1==OcupacaoCandidata::Indeterminado)){
                    pendente=Some(u.id);
                }
            }
            if l==h{continue;}
            let k=(0..3).max_by_key(|&i|d[i]).unwrap();
            let mut h1=h0;h1[k]=p0[k];let mut l2=l0;l2[k]=p0[k]+1;
            let v=|x:[i64;3]|Voxel::novo(x[0],x[1],x[2]);
            pilha.push((v(l2),h));pilha.push((l,v(h1)));
        }
    }
    Ok((match pendente{Some(ustr)=>GuardaTrecho::Indeterminado{ustr},None=>GuardaTrecho::LivreQuantoUstr},caixas))
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas};
    #[test]
    fn s195_refina_intersecao_sem_enumerar_volume(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let(mut livres,mut col,mut inc,mut completos,mut resolvidos,mut caixas)=(0,0,0,0,0,0u64);
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=crate::adam::transducao::transdutor_candidato::OrigemTransdutiva{utrd:lado,faixa,ponto:0};
            let a=aproximacao(&c,&s,o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let mut p=a.primeiro_centro_no_nucleo;let mut n=0;
            for _ in 0..100{
                let q=p.deslocar(0,sg*1_000_000,0).unwrap();
                let x=guardar_passo(&m,lado,p,q).unwrap();
                let (y,bx)=guardar_passo_refinado(&m,lado,p,q,100_000).unwrap();caixas+=bx;
                if !matches!(x,GuardaTrecho::Indeterminado{..}){assert_eq!(x,y);}else{
                    assert!(matches!(guardar_passo_refinado(&m,lado,p,q,0).unwrap().0,GuardaTrecho::Indeterminado{..}));
                    if !matches!(y,GuardaTrecho::Indeterminado{..}){resolvidos+=1;}
                }
                match y{
                    GuardaTrecho::LivreQuantoUstr=>{livres+=1;n+=1;p=q;},
                    GuardaTrecho::ColisaoCertificada{ustr,voxel}=>{
                        assert!(TrechoUpro::novo(p,q,Espessura::inicial()).unwrap().contem(voxel).unwrap());
                        let f=m.forma(ustr).unwrap();let (so,ps)=f.material(voxel,USTR_FRONTEIRA_INICIAL).unwrap();
                        assert!(so==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro));col+=1;break;
                    },
                    GuardaTrecho::Indeterminado{..}=>{inc+=1;break;}
                }
            }if n==100{completos+=1;}
        }}
        assert_eq!(col+inc+completos,128);
        println!("S195 passos_livres={} raias_100um={} colisoes={} indeterminadas={} refinamentos_decisivos={} caixas={} (sem desvio automático)",livres,completos,col,inc,resolvidos,caixas);
    }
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
