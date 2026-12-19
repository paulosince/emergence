//! Valores científicos e de engenharia decididos pelo responsável.
//! Cada constante remete a uma entrada de `docs/settings-fontes.md`
//! (decisão, data, commit, fontes, nível de leitura, confiança, perdas).
//! Só entram valores decididos. Itens em aberto ficam no documento, sem número aqui.
//! Nenhum código do núcleo lê este módulo até decisão do responsável.

use crate::uint::Tick;

/// Unidade de espaço: inteiro em unidades de 100 pm (1 µm = 10_000 unidades).
pub type SpaceUnit = u64;

// --- Unidades-base (engenharia, provisórias) ---------------------------------

/// [S-01] 1 tick = 1 ns, em `u64`. Provisório: nenhum quantum demonstrado suficiente (T23).
pub const TICK_NS: Tick = 1;
pub const NS: Tick = TICK_NS;
pub const US: Tick = 1_000 * NS;
pub const MS: Tick = 1_000 * US;
pub const S: Tick = 1_000 * MS;
pub const MIN: Tick = 60 * S;

/// [S-02] 1 unidade de espaço = 100 pm. Provisório (engenharia).
pub const SPACE_UNIT_PM: u64 = 100;
pub const UNITS_PER_UM: SpaceUnit = 1_000_000 / SPACE_UNIT_PM;

// --- Formação de ligação: janela, crescimento, região de contato -------------

/// [S-03] Janela Hebbiana: 100 ms, medida no disparo das origens (Uint ou Utrd).
pub const HEBBIAN_WINDOW: Tick = 100 * MS;

/// [S-04] Velocidade basal de avanço da Upro: 0,8 µm/min, só enquanto a ponta avança;
/// é também o piso: a velocidade nunca fica abaixo da basal [S-13],
/// expressa como ticks por unidade de espaço: 1 min / (0,8 × 10_000) = 7_500_000 ticks.
pub const BASAL_TICKS_PER_UNIT: Tick = (MIN * 10) / (8 * UNITS_PER_UM);

/// [S-10] Teto de velocidade: 58 µm/h (maior avanço sustentado in vivo encontrado).
/// Em ticks por unidade, o valor exato é 6_206_896,55...; arredonda-se para CIMA
/// (6_206_897) para que a velocidade nunca fique acima da literatura.
pub const MIN_TICKS_PER_UNIT: Tick = (60 * MIN + 58 * UNITS_PER_UM - 1) / (58 * UNITS_PER_UM);

/// [S-06] Tempo de exploração na região de contato: 60 min.
pub const EXPLORATION_TIME: Tick = 60 * MIN;

/// [S-07] Tempo de contato: 1 min.
pub const CONTACT_TIME: Tick = MIN;

/// [S-16] Tempo de vida da marca (sinal de plasticidade de propagação): 24 h, valor generoso
/// que precisa sobrar em relação a qualquer procura (S-14). Nunca é aumentado.
pub const MARK_LIFETIME: Tick = 24 * 60 * MIN;

/// [S-23] Período refratário do reforço na classe efêmera: 60 min. Um disparo com a ligação
/// percorrida só soma estabilidade se vier depois deste tempo desde o último reforço que somou [S-22].
pub const REFRACTORY_EPHEMERAL: Tick = 60 * MIN;

/// [S-23] Período refratário do reforço na classe consolidada: 240 min. Na estável, cresce de
/// `REFRACTORY_EPHEMERAL` até este valor ao longo da faixa, em reta [S-26, calibração].
pub const REFRACTORY_CONSOLIDATED: Tick = 240 * MIN;

/// [S-24] Reforços espaçados até o teto dentro de uma janela: 3. Duração da janela: em aberto.
pub const SATURATION_REINFORCEMENTS: u32 = 3;

/// [S-25] Janela do teto [S-24]: 4 h. VALOR DE CALIBRAÇÃO: não foi encontrada bibliografia que meça
/// a duração do teto; 4 h vem de inferência (Kramár 2012; Frey 1995 citado) e será testado.
pub const SATURATION_WINDOW: Tick = 4 * 60 * MIN;

/// [S-29] Escala da estabilidade (e da consolidação): inteiro decimal, 1 = 1_000_000.
pub type Stability = u32;
pub const STABILITY_ONE: Stability = 1_000_000;

/// [S-27] Estabilidade inicial de ligação que nasce sem repetição antes do contato: 0,1.
pub const STABILITY_INITIAL: Stability = STABILITY_ONE / 10;

/// [S-31] Fronteiras das classes, sobre a consolidação (confiança × estabilidade), na mesma escala:
/// efêmera < 0,1 <= estável < 0,64 <= consolidada. Com as duas iguais: abaixo de ~0,32 cada uma,
/// efêmera; acima de 0,8 cada uma, consolidada. Substituem 0,25 e 0,6 de 02/12.
pub const CLASS_STABLE_MIN: Stability = STABILITY_ONE / 10;
pub const CLASS_CONSOLIDATED_MIN: Stability = STABILITY_ONE * 64 / 100;

// Confiança: mesma escala inteira da estabilidade (1 = 1.000.000). [S-45]
pub type Confidence = u32;
pub const CONFIDENCE_ONE: Confidence = STABILITY_ONE;
// Confiança inicial de toda ligação: 0,1. [S-44]
pub const CONFIDENCE_INITIAL: Confidence = CONFIDENCE_ONE / 10;

// Aceite gradual: estabilidade inicial = piso + (máximo − piso) × e^(−diferença / constante de tempo),
// diferença = tamanho da distância entre os dois momentos dentro da janela de 100 ms. [S-43, S-47, S-48]
// Cálculo da exponencial em inteiros: pendente (mesma pendência do decaimento).
pub const STABILITY_ACCEPT_MAX: Stability = STABILITY_ONE / 2;   // [S-47] 0,5
pub const ACCEPT_TAU: Tick = 33 * MS;                              // [S-48] calibração

// Território da Ustr: esfera de 50 µm de diâmetro (Bushong 2002, volume equivalente). [S-62]
pub const USTR_TERRITORY_DIAMETER: SpaceUnit = 50 * UNITS_PER_UM;

/// Um dia em ticks (auxiliar para S-32).
pub const DAY: Tick = 24 * 60 * MIN;

/// [S-32] Constantes de tempo do decaimento por tempo sem disparo (tempo para a estabilidade cair 63%),
/// de Abraham, Logan, Greenwood e Dragunow 2002 (texto integral). Efêmera: 0,7 dia.
pub const DECAY_TAU_EPHEMERAL: Tick = DAY * 7 / 10;
/// [S-32] Estável, no início da faixa (consolidação 0,1): 1 dia; no fim (0,64): 32 dias.
/// No meio da faixa cresce em reta [S-33, calibração].
pub const DECAY_TAU_STABLE_LOW: Tick = DAY;
pub const DECAY_TAU_STABLE_HIGH: Tick = 32 * DAY;
/// [S-32] Consolidada: 127 dias (um único animal; confiança baixa; calibração).
pub const DECAY_TAU_CONSOLIDATED: Tick = 127 * DAY;

/// [S-34] O decaimento é escrito como meia-vida (cai à metade a cada meia-vida sem disparo; base 2).
/// Meia-vida = constante de tempo × ln 2, arredondada ao tick (1 ns) mais próximo; o ln 2 é irracional,
/// então o arredondamento é inevitável e fica abaixo de 1 ns em escalas de dias.
pub const HALF_LIFE_EPHEMERAL: Tick = 41_921_541_480_265;        // ~11,6 h
pub const HALF_LIFE_STABLE_LOW: Tick = 59_887_916_400_379;       // ~16,6 h
pub const HALF_LIFE_STABLE_HIGH: Tick = 1_916_413_324_812_137;   // ~22,2 dias
pub const HALF_LIFE_CONSOLIDATED: Tick = 7_605_765_382_848_168;  // ~88,0 dias

/// [S-35] Reforço espaçado que soma: estabilidade += (1 − estabilidade) × 3/10, com divisão inteira
/// (arredonda para baixo). Calibração herdada do V0.19 (02/12), sem número na literatura.
pub const REINFORCEMENT_GAIN_NUM: Stability = 3;
pub const REINFORCEMENT_GAIN_DEN: Stability = 10;

/// [S-36, S-37] Velocidade do sinal na rede de Ustr: 60 µm/s (Kuga 2011), em ticks por unidade de espaço.
/// Valor exato 1_666,67; arredonda-se para CIMA (1_667, 59,99 µm/s) para nunca ficar acima da literatura.
pub const USTR_SIGNAL_TICKS_PER_UNIT: Tick = (S + 60 * UNITS_PER_UM - 1) / (60 * UNITS_PER_UM);

// Filopódio: comprimento máximo (topo da faixa de 2 a 3 µm de Pertz 2011, texto integral). [S-38, S-39]
pub const FILOPODIUM_LENGTH: SpaceUnit = 3 * UNITS_PER_UM;
// Direção de cada tentativa: sorteada, mesma chance para qualquer direção (simplificação declarada). [S-40]
// Duração de cada tentativa: sorteada com chance igual entre os dois limites, em ticks inteiros (Pertz 2011). [S-41]
pub const FILOPODIUM_LIFETIME_MIN: Tick = 5 * MIN;
pub const FILOPODIUM_LIFETIME_MAX: Tick = 10 * MIN;
// Quantidade de filopódios por exploração: sorteada com chance igual entre os dois limites, inteiros (média 3,5;
// Berman et al. 1993: 3,6 com alvo presente). [S-42] VALOR DE CALIBRAÇÃO quanto à faixa.
pub const FILOPODIA_COUNT_MIN: u32 = 1;
pub const FILOPODIA_COUNT_MAX: u32 = 6;

// Conferências de conversão (falham na compilação se a aritmética mudar).
const _: () = assert!(HEBBIAN_WINDOW == 100_000_000);
const _: () = assert!(BASAL_TICKS_PER_UNIT == 7_500_000);
const _: () = assert!((MIN * 10) % (8 * UNITS_PER_UM) == 0);
const _: () = assert!(MIN_TICKS_PER_UNIT == 6_206_897);
const _: () = assert!(MIN_TICKS_PER_UNIT < BASAL_TICKS_PER_UNIT);
const _: () = assert!(EXPLORATION_TIME == 3_600_000_000_000);
const _: () = assert!(CONTACT_TIME == 60_000_000_000);
const _: () = assert!(MARK_LIFETIME == 86_400_000_000_000);
const _: () = assert!(MARK_LIFETIME > EXPLORATION_TIME + CONTACT_TIME);
const _: () = assert!(REFRACTORY_EPHEMERAL == 3_600_000_000_000);
const _: () = assert!(REFRACTORY_CONSOLIDATED == 14_400_000_000_000);
const _: () = assert!(REFRACTORY_EPHEMERAL < REFRACTORY_CONSOLIDATED);
const _: () = assert!(SATURATION_WINDOW == 14_400_000_000_000);
const _: () = assert!(STABILITY_INITIAL == 100_000);
const _: () = assert!(CONFIDENCE_INITIAL == 100_000);
const _: () = assert!(STABILITY_ACCEPT_MAX > STABILITY_INITIAL && STABILITY_ACCEPT_MAX < STABILITY_ONE);
const _: () = assert!(ACCEPT_TAU == 33_000_000 && ACCEPT_TAU < HEBBIAN_WINDOW);
const _: () = assert!(USTR_TERRITORY_DIAMETER == 500_000);
// Nasce efêmera: 0,1 × estabilidade abaixo de 1 fica abaixo da fronteira 0,1 (produto exato em u64).
const _: () = assert!((CONFIDENCE_INITIAL as u64) * ((STABILITY_ONE - 1) as u64) < (CLASS_STABLE_MIN as u64) * (STABILITY_ONE as u64));
const _: () = assert!(CLASS_STABLE_MIN == 100_000);
const _: () = assert!(CLASS_CONSOLIDATED_MIN == 640_000);
const _: () = assert!((STABILITY_ONE * 64) % 100 == 0);
const _: () = assert!(DAY == 86_400_000_000_000);
const _: () = assert!((DAY * 7) % 10 == 0);
const _: () = assert!(DECAY_TAU_EPHEMERAL == 60_480_000_000_000);
const _: () = assert!(DECAY_TAU_EPHEMERAL < DECAY_TAU_STABLE_LOW);
const _: () = assert!(DECAY_TAU_STABLE_HIGH < DECAY_TAU_CONSOLIDATED);
const _: () = assert!(HALF_LIFE_EPHEMERAL < DECAY_TAU_EPHEMERAL);
const _: () = assert!(HALF_LIFE_STABLE_LOW < HALF_LIFE_STABLE_HIGH);
const _: () = assert!(HALF_LIFE_STABLE_HIGH < HALF_LIFE_CONSOLIDATED);
const _: () = assert!(HALF_LIFE_CONSOLIDATED < u64::MAX / 2);
const _: () = assert!(USTR_SIGNAL_TICKS_PER_UNIT == 1_667);
const _: () = assert!(FILOPODIUM_LENGTH == 30_000);
const _: () = assert!(FILOPODIUM_LIFETIME_MIN < FILOPODIUM_LIFETIME_MAX);
const _: () = assert!(FILOPODIA_COUNT_MIN >= 1 && FILOPODIA_COUNT_MIN < FILOPODIA_COUNT_MAX);
const _: () = assert!((STABILITY_ONE as u64) * (REINFORCEMENT_GAIN_NUM as u64) < u32::MAX as u64);
