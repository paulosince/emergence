//! Estado do universo e conexão explícita de Uints instrumentais ao relógio comum.
//! Ainda não implementa constituição, ocupação, interações espaciais ou agenda geral.
use std::collections::BTreeMap;
use crate::espaco::Voxel;
use crate::tempo::{Duracao, Instante};
use crate::sdom::integracao::{Arrival, Config, Effect, Fault, Tick, Uint};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroRelogio {
    InstanteAnterior,
    CapacidadeExcedida,
    PrazoPendente(Instante),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroUint {
    IdDuplicado,
    NaoEncontrada,
    Integracao(Fault),
}

/// Unidade localizada e integração instrumental; a localização não representa ocupação.
#[derive(Debug)]
struct UintLocal {
    posicao: Voxel,
    integracao: Uint,
}

/// A criação explícita de Uints serve a ensaios controlados, não à constituição autônoma.
#[derive(Debug)]
pub struct Universo {
    instante: Instante,
    uints: BTreeMap<u64, UintLocal>,
}

impl Universo {
    pub const fn novo() -> Self { Self { instante: Instante::ZERO, uints: BTreeMap::new() } }
    pub const fn instante(&self) -> Instante { self.instante }

    /// Recusa ultrapassar o próximo prazo local de qualquer Uint registrada.
    /// Não substitui uma agenda geral nem descobre entradas externas.
    pub fn avancar_ate(&mut self, destino: Instante) -> Result<(), ErroRelogio> {
        if destino < self.instante { return Err(ErroRelogio::InstanteAnterior); }
        let proximo = self.uints.values().filter_map(|u| u.integracao.next_wake()).min();
        if let Some(t) = proximo {
            if t < destino.femtossegundos() {
                return Err(ErroRelogio::PrazoPendente(Instante::de_femtossegundos(t)));
            }
        }
        self.instante = destino;
        Ok(())
    }

    pub fn avancar_por(&mut self, duracao: Duracao) -> Result<(), ErroRelogio> {
        let destino = self.instante.somar(duracao).ok_or(ErroRelogio::CapacidadeExcedida)?;
        self.avancar_ate(destino)
    }

    /// Cadastro instrumental explícito: não modela nascimento autônomo.
    pub fn registrar_uint(&mut self, id: u64, posicao: Voxel, cfg: Config)
        -> Result<(), ErroUint>
    {
        if self.uints.contains_key(&id) { return Err(ErroUint::IdDuplicado); }
        let integracao = Uint::new(cfg, None).map_err(ErroUint::Integracao)?;
        self.uints.insert(id, UintLocal { posicao, integracao });
        Ok(())
    }

    pub fn posicao_uint(&self, id: u64) -> Option<Voxel> {
        self.uints.get(&id).map(|u| u.posicao)
    }

    /// Entrega um lote completo para o instante corrente. Identidades e proveniência
    /// das incidências são responsabilidade do chamador, não validação de Upros.
    pub fn atualizar_uint(&mut self, id: u64, entradas: &[Arrival]) -> Result<Effect, ErroUint> {
        let u = self.uints.get_mut(&id).ok_or(ErroUint::NaoEncontrada)?;
        let t: Tick = self.instante.femtossegundos();
        u.integracao.step(t, entradas).map_err(ErroUint::Integracao)
    }
}

impl Default for Universo {
    fn default() -> Self { Self::novo() }
}
