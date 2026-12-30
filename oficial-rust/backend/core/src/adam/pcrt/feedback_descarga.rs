//! S223: feedback de plasticidade somente a partir do que a Uint
//! realmente consumiu na própria descarga (Effect). Não presume
//! relação entre ID de origem, Upro, ramo ou episódio de busca.
//! Aferências validadas pelo futuro mecanismo material devem declarar
//! essa relação explicitamente. Uma ligação reforça no máximo uma vez
//! por descarga, mas todas incidências permanecem distinguíveis.
use std::collections::{BTreeMap,BTreeSet};
use crate::Instante;
use crate::adam::sdom::{integracao::{Arrival,Effect},ustr_encaminhamento::{Ida,Sinal}};
use super::catalogo_sinais::{CatalogoSinais,RegiaoFuncional,ErroSinal};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct LigacaoId{pub upro:u64,pub ramo:u64,pub uint:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AferenciaVinculada{
    pub chegada:Arrival,pub ligacao:LigacaoId,
    /// Identidade da marca SPP correspondente segundo o mecanismo
    /// de aceite, não necessariamente o ordinal desta incidência.
    pub responde_a:Ida,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConfirmacaoLigacao{pub ligacao:LigacaoId,pub incidencias:Vec<AferenciaVinculada>}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct DescargaReal{pub uint:u64,pub ordinal:u64,pub instante:Instante,pub magnitude_integrada:u64,pub confirmacoes:Vec<ConfirmacaoLigacao>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroFeedback{Identidade,Causalidade,Inconsistente,Capacidade,Sinal(ErroSinal)}
#[derive(Default)]
pub struct RegistroAferencias{registros:BTreeMap<u64,AferenciaVinculada>}
impl RegistroAferencias{
    pub fn novo()->Self{Self::default()}
    /// Instrumentado pelo ponto de entrega material, nunca pela
    /// expectativa de que a incidência virá a ser consumida.
    pub fn registrar(&mut self,r:AferenciaVinculada)->Result<(),ErroFeedback>{
        if r.ligacao.upro!=r.responde_a.upro||r.ligacao.ramo!=r.responde_a.ramo||r.chegada.branch!=r.ligacao.ramo{return Err(ErroFeedback::Identidade);}
        if let Some(a)=self.registros.get(&r.chegada.id){if a!=&r{return Err(ErroFeedback::Identidade);}return Ok(());}
        self.registros.insert(r.chegada.id,r);Ok(())
    }
    pub fn consultar(&self,id:u64)->Option<AferenciaVinculada>{self.registros.get(&id).copied()}
}
#[derive(Default)]
pub struct RegistroDescargas{ultimas:BTreeMap<u64,(Instante,u64)>}
impl RegistroDescargas{
    pub fn novo()->Self{Self::default()}
    pub fn registrar(&mut self,uint:u64,e:&Effect,r:&RegistroAferencias)->Result<Option<DescargaReal>,ErroFeedback>{
        if !e.fired{
            if !e.consumed.is_empty(){return Err(ErroFeedback::Inconsistente);}
            return Ok(None);
        }
        let t=Instante::de_femtossegundos(e.at);
        let ordinal=if let Some(&(a,n))=self.ultimas.get(&uint){if a>=t{return Err(ErroFeedback::Causalidade);}n.checked_add(1).ok_or(ErroFeedback::Capacidade)?}else{0};
        let mut m=BTreeMap::<LigacaoId,Vec<AferenciaVinculada>>::new();let mut ids=BTreeSet::new();let mut soma=0u64;
        for a in e.consumed.values().flatten(){
            if a.at>e.at||!ids.insert(a.id){return Err(ErroFeedback::Inconsistente);}
            let v=r.consultar(a.id).ok_or(ErroFeedback::Identidade)?;
            if v.chegada!=*a||v.ligacao.uint!=uint{return Err(ErroFeedback::Identidade);}
            soma=soma.checked_add(a.magnitude).ok_or(ErroFeedback::Capacidade)?;
            m.entry(v.ligacao).or_default().push(v);
        }
        if e.consumed.is_empty()||soma!=e.integrated{return Err(ErroFeedback::Inconsistente);}
        let confirmacoes=m.into_iter().map(|(ligacao,mut incidencias)|{incidencias.sort_by_key(|v|(v.chegada.at,v.chegada.id));ConfirmacaoLigacao{ligacao,incidencias}}).collect();
        self.ultimas.insert(uint,(t,ordinal));Ok(Some(DescargaReal{uint,ordinal,instante:t,magnitude_integrada:soma,confirmacoes}))
    }
}
impl DescargaReal{
    /// SPI ligado à descarga observada, não a cada recepção SPP.
    /// magnitude_integrada é metadado da fonte Uint, não concentração
    /// química. Novas respostas têm ID próprio e preservam a marca
    /// a que respondem. Ainda exigem superfície física e percurso.
    pub fn preparar_spis(&self,c:&mut CatalogoSinais,regiao:RegiaoFuncional)->Result<Vec<Sinal>,ErroFeedback>{
        let mut ids=BTreeSet::new();
        for l in &self.confirmacoes{for i in &l.incidencias{ids.insert(i.responde_a);}}
        // Validar todo lote antes de registrar qualquer SPI.
        for &id in &ids{
            let d=c.dados(Sinal::Ida(id)).ok_or(ErroFeedback::Identidade)?;
            if d.regiao!=regiao||d.fonte>self.instante{return Err(ErroFeedback::Causalidade);}
            let s=Sinal::Volta{uint:self.uint,emissao:self.ordinal,responde_a:id};
            if let Some(old)=c.dados(s){
                if old.fonte!=self.instante||old.magnitude!=self.magnitude_integrada||old.regiao!=regiao{return Err(ErroFeedback::Identidade);}
            }
        }
        ids.into_iter().map(|id|c.registrar_spi_observado(self.uint,self.ordinal,id,self.instante,self.magnitude_integrada,regiao).map_err(ErroFeedback::Sinal)).collect()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::adam::{sdom::{integracao::Uint,cpro_estado_candidato::IncidenciaCpro,parametros::UINT_DURACAO_CONTRIBUICAO_INICIAL},transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
    #[test]
    fn s223_descarga_real_nao_premia_ausencia_ou_incidir_sem_consumo(){
        let mut u=Uint::nova_inicial_constitutiva(100).unwrap();let t=2;
        let a=Arrival{id:1,origin:3,emission:1,branch:1,at:t,duration:UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(),magnitude:15};
        let b=Arrival{id:2,emission:2,magnitude:16,..a};
        let mut r=RegistroAferencias::novo();let ligacao=LigacaoId{upro:7,ramo:1,uint:99};
        let ida=Ida{upro:7,ramo:1,emissao:0};
        r.registrar(AferenciaVinculada{chegada:a,ligacao,responde_a:ida}).unwrap();
        r.registrar(AferenciaVinculada{chegada:b,ligacao,responde_a:ida}).unwrap();
        let mut d=RegistroDescargas::novo();
        let e=u.step(1,&[]).unwrap();assert_eq!(d.registrar(99,&e,&r).unwrap(),None);
        let e=u.step(t,&[a,b]).unwrap();assert!(e.fired);
        let d=d.registrar(99,&e,&r).unwrap().unwrap();assert_eq!(d.confirmacoes.len(),1);assert_eq!(d.confirmacoes[0].incidencias.len(),2);
        assert_eq!(d.magnitude_integrada,31);
        let mut c=CatalogoSinais::novo();let regiao=RegiaoFuncional(1);
        let i=IncidenciaCpro{origem:OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:1,ponto:1},ordinal:0,fonte:Instante::ZERO,magnitude:1};
        c.registrar_incidencia(7,1,i,regiao).unwrap();
        let spis=d.preparar_spis(&mut c,regiao).unwrap();assert_eq!(spis,vec![Sinal::Volta{uint:99,emissao:0,responde_a:ida}]);
        assert_eq!(c.dados(spis[0]).unwrap().fonte,Instante::de_femtossegundos(t));
        println!("S223 uma descarga efetiva, duas incidências consumidas, uma ligação confirmada, um SPI distinto; sem confirmação por ausência");
    }
}
