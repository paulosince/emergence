use emergence_core::{Duracao, ErroRelogio, Instante, Universo, Voxel};

#[test]
fn deslocamento_preserva_sinais_e_recusa_excesso() {
    assert_eq!(Voxel::novo(-2, 3, 0).deslocar(1, -5, 7), Some(Voxel::novo(-1, -2, 7)));
    assert_eq!(Voxel::novo(i64::MAX, 0, 0).deslocar(1, 0, 0), None);
    assert_eq!(Voxel::novo(0, i64::MIN, 0).deslocar(0, -1, 0), None);
}

#[test]
fn relogio_permite_iguais_e_saltos_mas_recusa_retrocesso() {
    let mut u = Universo::novo();
    assert_eq!(u.avancar_ate(Instante::ZERO), Ok(()));
    assert_eq!(u.avancar_por(Duracao::de_femtossegundos(42)), Ok(()));
    assert_eq!(u.instante().femtossegundos(), 42);
    assert_eq!(u.avancar_ate(Instante::de_femtossegundos(41)), Err(ErroRelogio::InstanteAnterior));
    assert_eq!(u.instante().femtossegundos(), 42);
}

#[test]
fn estouro_temporal_e_explicito_e_nao_muda_estado() {
    let mut u = Universo::novo();
    u.avancar_ate(Instante::de_femtossegundos(u128::MAX)).unwrap();
    assert_eq!(u.avancar_por(Duracao::de_femtossegundos(1)), Err(ErroRelogio::CapacidadeExcedida));
    assert_eq!(u.instante().femtossegundos(), u128::MAX);
}
