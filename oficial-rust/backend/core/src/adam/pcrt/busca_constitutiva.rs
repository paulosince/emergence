//! S214: busca constitutiva, distinta de recepção e disparo.
//! Ausência de resposta não se deduz de tempo transcorrido, trace
//! parcial ou silêncio de um observador. Uma demanda registrada
//! conserva a PRIMEIRA marca, prazo separado e pendências causais.
//! Fechar só após resolver eventos da busca efetivamente iniciada.
//! O resultado é uma lista de possíveis mediadoras observadas em
//! região compatível; ainda requer volume, sorteio e transação material.
use std::collections::{BTreeMap,BTreeSet};
use crate::Instante;
use crate::adam::sdom::{parametros::VIDA_MARCA,ril_campo::CelulaRil};
use super::{grupos_locais::{GrupoLocalElegivel,IdentidadeMarca,MarcaLocal,Localidade},ril_marcas_locais::GrupoMarcaRil};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroBusca{Causalidade,Prazo,Grupo,Identidade,Pendencia,Capacidade,Fechada}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ResultadoBusca{EmCurso{pendencias:usize},RespostaConfirmada{uint:u64},ProntaParaVolume{ustrs:Vec<u64>},SemRegiaoObservada,Expirada}
pub struct BuscaConstitutiva{
    marcas:BTreeMap<IdentidadeMarca,MarcaLocal>,primeira:Instante,prazo:Instante,
    pendentes:BTreeSet<u64>,vistos:BTreeSet<u64>,resolvidos:u64,elegiveis:BTreeMap<u64,BTreeSet<CelulaRil>>,
    resposta:Option<u64>,agora:Instante,fechada:bool,
}
impl BuscaConstitutiva{
    /// Recebe demandante material real e prazo já calculado pelos
    /// relógios de procura dos ramos. Não fixa um novo prazo aqui.
    pub fn nova(g:&GrupoLocalElegivel,prazo:Instante,primeiro_evento:u64)->Result<Self,ErroBusca>{
        if g.marcas.is_empty(){return Err(ErroBusca::Grupo);}
        let primeira=g.marcas.iter().map(|m|m.fonte).min().unwrap();
        if g.observado>=prazo{return Err(ErroBusca::Prazo);}
        let mut marcas=BTreeMap::new();
        for &m in &g.marcas{
            if m.fonte>m.chegou||m.chegou>g.observado||m.magnitude==0{return Err(ErroBusca::Causalidade);}
            if prazo>=m.fonte.somar(VIDA_MARCA).ok_or(ErroBusca::Capacidade)?{return Err(ErroBusca::Prazo);}
            if marcas.insert(m.id,m).is_some(){return Err(ErroBusca::Identidade);}
        }
        Ok(Self{marcas,primeira,prazo,pendentes:BTreeSet::from([primeiro_evento]),vistos:BTreeSet::from([primeiro_evento]),
            resolvidos:0,elegiveis:BTreeMap::new(),resposta:None,agora:g.observado,fechada:false})
    }
    fn tempo(&self,t:Instante)->Result<(),ErroBusca>{
        if self.fechada{return Err(ErroBusca::Fechada);}if t<self.agora{return Err(ErroBusca::Causalidade);}Ok(())
    }
    pub fn primeira(&self)->Instante{self.primeira}
    pub fn prazo(&self)->Instante{self.prazo}
    pub fn pendencias(&self)->usize{self.pendentes.len()}
    pub fn celulas_elegiveis(&self,ustr:u64)->Option<&BTreeSet<CelulaRil>>{self.elegiveis.get(&ustr)}
    /// S49/S15: a repetição de um episódio já identificado não
    /// reabre nem alonga a vida da marca ou o relógio de procura.
    /// Reconhecer a repetição pertence à regra PCRT causal; NÃO
    /// inferir equivalência de um conjunto por nomes/contagens.
    pub fn repeticao_identificada(&self,t:Instante)->Result<(),ErroBusca>{self.tempo(t)}
    /// Resolver um evento observado e registrar seus efeitos futuros
    /// no mesmo lote. Indeterminação física mantém o token pendente.
    pub fn resolver_evento(&mut self,id:u64,t:Instante,filhos:&[u64])->Result<(),ErroBusca>{
        self.tempo(t)?;if !self.pendentes.contains(&id){return Err(ErroBusca::Pendencia);}
        let mut n=BTreeSet::new();
        for &e in filhos{if self.vistos.contains(&e)||!n.insert(e){return Err(ErroBusca::Identidade);}}
        let r=self.resolvidos.checked_add(1).ok_or(ErroBusca::Capacidade)?;
        self.pendentes.remove(&id);self.pendentes.extend(n.iter().copied());self.vistos.extend(n);self.resolvidos=r;self.agora=t;Ok(())
    }
    /// Região é relação de marcas no local FISICAMENTE observado.
    /// Só a mesma primeira demanda, não uma equivalência presumida
    /// pela mera coincidência do conjunto de origens.
    pub fn observar_mediadora(&mut self,g:&GrupoMarcaRil)->Result<(),ErroBusca>{
        let t=g.grupo.observado;self.tempo(t)?;
        let Some(celula)=g.local else{return Ok(());};if g.relacoes_compativeis.is_empty(){return Ok(());}
        if g.relacoes_compativeis.iter().any(|&(a,b)|a>=g.medidas.len()||b>=g.medidas.len()||a==b){return Err(ErroBusca::Grupo);}
        if g.grupo.marcas.len()!=self.marcas.len(){return Err(ErroBusca::Grupo);}
        for m in &g.grupo.marcas{
            let a=self.marcas.get(&m.id).ok_or(ErroBusca::Grupo)?;
            if a.fonte!=m.fonte||a.magnitude!=m.magnitude{return Err(ErroBusca::Grupo);}
        }
        // Estações dos trilhos são os centros dos somas. O
        // mesmo registro de SPP físico pode ser observado na
        // superfície ou no soma, sem converter marca em descarga.
        let id=match g.grupo.local{Localidade::Ustr{id,..}|Localidade::SomaUstr{id,..}=>id,_=>return Err(ErroBusca::Grupo)};
        self.elegiveis.entry(id).or_default().insert(celula);self.agora=t;Ok(())
    }
    /// Aceite validado pelo mecanismo de resposta da Uint (SPI,
    /// identidade e descarga). Registro de teste NÃO é uma descarga.
    pub fn registrar_resposta_validada(&mut self,uint:u64,t:Instante)->Result<(),ErroBusca>{
        self.tempo(t)?;if t>=self.prazo{return Err(ErroBusca::Prazo);}
        if self.resposta.is_none(){self.resposta=Some(uint);}
        self.agora=t;Ok(())
    }
    pub fn resultado(&self,t:Instante)->Result<ResultadoBusca,ErroBusca>{
        self.tempo(t)?;
        if let Some(uint)=self.resposta{return Ok(ResultadoBusca::RespostaConfirmada{uint});}
        if t>=self.prazo{return Ok(ResultadoBusca::Expirada);}
        if !self.pendentes.is_empty()||self.resolvidos==0{return Ok(ResultadoBusca::EmCurso{pendencias:self.pendentes.len()});}
        Ok(if self.elegiveis.is_empty(){ResultadoBusca::SemRegiaoObservada}else{ResultadoBusca::ProntaParaVolume{ustrs:self.elegiveis.keys().copied().collect()}})
    }
    /// Fechar resultado da busca depois de observar quiescência ou
    /// resposta. A ordem de nascimento permanece responsabilidade da
    /// operação física de escolha do volume e registro atômico.
    pub fn fechar(&mut self,t:Instante)->Result<ResultadoBusca,ErroBusca>{
        let r=self.resultado(t)?;
        if matches!(r,ResultadoBusca::EmCurso{..}){return Err(ErroBusca::Pendencia);}
        self.fechada=true;self.agora=t;Ok(r)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{Voxel,adam::sdom::ril_campo::CelulaRil};
    use super::super::{grupos_locais::OrigemPcrt,ril_marcas_locais::GrupoMarcaRil};
    fn grupo(t:u128,id:u64)->GrupoLocalElegivel{
        let m=MarcaLocal{id:IdentidadeMarca{origem:OrigemPcrt::Uint(77),ramo:0,emissao:1},fonte:Instante::de_femtossegundos(1),magnitude:9,chegou:Instante::de_femtossegundos(t)};
        GrupoLocalElegivel{local:Localidade::Ustr{id,ponta:1,voxel:Voxel::novo(0,0,0)},observado:m.chegou,marcas:vec![m],origens:BTreeSet::from([m.id.origem])}
    }
    #[test]
    fn s214_sem_resposta_exige_busca_resolvida_e_nao_alonga_prazo(){
        let t=Instante::de_femtossegundos;let mut b=BuscaConstitutiva::nova(&grupo(10,1),t(1000),1).unwrap();
        assert_eq!(b.resultado(t(999)).unwrap(),ResultadoBusca::EmCurso{pendencias:1});
        assert_eq!(b.fechar(t(999)),Err(ErroBusca::Pendencia));assert_eq!(b.primeira(),t(1));
        b.repeticao_identificada(t(11)).unwrap();assert_eq!(b.prazo(),t(1000));
        b.resolver_evento(1,t(20),&[2,3]).unwrap();
        assert_eq!(b.resolver_evento(2,t(21),&[3]),Err(ErroBusca::Identidade));assert_eq!(b.pendencias(),2);
        b.resolver_evento(2,t(21),&[]).unwrap();
        assert_eq!(b.resultado(t(22)).unwrap(),ResultadoBusca::EmCurso{pendencias:1});
        // Sem região fisicamente observada não há fábrica automática.
        b.resolver_evento(3,t(23),&[]).unwrap();
        assert_eq!(b.resultado(t(24)).unwrap(),ResultadoBusca::SemRegiaoObservada);
        let invalido=GrupoMarcaRil{grupo:grupo(25,7),local:Some(CelulaRil{r:1,i:1,l:1}),medidas:vec![],relacoes_compativeis:vec![],marcas_nao_auditivas:1};
        b.observar_mediadora(&invalido).unwrap();assert_eq!(b.resultado(t(25)).unwrap(),ResultadoBusca::SemRegiaoObservada);
        let mut z=BuscaConstitutiva::nova(&grupo(10,1),t(1000),1).unwrap();
        z.registrar_resposta_validada(42,t(11)).unwrap();assert_eq!(z.fechar(t(12)).unwrap(),ResultadoBusca::RespostaConfirmada{uint:42});
        let mut exp=BuscaConstitutiva::nova(&grupo(10,1),t(1000),1).unwrap();
        assert_eq!(exp.fechar(t(1000)).unwrap(),ResultadoBusca::Expirada);
        println!("S214 pendência impede ausência; repetição conserva marca/prazo; resposta válida bloqueia nova Uint; sem região não autoriza criar");
    }
}
