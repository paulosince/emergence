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
/// 31/12: semente abstrata, não tamanho de neurônio biológico.
pub const UINT_SEMENTE_DIAMETRO_PM: i64 = 1_000_000;
/// Calibração aprovada, 1µm/min em cruzeiro. NÃO duração da aceleração
/// ou do brotamento; fs/pm exatos.
pub const UINT_MIGRACAO_CRUZEIRO_FS_PM:u128=60_000_000_000;
/// S495: 1µm/min de DIÂMETRO, parâmetro escolhido pelo responsável 31/12 19h01; não medida NB.
pub const UINT_EXPANSAO_DIAMETRO_FS_PM:u128=60_000_000_000;
/// Em uma esfera na grade, um pm radial acrescenta dois pm ao diâmetro.
pub const UINT_EXPANSAO_RAIO_FS_PM:u128=2*UINT_EXPANSAO_DIAMETRO_FS_PM;
/// Hipótese de recuperação de matéria independente da migração.
/// S472: Paulo, 31/12 17h55 BRT: 2 min de formação do broto.
/// Escolha explícita de MODELAGEM, não constante neurobiológica.
/// Separada da recuperação materna, migração, e maturação Uint.
pub const UINT_FORMACAO_BROTO:Duracao=Duracao::de_femtossegundos(120_000_000_000_000_000);
pub const USTR_RECUPERACAO_VOLUME:Duracao=Duracao::de_femtossegundos(60_000_000_000_000_000);
pub const UPRO_DIAMETRO_INICIAL_PM: i64 = 800_000;
pub const UPRO_DIAMETRO_MINIMO_PM: i64 = 200_000;
pub const USTR_DIAMETRO_PM: i64 = 8_000_000;
pub const USTR_TERRITORIO_DIAMETRO_PM: i64 = 50_000_000;

/// S-75: raio de criação derivado de S-62; 25 µm = 25.000.000 pm.
pub const USTR_CREATION_RADIUS_PM: i64 = USTR_TERRITORIO_DIAMETRO_PM / 2;
/// S-76: parâmetro de calibração NB, não teto biológico universal.
/// S215 (Paulo, 30/12 15h29): referência neurobiológica de densidade;
/// não impõe teto de ownership ou nascimento. Volume material é a guarda.
pub const USTR_UINTS_REFERENCIA_DENSIDADE: u32 = 8;
/// Referências alternativas de densidade para análise do observador,
/// jamais regras de rejeição do motor.
pub const USTR_DENSITY_REFERENCES: [u32; 3] = [4, 8, 14];
const _: () = assert!(USTR_CREATION_RADIUS_PM == 25_000_000);

/// S-77: refratariedade absoluta inicial da Uint (0,7 ms, calibração NB).
/// Distinta da refratariedade de reforço das ligações. Catálogo, não regra operacional.
pub const UINT_REFRATARIEDADE_ABSOLUTA_INICIAL: Duracao = Duracao::de_femtossegundos(700_000_000_000);

/// S-79: limiar inicial = 3/10 da magnitude de referência constitutiva.
/// Calibração; não cria o valor local nem arredonda uma razão para decidir disparo.
pub const UINT_LIMIAR_INICIAL_NUM: u64 = 3;
pub const UINT_LIMIAR_INICIAL_DEN: u64 = 10;

/// S-80: contribuição inicial de cada incidência por 1 ms; independente da defasagem constitutiva.
/// Catálogo de calibração inspirado em NB, distinto da janela hebbiana e da refratariedade.
pub const UINT_DURACAO_CONTRIBUICAO_INICIAL: Duracao = Duracao::de_femtossegundos(1_000_000_000_000);

/// S-82: faixa inicial de protuberâncias da Ustr; geometria sorteada pelo backend e persistida.
pub const USTR_PROTUBERANCIAS_MIN: u32 = 5;
pub const USTR_PROTUBERANCIAS_MAX: u32 = 10;

/// S-83: pontas radiais dentro do território, diâmetros do cone truncado em pm.
pub const USTR_PONTA_DIST_MIN_PM: i64 = 10_000_000;
pub const USTR_PONTA_DIST_MAX_PM: i64 = 25_000_000;
pub const USTR_PROTUBERANCIA_BASE_DIAM_PM: i64 = 1_600_000;
pub const USTR_PROTUBERANCIA_PONTA_DIAM_PM: i64 = 250_000;
const _: () = assert!(USTR_PONTA_DIST_MAX_PM == USTR_CREATION_RADIUS_PM);

/// S-92/S-95/S-99. Novos contratos; os valores S82/S83 acima pertencem
/// exclusivamente ao protótipo histórico ustr_geometria/1 até sua migração.
pub const USTR_PROTUBERANCIAS_N: u32 = 14;
pub const USTR_PONTA_DIST_MIN_S95_PM: i64 = 4_500_000;
pub const USTR_INITIAL_BCC_STEP_PM: i64 = 42_000_000;
pub const USTR_INITIAL_JITTER_MAX_PM: i64 = 500_000;
