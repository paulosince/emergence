//! Índices de voxels cúbicos de um picômetro de lado.

/// Uma posição discreta identificada por três índices inteiros.
///
/// A faixa de i64 é um limite da representação, não uma fronteira física.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Voxel {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl Voxel {
    pub const fn novo(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }

    /// Desloca em voxels; retorna None se qualquer coordenada exceder a capacidade.
    pub fn deslocar(self, dx: i64, dy: i64, dz: i64) -> Option<Self> {
        Some(Self {
            x: self.x.checked_add(dx)?,
            y: self.y.checked_add(dy)?,
            z: self.z.checked_add(dz)?,
        })
    }
}

/// Envelope conservador de busca causal (T25).
pub mod influencia;

/// Índice de candidatos espaciais (T26).
pub mod indice;
