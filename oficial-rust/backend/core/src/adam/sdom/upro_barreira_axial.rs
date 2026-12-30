//! S202: primeira barreira material na orientação axial proposta
//! pela Cpro, inclusive fora da fronteira regional. Não pré-escolhe
//! a direção depois da barreira; observa apenas o prefixo seguro.
//! A identidade do primeiro voxel é inteira e não depende do bloco.
use crate::Voxel;
use super::{malha_snapshot_indice::{MalhaRegionalIndexada,ErroIndiceMaterial},ustr_morfologia::{Extremidade,ErroForma},
    ustr_ocupacao::{caixa_fora_soma,caixa_fora_frusto,OcupacaoCandidata},ustr_material_rede::USTR_FRONTEIRA_INICIAL,
    upro_geometria::{TrechoUpro,Espessura,ErroUproGeom},parametros::{USTR_CREATION_RADIUS_PM,UPRO_DIAMETRO_INICIAL_PM}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroBarreira{Indice(ErroIndiceMaterial),Forma(ErroForma),Upro(ErroUproGeom),Capacidade,Direcao}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BarreiraAxial{LivreAte{pm:u64},Primeira{pm:u64,ustr:u64,voxel:Voxel},Indeterminada{a_partir_pm:u64}}
fn xyz(a:Voxel)->[i64;3]{[a.x,a.y,a.z]}
fn v(a:[i64;3])->Voxel{Voxel::novo(a[0],a[1],a[2])}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
pub fn primeira_barreira(m:&MalhaRegionalIndexada,a:Voxel,b:Voxel,max_caixas:u64)->Result<(BarreiraAxial,u64),ErroBarreira>{
    if a.x!=b.x||a.z!=b.z||a.y==b.y{return Err(ErroBarreira::Direcao);}
    let sg=if b.y>a.y{1}else{-1};
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroBarreira::Upro)?;
    let r=UPRO_DIAMETRO_INICIAL_PM/2;
    // Cilindro axial: discos planos no início e fim; nada além do y.
    let l=Voxel::novo(a.x,a.y.min(b.y),a.z).deslocar(-r,0,-r).ok_or(ErroBarreira::Capacidade)?;
    let h=Voxel::novo(a.x,a.y.max(b.y),a.z).deslocar(r,0,r).ok_or(ErroBarreira::Capacidade)?;
    let formas=m.formas_para_caixa(l,h,100_000).map_err(ErroBarreira::Indice)?;
    let (mut caixas,mut melhor,mut pendente)=(0u64,None::<(u64,u64,Voxel)>,None::<u64>);
    let (l0,h0)=(xyz(l),xyz(h));let rr=USTR_CREATION_RADIUS_PM;
    for (id,f) in formas{
        let c=f.centro();
        let lo=xyz(c.deslocar(-rr,-rr,-rr).ok_or(ErroBarreira::Capacidade)?);
        let hi=xyz(c.deslocar(rr,rr,rr).ok_or(ErroBarreira::Capacidade)?);
        let l=std::array::from_fn::<_,3,_>(|i|l0[i].max(lo[i]));let h=std::array::from_fn::<_,3,_>(|i|h0[i].min(hi[i]));
        if (0..3).any(|i|l[i]>h[i]){continue;}
        let ns=f.prolongamentos().iter().map(|p|match p.extremidade{Extremidade::Livre{ponta}=>delta(c,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)}).collect::<Vec<_>>();
        let mut pilha=vec![(l,h)];
        while let Some((l,h))=pilha.pop(){
            let kmin=if sg==1{a.y.abs_diff(l[1])}else{a.y.abs_diff(h[1])};
            if melhor.is_some_and(|w|w.0<=kmin){continue;}
            if caixas>=max_caixas{
                // A outra caixa ainda pode anteceder o testemunho;
                // devolver pendência conservadora desde a origem.
                return Ok((BarreiraAxial::Indeterminada{a_partir_pm:0},caixas));
            }
            caixas+=1;
            if tubo.caixa_fora(v(l),v(h)){continue;}
            if caixa_fora_soma(c,v(l),v(h))&&ns.iter().all(|&n|caixa_fora_frusto(c,n,v(l),v(h))){continue;}
            let ds=std::array::from_fn::<_,3,_>(|i|h[i].abs_diff(l[i]));
            let mm=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(l[i])+i128::from(ds[i]/2)).unwrap());
            let p=v(mm);
            if tubo.contem(p).map_err(ErroBarreira::Upro)?{
                let(soma,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroBarreira::Forma)?;
                let k=a.y.abs_diff(p.y);
                if soma==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro){
                    if melhor.is_none_or(|w|k<w.0){melhor=Some((k,id,p));}
                }else if l==h&&(soma==OcupacaoCandidata::Indeterminado||ps.iter().any(|x|x.1==OcupacaoCandidata::Indeterminado)){
                    pendente=Some(pendente.map_or(k,|x|x.min(k)));
                }
            }
            if l==h{continue;}
            let k=(0..3).max_by_key(|&i|ds[i]).unwrap();
            let mut he=h;he[k]=mm[k];let mut ld=l;ld[k]=mm[k]+1;
            if k==1&&sg<0{pilha.push((l,he));pilha.push((ld,h));}
            else{pilha.push((ld,h));pilha.push((l,he));}
        }
    }
    if let Some(p)=pendente{if melhor.is_none_or(|w|p<w.0){return Ok((BarreiraAxial::Indeterminada{a_partir_pm:p},caixas));}}
    Ok((match melhor{Some((pm,ustr,voxel))=>BarreiraAxial::Primeira{pm,ustr,voxel},None=>BarreiraAxial::LivreAte{pm:a.y.abs_diff(b.y)}},caixas))
}

/// S206: prova incremental da MESMA primeira barreira. A AABB
/// congelada restringe intervalos de y em que pode existir matéria.
/// Fora deles não há Ustr. Dentro, blocos de até 1µm são somente
/// estrutura de pesquisa; o primeiro bloco impedido é refinado até
/// o voxel exato. Nunca publicar ocupação futura.
pub fn primeira_barreira_blocos(m:&MalhaRegionalIndexada,a:Voxel,b:Voxel,max_caixas:u64)->Result<(BarreiraAxial,u64),ErroBarreira>{
    use super::upro_crescimento_local_ril::{guardar_passo_refinado,GuardaTrecho};
    use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
    if a.x!=b.x||a.z!=b.z||a.y==b.y{return Err(ErroBarreira::Direcao);}
    let sg=if b.y>a.y{1i64}else{-1};let total=a.y.abs_diff(b.y);
    let r=UPRO_DIAMETRO_INICIAL_PM/2;
    let l=Voxel::novo(a.x,a.y.min(b.y),a.z).deslocar(-r,0,-r).ok_or(ErroBarreira::Capacidade)?;
    let h=Voxel::novo(a.x,a.y.max(b.y),a.z).deslocar(r,0,r).ok_or(ErroBarreira::Capacidade)?;
    let mut intervalos=vec![];
    for (_,f) in m.formas_para_caixa(l,h,100_000).map_err(ErroBarreira::Indice)?{
        let y=i128::from(f.centro().y);let rr=i128::from(USTR_CREATION_RADIUS_PM);
        let x=(y-rr-i128::from(a.y))*i128::from(sg);
        let z=(y+rr-i128::from(a.y))*i128::from(sg);
        let i=x.min(z).max(0);let j=x.max(z).min(i128::from(total));
        if i<=j{intervalos.push((i as u64,j as u64));}
    }
    intervalos.sort_unstable();let mut unidos:Vec<(u64,u64)>=vec![];
    for (i,j) in intervalos{if let Some(u)=unidos.last_mut(){if u.1.saturating_add(1)>=i{u.1=u.1.max(j);continue;}}unidos.push((i,j));}
    let p=|k:u64|a.deslocar(0,sg*i64::try_from(k).map_err(|_|ErroBarreira::Capacidade)?,0).ok_or(ErroBarreira::Capacidade);
    let mut caixas=0;
    for (inicio,fim) in unidos{
        // Incluir o voxel do início e o do fim, mesmo intervalo com
        // um único centro. Ponto anterior fora do envelope já livre.
        let mut k=inicio.saturating_sub(1);let fim=fim.saturating_add(1).min(total);
        while k<fim{
            let q=k.saturating_add(1_000_000).min(fim);
            let guard=|d:u64|guardar_passo_refinado(m,UtrdAuditiva::Esquerda,p(k)?,p(d)?,max_caixas).map_err(|_|ErroBarreira::Capacidade);
            let (g,n)=guard(q)?;caixas+=n;
            match g{
                GuardaTrecho::LivreQuantoUstr=>{k=q;},
                GuardaTrecho::Indeterminado{..}=>return Ok((BarreiraAxial::Indeterminada{a_partir_pm:k},caixas)),
                GuardaTrecho::ColisaoCertificada{..}=>{
                    let(mut lo,mut hi)=(k+1,q);
                    while lo<hi{let mid=lo+(hi-lo)/2;let(g,n)=guard(mid)?;caixas+=n;
                        match g{GuardaTrecho::LivreQuantoUstr=>lo=mid+1,GuardaTrecho::ColisaoCertificada{..}=>hi=mid,
                            GuardaTrecho::Indeterminado{..}=>return Ok((BarreiraAxial::Indeterminada{a_partir_pm:k},caixas))}
                    }
                    if lo==k+1{
                        let (v,n)=primeira_barreira(m,p(k)?,p(lo)?,max_caixas)?;caixas+=n;
                        return Ok((match v{BarreiraAxial::Primeira{pm,ustr,voxel}=>BarreiraAxial::Primeira{pm:k+pm,ustr,voxel},BarreiraAxial::Indeterminada{a_partir_pm}=>BarreiraAxial::Indeterminada{a_partir_pm:k+a_partir_pm},BarreiraAxial::LivreAte{..}=>return Err(ErroBarreira::Capacidade)},caixas));
                    }
                    let (g,n)=guard(lo)?;caixas+=n;
                    let GuardaTrecho::ColisaoCertificada{ustr,voxel}=g else{return Err(ErroBarreira::Capacidade);};
                    if voxel.y.abs_diff(a.y)!=lo{return Err(ErroBarreira::Capacidade);}
                    return Ok((BarreiraAxial::Primeira{pm:lo,ustr,voxel},caixas));
                }
            }
        }
    }
    Ok((BarreiraAxial::LivreAte{pm:total},caixas))
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,
        saidas_upro_cpro::SaidasUprosCandidatas,upro_crescimento_local_ril::{guardar_passo_refinado,GuardaTrecho}};
    #[test]
    fn s206_primeira_barreira_em_blocos_e_direcao_permissiva(){
        use super::super::{upro_direcao_local::{escolher_material,ChaveEmpate,EscolhaDirecao},upro_material_dinamico::MaterialUprosCandidato};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let u=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        let (mut livres,mut col,mut inc,mut antes,mut caixas,mut desvios,mut sem,mut dir_inc)=(0,0,0,0,0,0,0,0);
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};let a=aproximacao(&c,&sa,o).unwrap();
            let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let fim=a.primeiro_centro_no_nucleo.deslocar(0,100_000_000*sg,0).unwrap();
            let (b,n)=primeira_barreira_blocos(&ix,a.saida,fim,100_000).unwrap();caixas+=n;
            match b{
                BarreiraAxial::LivreAte{..}=>livres+=1,
                BarreiraAxial::Indeterminada{..}=>inc+=1,
                BarreiraAxial::Primeira{pm,..}=>{
                    col+=1;if pm<a.distancia_pm{antes+=1;}
                    if pm==0{sem+=1;continue;}
                    let p=a.saida.deslocar(0,sg*i64::try_from(pm-1).unwrap(),0).unwrap();
                    let k=ChaveEmpate{semente:0x53444f4d,upro:faixa as u64+if lado==UtrdAuditiva::Direita{64}else{0},ramo:0,decisao:0};
                    match escolher_material(&ix,&u,lado,p,[0,sg,0],k,100_000).unwrap(){
                        EscolhaDirecao::Escolhida{direcao,..}=>{assert_ne!(direcao.componentes(),[0,sg as i8,0]);desvios+=1;},
                        EscolhaDirecao::SemPassoLocal=>sem+=1,
                        EscolhaDirecao::Indeterminada=>dir_inc+=1,
                    }
                }
            }
        }}
        assert_eq!(livres+col+inc,128);assert_eq!(desvios+sem+dir_inc,col);
        println!("S206 raias_livres={} primeiras_barreiras={} antes_fronteira={} indeterminadas={} caixas={} desvio_permissivo={} sem_passo={} direcao_indeterminada={} (somente matéria Ustr estática)",livres,col,antes,inc,caixas,desvios,sem,dir_inc);
    }
    #[test]
    fn s202_primeira_barreira_pelo_voxel_e_trajecto_inteiro(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let (mut livres,mut col,mut inc,mut antes,mut caixas)=(0,0,0,0,0);
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};let a=aproximacao(&c,&sa,o).unwrap();
            let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};
            let fim=a.primeiro_centro_no_nucleo.deslocar(0,100_000_000*sg,0).unwrap();
            let (b,ns)=primeira_barreira(&ix,a.saida,fim,500_000).unwrap();caixas+=ns;
            match b{
                BarreiraAxial::LivreAte{..}=>livres+=1,
                BarreiraAxial::Indeterminada{..}=>inc+=1,
                BarreiraAxial::Primeira{pm,ustr,voxel}=>{
                    col+=1;if pm<a.distancia_pm{antes+=1;}
                    let f=ix.snapshot().forma(ustr).unwrap();let(soma,ps)=f.material(voxel,USTR_FRONTEIRA_INICIAL).unwrap();
                    assert!(soma==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro));
                    assert_eq!(voxel.y.abs_diff(a.saida.y),pm);
                    // Último pm livre e primeiro ocupado, em nova
                    // consulta local. Não deslocar o eixo da Upro.
                    if pm>=2{
                        let inicio=a.saida.deslocar(0,sg*i64::try_from(pm-2).unwrap(),0).unwrap();
                        let livre=a.saida.deslocar(0,sg*i64::try_from(pm-1).unwrap(),0).unwrap();
                        let ocupado=a.saida.deslocar(0,sg*i64::try_from(pm).unwrap(),0).unwrap();
                        assert_eq!(guardar_passo_refinado(&ix,lado,inicio,livre,100_000).unwrap().0,GuardaTrecho::LivreQuantoUstr);
                        assert!(matches!(guardar_passo_refinado(&ix,lado,livre,ocupado,100_000).unwrap().0,GuardaTrecho::ColisaoCertificada{..}));
                    }
                }
            }
        }}
        assert_eq!(livres+col+inc,128);
        println!("S202 raias_livres={} primeira_barreira={} antes_fronteira={} indeterminadas={} caixas={} (trajetos potenciais, não ocupação)",livres,col,antes,inc,caixas);
    }
}
