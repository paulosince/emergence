//! S185: localização de superfícies candidatas de recepção SPP/SPI
//! na malha física de referência. Não usa a área de influência como
//! trajeto, nem atribui alvo ao pacote. Uma proposta ainda requer
//! prova de acesso extracelular e presença material de todos os tipos.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva,medidas::DistanciaEntreVoxels};
use crate::adam::pcrt::dispersao::{PacotePlasticidade,FaceMaterial,RecepcaoPossivel,ErroDispersao,RAIO_OPERACIONAL_PM};
use super::{malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},
    ustr_material_rede::{ConsultaMaterial,Atribuicao,USTR_FRONTEIRA_INICIAL},
    ustr_morfologia::{Extremidade,ErroForma},ustr_ocupacao::OcupacaoCandidata,
    ustr_contato_voxel::{testemunhar,ErroContato},ustr_trilhos::PontaRef,
    parametros::USTR_PROTUBERANCIA_PONTA_DIAM_PM};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroReceptor{Malha(ErroMalha),Forma(ErroForma),Contato(ErroContato),Dispersao(ErroDispersao),Capacidade}
pub fn material_local(m:&MalhaInicialCandidata,lado:UtrdAuditiva,p:Voxel)->Result<ConsultaMaterial,ErroReceptor>{
    use OcupacaoCandidata::*;
    let cs=m.centros_locais_para_material(lado,p).map_err(ErroReceptor::Malha)?;
    let mut ret=ConsultaMaterial{certos:vec![],indeterminados:vec![]};
    for u in cs{
        let f=m.forma(u.id).map_err(ErroReceptor::Malha)?;
        let (soma,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroReceptor::Forma)?;
        let mut a=Atribuicao{unidade:u.id,soma:soma==Dentro,prolongamentos:vec![]};
        let mut b=Atribuicao{unidade:u.id,soma:soma==Indeterminado,prolongamentos:vec![]};
        for (id,r) in ps{match r{Dentro=>a.prolongamentos.push(id),Indeterminado=>b.prolongamentos.push(id),Fora=>{}}}
        if a.soma||!a.prolongamentos.is_empty(){ret.certos.push(a);}
        if b.soma||!b.prolongamentos.is_empty(){ret.indeterminados.push(b);}
    }Ok(ret)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PontaReceptoraPossivel{pub ponta:PontaRef,pub recepcao:RecepcaoPossivel}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CandidatosReceptores{
    pub faces:Vec<PontaReceptoraPossivel>,
    pub discos_pendentes:Vec<PontaRef>,
    pub centros_consultados:usize,
}
const RT:u128=USTR_PROTUBERANCIA_PONTA_DIAM_PM as u128/2;
/// Buscar candidatos cujo envelope material poderia incluir superfície
/// terminal ao alcance. Se a ponta central não fornece testemunho,
/// não confundir isso com a ausência de toda a superfície do disco.
pub fn receptores_ustr_candidatos(m:&MalhaInicialCandidata,lado:UtrdAuditiva,pacote:PacotePlasticidade)->Result<CandidatosReceptores,ErroReceptor>{
    let r=RAIO_OPERACIONAL_PM+RT+4;
    let candidatos=m.centros_locais_para_esfera(lado,pacote.face.exterior,i64::try_from(r).map_err(|_|ErroReceptor::Capacidade)?).map_err(ErroReceptor::Malha)?;
    let mut ret=CandidatosReceptores{faces:vec![],discos_pendentes:vec![],centros_consultados:candidatos.len()};
    for u in candidatos{
        let f=m.forma(u.id).map_err(ErroReceptor::Malha)?;
        for p in f.prolongamentos(){
            let ponta=PontaRef{ustr:u.id,prolongamento:p.id};
            let terminal=match p.extremidade{
                Extremidade::Livre{ponta}=>ponta,
                Extremidade::ContatoCandidato{vizinho}=>{
                    let Some(t)=testemunhar(u.centro,vizinho,USTR_FRONTEIRA_INICIAL).map_err(ErroReceptor::Contato)?.primeiro else{
                        ret.discos_pendentes.push(ponta);continue;
                    };
                    if (u.centro.x,u.centro.y,u.centro.z)<(vizinho.x,vizinho.y,vizinho.z){t.menor}else{t.maior}
                }
            };
            let d=DistanciaEntreVoxels::medir(terminal,pacote.face.exterior).ok_or(ErroReceptor::Capacidade)?.quadrado_pm2();
            if d>r*r{continue;} // cápsula conservadora do disco terminal
            let m0=material_local(m,lado,terminal)?;
            if !m0.unico().is_some_and(|a|a.unidade==u.id&&a.prolongamentos.contains(&p.id)){
                ret.discos_pendentes.push(ponta);continue;
            }
            let antes=ret.faces.len();
            for (x,y,z) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
                let ext=terminal.deslocar(x,y,z).ok_or(ErroReceptor::Capacidade)?;
                let material=material_local(m,lado,ext)?;
                if !material.certos.is_empty()||!material.indeterminados.is_empty(){continue;}
                let face=FaceMaterial::nova(terminal,ext).map_err(ErroReceptor::Dispersao)?;
                if let Some(recepcao)=pacote.propor_recepcao(face).map_err(ErroReceptor::Dispersao)?{
                    ret.faces.push(PontaReceptoraPossivel{ponta,recepcao});
                }
            }
            if ret.faces.len()==antes{ret.discos_pendentes.push(ponta);}
        }
    }Ok(ret)
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas};
    use crate::{Instante,adam::{transducao::transdutor_candidato::OrigemTransdutiva,pcrt::dispersao::SinalPlasticidade,sdom::ustr_encaminhamento::Ida}};
    #[test]
    fn s185_superficies_receptoras_reais_na_fronteira_potencial(){
        let c=carregar_fixture();let m=if std::env::var_os("V21_MALHA_REGIONAL").is_some(){MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap()}else{MalhaInicialCandidata::nova(&c,[0x53444f45,0x53444f44],1_000_000).unwrap()};
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let mut total=0;let(mut faces,mut discos,mut com_receptor,mut fronteiras,mut conflito_fonte)=(0,0,0,0,0);
        let mut trace=String::new();use std::fmt::Write;
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};let a=aproximacao(&c,&s,o).unwrap();
            let p=a.primeiro_centro_no_nucleo;let sg=if p.y>a.saida.y{1}else{-1};let q=p.deslocar(0,sg,0).unwrap();
            let face=FaceMaterial::nova(p,q).unwrap();total+=1;
            // Fonte hipotética da Upro no primeiro centro do núcleo;
            // se a matéria Ustr já ocupa esta face, não propor emissão.
            let verificacao=(||->Result<bool,ErroReceptor>{
                for p in [p,q]{let v=material_local(&m,lado,p)?;if !v.certos.is_empty()||!v.indeterminados.is_empty(){return Ok(false);}}Ok(true)
            })();
            match verificacao{
                Ok(true)=>{},Ok(false)=>{conflito_fonte+=1;continue;},
                Err(ErroReceptor::Malha(ErroMalha::FronteiraPendente))=>{fronteiras+=1;continue;},Err(e)=>panic!("{e:?}")
            }
            let pacote=PacotePlasticidade::novo(SinalPlasticidade::Propagacao(Ida{upro:total,ramo:0,emissao:0}),Instante::ZERO,Instante::ZERO,1,face).unwrap();
            let r=match receptores_ustr_candidatos(&m,lado,pacote){
                Ok(r)=>r,Err(ErroReceptor::Malha(ErroMalha::FronteiraPendente))=>{fronteiras+=1;continue;},Err(e)=>panic!("{e:?}")
            };
            faces+=r.faces.len();discos+=r.discos_pendentes.len();if !r.faces.is_empty(){com_receptor+=1;}
            for v in &r.faces{assert!(v.recepcao.distancia2_pm<=RAIO_OPERACIONAL_PM.pow(2));}
            writeln!(trace,"{:?}\t{}\t{}\t{}\t{}",lado,faixa,r.centros_consultados,r.faces.len(),r.discos_pendentes.len()).unwrap();
        }}
        println!("S185 fontes_potenciais={} com_receptor_candidato={} faces={} discos_pendentes={} fronteira_pendente={} conflito_fonte_ustr={} (não entregar sinal)",total,com_receptor,faces,discos,fronteiras,conflito_fonte);
        if let Ok(p)=std::env::var("V21_RECEPTORES_TRACE"){std::fs::write(p,trace).unwrap();}
    }
}
