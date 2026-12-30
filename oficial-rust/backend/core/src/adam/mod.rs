//! Adam, primeiro robô. Pastas organizam responsabilidades; não afirmam implementação.
pub mod corpo;
pub mod endogeno;
pub mod sdom;

/// S131: hardware de transdução, separado de PCRT/Sdom.
pub mod transducao;

/// PCRT candidata independente dos mecanismos de acesso.
pub mod pcrt;
