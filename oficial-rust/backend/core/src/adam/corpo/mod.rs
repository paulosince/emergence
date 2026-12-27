//! Casca estática de Adam: geometria de referência e posições neutras.
//! Referência: src/robot/body/robot-model.js (histórico). Sem física ou sensores.
pub mod geometria;
pub use geometria::{AdamCasca, Articulacao, Eixo, ErroGeometria, Forma, Parte};
