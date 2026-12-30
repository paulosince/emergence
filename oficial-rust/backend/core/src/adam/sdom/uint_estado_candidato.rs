//! S124: acopla identidade do corpo/owner candidato ao estado LOCAL da
//! integração, sem confundir PCRT e dinâmica de acesso. Sem gatilho
//! autônomo: a referência constitutiva e identidade do evento provêm de
//! proposta explícita; Upro/convergência causal e agenda geral ainda faltam.
//! Esta estrutura não cria relógio próprio.
use std::collections::BTreeMap;
use crate::{Instante,Voxel};
use super::{ustr_mapa_formas::MapaFormasCandidato,ustr_territorio_inicial::TerritorioInicialCandidato,
    ustr_ownership::{RegraOwnership,Ownership},uint_material_candidato::SomaUintCandidata,
    uint_constituicao_candidata::{ConstituirUintCandidata,ResultadoProposta,ErroProposta},
    integracao::{Uint,Arrival,Fault,Effect,Magnitude}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PropostaConstitutiva {
    pub uint:u64,pub centro:Voxel,
    /// Identidade do evento/registro de convergência que fornece a referência.
    /// Não confundir com ID de unidade, classe de estímulo ou alvo.
    pub evento_constituicao:u64,
    pub magnitude_referencia:Magnitude,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RegistroConstitutivo{pub proposta:PropostaConstitutiva,pub desde:Instante}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ResultadoEstado{
    Candidato(RegistroConstitutivo),JaCandidato(RegistroConstitutivo),
    Recusado(ResultadoProposta),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroEstado{Proposta(ErroProposta),Integracao(Fault),Identidade,Inconsistente,Ausente,AntesDaConstituicao,Bloqueado}
struct Local{registro:RegistroConstitutivo,integracao:Uint}
pub struct EstadoUintsCandidato<'a>{
    constituicao:ConstituirUintCandidata<'a>,integradores:BTreeMap<u64,Local>,bloqueado:bool,
}
impl<'a> EstadoUintsCandidato<'a>{
    pub fn novo(mapa:&'a MapaFormasCandidato,t:&'a TerritorioInicialCandidato,regra:RegraOwnership,lado:i64,limite:u64)->Result<Self,ErroEstado>{
        Ok(Self{constituicao:ConstituirUintCandidata::nova(mapa,t,regra,lado,limite).map_err(ErroEstado::Proposta)?,integradores:BTreeMap::new(),bloqueado:false})
    }
    pub fn quantidade(&self)->usize{self.integradores.len()}
    pub fn soma(&self,id:u64)->Option<&SomaUintCandidata>{self.constituicao.soma(id)}
    pub fn owner(&self,id:u64)->Option<&Ownership>{self.constituicao.owner(id)}
    /// Valida a existência de referência e prepara integrador inicial
    /// antes de qualquer publicação de corpo e owner. Uma proposta
    /// duplicada não recria o integrador nem apaga seu histórico.
    pub fn registrar_proposta(&mut self,p:PropostaConstitutiva,agora:Instante)->Result<ResultadoEstado,ErroEstado>{
        if self.bloqueado{return Err(ErroEstado::Bloqueado);}
        if let Some(u)=self.integradores.get(&p.uint){
            if u.registro.proposta!=p{return Err(ErroEstado::Identidade);}
            if agora<u.registro.desde{return Err(ErroEstado::AntesDaConstituicao);}
            if self.soma(p.uint).is_none()||self.owner(p.uint).is_none(){self.bloqueado=true;return Err(ErroEstado::Inconsistente);}
            return Ok(ResultadoEstado::JaCandidato(u.registro));
        }
        let integracao=Uint::nova_inicial_constitutiva(p.magnitude_referencia).map_err(ErroEstado::Integracao)?;
        let r=self.constituicao.registrar_proposta(p.uint,p.centro,agora).map_err(ErroEstado::Proposta)?;
        match r{
            ResultadoProposta::Candidata{..}=>{
                let registro=RegistroConstitutivo{proposta:p,desde:agora};
                self.integradores.insert(p.uint,Local{registro,integracao});
                Ok(ResultadoEstado::Candidato(registro))
            },
            ResultadoProposta::JaCandidata{..}=>{self.bloqueado=true;Err(ErroEstado::Inconsistente)},
            outro=>Ok(ResultadoEstado::Recusado(outro)),
        }
    }
    pub fn proximo_prazo(&self)->Option<Instante>{
        self.integradores.values().filter_map(|u|u.integracao.next_wake().map(Instante::de_femtossegundos)).min()
    }
    /// Entrada de bancada. O coordenador externo deve fornecer o lote
    /// completo no instante global; não há seleção por campo de influência.
    /// Não autoriza uso direto de dados de transdução como chegada a uma
    /// Uint sem percorrer Upro/contato realmente constituídos.
    pub fn integrar_lote(&mut self,id:u64,t:Instante,entradas:&[Arrival])->Result<Effect,ErroEstado>{
        if self.bloqueado{return Err(ErroEstado::Bloqueado);}
        let u=self.integradores.get_mut(&id).ok_or(ErroEstado::Ausente)?;
        if t<u.registro.desde{return Err(ErroEstado::AntesDaConstituicao);}
        u.integracao.step(t.femtossegundos(),entradas).map_err(ErroEstado::Integracao)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_lacuna::UstrPresente,ustr_morfologia::{FormaUstr,Prolongamento,Extremidade},parametros::*};
    fn mapa()->MapaFormasCandidato{
        let c=Voxel::novo(0,0,0);
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        let f=FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:Voxel::novo(v[0],v[1],v[2])}}).collect()).unwrap();
        MapaFormasCandidato::novo(vec![(1,f)],25_000_000,1000).unwrap()
    }
    #[test]
    fn estado_local_nao_reinicia_na_reapresentacao_do_registro(){
        let m=mapa();let t=TerritorioInicialCandidato::novo(vec![UstrPresente{id:1,centro:Voxel::novo(0,0,0)}]).unwrap();
        let mut u=EstadoUintsCandidato::novo(&m,&t,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let p=PropostaConstitutiva{uint:42,centro:Voxel::novo(12_000_000,9_000_000,0),evento_constituicao:7,magnitude_referencia:100};
        let data=Instante::de_femtossegundos(123);
        assert_eq!(u.quantidade(),0);
        assert!(matches!(u.registrar_proposta(PropostaConstitutiva{magnitude_referencia:0,..p},data),Err(ErroEstado::Integracao(Fault::ReferenciaConstitutivaZero))));
        assert_eq!(u.quantidade(),0);assert!(u.owner(42).is_none());
        assert!(matches!(u.registrar_proposta(p,data).unwrap(),ResultadoEstado::Candidato(_)));
        let a=Arrival{id:1,origin:2,emission:3,branch:4,at:123,duration:UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(),magnitude:31};
        assert!(matches!(u.integrar_lote(42,Instante::ZERO,&[]),Err(ErroEstado::AntesDaConstituicao)));
        assert!(u.integrar_lote(42,data,&[a]).unwrap().fired);
        let fim=data.somar(UINT_REFRATARIEDADE_ABSOLUTA_INICIAL).unwrap();
        assert_eq!(u.proximo_prazo(),Some(fim));
        assert!(matches!(u.registrar_proposta(p,Instante::de_femtossegundos(124)).unwrap(),ResultadoEstado::JaCandidato(_)));
        assert_eq!(u.proximo_prazo(),Some(fim));
        let b=Arrival{id:2,at:124,magnitude:100,..a};
        assert!(!u.integrar_lote(42,Instante::de_femtossegundos(124),&[b]).unwrap().fired);
        assert_eq!(u.soma(42).unwrap().centro,p.centro);
        assert_eq!(u.owner(42).unwrap().ustr,1);
        assert!(matches!(u.registrar_proposta(PropostaConstitutiva{uint:43,evento_constituicao:8,..p},Instante::de_femtossegundos(124)).unwrap(),ResultadoEstado::Recusado(_)));
        assert!(u.soma(43).is_none()&&u.owner(43).is_none());
        assert!(matches!(u.integrar_lote(43,Instante::de_femtossegundos(124),&[]),Err(ErroEstado::Ausente)));
        println!("S124 estado local preservado, referencia causal explicita, sem Uint duplicada");
    }
}
