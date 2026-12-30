//! Transdução auditiva: porta auditável da V18. Hardware separado de PCRT,
//! dinâmica representacional e observador. Os números float da borda
//! histórica ficam confinados aqui; a passagem para quanta do Sdom exige
//! contrato e auditoria explícitos, não equivalência presumida.
pub mod motor_v18;

pub mod coclea_v18;

pub mod quanta;
pub mod reflexo_v18;

pub mod hardware_v18;

#[cfg(test)]
mod auditoria_v18;

pub mod transdutor_candidato;

#[cfg(feature = "certificacao-numerica")]
pub mod numerica_certificada;

#[cfg(feature = "certificacao-numerica")]
pub mod utrd_certificada;

#[cfg(feature = "certificacao-numerica")]
pub mod fir_certificada;
#[cfg(feature = "certificacao-numerica")]
pub mod coclea_certificada;

#[cfg(feature = "certificacao-numerica")]
pub mod transdutor_certificado;

/// S142: geometria histórica candidata do hardware sensorial.
pub mod origens_fisicas;
