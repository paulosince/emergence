//! S182: plano de aproximação basal para a bancada com SDOM vazio
//! de Ustr/Uint. Separação primária Upro↔Upro deve estar auditada;
//! não usar como licença para atravessar outra matéria. Ao chegar à
//! fronteira, entrega evento de PASSAGEM à futura dinâmica local.
use std::collections::BTreeMap;
use crate::{Instante,adam::transducao::transdutor_candidato::OrigemTransdutiva};
use super::{ril_configuracao::ConfiguracaoRilCandidata,saidas_upro_cpro::SaidasUprosCandidatas,upro_distal_ril::TemposCproCompleta,
    cpro_hardware_candidato::ComprimentosCproFixos,aproximacao_nucleo_ril::{aproximacao,AproximacaoPotencial,ErroAproximacao},
    aproximacao_tempo::{RelogioAproximacao,EncontroAproximacao,ErroAproximacaoTempo},cpro_estado_candidato::{IncidenciaCpro,EncontroPonta,LugarPonta}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPlanoAproximacao{Geometria(ErroAproximacao),Tempo(ErroAproximacaoTempo),Ausente,LugarInvalido,Configuracao}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TipoMarcoAproximacao{Inicio,Fronteira}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MarcoAproximacao{pub origem:OrigemTransdutiva,pub instante:Instante,pub tipo:TipoMarcoAproximacao}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RegistroAproximacao{pub incidencia:IncidenciaCpro,pub encontro:EncontroAproximacao}
pub struct PlanoAproximacaoVaziaCandidato{
    p:BTreeMap<OrigemTransdutiva,AproximacaoPotencial>,
    t:BTreeMap<OrigemTransdutiva,TemposCproCompleta>,
    comprimentos:ComprimentosCproFixos,
}
impl PlanoAproximacaoVaziaCandidato{
    pub fn novo(c:&ConfiguracaoRilCandidata,s:&SaidasUprosCandidatas,t:BTreeMap<OrigemTransdutiva,TemposCproCompleta>,comprimentos:ComprimentosCproFixos)->Result<Self,ErroPlanoAproximacao>{
        if t.len()!=c.raizes().len(){return Err(ErroPlanoAproximacao::Configuracao);}
        let mut p=BTreeMap::new();
        for r in c.raizes().iter(){
            let o=r.origem;if !t.contains_key(&o){return Err(ErroPlanoAproximacao::Ausente);}
            p.insert(o,aproximacao(c,s,o).map_err(ErroPlanoAproximacao::Geometria)?);
        }Ok(Self{p,t,comprimentos})
    }
    fn relogio(&self,o:OrigemTransdutiva,nascimento:Instante)->Result<RelogioAproximacao,ErroPlanoAproximacao>{
        let p=*self.p.get(&o).ok_or(ErroPlanoAproximacao::Ausente)?;let t=*self.t.get(&o).ok_or(ErroPlanoAproximacao::Ausente)?;
        RelogioAproximacao::novo(p,t,nascimento).map_err(ErroPlanoAproximacao::Tempo)
    }
    pub fn marcos(&self,o:OrigemTransdutiva,nascimento:Instante)->Result<[MarcoAproximacao;2],ErroPlanoAproximacao>{
        let r=self.relogio(o,nascimento)?;
        Ok([MarcoAproximacao{origem:o,instante:r.inicio(),tipo:TipoMarcoAproximacao::Inicio},MarcoAproximacao{origem:o,instante:r.prazo_fronteira(),tipo:TipoMarcoAproximacao::Fronteira}])
    }
    pub fn encontro(&self,e:EncontroPonta,nascimento:Instante)->Result<RegistroAproximacao,ErroPlanoAproximacao>{
        if e.lugar!=LugarPonta::NaSaidaCpro{return Err(ErroPlanoAproximacao::LugarInvalido);}
        let o=e.incidencia.origem;let r=self.relogio(o,nascimento)?;
        let a=r.encontro(e.incidencia.fonte,|k|self.comprimentos.conducao_com_distancia(o,k).map_err(|_|ErroAproximacaoTempo::Refino)).map_err(ErroPlanoAproximacao::Tempo)?;
        if a.instante<e.instante{return Err(ErroPlanoAproximacao::Tempo(ErroAproximacaoTempo::Tempo));}
        Ok(RegistroAproximacao{incidencia:e.incidencia,encontro:a})
    }
}
