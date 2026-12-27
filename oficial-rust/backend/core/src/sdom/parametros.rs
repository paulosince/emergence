//! Conversões exatas de decisões documentadas. Ainda não são mecanismos operacionais.
//! Consulte docs/settings-fontes.md: valores antigos em ticks 1 ns/100 pm não se copiam.
use crate::tempo::Duracao;

/// S-03: 100 ms.
pub const JANELA_ACEITE: Duracao = Duracao::de_femtossegundos(100_000_000_000_000);
/// S-06: 60 minutos.
pub const EXPLORACAO: Duracao = Duracao::de_femtossegundos(3_600_000_000_000_000_000);
/// S-07: 1 minuto.
pub const CONTATO: Duracao = Duracao::de_femtossegundos(60_000_000_000_000_000);
/// S-16: 24 horas.
pub const VIDA_MARCA: Duracao = Duracao::de_femtossegundos(86_400_000_000_000_000_000);
/// S-68, S-69, S-70, S-72, S-62: diâmetros em picômetros.
pub const UINT_DIAMETRO_PM: i64 = 15_000_000;
pub const UPRO_DIAMETRO_INICIAL_PM: i64 = 800_000;
pub const UPRO_DIAMETRO_MINIMO_PM: i64 = 200_000;
pub const USTR_DIAMETRO_PM: i64 = 8_000_000;
pub const USTR_TERRITORIO_DIAMETRO_PM: i64 = 50_000_000;
