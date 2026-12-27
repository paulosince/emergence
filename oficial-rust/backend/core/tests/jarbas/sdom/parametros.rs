use emergence_core::jarbas::sdom::parametros::*;
use emergence_core::{Duracao, UnidadeTemporal};
#[test]
fn conversoes_mantem_grandezas_fisicas_e_nao_ticks_antigos() {
    assert_eq!(JANELA_ACEITE, Duracao::de_unidades(100, UnidadeTemporal::Milissegundo).unwrap());
    assert_eq!(EXPLORACAO, Duracao::de_unidades(60, UnidadeTemporal::Minuto).unwrap());
    assert_eq!(CONTATO, Duracao::de_unidades(1, UnidadeTemporal::Minuto).unwrap());
    assert_eq!(VIDA_MARCA, Duracao::de_unidades(24, UnidadeTemporal::Hora).unwrap());
    assert_eq!((UINT_DIAMETRO_PM, UPRO_DIAMETRO_INICIAL_PM, USTR_TERRITORIO_DIAMETRO_PM),
        (15_000_000, 800_000, 50_000_000));
}
