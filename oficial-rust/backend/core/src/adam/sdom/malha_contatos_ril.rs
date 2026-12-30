//! S158: contato e continuidade dos trilhos na população inicial
//! candidata completa, por consulta local que não ignora outros corpos.
//! Não constitui enlace e não registra transporte. O certificado
//! só vale para este snapshot inicial, antes de crescimento.
use std::collections::BTreeMap;
use super::{malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},
    ustr_material_rede::{ResultadoContato,ContatoCandidato,USTR_FRONTEIRA_INICIAL},
    ustr_contato_voxel::{testemunhar,ErroContato},
    ustr_mapa_formas::{MapaFormasCandidato,ErroMapaFormas},
    ustr_trilho_material::{certificar,CertificadoTrilho,ErroCertificado},
    ustr_morfologia::Extremidade,parametros::USTR_CREATION_RADIUS_PM};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroContatoMalha{Malha(ErroMalha),Contato(ErroContato),Mapa(ErroMapaFormas),Trilho(ErroCertificado)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TrilhosContiguosCandidatos{pub contato:ContatoCandidato,pub menor:CertificadoTrilho,pub maior:CertificadoTrilho}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultadoTrilhos{SemContato(ResultadoContato),Candidato(TrilhosContiguosCandidatos)}
/// Exige reciprocidade na forma, voxels diferentes com face comum,
/// ocupantes exclusivos perante TODOS os candidatos no envelope
/// material de cada voxel, continuidade de cada trecho até o soma.
pub fn testemunhar_trilhos(m:&MalhaInicialCandidata,a:u64,b:u64)->Result<ResultadoTrilhos,ErroContatoMalha>{
    use ResultadoContato::*;
    let (Some(u),Some(v))=(m.centro(a),m.centro(b))else{return Ok(ResultadoTrilhos::SemContato(AusenciaDeUnidade));};
    if u.chave.lado!=v.chave.lado||a==b{return Ok(ResultadoTrilhos::SemContato(SemParGeometrico));}
    let fa=m.forma(a).map_err(ErroContatoMalha::Malha)?;let fb=m.forma(b).map_err(ErroContatoMalha::Malha)?;
    if !fa.prolongamentos().iter().any(|p|p.extremidade==Extremidade::ContatoCandidato{vizinho:v.centro})||
       !fb.prolongamentos().iter().any(|p|p.extremidade==Extremidade::ContatoCandidato{vizinho:u.centro}){
        return Ok(ResultadoTrilhos::SemContato(SemParGeometrico));
    }
    let Some(w)=testemunhar(u.centro,v.centro,USTR_FRONTEIRA_INICIAL).map_err(ErroContatoMalha::Contato)?.primeiro else{
        return Ok(ResultadoTrilhos::SemContato(SemTestemunhoLocal));};
    let mut formas=BTreeMap::from([(a,fa),(b,fb)]);
    for p in [w.menor,w.maior]{
        for x in m.centros_locais_para_material(u.chave.lado,p).map_err(ErroContatoMalha::Malha)?{
            if !formas.contains_key(&x.id){formas.insert(x.id,m.forma(x.id).map_err(ErroContatoMalha::Malha)?);}
        }
    }
    let mapa=MapaFormasCandidato::novo(formas.into_iter().collect(),USTR_CREATION_RADIUS_PM,1024).map_err(ErroContatoMalha::Mapa)?;
    let r=mapa.contato_candidato(a,b).map_err(ErroContatoMalha::Mapa)?;
    let Candidato(contato)=r else{return Ok(ResultadoTrilhos::SemContato(r));};
    let menor=certificar(mapa.forma(contato.menor).unwrap(),contato.prolong_menor,contato.voxel_menor).map_err(ErroContatoMalha::Trilho)?;
    let maior=certificar(mapa.forma(contato.maior).unwrap(),contato.prolong_maior,contato.voxel_maior).map_err(ErroContatoMalha::Trilho)?;
    Ok(ResultadoTrilhos::Candidato(TrilhosContiguosCandidatos{contato,menor,maior}))
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ril_configuracao::carregar_fixture;
    use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
    use std::collections::BTreeSet;
    #[test]
    fn s158_trilhos_do_catalogo_ril_em_todas_as_faixas_r(){
        let c=carregar_fixture();let m=if std::env::var_os("V21_MALHA_REGIONAL").is_some(){MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap()}else{MalhaInicialCandidata::nova(&c,[0x53444f45,0x53444f44],1_000_000).unwrap()};
        // Uma estação testemunho por R e ouvido, escolhida unicamente
        // por proximidade ao centro I/L da carta. Não escolhe por contato.
        let mut amostras=BTreeMap::new();
        for u in m.centros(){
            if let Some(r)=c.regiao(u.chave.lado,u.centro).unwrap(){
                let score=(u8::abs_diff(r.i,31) as u16+u8::abs_diff(r.l,31) as u16,u.id);
                let a=amostras.entry((u.chave.lado,r.r)).or_insert(score);
                if score<*a{*a=score;}
            }
        }
        assert_eq!(amostras.len(),128);
        let mut pares=BTreeSet::new();let mut pendentes=0;
        for &(_,id) in amostras.values(){
            match m.vizinhos_reais(id){
                Ok(v)=>for u in v{pares.insert((id.min(u.id),id.max(u.id)));},
                Err(ErroMalha::FronteiraPendente)=>pendentes+=1,
                Err(e)=>panic!("{e:?}"),
            }
        }
        let(mut contiguos,mut sem,mut falhas)=(0,0,0);
        let mut trace=String::new();use std::fmt::Write;
        for &(a,b) in &pares{
            let t=testemunhar_trilhos(&m,a,b);
            assert_eq!(t,testemunhar_trilhos(&m,b,a));
            match t{
                Ok(ResultadoTrilhos::Candidato(x))=>{
                    let w=x.contato;let p=w.voxel_menor;let q=w.voxel_maior;
                    assert_eq!(p.x.abs_diff(q.x)+p.y.abs_diff(q.y)+p.z.abs_diff(q.z),1);
                    assert_eq!(m.centro(w.menor).unwrap().centro,x.menor.centro_soma);
                    assert_eq!(m.centro(w.maior).unwrap().centro,x.maior.centro_soma);
                    writeln!(trace,"C\t{a}\t{b}\t{:?}",x).unwrap();contiguos+=1;
                },
                Ok(ResultadoTrilhos::SemContato(r))=>{writeln!(trace,"S\t{a}\t{b}\t{r:?}").unwrap();sem+=1;},
                Err(ErroContatoMalha::Malha(ErroMalha::FronteiraPendente))=>{writeln!(trace,"F\t{a}\t{b}").unwrap();falhas+=1;},
                Err(e)=>panic!("{e:?}"),
            }
        }
        assert_eq!(pares.len(),contiguos+sem+falhas);assert!(contiguos>0);
        let a=amostras[&(UtrdAuditiva::Esquerda,32)].1;let b=amostras[&(UtrdAuditiva::Direita,32)].1;
        assert_eq!(testemunhar_trilhos(&m,a,b),Ok(ResultadoTrilhos::SemContato(ResultadoContato::SemParGeometrico)));
        println!("S158 estações={} pares={} trilhos_contiguos={} sem_contato={} fronteiras_de_estacao={} fronteiras_de_par={} (nenhum enlace criado)",amostras.len(),pares.len(),contiguos,sem,pendentes,falhas);
        if let Ok(path)=std::env::var("V21_MALHA_CONTATOS_TRACE"){std::fs::write(path,trace).unwrap();}
    }
}
