//! Agenda serial comum: prazos no tempo do universo, não tempo de parede.
//! Não fornece semântica causal de um mecanismo. Um lote é completo para os
//! eventos já agendados: o coordenador precisa resolver qualquer efeito local
//! no mesmo instante pelas regras próprias antes de fechar o lote.
use std::collections::BTreeMap;
use crate::{Duracao,Instante,Universo,ErroRelogio};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAgenda { Passado, InstanteFechado, LoteAberto, SemLote, PrazoPendente(Instante), Relogio(ErroRelogio) }

#[derive(Debug)]
pub struct Lote<E>{pub instante:Instante,pub eventos:Vec<E>}

pub struct Agenda<E>{
    universo:Universo,
    fila:BTreeMap<Instante,Vec<E>>,
    aberto:Option<Instante>,
    ultimo_fechado:Option<Instante>,
}
impl<E> Agenda<E>{
    pub fn nova()->Self{Self{universo:Universo::novo(),fila:BTreeMap::new(),aberto:None,ultimo_fechado:None}}
    pub fn instante(&self)->Instante{self.universo.instante()}
    pub fn proximo(&self)->Option<Instante>{self.fila.first_key_value().map(|(&t,_)|t)}
    /// Inspeção sem abrir lote nem avançar relógio, para provar
    /// independência de eventos num horizonte já guardado.
    pub fn eventos_ate(&self,t:Instante)->impl Iterator<Item=(Instante,&E)>{
        self.fila.range(..=t).flat_map(|(&d,es)|es.iter().map(move |e|(d,e)))
    }
    pub fn agendar(&mut self,t:Instante,e:E)->Result<(),ErroAgenda>{
        if t<self.instante(){return Err(ErroAgenda::Passado);}
        if self.ultimo_fechado.is_some_and(|f|t<=f){return Err(ErroAgenda::InstanteFechado);}
        self.fila.entry(t).or_default().push(e);
        Ok(())
    }
    /// Admissão atômica quanto à validade temporal. O lote é validado
    /// inteiro antes de inserir qualquer evento; não desloca relógio,
    /// não aceita passado ou instante já fechado.
    pub fn agendar_lote(&mut self,eventos:Vec<(Instante,E)>)->Result<(),ErroAgenda>{
        for (t,_) in &eventos{
            if *t<self.instante(){return Err(ErroAgenda::Passado);}
            if self.ultimo_fechado.is_some_and(|f|*t<=f){return Err(ErroAgenda::InstanteFechado);}
        }
        for (t,e) in eventos{self.fila.entry(t).or_default().push(e);}
        Ok(())
    }
    pub fn agendar_apos(&mut self,d:Duracao,e:E)->Result<(),ErroAgenda>{
        let t=self.instante().somar(d).ok_or(ErroAgenda::Relogio(ErroRelogio::CapacidadeExcedida))?;
        self.agendar(t,e)
    }
    /// Abre o próximo instante e devolve os eventos simultâneos conhecidos.
    /// O chamador NÃO deve tratar a ordem do vetor como ordem causal.
    pub fn abrir_proximo(&mut self)->Result<Option<Lote<E>>,ErroAgenda>{
        if self.aberto.is_some(){return Err(ErroAgenda::LoteAberto);}
        let Some(t)=self.proximo() else{return Ok(None);};
        self.universo.avancar_ate(t).map_err(ErroAgenda::Relogio)?;
        self.aberto=Some(t);
        Ok(Some(Lote{instante:t,eventos:self.fila.remove(&t).expect("prazo extraído da fila")}))
    }
    /// Recupera eventos adicionais do mesmo instante (ex.: efeito local).
    /// Antes de fechar, o coordenador deve completar a semântica de simultaneidade.
    pub fn retirar_subsequentes(&mut self)->Result<Vec<E>,ErroAgenda>{
        let t=self.aberto.ok_or(ErroAgenda::SemLote)?;
        Ok(self.fila.remove(&t).unwrap_or_default())
    }
    pub fn fechar(&mut self)->Result<(),ErroAgenda>{
        let t=self.aberto.ok_or(ErroAgenda::SemLote)?;
        if self.fila.contains_key(&t){return Err(ErroAgenda::PrazoPendente(t));}
        self.aberto=None;self.ultimo_fechado=Some(t);Ok(())
    }
    /// Avançar sem evento não pode saltar um prazo, nem um lote aberto.
    pub fn avancar_sem_eventos(&mut self,t:Instante)->Result<(),ErroAgenda>{
        if self.aberto.is_some(){return Err(ErroAgenda::LoteAberto);}
        if let Some(p)=self.proximo(){if p<=t{return Err(ErroAgenda::PrazoPendente(p));}}
        self.universo.avancar_ate(t).map_err(ErroAgenda::Relogio)
    }
}
