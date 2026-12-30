//! S212: batching de contorno SEM perder a mudança de direção
//! relevante. A testemunha do bloqueio de uma direção MELHOR é
//! transladada com a ponta: o cilindro unitário hipotético sofre a
//! mesma translação. Se os dois extremos da testemunha pertencem
//! à mesma parte convexa Ustr (soma ou frusto), cada centro inteiro
//! intermediário também pertence. Só avançar enquanto as direções
//! melhores continuam comprovadamente impedidas e a direção atual
//! tem volume livre. Falha da prova => reavaliar, não conceder passagem.
use std::cmp::Ordering;
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva};
use super::{malha_snapshot_indice::MalhaRegionalIndexada,ustr_morfologia::{FormaUstr,ErroForma},ustr_material_rede::USTR_FRONTEIRA_INICIAL,
    ustr_ocupacao::OcupacaoCandidata,upro_avanco_tempo::{DirecaoLocal,ErroAvanco},
    upro_direcao_local::{angular,ErroDirecao},upro_crescimento_local_ril::{guardar_passo_refinado,GuardaTrecho,ErroGuarda}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroBlocoLocal{Forma(ErroForma),Avanco(ErroAvanco),Direcao(ErroDirecao),Guarda(ErroGuarda),Ausente,Limite}
fn partes(f:&FormaUstr,w:Voxel)->Result<Vec<Option<u8>>,ErroBlocoLocal>{
    let (soma,ps)=f.material(w,USTR_FRONTEIRA_INICIAL).map_err(ErroBlocoLocal::Forma)?;
    let mut a=vec![];if soma==OcupacaoCandidata::Dentro{a.push(None);}
    for (id,p) in ps{if p==OcupacaoCandidata::Dentro{a.push(Some(id));}}Ok(a)
}
fn persistencia(f:&FormaUstr,w:Voxel,d:DirecaoLocal,max:u64)->Result<u64,ErroBlocoLocal>{
    let ps=partes(f,w)?;if ps.is_empty(){return Err(ErroBlocoLocal::Ausente);}
    let mut melhor=0;
    for parte in ps{
        let (mut lo,mut hi)=(0,max);
        while lo<hi{
            let mid=lo+(hi-lo)/2+(hi-lo)%2;
            let q=d.ponto(w,mid).map_err(ErroBlocoLocal::Avanco)?;
            if partes(f,q)?.contains(&parte){lo=mid;}else{hi=mid-1;}
        }
        melhor=melhor.max(lo);
    }Ok(melhor)
}
/// Determina prefixo comprovado de uma direção JÁ escolhida. O
/// limite arbitrário de pesquisa não altera o resultado da decisão
/// no próximo quantum. Retorna número de passos seguros (>=1)
/// ou zero se nem o primeiro cilindro está certificado.
pub fn bloco_ustr_estatico(m:&MalhaRegionalIndexada,lado:UtrdAuditiva,p:Voxel,preferencia:[i64;3],atual:DirecaoLocal,max:u64,max_caixas:u64)->Result<u64,ErroBlocoLocal>{
    if max==0||max>1_000_000{return Err(ErroBlocoLocal::Limite);}
    let mut limite=max;
    for x in -1..=1{for y in -1..=1{for z in -1..=1{if [x,y,z]!=[0;3]{
        let d=DirecaoLocal::nova([x,y,z]).map_err(ErroBlocoLocal::Avanco)?;
        // Só direções estritamente melhores podem mudar escolha
        // enquanto a atual permanece permissiva (empate persistente).
        if angular(preferencia,d,atual).map_err(ErroBlocoLocal::Direcao)?!=Ordering::Greater{continue;}
        let q=d.ponto(p,1).map_err(ErroBlocoLocal::Avanco)?;
        let (g,_)=guardar_passo_refinado(m,lado,p,q,max_caixas).map_err(ErroBlocoLocal::Guarda)?;
        let GuardaTrecho::ColisaoCertificada{ustr,voxel}=g else{
            // Pode ter sido bloqueada por material Upro numa guarda
            // mais ampla, mas este bloco NÃO prova isso. Só um passo.
            limite=1;continue;
        };
        let f=m.snapshot().forma(ustr).map_err(|_|ErroBlocoLocal::Ausente)?;
        let k=persistencia(&f,voxel,atual,limite-1)?;
        limite=limite.min(k+1);
    }}}}
    // Prefixos colineares do cilindro são aninhados. Indeterminado
    // não declara colisão, mas limita o prefixo comprovado.
    let (mut lo,mut hi)=(0,limite);
    while lo<hi{
        let mid=lo+(hi-lo)/2+(hi-lo)%2;
        let q=atual.ponto(p,mid).map_err(ErroBlocoLocal::Avanco)?;
        let (g,_)=guardar_passo_refinado(m,lado,p,q,max_caixas).map_err(ErroBlocoLocal::Guarda)?;
        if g==GuardaTrecho::LivreQuantoUstr{lo=mid;}else{hi=mid-1;}
    }Ok(lo)
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,
        saidas_upro_cpro::SaidasUprosCandidatas,upro_barreira_axial::{primeira_barreira_blocos,BarreiraAxial},
        upro_direcao_local::{escolher_material_ou_manter,ChaveEmpate,EscolhaDirecao},upro_material_dinamico::MaterialUprosCandidato};
    use crate::adam::transducao::transdutor_candidato::OrigemTransdutiva;
    #[test]
    fn s212_contorno_com_blocos_certificados_versus_um_pm(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let u=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        let(mut amostras,mut total,mut blocos,mut maior,mut pendentes)=(0,0u64,0,0,0);
        // Todas as faixas, uma origem por faixa; comparar até 32
        // quanta unitários de cada caso que permita primeiro desvio.
        for faixa in 0..64{
            let lado=UtrdAuditiva::Esquerda;let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};
            let a=aproximacao(&c,&sa,o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};
            let fim=a.primeiro_centro_no_nucleo.deslocar(0,100_000_000*sg,0).unwrap();
            let (bar,_)=primeira_barreira_blocos(&ix,a.saida,fim,100_000).unwrap();
            let BarreiraAxial::Primeira{pm,..}=bar else{continue;};if pm==0{continue;}
            let p=a.saida.deslocar(0,sg*i64::try_from(pm-1).unwrap(),0).unwrap();
            let chave=ChaveEmpate{semente:0x53444f4d,upro:u64::from(faixa),ramo:0,decisao:0};
            let EscolhaDirecao::Escolhida{direcao,..}=escolher_material_ou_manter(&ix,&u,lado,p,[0,sg,0],chave,None,100_000).unwrap()else{pendentes+=1;continue;};
            let k=bloco_ustr_estatico(&ix,lado,p,[0,sg,0],direcao,1_000_000,100_000).unwrap();assert!(k>0);
            amostras+=1;blocos+=1;maior=maior.max(k);
            // Conferir cada centro em prefixo de 32 passos, sem
            // supor equivalência da decisão batida com a literal.
            for j in 0..k.min(32){
                let q=direcao.ponto(p,j).unwrap();
                let x=escolher_material_ou_manter(&ix,&u,lado,q,[0,sg,0],chave,Some(direcao),100_000).unwrap();
                let EscolhaDirecao::Escolhida{direcao:d,..}=x else{panic!("{x:?}")};assert_eq!(d,direcao);total+=1;
            }
        }
        assert!(amostras>0);println!("S212 amostras={} blocos={} maior_passos={} decisões_unitárias_conferidas={} pendentes={} (Ustr estática; sem reservar Upro futura)",amostras,blocos,maior,total,pendentes);
    }
}
