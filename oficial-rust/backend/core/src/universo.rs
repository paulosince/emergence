//! Estado inicial do universo. Nenhuma regra de dinâmica é presumida.
use crate::tempo::{Duracao, Instante};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroRelogio {
    InstanteAnterior,
    CapacidadeExcedida,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Universo {
    instante: Instante,
}

impl Universo {
    pub const fn novo() -> Self { Self { instante: Instante::ZERO } }
    pub const fn instante(&self) -> Instante { self.instante }

    /// Operação de relógio, não processa nem verifica eventos pendentes.
    pub fn avancar_ate(&mut self, destino: Instante) -> Result<(), ErroRelogio> {
        if destino < self.instante { return Err(ErroRelogio::InstanteAnterior); }
        self.instante = destino;
        Ok(())
    }

    pub fn avancar_por(&mut self, duracao: Duracao) -> Result<(), ErroRelogio> {
        let destino = self.instante.somar(duracao).ok_or(ErroRelogio::CapacidadeExcedida)?;
        self.avancar_ate(destino)
    }
}

impl Default for Universo {
    fn default() -> Self { Self::novo() }
}
