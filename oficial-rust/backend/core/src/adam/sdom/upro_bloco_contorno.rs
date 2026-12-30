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
    upro_direcao_local::{angular,ErroDirecao},upro_crescimento_local_ril::{guardar_passo_refinado,guardar_passo_primitivo_2d,guardar_colinear_ortogonal,testemunha_persistente_2d,GuardaTrecho,ErroGuarda}};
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
    bloco_com_testemunha(m,lado,p,preferencia,atual,max,max_caixas,false,false)
}
fn bloco_com_testemunha(m:&MalhaRegionalIndexada,lado:UtrdAuditiva,p:Voxel,preferencia:[i64;3],atual:DirecaoLocal,max:u64,max_caixas:u64,usar_2d:bool,usar_ortogonal:bool)->Result<u64,ErroBlocoLocal>{
    if max==0||max>1_000_000{return Err(ErroBlocoLocal::Limite);}
    let mut limite=max;
    for x in -1..=1{for y in -1..=1{for z in -1..=1{if [x,y,z]!=[0;3]{
        let d=DirecaoLocal::nova([x,y,z]).map_err(ErroBlocoLocal::Avanco)?;
        // Só direções estritamente melhores podem mudar escolha
        // enquanto a atual permanece permissiva (empate persistente).
        if angular(preferencia,d,atual).map_err(ErroBlocoLocal::Direcao)?!=Ordering::Greater{continue;}
        let q=d.ponto(p,1).map_err(ErroBlocoLocal::Avanco)?;
        let (mut g,_)=guardar_passo_refinado(m,lado,p,q,max_caixas).map_err(ErroBlocoLocal::Guarda)?;
        // S281: um testemunho material 2D pode provar o mesmo
        // impedimento quando a busca 3D ainda não concluiu. Sua
        // persistência convexa é verificada pela função normal.
        if usar_2d&&matches!(g,GuardaTrecho::Indeterminado{..}){g=guardar_passo_primitivo_2d(m,lado,p,q,max_caixas).map_err(ErroBlocoLocal::Guarda)?.0;}
        let GuardaTrecho::ColisaoCertificada{ustr,voxel}=g else{
            // Pode ter sido bloqueada por material Upro numa guarda
            // mais ampla, mas este bloco NÃO prova isso. Só um passo.
            limite=1;continue;
        };
        let f=m.snapshot().forma(ustr).map_err(|_|ErroBlocoLocal::Ausente)?;
        let mut k=persistencia(&f,voxel,atual,limite-1)?;
        // S286: um testemunho na borda pode persistir só 1pm
        // embora outra célula do MESMO cilindro hipotético bloqueie
        // toda a direção melhor por um bloco. Procurar a prova,
        // jamais presumir que o bloqueio permanece.
        if usar_2d{
            let mut alvo=limite-1;
            while alvo>k{
                let comp=atual.componentes().map(|x|i64::from(x)*alvo as i64);
                let w=testemunha_persistente_2d(m,lado,p,q,comp,max_caixas).map_err(ErroBlocoLocal::Guarda)?;
                if let Some((id,w))=w{
                    let forma=m.snapshot().forma(id).map_err(|_|ErroBlocoLocal::Ausente)?;
                    let novo=persistencia(&forma,w,atual,limite-1)?;
                    if novo<alvo{return Err(ErroBlocoLocal::Limite);}
                    k=k.max(novo);break;
                }
                alvo/=2;
            }
        }
        limite=limite.min(k+1);
    }}}}
    // Prefixos colineares do cilindro são aninhados. Indeterminado
    // não declara colisão, mas limita o prefixo comprovado.
    let (mut lo,mut hi)=(0,limite);
    while lo<hi{
        let mid=lo+(hi-lo)/2+(hi-lo)%2;
        let q=atual.ponto(p,mid).map_err(ErroBlocoLocal::Avanco)?;
        // S264: a escolha angular já usa a camada primitiva 2D.
        // Não negar esse mesmo passo por esgotamento da busca 3D.
        let (g,_)=if mid==1{guardar_passo_primitivo_2d(m,lado,p,q,max_caixas)}
        else if usar_ortogonal{
            let r=guardar_colinear_ortogonal(m,lado,p,q,max_caixas).map_err(ErroBlocoLocal::Guarda)?;
            if matches!(r.0,GuardaTrecho::Indeterminado{..}){guardar_passo_refinado(m,lado,p,q,max_caixas)}else{Ok(r)}
        }else{guardar_passo_refinado(m,lado,p,q,max_caixas)}.map_err(ErroBlocoLocal::Guarda)?;
        if g==GuardaTrecho::LivreQuantoUstr{lo=mid;}else{hi=mid-1;}
    }Ok(lo)
}

/// S213: controle de um caminho que deixa de ser axial devido a Ustr
/// inicial. O crescimento é cumulativo na norma geométrica; comprimir
/// apenas a régua das direções 1/sqrt(2)/sqrt(3), manter a geometria
/// traçada e a mesma fonte. Sem outros Upros/Uint, não é o motor final.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MotivoPendente{OrcamentoDeBlocos,SemPassoLocal,DirecaoIndeterminada,BlocoSemProva}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ContornoObservado{
    Encontro{instante:crate::Instante,voxel:Voxel,passos:u64,blocos:u64,mudancas:u64,pontos:Vec<Voxel>},
    Pendente{passos:u64,blocos:u64,mudancas:u64,voxel:Voxel,motivo:MotivoPendente},
}
fn qs_contagem(n:[u64;3])->Vec<u128>{
    n.into_iter().enumerate().filter(|(_,x)|*x>0).map(|(i,x)|u128::from(x).pow(2)*(i as u128+1)).collect()
}
pub(crate) fn observar_contorno(m:&MalhaRegionalIndexada,lado:UtrdAuditiva,saida:Voxel,sg:i8,ultimo_axial:u64,
    epoca:crate::Instante,fonte:crate::Instante,conducao_cpro:super::upro_tempo::LimitesComprimento,mut chave:super::upro_direcao_local::ChaveEmpate,
    max_blocos:u64)->Result<ContornoObservado,ErroBlocoLocal>{
    use super::{upro_direcao_local::{escolher_material_ou_manter,EscolhaDirecao},upro_material_dinamico::MaterialUprosCandidato,
        upro_avanco_tempo::{AvancoLocalGuardado,ResultadoEncontro},upro_tempo::LimitesComprimento,upro_crescimento_tempo::FS_PM_BASAL};
    let d=DirecaoLocal::nova([0,sg,0]).map_err(ErroBlocoLocal::Avanco)?;
    let mut p=d.ponto(saida,ultimo_axial).map_err(ErroBlocoLocal::Avanco)?;
    let mut pontos=vec![saida,p];let mut n=[ultimo_axial,0,0];let mut atual=Some(d);
    let (mut total,mut blocos,mut mudancas)=(0u64,0u64,0u64);
    let u=MaterialUprosCandidato::novo(25_000_000,1000).map_err(|_|ErroBlocoLocal::Limite)?;
    let mut motivo=MotivoPendente::OrcamentoDeBlocos;
    for _ in 0..max_blocos{
        let mut x=EscolhaDirecao::Indeterminada;let mut max_caixas=100_000;
        // S216: aumentar SOMENTE a capacidade de provar, enquanto
        // a decisão angular é indeterminada. Não mudar a preferência.
        for max in [100_000,1_000_000,5_000_000]{
            max_caixas=max;x=escolher_material_ou_manter(m,&u,lado,p,[0,i64::from(sg),0],chave,atual,max).map_err(ErroBlocoLocal::Direcao)?;
            if x!=EscolhaDirecao::Indeterminada{break;}
        }
        let direcao=match x{EscolhaDirecao::Escolhida{direcao,..}=>direcao,EscolhaDirecao::SemPassoLocal=>{motivo=MotivoPendente::SemPassoLocal;break;},EscolhaDirecao::Indeterminada=>{motivo=MotivoPendente::DirecaoIndeterminada;break;}};
        if atual!=Some(direcao){mudancas+=1;chave.decisao=chave.decisao.checked_add(1).ok_or(ErroBlocoLocal::Limite)?;}
        atual=Some(direcao);
        let k=bloco_ustr_estatico(m,lado,p,[0,i64::from(sg),0],direcao,1_000_000,max_caixas)?;
        if k==0{motivo=MotivoPendente::BlocoSemProva;break;}
        let qs=qs_contagem(n);
        let av=AvancoLocalGuardado::novo(p,direcao,k,epoca,LimitesComprimento::novo(&qs),conducao_cpro.com_prefixo(&qs),FS_PM_BASAL).map_err(ErroBlocoLocal::Avanco)?;
        match av.encontro(fonte).map_err(ErroBlocoLocal::Avanco)?{
            ResultadoEncontro::Ponta{instante,voxel,passo}=>{
                if voxel!=p{pontos.push(voxel);}
                return Ok(ContornoObservado::Encontro{instante,voxel,passos:total+passo,blocos:blocos+1,mudancas,pontos});
            },
            ResultadoEncontro::ReavaliarNaFronteira{..}=>{
                p=direcao.ponto(p,k).map_err(ErroBlocoLocal::Avanco)?;pontos.push(p);
                let j=direcao.norma2() as usize-1;n[j]=n[j].checked_add(k).ok_or(ErroBlocoLocal::Limite)?;
                total=total.checked_add(k).ok_or(ErroBlocoLocal::Limite)?;blocos+=1;
            }
        }
    }
    Ok(ContornoObservado::Pendente{passos:total,blocos,mudancas,voxel:p,motivo})
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,
        saidas_upro_cpro::SaidasUprosCandidatas,upro_barreira_axial::{primeira_barreira_blocos,BarreiraAxial},
        upro_direcao_local::{escolher_material_ou_manter,ChaveEmpate,EscolhaDirecao},upro_material_dinamico::MaterialUprosCandidato};
    use crate::adam::transducao::transdutor_candidato::OrigemTransdutiva;
    #[test]
    fn s291_diagnostico_decisao_literal(){
        use super::super::upro_direcao_local::{escolher_refinando,Permissao};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let p=Voxel::novo(-6034760966,6479171475,25553485);let d=DirecaoLocal::nova([-1,-1,0]).unwrap();let lado=UtrdAuditiva::Esquerda;
        let a=bloco_com_testemunha(&ix,lado,p,[0,-1,0],d,1_000_000,100_000,false,false).unwrap();
        let b=bloco_com_testemunha(&ix,lado,p,[0,-1,0],d,1_000_000,100_000,true,true).unwrap();
        let ch=ChaveEmpate{semente:0x53444f4d,upro:1976,ramo:0,decisao:1};let mut conferidos=0;
        for i in 0..b.min(1024){let q=d.ponto(p,i).unwrap();
            let mut vals=Vec::new();let (r,budget)=escolher_refinando([0,-1,0],ch,Some(d),&[100_000,1_000_000,5_000_000],|c,max|{
                let v=c.ponto(q,1).map_err(ErroDirecao::Avanco)?;
                let (g,caixas)=guardar_passo_primitivo_2d(&ix,lado,q,v,max).map_err(ErroDirecao::Ustr)?;vals.push((c.componentes(),max,g,caixas));
                Ok(match g{GuardaTrecho::LivreQuantoUstr=>Permissao::Livre,GuardaTrecho::ColisaoCertificada{..}=>Permissao::Impedida,_=>Permissao::Indeterminada})
            }).unwrap();if !matches!(r,EscolhaDirecao::Escolhida{direcao,..} if direcao==d){println!("S291 FALHA i={} pos={:?} resultado={:?} budget={} consultas={:?}",i,q,r,budget,vals);break;}if budget>100_000{println!("S291 REFINOU i={} budget={} resultado={:?}",i,budget,r);}conferidos+=1;
        }
        println!("S291 prefixo anterior={} dupla prova={} decisões literais conferidas={}",a,b,conferidos);assert_eq!(conferidos as u64,b.min(1024));
    }
    #[test]
    fn s286_persistencia_e_volume_livre_sao_provas_separadas(){
        use super::super::upro_direcao_local::{escolher_ou_manter,Permissao};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let p=Voxel::novo(-6034760966,6479171475,25553485);let d=DirecaoLocal::nova([-1,-1,0]).unwrap();let lado=UtrdAuditiva::Esquerda;
        let a=bloco_com_testemunha(&ix,lado,p,[0,-1,0],d,1_000_000,100_000,false,false).unwrap();
        let b=bloco_com_testemunha(&ix,lado,p,[0,-1,0],d,1_000_000,100_000,true,false).unwrap();
        let ch=ChaveEmpate{semente:0x53444f4d,upro:1976,ramo:0,decisao:1};let mut conferidos=0;
        for i in 0..b.min(32){let q=d.ponto(p,i).unwrap();
            let r=escolher_ou_manter([0,-1,0],ch,Some(d),|c|{
                let v=c.ponto(q,1).map_err(ErroDirecao::Avanco)?;
                let g=guardar_passo_primitivo_2d(&ix,lado,q,v,100_000).map_err(ErroDirecao::Ustr)?.0;
                Ok(match g{GuardaTrecho::LivreQuantoUstr=>Permissao::Livre,GuardaTrecho::ColisaoCertificada{..}=>Permissao::Impedida,_=>Permissao::Indeterminada})
            }).unwrap();assert!(matches!(r,EscolhaDirecao::Escolhida{direcao,..} if direcao==d));conferidos+=1;
        }
        println!("S286 prefixo antes={} com persistência={} decisões literais conferidas={}",a,b,conferidos);
    }
    #[test]
    fn s285_testemunha_persistente_no_contorno_real(){
        use super::super::upro_crescimento_local_ril::testemunha_persistente_2d;
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let p=Voxel::novo(-6034760966,6479171475,25553485);
        let q=p.deslocar(0,-1,0).unwrap();let d=DirecaoLocal::nova([-1,-1,0]).unwrap();
        let mut best=0;
        for k in [1_000_000i64,100_000,10_000,1000,100,64,32,1]{
            let w=testemunha_persistente_2d(&ix,UtrdAuditiva::Esquerda,p,q,[-k,-k,0],100000).unwrap();
            println!("S285 horizonte={} testemunho persistente={:?}",k,w);
            if let Some((id,w))=w{
                let f=ix.snapshot().forma(id).unwrap();
                assert!(persistencia(&f,w,d,k as u64).unwrap()>=k as u64);
                assert!(super::super::upro_geometria::TrechoUpro::novo(p,q,super::super::upro_geometria::Espessura::inicial()).unwrap().contem(w).unwrap());
                best=k;break;
            }
        }
        println!("S285 prova de persistência no mesmo contorno, pelo menos {} passos (não adotado)",best);
    }
    #[test]
    fn s281_testemunhas_de_contorno_2d(){
        use super::super::upro_direcao_local::{escolher_ou_manter,Permissao};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let p=Voxel::novo(-6034760966,6479171475,25553485);
        let d=DirecaoLocal::nova([-1,-1,0]).unwrap();let lado=UtrdAuditiva::Esquerda;
        let a=bloco_com_testemunha(&ix,lado,p,[0,-1,0],d,1_000_000,100_000,false,false).unwrap();
        let b=bloco_com_testemunha(&ix,lado,p,[0,-1,0],d,1_000_000,100_000,true,false).unwrap();
        let ch=ChaveEmpate{semente:0x53444f4d,upro:1976,ramo:0,decisao:1};
        let mut total=0;
        for i in 0..b.min(32){let q=d.ponto(p,i).unwrap();
            let x=escolher_ou_manter([0,-1,0],ch,Some(d),|c|{
                let v=c.ponto(q,1).map_err(ErroDirecao::Avanco)?;
                let g=guardar_passo_primitivo_2d(&ix,lado,q,v,100_000).map_err(ErroDirecao::Ustr)?.0;
                Ok(match g{GuardaTrecho::LivreQuantoUstr=>Permissao::Livre,GuardaTrecho::ColisaoCertificada{..}=>Permissao::Impedida,_=>Permissao::Indeterminada})
            }).unwrap();assert!(matches!(x,EscolhaDirecao::Escolhida{direcao,..} if direcao==d));total+=1;
        }
        println!("S281 prefixos do mesmo ponto real: testemunha original={} alternativa={} passos unitários conferidos={}",a,b,total);
    }
    #[test]
    fn s264_primeiro_passo_do_bloco_usa_a_mesma_prova(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        // Ponto exato da pendência de volume da coorte dupla S262.
        let p=Voxel::novo(-6034760966,6479171475,25553485);
        let d=DirecaoLocal::nova([-1,-1,0]).unwrap();let q=d.ponto(p,1).unwrap();
        let(a,n3)=guardar_passo_refinado(&ix,UtrdAuditiva::Esquerda,p,q,100_000).unwrap();
        let(b,n2)=guardar_passo_primitivo_2d(&ix,UtrdAuditiva::Esquerda,p,q,100_000).unwrap();
        let k=bloco_ustr_estatico(&ix,UtrdAuditiva::Esquerda,p,[0,-1,0],d,1_000_000,100_000).unwrap();
        assert_eq!(b,GuardaTrecho::LivreQuantoUstr);assert!(k>=1);
        println!("S264 ponto real S262 guarda 3D={:?} caixas={} 2D={:?} caixas={} prefixo={}",a,n3,b,n2,k);
    }
    #[test]
    fn s216_refina_pendencia_real_de_direcao(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let u=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        let lado=UtrdAuditiva::Esquerda;
        // Reproduções específicas de S213 indeterminado, não amostra
        // escolhida pela chance de gerar um resultado desejado.
        for (faixa,pm,k,p) in [(9,340641925i64,186689i64,Voxel::novo(-6034761054,6479171387,25553485)),
            (11,355327237,161264,Voxel::novo(-5432161835,6464511500,33028050))]{
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};let a=aproximacao(&c,&sa,o).unwrap();
            let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let ant=a.saida.deslocar(0,sg*(pm-1),0).unwrap();
            let d=DirecaoLocal::nova([(p.x-ant.x)/k,(p.y-ant.y)/k,(p.z-ant.z)/k].map(|x|x as i8)).unwrap();
            assert_eq!(d.ponto(ant,k as u64).unwrap(),p);
            let chave=ChaveEmpate{semente:0x53444f4d,upro:faixa as u64,ramo:0,decisao:1};
            for max in [100_000,1_000_000,5_000_000]{
                let x=escolher_material_ou_manter(&ix,&u,lado,p,[0,sg,0],chave,Some(d),max).unwrap();
                println!("S216 faixa={} limite={} escolha={:?}",faixa,max,x);
                if !matches!(x,EscolhaDirecao::Indeterminada){break;}
            }
        }
    }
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
