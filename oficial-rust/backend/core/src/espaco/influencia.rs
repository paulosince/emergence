//! T25: envelope causal de busca, NÃO mecanismo de emissão ou transmissão.
//! Posições em pm, tempos em fs. Um limite de velocidade exige proveniência
//! por mecanismo. Ausência de limite comprovado não autoriza excluir candidatos.
use crate::{Instante, Voxel};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroInfluencia { CaixaInvertida, TaxaInvalida, CapacidadeExcedida }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caixa { min: Voxel, max: Voxel }

impl Caixa {
    pub fn nova(min: Voxel, max: Voxel) -> Result<Self, ErroInfluencia> {
        if min.x > max.x || min.y > max.y || min.z > max.z {
            return Err(ErroInfluencia::CaixaInvertida);
        }
        Ok(Self { min, max })
    }
    pub const fn ponto(p: Voxel) -> Self { Self { min: p, max: p } }
    pub const fn min(self) -> Voxel { self.min }
    pub const fn max(self) -> Voxel { self.max }

    /// Separação L-infinito: limite inferior conservador da distância euclidiana.
    /// i128 comporta a diferença de todo par i64 sem overflow.
    pub fn distancia_minima_pm(self, outra: Self) -> u128 {
        fn lacuna(a: i64, b: i64, c: i64, d: i64) -> u128 {
            ((i128::from(c) - i128::from(b)).max(i128::from(a) - i128::from(d)).max(0)) as u128
        }
        lacuna(self.min.x,self.max.x,outra.min.x,outra.max.x)
            .max(lacuna(self.min.y,self.max.y,outra.min.y,outra.max.y))
            .max(lacuna(self.min.z,self.max.z,outra.min.z,outra.max.z))
    }

    pub fn expandir(self, raio_pm: u128) -> Result<Self, ErroInfluencia> {
        let r = i128::try_from(raio_pm).map_err(|_| ErroInfluencia::CapacidadeExcedida)?;
        fn ajustar(x: i64, r: i128, somar: bool) -> Result<i64, ErroInfluencia> {
            let y = if somar { i128::from(x).checked_add(r) } else { i128::from(x).checked_sub(r) }
                .ok_or(ErroInfluencia::CapacidadeExcedida)?;
            i64::try_from(y).map_err(|_| ErroInfluencia::CapacidadeExcedida)
        }
        Ok(Self {
            min: Voxel::novo(ajustar(self.min.x,r,false)?,ajustar(self.min.y,r,false)?,ajustar(self.min.z,r,false)?),
            max: Voxel::novo(ajustar(self.max.x,r,true)?,ajustar(self.max.y,r,true)?,ajustar(self.max.z,r,true)?),
        })
    }
}

/// Razão positiva exata: pm por fs. Não é uma taxa de crescimento implícita.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VelocidadeLimite { num: u64, den: u64 }
impl VelocidadeLimite {
    pub fn nova(num: u64, den: u64) -> Result<Self, ErroInfluencia> {
        if num == 0 || den == 0 { return Err(ErroInfluencia::TaxaInvalida); }
        Ok(Self { num, den })
    }
    /// S-36, sinal da rede Ustr: 60 µm/s = 3 / 50.000.000 pm/fs.
    pub const SINAL_USTR: Self = Self { num: 3, den: 50_000_000 };
    /// S-74, condução pela Upro: 0,37 m/s = 37 / 100.000 pm/fs.
    pub const CONDUCAO_UPRO: Self = Self { num: 37, den: 100_000 };
    /// S153: 0,037 m/s, crescimento guiado Cpro APENAS; não condução.
    pub const CRESCIMENTO_GUIADO_CPRO: Self = Self { num: 37, den: 1_000_000 };
    /// Razão exata para outros consumidores de réguas/relógios; não é um trajeto.
    pub const fn razao_pm_fs(self)->(u64,u64){(self.num,self.den)}

    /// Piso da distância possível em coordenadas inteiras. Quociente+resto
    /// evitam o produto dt*num onde seu intermediário não caberia em u128.
    pub fn alcance_pm(self, dt_fs: u128) -> Result<u128, ErroInfluencia> {
        let n = u128::from(self.num); let d = u128::from(self.den);
        (dt_fs / d).checked_mul(n)
            .and_then(|q| q.checked_add((dt_fs % d) * n / d))
            .ok_or(ErroInfluencia::CapacidadeExcedida)
    }
    /// Teto do atraso mínimo por uma separação axial (não pelo trajeto real).
    pub fn atraso_minimo_fs(self, distancia_pm: u128) -> Result<u128, ErroInfluencia> {
        let n = u128::from(self.num); let d = u128::from(self.den);
        let a = (distancia_pm / n).checked_mul(d).ok_or(ErroInfluencia::CapacidadeExcedida)?;
        let p = (distancia_pm % n) * d;
        a.checked_add(p / n).and_then(|v| v.checked_add(u128::from(p % n != 0)))
            .ok_or(ErroInfluencia::CapacidadeExcedida)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limite { Velocidade(VelocidadeLimite), SemLimiteComprovado }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Envelope { AindaNaoEmitido, Caixa(Caixa), NaoExcluir }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Candidato { AntesDaEmissao, ForaDoAlcance, Possivel, Indeterminado }

/// Evento que parte de uma região efetiva conhecida em um instante.
/// Não atribui destino, não percorre grafo, não liga unidades e não filtra
/// sinais cujo limite é desconhecido. "Possível" nunca significa "chegou".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Influencia { pub origem: Caixa, pub emissao: Instante, pub limite: Limite }

impl Influencia {
    pub fn envelope_ate(self, t: Instante) -> Result<Envelope, ErroInfluencia> {
        let Some(dt) = t.femtossegundos().checked_sub(self.emissao.femtossegundos()) else {
            return Ok(Envelope::AindaNaoEmitido);
        };
        match self.limite {
            Limite::SemLimiteComprovado => Ok(Envelope::NaoExcluir),
            Limite::Velocidade(v) => Ok(Envelope::Caixa(self.origem.expandir(v.alcance_pm(dt)?)?)),
        }
    }
    pub fn candidato_ate(self, alvo: Caixa, t: Instante) -> Result<Candidato, ErroInfluencia> {
        let Some(dt) = t.femtossegundos().checked_sub(self.emissao.femtossegundos()) else {
            return Ok(Candidato::AntesDaEmissao);
        };
        match self.limite {
            Limite::SemLimiteComprovado => Ok(Candidato::Indeterminado),
            Limite::Velocidade(v) => Ok(if self.origem.distancia_minima_pm(alvo) <= v.alcance_pm(dt)? {
                Candidato::Possivel
            } else {
                Candidato::ForaDoAlcance
            }),
        }
    }
}
