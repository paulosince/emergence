//! Bancada instrumental da Uint de Jarbas no relógio de um universo.
//! Esta estrutura não implementa o robô, a constituição nem uma agenda geral.
use std::collections::BTreeMap;
use crate::{Duracao, ErroRelogio, Instante, Universo, Voxel};
use super::integracao::{Arrival, Config, Effect, Fault, Uint};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroUint { IdDuplicado, NaoEncontrada, Integracao(Fault) }

#[derive(Debug)]
struct UintLocal { posicao: Voxel, integracao: Uint }

/// Coordena apenas a bancada localizada e protege seus prazos internos.
/// É uma configuração de teste; não afirma que o universo seja parte do robô.
#[derive(Debug)]
pub struct EnsaioSdom {
    universo: Universo,
    uints: BTreeMap<u64, UintLocal>,
}

impl EnsaioSdom {
    pub const fn novo() -> Self { Self { universo: Universo::novo(), uints: BTreeMap::new() } }
    pub const fn instante(&self) -> Instante { self.universo.instante() }

    pub fn avancar_ate(&mut self, destino: Instante) -> Result<(), ErroRelogio> {
        if destino < self.instante() { return Err(ErroRelogio::InstanteAnterior); }
        let proximo = self.uints.values().filter_map(|u| u.integracao.next_wake()).min();
        if let Some(t) = proximo {
            if t < destino.femtossegundos() {
                return Err(ErroRelogio::PrazoPendente(Instante::de_femtossegundos(t)));
            }
        }
        self.universo.avancar_ate(destino)
    }

    pub fn avancar_por(&mut self, duracao: Duracao) -> Result<(), ErroRelogio> {
        let destino = self.instante().somar(duracao).ok_or(ErroRelogio::CapacidadeExcedida)?;
        self.avancar_ate(destino)
    }

    /// Cadastro manual apenas para ensaio, não nascimento autônomo.
    pub fn registrar_uint(&mut self, id: u64, posicao: Voxel, cfg: Config) -> Result<(), ErroUint> {
        if self.uints.contains_key(&id) { return Err(ErroUint::IdDuplicado); }
        let integracao = Uint::new(cfg, None).map_err(ErroUint::Integracao)?;
        self.uints.insert(id, UintLocal { posicao, integracao });
        Ok(())
    }

    pub fn posicao_uint(&self, id: u64) -> Option<Voxel> {
        self.uints.get(&id).map(|u| u.posicao)
    }

    /// O chamador entrega o lote completo no instante corrente; procedência
    /// e trânsito por Upros não são verificados nesta bancada.
    pub fn atualizar_uint(&mut self, id: u64, entradas: &[Arrival]) -> Result<Effect, ErroUint> {
        let t = self.instante().femtossegundos();
        let u = self.uints.get_mut(&id).ok_or(ErroUint::NaoEncontrada)?;
        u.integracao.step(t, entradas).map_err(ErroUint::Integracao)
    }
}
impl Default for EnsaioSdom {
    fn default() -> Self { Self::novo() }
}
