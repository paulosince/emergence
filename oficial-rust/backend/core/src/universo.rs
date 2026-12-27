//! Relógio do universo, independente de qualquer robô.
//! Não é escalonador e não examina prazos dos componentes.
use crate::tempo::{Duracao, Instante};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroRelogio {
    InstanteAnterior,
    CapacidadeExcedida,
    /// Usado pelo coordenador de ensaio ao proteger prazos conhecidos.
    PrazoPendente(Instante),
}

#[derive(Debug)]
pub struct Universo { instante: Instante }

impl Universo {
    pub const fn novo() -> Self { Self { instante: Instante::ZERO } }
    pub const fn instante(&self) -> Instante { self.instante }

    /// Atualiza somente o relógio. Um coordenador responsável deve verificar
    /// os prazos dos mecanismos antes de usar este método.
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
