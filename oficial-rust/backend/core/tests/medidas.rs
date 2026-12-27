use emergence_core::{Comprimento, Duracao, UnidadeEspacial as E, UnidadeTemporal as T};

#[test]
fn mesmas_posicoes_em_reguas_diferentes_e_resto_explicito() {
    let m = Comprimento::de_unidades(2, E::Metro).unwrap();
    let cm = Comprimento::de_unidades(200, E::Centimetro).unwrap();
    assert_eq!(m, cm);
    assert_eq!(m.picometros(), 2_000_000_000_000);
    let x = Comprimento::de_unidades(-1_500_000, E::Picometro).unwrap();
    assert_eq!(x.em_unidades(E::Micrometro), (-1, -500_000));
    assert_eq!(x.indice_voxel(), Some(-1_500_000));
}

#[test]
fn medidas_recusam_estouro_e_limite_atual_de_coordenada() {
    assert_eq!(Comprimento::de_unidades(i128::MAX, E::Metro), None);
    let x = Comprimento::de_unidades(i64::MAX as i128 + 1, E::Picometro).unwrap();
    assert_eq!(x.indice_voxel(), None);
}

#[test]
fn relogios_convertem_exatamente_e_mostram_restante() {
    assert_eq!(Duracao::de_unidades(1, T::Segundo), Duracao::de_unidades(1_000, T::Milissegundo));
    let d = Duracao::de_femtossegundos(1_500_001);
    assert_eq!(d.em_unidades(T::Nanossegundo), (1, 500_001));
    assert_eq!(Duracao::de_unidades(u128::MAX, T::Segundo), None);
}
