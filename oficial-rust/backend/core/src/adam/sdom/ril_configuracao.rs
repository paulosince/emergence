//! S150: configuração auditiva candidata aprovada: RIL inscrito.
//! Conecta dados congelados e interfaces físicas já verificadas.
//! Não instala Uints, Upros ou Cpros e não executa transdução.
//! Portas são locais potenciais de passagem do corredor guiado;
//! entre raiz e porta deve existir trajetória material, sem teleporte.
use crate::Voxel;
use crate::adam::transducao::{hardware_v18::{HardwareBordaV18,ErroHardware},
    origens_fisicas::{CatalogoRaizesCandidato,RaizTransdutivaCandidata,ErroOrigemFisica},
    transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
use super::{nucleo_coclear::{NucleosCoclearesCandidatos,NucleoCoclearCandidato,ErroNucleo},
    portas_ril::{PortasTonotopicasCandidatas,PortaCandidata,ErroPortas},
    ril_campo::{EscalasRil,CampoRilCandidato,EncaixeRil,CompatibilidadeGrupoRil,ErroCarta,CelulaRil},
    ril_temporal::GrupoLocalMedido};
/// Decisão explícita de Paulo 30/12 12h56. Recorte permanece controle,
/// não instalação adicional nem mapa concorrente.
pub const ENCAIXE_RIL_CANDIDATO:EncaixeRil=EncaixeRil::Inscrita;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroConfiguracaoRil{Hardware(ErroHardware),Raiz(ErroOrigemFisica),Nucleo(ErroNucleo),Porta(ErroPortas),Carta(ErroCarta),DadosIncompativeis}
#[derive(Clone,Debug)]
pub struct ConfiguracaoRilCandidata{
    raizes:CatalogoRaizesCandidato,nucleos:NucleosCoclearesCandidatos,portas:PortasTonotopicasCandidatas,
    escalas:EscalasRil,campos:[CampoRilCandidato;2],
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ExtremosPotenciaisUpro{pub raiz:RaizTransdutivaCandidata,pub porta:PortaCandidata}
impl ConfiguracaoRilCandidata{
    pub fn carregar(hardware_borda:&[u8],geometria_raizes:&[u8],nucleos:&[u8],slots:&[u8],escalas:&[u8],campo:&[u8])->Result<Self,ErroConfiguracaoRil>{
        let hw=HardwareBordaV18::ler(hardware_borda).map_err(ErroConfiguracaoRil::Hardware)?;
        let raizes=CatalogoRaizesCandidato::ler_referencia_v20(geometria_raizes,&hw).map_err(ErroConfiguracaoRil::Raiz)?;
        let nucleos=NucleosCoclearesCandidatos::ler(nucleos).map_err(ErroConfiguracaoRil::Nucleo)?;
        if nucleos!=NucleosCoclearesCandidatos::referencia_v20().map_err(ErroConfiguracaoRil::Nucleo)?{return Err(ErroConfiguracaoRil::DadosIncompativeis);}
        let portas=PortasTonotopicasCandidatas::ler_slots_v20(slots,&nucleos).map_err(ErroConfiguracaoRil::Porta)?;
        let escalas=EscalasRil::ler(escalas).map_err(ErroConfiguracaoRil::Carta)?;
        let campos=[
            CampoRilCandidato::ler(nucleos.lado(UtrdAuditiva::Esquerda),campo,ENCAIXE_RIL_CANDIDATO).map_err(ErroConfiguracaoRil::Carta)?,
            CampoRilCandidato::ler(nucleos.lado(UtrdAuditiva::Direita),campo,ENCAIXE_RIL_CANDIDATO).map_err(ErroConfiguracaoRil::Carta)?,
        ];
        Ok(Self{raizes,nucleos,portas,escalas,campos})
    }
    pub fn raizes(&self)->&CatalogoRaizesCandidato{&self.raizes}
    pub fn nucleo(&self,lado:UtrdAuditiva)->NucleoCoclearCandidato{self.nucleos.lado(lado)}
    pub fn campo(&self,lado:UtrdAuditiva)->&CampoRilCandidato{&self.campos[if lado==UtrdAuditiva::Esquerda{0}else{1}]}
    pub fn extremos_potenciais(&self,origem:OrigemTransdutiva)->Result<ExtremosPotenciaisUpro,ErroConfiguracaoRil>{
        let raiz=self.raizes.consultar(origem).map_err(ErroConfiguracaoRil::Raiz)?;
        let porta=self.portas.consultar(origem.utrd,origem.faixa).ok_or(ErroConfiguracaoRil::DadosIncompativeis)?;
        // Mesma Utrd/faixa. Não é aresta de transmissão; registra
        // somente extremos que o crescimento poderá usar como guia.
        Ok(ExtremosPotenciaisUpro{raiz,porta})
    }
    pub fn regiao(&self,lado:UtrdAuditiva,p:Voxel)->Result<Option<CelulaRil>,ErroConfiguracaoRil>{
        self.campo(lado).localizar(p).map_err(ErroConfiguracaoRil::Carta)
    }
    pub fn compatibilidade_local<'a>(&'a self,lado:UtrdAuditiva,p:Voxel,grupo:&'a GrupoLocalMedido)->Result<Option<CompatibilidadeGrupoRil<'a>>,ErroConfiguracaoRil>{
        self.campo(lado).compatibilidades(p,grupo,&self.escalas).map_err(ErroConfiguracaoRil::Carta)
    }
}
#[cfg(test)]
pub(crate) fn carregar_fixture()->ConfiguracaoRilCandidata{
    let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let h=root.join("oficial-rust/ensaios/transducao-v18-rust/hardware");
    let ler=|f|std::fs::read(h.join(f)).unwrap();
    ConfiguracaoRilCandidata::carregar(&ler("hardware-borda.bin"),
        &std::fs::read(root.join("bancada-v20/v19-origens.bin")).unwrap(),
        &ler("nucleos-v20.bin"),&ler("slots-historicos-ril.bin"),
        &ler("ril-escalas.bin"),&ler("ril-campo.bin")).unwrap()
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s150_configuracao_conecta_todas_raizes_e_portas_sem_criar_unidades(){
        let c=carregar_fixture();let mut n=0;
        for r in c.raizes().iter(){
            let e=c.extremos_potenciais(r.origem).unwrap();
            assert_eq!(e.raiz,r);
            assert_eq!((e.porta.utrd,e.porta.faixa),(r.origem.utrd,r.origem.faixa));
            assert_ne!(e.raiz.local_cabeca,e.porta.local_cabeca);
            n+=1;
        }
        assert_eq!(n,43462);
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            assert_eq!(c.campo(lado).modo,EncaixeRil::Inscrita);
            assert_eq!(c.regiao(lado,c.nucleo(lado).centro()).unwrap(),Some(CelulaRil{r:32,i:32,l:32}));
        }
        println!("S150 configuração inscrita: {} origens e 128 saídas potenciais vinculadas por faixa, sem instalar Upros",n);
    }
}
