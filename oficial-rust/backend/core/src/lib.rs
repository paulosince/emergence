//! Base inicial do universo oficial: coordenadas inteiras e tempo discreto.
//! Não implementa ocupação, eventos nem dinâmica.
#![forbid(unsafe_code)]

pub mod espaco;
pub mod tempo;
pub mod universo;

pub use espaco::Voxel;
pub use tempo::{Duracao, Instante};
pub use universo::{ErroRelogio, Universo};
