//! Adaptação do componente local de auditoria para tempo u128 em femtossegundos.
//! Magnitudes e consumo continuam instrumentais; equivalência integrada não demonstrada.
//! Nenhum parâmetro neurobiológico, resolução definitiva ou mecanismo distante.
//! O proprietário entrega um lote completo para cada instante simulado.
use std::collections::{BTreeMap, HashSet};

/// Instante e duração em femtossegundos no universo oficial.
pub type Tick = u128;
pub type Magnitude = u64;
pub type Id = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrival {
    pub id: Id,
    pub origin: Id,
    pub emission: Id,
    pub branch: Id,
    pub at: Tick,
    pub duration: Tick,
    pub magnitude: Magnitude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub threshold: Magnitude,
    pub refractory: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    ZeroRefractory,
    ZeroDuration,
    WrongTimestamp,
    LateOrRepeatedBatch,
    SkippedDeadline(Tick),
    DuplicateIncidence(Id),
    Overflow,
    Invariant,
}

#[derive(Debug)]
pub struct Effect {
    pub at: Tick,
    pub expired: Vec<Arrival>,
    pub consumed: BTreeMap<Tick, Vec<Arrival>>,
    pub released: bool,
    pub fired: bool,
    pub integrated: Magnitude,
    pub remaining: Magnitude,
    pub next_wake: Option<Tick>,
}

#[derive(Debug)]
pub struct Uint {
    cfg: Config,
    last: Option<Tick>,
    refractory_until: Option<Tick>,
    expiry: BTreeMap<Tick, Vec<Arrival>>,
    live_ids: HashSet<Id>,
    sum: Magnitude,
}

impl Uint {
    /// initial_refractory_until é estado inicial explícito de ensaio/restauração,
    /// não inferência de nascimento nem autorização de restauração de indivíduo.
    pub fn new(cfg: Config, initial_refractory_until: Option<Tick>) -> Result<Self, Fault> {
        if cfg.refractory == 0 {
            return Err(Fault::ZeroRefractory);
        }
        Ok(Self {
            cfg, last: None, refractory_until: initial_refractory_until,
            expiry: BTreeMap::new(), live_ids: HashSet::new(), sum: 0,
        })
    }

    pub fn remaining(&self) -> Magnitude { self.sum }
    pub fn refractory_until(&self) -> Option<Tick> { self.refractory_until }
    pub fn next_wake(&self) -> Option<Tick> {
        match (self.expiry.first_key_value().map(|(&t, _)| t), self.refractory_until) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        }
    }

    /// A própria unidade recebe efeitos que a alcançaram neste instante;
    /// não lê estado remoto e não aguarda as consequências do disparo.
    /// A validação antecede a transformação local (sem rollback de percurso).
    pub fn step(&mut self, t: Tick, arrivals: &[Arrival]) -> Result<Effect, Fault> {
        if self.last.is_some_and(|last| t <= last) {
            return Err(Fault::LateOrRepeatedBatch);
        }
        if let Some(next) = self.next_wake() {
            if next < t {
                return Err(Fault::SkippedDeadline(next));
            }
        }
        let expired_sum = self.expiry.get(&t).map_or(Ok(0), |v|
            v.iter().try_fold(0u64, |s, a| s.checked_add(a.magnitude).ok_or(Fault::Invariant))
        )?;
        let mut integrated = self.sum.checked_sub(expired_sum).ok_or(Fault::Invariant)?;
        let mut batch = HashSet::with_capacity(arrivals.len());
        for a in arrivals {
            if a.at != t { return Err(Fault::WrongTimestamp); }
            if a.duration == 0 { return Err(Fault::ZeroDuration); }
            if self.live_ids.contains(&a.id) || !batch.insert(a.id) {
                return Err(Fault::DuplicateIncidence(a.id));
            }
            t.checked_add(a.duration).ok_or(Fault::Overflow)?;
            integrated = integrated.checked_add(a.magnitude).ok_or(Fault::Overflow)?;
        }
        let released = self.refractory_until == Some(t);
        let current_ref = if released { None } else { self.refractory_until };
        let fired = current_ref.is_none() && integrated > self.cfg.threshold;
        let future_ref = if fired {
            Some(t.checked_add(self.cfg.refractory).ok_or(Fault::Overflow)?)
        } else { current_ref };

        // Aritmética e entradas já verificadas; nenhuma varredura das vivas.
        // Expirar só o balde devido, acrescentar só o lote recebido.
        let expired = self.expiry.remove(&t).unwrap_or_default();
        for a in &expired {
            debug_assert!(self.live_ids.contains(&a.id));
            self.live_ids.remove(&a.id);
        }
        for a in arrivals {
            self.live_ids.insert(a.id);
            self.expiry.entry(t + a.duration).or_default().push(*a);
        }

        // Consumo integral instrumental: transfere a posse da agenda anterior,
        // sem reconstruir ou copiar as contribuições, e invalida expirações
        // daquela agenda. Um wake-up antigo sem evento efetivo é inofensivo.
        let consumed = if fired {
            self.live_ids.clear();
            std::mem::take(&mut self.expiry)
        } else { BTreeMap::new() };
        self.sum = if fired { 0 } else { integrated };
        self.refractory_until = future_ref;
        self.last = Some(t);
        Ok(Effect {
            at: t, expired, consumed, released, fired, integrated,
            remaining: self.sum, next_wake: self.next_wake(),
        })
    }
}

