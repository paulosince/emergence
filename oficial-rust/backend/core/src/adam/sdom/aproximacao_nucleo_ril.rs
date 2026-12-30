//! S177: fronteira geométrica da aproximação após a Cpro.
//! A direção é a referência do piloto V203 (longitudinal, para dentro
//! do núcleo), sem alvo Uint/Ustr pré-atribuído. Não reusar a velocidade
//! instrumental histórica sem decisão. Corpo e ocupação são distintos:
//! cruzar a fronteira analítica não comprova contato ou volume livre.
use crate::{Voxel,adam::transducao::transdutor_candidato::OrigemTransdutiva};
use super::{ril_configuracao::ConfiguracaoRilCandidata,nucleo_coclear::{NucleoCoclearCandidato,ErroNucleo},saidas_upro_cpro::SaidasUprosCandidatas};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAproximacao{Nucleo(ErroNucleo),Capacidade,PortaInterior,ProjecaoExterior,Ausente}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AproximacaoPotencial{pub origem:OrigemTransdutiva,pub saida:Voxel,pub primeiro_centro_no_nucleo:Voxel,pub distancia_pm:u64}
/// Primeiro centro de voxel no domínio em linha para dentro, sem
/// fracionar voxel de matéria ou calcular raiz quadrada em float.
pub fn primeiro_centro(n:NucleoCoclearCandidato,p:Voxel)->Result<(Voxel,u64),ErroAproximacao>{
    if n.contem(p).map_err(ErroAproximacao::Nucleo)?{return Err(ErroAproximacao::PortaInterior);}
    let o=n.centro();
    let sg=if o.y>p.y{1i64}else{-1};
    let q=Voxel::novo(p.x,o.y,p.z);
    if !n.contem(q).map_err(ErroAproximacao::Nucleo)?{return Err(ErroAproximacao::ProjecaoExterior);}
    let mut lo=0u64;let mut hi=p.y.abs_diff(o.y);
    let ponto=|d:u64|->Result<Voxel,ErroAproximacao>{
        let d=i64::try_from(d).map_err(|_|ErroAproximacao::Capacidade)?;
        p.deslocar(0,d.checked_mul(sg).ok_or(ErroAproximacao::Capacidade)?,0).ok_or(ErroAproximacao::Capacidade)
    };
    while hi-lo>1{
        let m=lo+(hi-lo)/2;
        if n.contem(ponto(m)?).map_err(ErroAproximacao::Nucleo)?{hi=m;}else{lo=m;}
    }Ok((ponto(hi)?,hi))
}
pub fn aproximacao(c:&ConfiguracaoRilCandidata,s:&SaidasUprosCandidatas,o:OrigemTransdutiva)->Result<AproximacaoPotencial,ErroAproximacao>{
    let p=s.consultar(o).ok_or(ErroAproximacao::Ausente)?.saida_local_cabeca;
    let(q,d)=primeiro_centro(c.nucleo(o.utrd),p)?;
    Ok(AproximacaoPotencial{origem:o,saida:p,primeiro_centro_no_nucleo:q,distancia_pm:d})
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{ril_configuracao::carregar_fixture,upro_crescimento_tempo::FS_PM_BASAL};
    #[test]
    fn s177_primeira_fronteira_exata_de_todas_as_saidas(){
        let c=carregar_fixture();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let(mut min,mut max)=(u64::MAX,0);let mut n=0;let mut t=String::new();use std::fmt::Write;
        for v in s.iter(){
            let a=aproximacao(&c,&s,v.origem).unwrap();assert_eq!(a.saida,v.saida_local_cabeca);
            let q=a.primeiro_centro_no_nucleo;let nu=c.nucleo(a.origem.utrd);let sg=if q.y>a.saida.y{1}else{-1};
            assert!(nu.contem(q).unwrap());assert!(!nu.contem(q.deslocar(0,-sg,0).unwrap()).unwrap());
            assert_eq!(a.distancia_pm,q.y.abs_diff(a.saida.y));
            assert_eq!((q.x,q.z),(a.saida.x,a.saida.z));
            min=min.min(a.distancia_pm);max=max.max(a.distancia_pm);n+=1;
            writeln!(t,"{:?}\t{}\t{}\t{}\t{}\t{}\t{}",a.origem.utrd,a.origem.faixa,a.origem.ponto,q.x,q.y,q.z,a.distancia_pm).unwrap();
        }
        assert_eq!(n,43462);assert_eq!(s.proximidades_incompativeis(),0);
        // Mesmas seções transversais em linhas longitudinais paralelas;
        // não implica separação de Ustrs ou outras matérias no domínio.
        println!("S177 saídas={} primeiro_centro_exato={}..{}pm tempo_se_basal={}..{}fs (nenhum alvo ou crescimento instalado)",n,min,max,u128::from(min)*FS_PM_BASAL,u128::from(max)*FS_PM_BASAL);
        if let Ok(p)=std::env::var("V21_APROXIMACAO_TRACE"){std::fs::write(p,t).unwrap();}
    }
}
