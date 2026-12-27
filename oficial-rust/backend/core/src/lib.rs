//! Base inicial do universo oficial: coordenadas inteiras e tempo discreto.
//! A Uint instrumental integra lotes no relógio comum; não há ocupação ou agenda geral.
#![forbid(unsafe_code)]

pub mod espaco;
pub mod medidas;
pub mod sdom;
pub mod tempo;
pub mod universo;

pub use espaco::Voxel;
pub use medidas::{Comprimento, UnidadeEspacial, UnidadeTemporal};
pub use tempo::{Duracao, Instante};
pub use universo::{ErroRelogio, ErroUint, Universo};
