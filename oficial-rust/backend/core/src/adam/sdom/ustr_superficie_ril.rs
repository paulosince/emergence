//! S190: procura local de testemunhos em TODA a superfície da Ustr,
//! não apenas terminais. O pacote não carrega endereço de receptor.
//! Projeção/raio selecionam candidatos geométricos e a classificação
//! inteira da matéria confirma a face. Não declarar ausência se a busca
//! de testemunho falhar, nem supor que uma face escolhida é a primeira
//! de toda superfície. Propagação extracelular continua a certificar.
use std::collections::BTreeSet;
use crate::{Voxel,medidas::{DistanciaEntreVoxels,raiz_inteira_teto},adam::transducao::transdutor_candidato::UtrdAuditiva};
use crate::adam::pcrt::dispersao::{PacotePlasticidade,FaceMaterial,RecepcaoPossivel,RAIO_OPERACIONAL_PM};
use super::{malha_snapshot_indice::{FonteMaterialUstr,ErroFonteMaterial},malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},
    malha_receptores_ril::{material_local,ErroReceptor},
    ustr_morfologia::{FormaUstr,Extremidade,ErroForma},ustr_captacao_material::{SuperficieUstr,ChegadaAoSomaCertificada,certificar},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::OcupacaoCandidata,
    ustr_contato_voxel::testemunhar,parametros::{USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_BASE_DIAM_PM}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSuperficieToda{Material(ErroFonteMaterial),Malha(ErroMalha),Receptor(ErroReceptor),Forma(ErroForma),Capacidade,EmissorOcupado}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CaptacaoPossivel{pub ustr:u64,pub parte:SuperficieUstr,pub recepcao:RecepcaoPossivel,pub caminho:ChegadaAoSomaCertificada}
#[derive(Clone,Debug)]
pub struct SuperficiesPossiveis{pub testemunhos:Vec<CaptacaoPossivel>,pub partes_pendentes:usize,pub centros_consultados:usize}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a.into_iter().zip(b).map(|(a,b)|a*b).sum()}
fn xyz(c:Voxel,d:[i128;3])->Result<Voxel,ErroSuperficieToda>{
    c.deslocar(i64::try_from(d[0]).map_err(|_|ErroSuperficieToda::Capacidade)?,i64::try_from(d[1]).map_err(|_|ErroSuperficieToda::Capacidade)?,i64::try_from(d[2]).map_err(|_|ErroSuperficieToda::Capacidade)?).ok_or(ErroSuperficieToda::Capacidade)
}
fn metade(n:i128,d:i128)->i128{
    let q=n.div_euclid(d);let r=n.rem_euclid(d);q+i128::from(2*r>d||2*r==d&&q.rem_euclid(2)!=0)
}
fn parte_ocupa(f:&FormaUstr,p:Voxel,parte:SuperficieUstr)->Result<bool,ErroSuperficieToda>{
    let(s,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroSuperficieToda::Forma)?;
    Ok(match parte{SuperficieUstr::Soma=>s==OcupacaoCandidata::Dentro,SuperficieUstr::Prolongamento(id)=>ps.iter().any(|&(i,x)|i==id&&x==OcupacaoCandidata::Dentro)})
}
fn ocupa_alguma(f:&FormaUstr,p:Voxel)->Result<bool,ErroSuperficieToda>{
    let(s,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroSuperficieToda::Forma)?;
    Ok(s!=OcupacaoCandidata::Fora||ps.iter().any(|x|x.1!=OcupacaoCandidata::Fora))
}
/// Semente interna -> ponto exterior. Subdivisão encontra vizinhança
/// da superfície; o testemunho final é inteiro e consultado no mapa.
/// Arredondamento do ponto de busca não autoriza a recepção.
fn limite(f:&FormaUstr,a:Voxel,b:Voxel,parte:SuperficieUstr)->Result<Option<Voxel>,ErroSuperficieToda>{
    if !parte_ocupa(f,a,parte)?||parte_ocupa(f,b,parte)?{return Ok(None);}
    let d=delta(a,b);let n=d.into_iter().map(i128::abs).max().unwrap();
    if n==0{return Ok(None);}
    let ponto=|k|xyz(a,d.map(|x|metade(x*k,n)));
    let(mut lo,mut hi)=(0,n);
    while hi-lo>1{let k=(lo+hi)/2;if parte_ocupa(f,ponto(k)?,parte)?{lo=k;}else{hi=k;}}
    Ok(Some(ponto(lo)?))
}
fn sementes_prolongamento(f:&FormaUstr,p:super::ustr_morfologia::Prolongamento,b:Voxel)->Result<Option<Vec<Voxel>>,ErroSuperficieToda>{
    let c=f.centro();
    let n=match p.extremidade{Extremidade::Livre{ponta}=>delta(c,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)};
    let w=delta(c,b).map(|x|2*x);let nn=dot(n,n);let h=dot(n,w);
    let d=if h<=0{(dot(w,w),1)}else if h>=nn{let q=std::array::from_fn::<_,3,_>(|i|w[i]-n[i]);(dot(q,q),1)}else{(dot(w,w)*nn-h*h,nn)};
    let r=2*(RAIO_OPERACIONAL_PM as i128+i128::from(USTR_PROTUBERANCIA_BASE_DIAM_PM/2)+4);
    if d.0>r*r*d.1{return Ok(None);}
    let h=(h.clamp(0,nn))/2;let proj=xyz(c,n.map(|x|metade(x*h,nn)))?;
    let comprimento=raiz_inteira_teto(nn as u128) as i128;
    let base=xyz(c,n.map(|x|metade(x*i128::from(USTR_DIAMETRO_PM/2+4),comprimento)))?;
    let ponta=match p.extremidade{
        Extremidade::Livre{ponta}=>ponta,
        Extremidade::ContatoCandidato{vizinho}=>{
            let t=testemunhar(c,vizinho,USTR_FRONTEIRA_INICIAL).map_err(|_|ErroSuperficieToda::Capacidade)?.primeiro.ok_or(ErroSuperficieToda::Capacidade)?;
            if (c.x,c.y,c.z)<(vizinho.x,vizinho.y,vizinho.z){t.menor}else{t.maior}
        }
    };
    Ok(Some(vec![proj,base,ponta]))
}
pub fn testemunhos_superficies(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,pacote:PacotePlasticidade)->Result<SuperficiesPossiveis,ErroSuperficieToda>{
    let b=pacote.face.exterior;
    let cs=m.formas_relevantes(lado,b,RAIO_OPERACIONAL_PM as i64+4).map_err(ErroSuperficieToda::Material)?;
    let mut ret=SuperficiesPossiveis{testemunhos:vec![],partes_pendentes:0,centros_consultados:cs.len()};
    for (id,f) in cs{
        if ocupa_alguma(&f,b)?{return Err(ErroSuperficieToda::EmissorOcupado);}
        let mut partes=vec![];
        let r=i128::from(USTR_DIAMETRO_PM/2)+RAIO_OPERACIONAL_PM as i128+4;
        if DistanciaEntreVoxels::medir(f.centro(),b).ok_or(ErroSuperficieToda::Capacidade)?.quadrado_pm2()<= (r*r) as u128{
            partes.push((SuperficieUstr::Soma,vec![f.centro()]));
        }
        for p in f.prolongamentos(){
            if let Some(v)=sementes_prolongamento(&f,*p,b)?{partes.push((SuperficieUstr::Prolongamento(p.id),v));}
        }
        for (parte,seeds) in partes{
            let antes=ret.testemunhos.len();let mut faces=BTreeSet::new();let mut propostas=vec![];
            for a in seeds{
                let Some(p)=limite(&f,a,b,parte)?else{continue;};
                for x in -1..=1{for y in -1..=1{for z in -1..=1{
                    let q=p.deslocar(x,y,z).ok_or(ErroSuperficieToda::Capacidade)?;
                    if !parte_ocupa(&f,q,parte)?{continue;}
                    for (x,y,z) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
                        let ext=q.deslocar(x,y,z).ok_or(ErroSuperficieToda::Capacidade)?;
                        if ocupa_alguma(&f,ext)?{continue;}
                        if !faces.insert((q.x,q.y,q.z,ext.x,ext.y,ext.z)){continue;}
                        let face=FaceMaterial::nova(q,ext).map_err(|_|ErroSuperficieToda::Capacidade)?;
                        if let Some(r)=pacote.propor_recepcao(face).map_err(|_|ErroSuperficieToda::Capacidade)?{propostas.push(r);}
                    }
                }}}
            }
            // Ordenação diagnóstica, não seleção causal. Testar primeiro
            // os menores tempos de difusão; preservar múltiplos pontos.
            propostas.sort_by_key(|r|(r.quantum_caracteristico,r.receptor.corpo.x,r.receptor.corpo.y,r.receptor.corpo.z));
            // Limite do relatório (propostas, nunca recepções efetivas).
            // A superfície inteira continua elegível; não afirmar que
            // uma amostra é a primeira ou a única.
            for r in propostas{
                let q=r.receptor.corpo;let ext=r.receptor.exterior;
                let a=m.material_em(lado,q).map_err(ErroSuperficieToda::Material)?;
                let e=m.material_em(lado,ext).map_err(ErroSuperficieToda::Material)?;
                let Some(x)=a.unico()else{continue;};
                if x.unidade!=id||!e.certos.is_empty()||!e.indeterminados.is_empty(){continue;}
                if let Ok(c)=certificar(&f,q,parte){
                    ret.testemunhos.push(CaptacaoPossivel{ustr:id,parte,recepcao:r,caminho:c});
                    break; // testemunho de existência por parte, NÃO eleição de receptor
                }
            }
            if ret.testemunhos.len()==antes{ret.partes_pendentes+=1;}
        }
    }Ok(ret)
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas,upro_crescimento_local_ril::{guardar_passo,GuardaTrecho}};
    use crate::{Instante,adam::{transducao::transdutor_candidato::OrigemTransdutiva,pcrt::dispersao::SinalPlasticidade,sdom::ustr_encaminhamento::Ida}};
    #[test]
    fn s197_mesmas_consultas_sem_resemear_no_motor(){
        use super::super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata,
            acesso_extracelular_ril::certificar_direto,upro_geometria::{TrechoUpro,Espessura},upro_crescimento_local_ril::guardar_passo_refinado};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let (mut superf,mut acessos,mut passos)=(0,0,0);
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};let a=aproximacao(&c,&sa,o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let mut p=a.primeiro_centro_no_nucleo;
            for _ in 0..100{
                let f=FaceMaterial::nova(p,p.deslocar(0,sg,0).unwrap()).unwrap();
                let pacote=PacotePlasticidade::novo(SinalPlasticidade::Propagacao(Ida{upro:faixa as u64,ramo:0,emissao:0}),Instante::ZERO,Instante::ZERO,1,f).unwrap();
                let (a,b)=(testemunhos_superficies(&m,lado,pacote),testemunhos_superficies(&ix,lado,pacote));superf+=1;
                match(a,b){
                    (Ok(a),Ok(b))=>{
                        assert_eq!(a.testemunhos,b.testemunhos);assert_eq!(a.partes_pendentes,b.partes_pendentes);assert_eq!(a.centros_consultados,b.centros_consultados);
                        for t in a.testemunhos{
                            let tubo=TrechoUpro::novo(p.deslocar(0,-sg*3_000_000,0).unwrap(),p,Espessura::inicial()).unwrap();
                            assert_eq!(certificar_direto(&m,lado,pacote.face,t.recepcao.receptor,&[tubo]).unwrap(),certificar_direto(&ix,lado,pacote.face,t.recepcao.receptor,&[tubo]).unwrap());acessos+=1;
                        }
                    },
                    (Err(ErroSuperficieToda::EmissorOcupado),Err(ErroSuperficieToda::EmissorOcupado))=>break,
                    (a,b)=>panic!("divergência de erro: {a:?} {b:?}"),
                }
                let q=p.deslocar(0,sg*1_000_000,0).unwrap();
                let (a,b)=(guardar_passo_refinado(&m,lado,p,q,100_000).unwrap(),guardar_passo_refinado(&ix,lado,p,q,100_000).unwrap());
                assert_eq!(a,b);passos+=1;
                if !matches!(a.0,GuardaTrecho::LivreQuantoUstr){break;}p=q;
            }
        }}
        println!("S197 consultas_superficie={} acessos={} passos_refinados={} mesmos voxels/identidades/tempos (sem entrega efetiva)",superf,acessos,passos);
    }
    #[test]
    fn s190_captacao_toda_superficie_no_avanco_cego_candidato(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let(mut n,mut achou,mut soma,mut prolong,mut col,mut inc,mut nada,mut pendentes)=(0,0,0,0,0,0,0,0);
        let(mut acessos,mut sem_acesso,mut raias_com_acesso,mut caixas)=(0,0,0,0u64);
        let provar=std::env::var_os("V21_CERTIFICAR_ACESSO").is_some();
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};let a=aproximacao(&c,&s,o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let mut p=a.primeiro_centro_no_nucleo;let mut finalizou=false;n+=1;
            for _ in 0..100{
                let ext=p.deslocar(0,sg,0).unwrap();
                let f=FaceMaterial::nova(p,ext).unwrap();
                let pacote=PacotePlasticidade::novo(SinalPlasticidade::Propagacao(Ida{upro:n,ramo:0,emissao:0}),Instante::ZERO,Instante::ZERO,1,f).unwrap();
                match testemunhos_superficies(&m,lado,pacote){
                    Ok(r)=>{pendentes+=r.partes_pendentes;if !r.testemunhos.is_empty(){
                        achou+=1;let mut algum=false;for t in r.testemunhos{match t.parte{SuperficieUstr::Soma=>soma+=1,SuperficieUstr::Prolongamento(_)=>prolong+=1}
                            if provar{
                                use super::super::{acesso_extracelular_ril::{certificar_direto,AcessoExtracelular},upro_geometria::{TrechoUpro,Espessura}};
                                let tubo=TrechoUpro::novo(p.deslocar(0,-sg*3_000_000,0).unwrap(),p,Espessura::inicial()).unwrap();
                                match certificar_direto(&m,lado,pacote.face,t.recepcao.receptor,&[tubo]).unwrap(){
                                    AcessoExtracelular::DiretoCertificado{caixas:c}=>{acessos+=1;caixas+=c;algum=true;},
                                    AcessoExtracelular::DiretoNaoCertificado=>sem_acesso+=1,
                                }
                            }
                        }if algum{raias_com_acesso+=1;}
                        finalizou=true;break; // só observar a primeira possibilidade, não dirigir a Upro
                    }},
                    Err(ErroSuperficieToda::EmissorOcupado)=>{col+=1;finalizou=true;break;},
                    Err(e)=>panic!("{e:?}"),
                }
                let q=p.deslocar(0,sg*1_000_000,0).unwrap();
                match guardar_passo(&m,lado,p,q).unwrap(){
                    GuardaTrecho::LivreQuantoUstr=>p=q,
                    GuardaTrecho::ColisaoCertificada{..}=>{col+=1;finalizou=true;break;},
                    GuardaTrecho::Indeterminado{..}=>{inc+=1;finalizou=true;break;}
                }
            }if !finalizou{nada+=1;}
        }}
        assert_eq!(n,achou+col+inc+nada);
        println!("S190 raias={} com_testemunho={} soma={} prolongamento={} colisoes={} indeterminadas={} sem_testemunho_100um={} partes_pendentes={} (NÃO entrega pacote)",n,achou,soma,prolong,col,inc,nada,pendentes);
        if provar{assert_eq!(acessos+sem_acesso,soma+prolong);println!("S191 raias_com_acesso={} caminhos_diretos_certificados={} caminhos_nao_certificados={} caixas={} (matéria Ustr inicial e segmento emissor estático)",raias_com_acesso,acessos,sem_acesso,caixas);}
    }
}
