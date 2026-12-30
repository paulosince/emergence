//! S151: semeadura candidata de Ustrs no VOLUME do núcleo, e não uma
//! Ustr por região RIL. S-99 BCC 42 µm + jitter ±0,5 µm foi aprovado
//! como referência de comparação; não é densidade biológica congelada.
//! Registrar candidatos antes de construir morfologia/contatos. Carta
//! RIL somente consultada para auditoria de cobertura, sem ownership.
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
use super::{ril_configuracao::{ConfiguracaoRilCandidata,ErroConfiguracaoRil},
    ustr_semeadura::{SementeUstr,SitioBcc,amostrar,ErroSemeadura},
    nucleo_coclear::ErroNucleo,parametros::{USTR_DIAMETRO_PM,USTR_INITIAL_BCC_STEP_PM,USTR_INITIAL_JITTER_MAX_PM}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSementesRil{Capacidade,Geometria(ErroNucleo),Semente(ErroSemeadura),Ril(ErroConfiguracaoRil)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EncaixeSoma{
    /// Caixa circunscrita ao soma inteiramente no núcleo candidato.
    /// Só prova contenção no domínio, não ausência de outros materiais.
    ContencaoCertificada,
    /// Centro dentro, caixa não contida; requer verificação de esfera/
    /// domínio ou decisão de inicialização. Não descartar/mover em silêncio.
    InvestigarFronteira,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SementeNoNucleo{pub lado:UtrdAuditiva,pub semente:SementeUstr,pub encaixe:EncaixeSoma}
#[derive(Clone,Debug)]
pub struct CandidatosUstrRil{
    pub sementes:Vec<SementeNoNucleo>,pub contidas:usize,pub fronteira:usize,
    pub centros_na_carta:usize,pub centros_fora_carta:usize,pub rejeitadas_fora_nucleo:usize,pub rejeitadas_padding:usize,
}
/// Não altere parâmetros de unidade para preencher a carta. A semeadura
/// candidata usa o mesmo esquema físico em todo o núcleo. Qualquer
/// mudança de densidade exige comparação explícita em configuração.
pub fn semear_nucleo(c:&ConfiguracaoRilCandidata,lado:UtrdAuditiva,seed:u64,cap:usize)->Result<CandidatosUstrRil,ErroSementesRil>{
    semear_nucleo_regional(c,lado,seed,cap,None)
}
/// S186: padding apenas para distribuição inicial; não transforma a
/// região em parede nem limita futuras expansões justificadas.
pub fn semear_nucleo_regional(c:&ConfiguracaoRilCandidata,lado:UtrdAuditiva,seed:u64,cap:usize,padding:Option<i64>)->Result<CandidatosUstrRil,ErroSementesRil>{
    let n=c.nucleo(lado);let o=n.centro();
    let distrib=if let Some(r)=padding{n.com_padding_distribuicao(r).map_err(ErroSementesRil::Geometria)?}else{n};
    let e=n.eixos();let mut lim=[0;3];
    for i in 0..3{
        lim[i]=e[i].checked_add(USTR_INITIAL_JITTER_MAX_PM).ok_or(ErroSementesRil::Capacidade)?
            .checked_div(USTR_INITIAL_BCC_STEP_PM).ok_or(ErroSementesRil::Capacidade)?.checked_add(2).ok_or(ErroSementesRil::Capacidade)?;
    }
    let mut out=CandidatosUstrRil{sementes:Vec::new(),contidas:0,fronteira:0,centros_na_carta:0,centros_fora_carta:0,rejeitadas_fora_nucleo:0,rejeitadas_padding:0};
    for x in -lim[0]..=lim[0]{for y in -lim[1]..=lim[1]{for z in -lim[2]..=lim[2]{
        for corpo in [false,true]{
            let s=amostrar(o,SitioBcc{x,y,z,corpo},seed).map_err(ErroSementesRil::Semente)?;
            if !n.contem(s.centro).map_err(ErroSementesRil::Geometria)?{
                out.rejeitadas_fora_nucleo=out.rejeitadas_fora_nucleo.checked_add(1).ok_or(ErroSementesRil::Capacidade)?;
                continue;
            }
            if padding.is_some()&&!distrib.contem(s.centro).map_err(ErroSementesRil::Geometria)?{out.rejeitadas_padding+=1;continue;}
            if out.sementes.len()>=cap{return Err(ErroSementesRil::Capacidade);}
            let encaixe=if n.caixa_soma_contida(s.centro,USTR_DIAMETRO_PM/2).map_err(ErroSementesRil::Geometria)?{
                out.contidas+=1;EncaixeSoma::ContencaoCertificada
            }else{out.fronteira+=1;EncaixeSoma::InvestigarFronteira};
            if c.regiao(lado,s.centro).map_err(ErroSementesRil::Ril)?.is_some(){out.centros_na_carta+=1;}else{out.centros_fora_carta+=1;}
            out.sementes.push(SementeNoNucleo{lado,semente:s,encaixe});
        }
    }}}
    Ok(out)
}
/// Limite inferior de separação de centros para qualquer par de sítios
/// BCC distintos com o jitter aprovado. Não prova contato dos
/// prolongamentos nem ocupação por outras categorias.
pub fn limite_inferior_d2_bcc()->u128{
    let passo=USTR_INITIAL_BCC_STEP_PM as u128;let jitter=2*USTR_INITIAL_JITTER_MAX_PM as u128;
    let mesma=passo-jitter;let oposta=passo/2-jitter;
    (mesma*mesma).min(3*oposta*oposta)
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ril_configuracao::carregar_fixture;
    #[test]
    fn s151_semeadura_corpos_preservados_sem_ustres_por_celula(){
        let c=carregar_fixture();
        assert!(limite_inferior_d2_bcc()>u128::from(USTR_DIAMETRO_PM as u64).pow(2));
        let mut total=0;
        for (lado,seed) in [(UtrdAuditiva::Esquerda,0x53444f45),(UtrdAuditiva::Direita,0x53444f44)]{
            let d=semear_nucleo(&c,lado,seed,1_000_000).unwrap();
            assert_eq!(d.sementes.len(),d.contidas+d.fronteira);
            assert_eq!(d.sementes.len(),d.centros_na_carta+d.centros_fora_carta);
            assert!(d.centros_na_carta>0&&d.centros_fora_carta>0);
            assert!(d.sementes.windows(2).all(|x|x[0].semente.sitio<x[1].semente.sitio));
            println!("S151 {:?} sementes={} contidas={} fronteira={} dentro_carta={} fora_carta={} centros_fora_nucleo={}",lado,d.sementes.len(),d.contidas,d.fronteira,d.centros_na_carta,d.centros_fora_carta,d.rejeitadas_fora_nucleo);
            total+=d.sementes.len();
        }
        println!("S151 total={} min_d2_bcc_pm2={} (não cria Ustr/Uint)",total,limite_inferior_d2_bcc());
    }
}
