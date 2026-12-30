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
#[cfg(test)]
mod tests{
    use super::*;
    use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,
        saidas_upro_cpro::SaidasUprosCandidatas,upro_crescimento_local_ril::{guardar_passo_refinado,GuardaTrecho}};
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
