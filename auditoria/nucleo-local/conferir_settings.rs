//! Auditoria isolada. O executável de testes é o único consumidor destes cálculos.
//! As decisões do núcleo continuam em uint.rs. Esta referência não integra o motor.

pub mod uint;
pub mod settings;

#[cfg(test)]
mod conferencias {
    use super::settings::*;
    use super::uint::Tick;

    // Referência contínua da especificação. exp_m1 reduz cancelamento perto
    // de W. A diferença temporal e o teste de domínio permanecem inteiros.
    // Nenhum valor em ponto flutuante autoriza contato, ligação ou disparo.
    fn referencia_aceite(d: Tick) -> Option<f64> {
        let w = HEBBIAN_WINDOW;
        if d > w {
            return None;
        }
        let tau = ACCEPT_TAU as f64;
        let escala = STABILITY_ONE as f64;
        let piso = STABILITY_ACCEPT_MIN as f64 / escala;
        let maximo = STABILITY_ACCEPT_MAX as f64 / escala;
        // (exp((W-d)/tau) - 1) / (exp(W/tau) - 1)
        let peso = ((w - d) as f64 / tau).exp_m1() / (w as f64 / tau).exp_m1();
        Some(piso + (maximo - piso) * peso)
    }

    #[test]
    fn aceite_respeita_dominio_extremos_e_curvatura() {
        let w = HEBBIAN_WINDOW;
        assert_eq!(referencia_aceite(0), Some(0.5));
        assert_eq!(referencia_aceite(w), Some(0.1));
        assert_eq!(referencia_aceite(w + 1), None);
        assert_eq!(referencia_aceite(Tick::MAX), None);
        // Tolerância exclusiva da referência de auditoria, antes da quantização.
        for (d, esperado) in [(33 * MS, 0.23431912471278707), (50 * MS, 0.17207063734306793)] {
            assert!((referencia_aceite(d).unwrap() - esperado).abs() < 1e-14);
        }
        let mut anterior = referencia_aceite(0).unwrap();
        for d in (1..=100).map(|m| m * MS) {
            let atual = referencia_aceite(d).unwrap();
            assert!(atual < anterior && atual >= 0.1);
            anterior = atual;
        }
        assert!(referencia_aceite(w - 1).unwrap() > 0.1);
        // A expressão anterior não satisfazia a condição na borda.
        let antiga = 0.1 + 0.4 * (-(w as f64) / ACCEPT_TAU as f64).exp();
        assert!((antiga - 0.11932039969669206).abs() < 1e-14);
    }

    #[test]
    fn classes_preservam_as_igualdades_sem_truncar_o_produto() {
        let classe = |c: Confidence, s: Stability| {
            let produto = u64::from(c) * u64::from(s);
            let limite = |x: Stability| u64::from(x) * u64::from(CONFIDENCE_ONE);
            if produto < limite(CLASS_STABLE_MIN) {
                "efêmera"
            } else if produto < limite(CLASS_CONSOLIDATED_MIN) {
                "estável"
            } else {
                "consolidada"
            }
        };
        assert_eq!(classe(CONFIDENCE_INITIAL, STABILITY_ACCEPT_MIN), "efêmera");
        assert_eq!(classe(CONFIDENCE_INITIAL, STABILITY_ACCEPT_MAX), "efêmera");
        assert_eq!(classe(100_000, 1_000_000), "estável");
        assert_eq!(classe(316_227, 316_227), "efêmera");
        assert_eq!(classe(316_228, 316_228), "estável");
        assert_eq!(classe(799_999, 799_999), "estável");
        assert_eq!(classe(800_000, 800_000), "consolidada");
    }

    #[test]
    fn deslocamento_e_atraso_da_rede_ustr() {
        assert_eq!(S, 1_000_000_000);
        assert_eq!(UNITS_PER_UM, 10_000);
        assert_eq!(3 * S, 5_000 * 60 * UNITS_PER_UM);
        // Um terço de tick a mais por unidade. Multiplicar por 3 preserva o resto.
        let unidades_por_mm = 1_000 * UNITS_PER_UM;
        let excesso_triplo = (3 * USTR_SIGNAL_TICKS_PER_UNIT - 5_000) * unidades_por_mm;
        assert_eq!(excesso_triplo, 10 * MS);
        assert_eq!(2 * excesso_triplo, 20 * MS);
        assert_eq!(2 * USTR_SIGNAL_TICKS_PER_UNIT * unidades_por_mm, 33_340 * MS);
        assert_eq!(BASAL_TICKS_PER_UNIT * UNITS_PER_UM * 48, 60 * MIN);
        assert!((MIN_TICKS_PER_UNIT - 1) * UNITS_PER_UM * 58 < 60 * MIN);
        assert!(MIN_TICKS_PER_UNIT * UNITS_PER_UM * 58 >= 60 * MIN);
    }

    #[test]
    fn meias_vidas_arredondadas_ao_tick_mais_proximo() {
        // Limites decimais consecutivos para ln(2). As duas pontas precisam
        // produzir o mesmo arredondamento. Sem conversão dos tempos para f64.
        let escala = 10_u128.pow(21);
        let inf = 693_147_180_559_945_309_417_u128;
        for (tau, meia_vida) in [
            (DECAY_TAU_EPHEMERAL, HALF_LIFE_EPHEMERAL),
            (DECAY_TAU_STABLE_LOW, HALF_LIFE_STABLE_LOW),
            (DECAY_TAU_STABLE_HIGH, HALF_LIFE_STABLE_HIGH),
            (DECAY_TAU_CONSOLIDATED, HALF_LIFE_CONSOLIDATED),
        ] {
            for limite in [inf, inf + 1] {
                let arredondado = (u128::from(tau) * limite + escala / 2) / escala;
                assert_eq!(arredondado, u128::from(meia_vida));
            }
        }
    }
}
