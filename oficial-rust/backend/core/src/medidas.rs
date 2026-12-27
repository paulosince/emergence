//! Réguas e relógios: conversões inteiras exatas e leituras com resto explícito.
//! Uma unidade de escala não altera o voxel ou o tick fundamentais.
use crate::tempo::Duracao;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnidadeEspacial {
    Picometro,
    Nanometro,
    Micrometro,
    Milimetro,
    Centimetro,
    Metro,
    Quilometro,
}

impl UnidadeEspacial {
    pub const fn picometros(self) -> i128 {
        match self {
            Self::Picometro => 1,
            Self::Nanometro => 1_000,
            Self::Micrometro => 1_000_000,
            Self::Milimetro => 1_000_000_000,
            Self::Centimetro => 10_000_000_000,
            Self::Metro => 1_000_000_000_000,
            Self::Quilometro => 1_000_000_000_000_000,
        }
    }
}

/// Medida espacial assinada em picômetros; comprimento negativo pode representar
/// coordenada ou deslocamento. Não é uma posição tridimensional por si só.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Comprimento(i128);

impl Comprimento {
    /// Falha explicitamente se a conversão exceder a capacidade.
    pub fn de_unidades(valor: i128, unidade: UnidadeEspacial) -> Option<Self> {
        valor.checked_mul(unidade.picometros()).map(Self)
    }

    pub const fn picometros(self) -> i128 { self.0 }

    /// Retorna unidades inteiras e resto assinado em picômetros.
    /// valor_original = unidades * fator + resto; divisão truncada em direção a zero.
    pub fn em_unidades(self, unidade: UnidadeEspacial) -> (i128, i128) {
        let fator = unidade.picometros();
        (self.0 / fator, self.0 % fator)
    }

    /// Índice de voxel para a representação atual; None se não couber em i64.
    /// O alcance global definitivo segue em aberto.
    pub fn indice_voxel(self) -> Option<i64> { i64::try_from(self.0).ok() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnidadeTemporal {
    Femtossegundo,
    Picossegundo,
    Nanossegundo,
    Microssegundo,
    Milissegundo,
    Segundo,
    Minuto,
    Hora,
}

impl UnidadeTemporal {
    pub const fn femtossegundos(self) -> u128 {
        match self {
            Self::Femtossegundo => 1,
            Self::Picossegundo => 1_000,
            Self::Nanossegundo => 1_000_000,
            Self::Microssegundo => 1_000_000_000,
            Self::Milissegundo => 1_000_000_000_000,
            Self::Segundo => 1_000_000_000_000_000,
            Self::Minuto => 60_000_000_000_000_000,
            Self::Hora => 3_600_000_000_000_000_000,
        }
    }
}

impl Duracao {
    pub fn de_unidades(valor: u128, unidade: UnidadeTemporal) -> Option<Self> {
        valor.checked_mul(unidade.femtossegundos()).map(Self::de_femtossegundos)
    }

    /// Retorna unidades inteiras e resto em femtossegundos, sem arredondar.
    pub fn em_unidades(self, unidade: UnidadeTemporal) -> (u128, u128) {
        let fator = unidade.femtossegundos();
        (self.femtossegundos() / fator, self.femtossegundos() % fator)
    }
}
