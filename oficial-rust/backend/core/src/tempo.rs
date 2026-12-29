//! Instantes e durações em unidades inteiras de um femtossegundo.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instante(u128);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duracao(u128);

impl Instante {
    pub const ZERO: Self = Self(0);

    pub const fn de_femtossegundos(valor: u128) -> Self { Self(valor) }
    pub const fn femtossegundos(self) -> u128 { self.0 }

    /// None indica capacidade excedida, sem alteração do instante original.
    pub fn somar(self, duracao: Duracao) -> Option<Self> {
        self.0.checked_add(duracao.0).map(Self)
    }
}

impl Duracao {
    pub const fn de_femtossegundos(valor: u128) -> Self { Self(valor) }
    pub const fn femtossegundos(self) -> u128 { self.0 }
}

/// Agenda serial comum e prazos (R12).
pub mod agenda;
