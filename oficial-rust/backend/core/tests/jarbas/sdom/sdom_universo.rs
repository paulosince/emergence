use emergence_core::{Duracao, ErroRelogio, Instante, Voxel};
use emergence_core::jarbas::sdom::ensaio::EnsaioSdom as Universo;
use emergence_core::jarbas::sdom::ensaio::ErroUint;
use emergence_core::jarbas::sdom::integracao::{Arrival, Config, Fault};

fn incidencia(id: u64, at: u128, duration: u128) -> Arrival {
    Arrival { id, origin: id, emission: id, branch: id, at, duration, magnitude: 1 }
}

#[test]
fn uint_usa_tempo_compartilhado_e_disparo_estrito() {
    let mut u = Universo::novo();
    let pos = Voxel::novo(10, -20, 30);
    u.registrar_uint(7, pos, Config { threshold: 1, refractory: 5 }).unwrap();
    assert_eq!(u.posicao_uint(7), Some(pos));
    u.avancar_ate(Instante::de_femtossegundos(10)).unwrap();
    let e = u.atualizar_uint(7, &[incidencia(1, 10, 20)]).unwrap();
    assert!(!e.fired);
    u.avancar_por(Duracao::de_femtossegundos(2)).unwrap();
    let e = u.atualizar_uint(7, &[incidencia(2, 12, 20)]).unwrap();
    assert!(e.fired);
    assert_eq!(e.at, 12);
    assert_eq!(e.integrated, 2);
    assert_eq!(e.next_wake, Some(17));
}

#[test]
fn prazo_pendente_nao_pode_ser_ultrapassado_e_expiracao_e_processada() {
    let mut u = Universo::novo();
    u.registrar_uint(1, Voxel::novo(0, 0, 0), Config { threshold: 2, refractory: 5 }).unwrap();
    u.atualizar_uint(1, &[incidencia(1, 0, 10)]).unwrap();
    assert_eq!(u.avancar_ate(Instante::de_femtossegundos(11)),
        Err(ErroRelogio::PrazoPendente(Instante::de_femtossegundos(10))));
    assert_eq!(u.instante(), Instante::ZERO);
    u.avancar_ate(Instante::de_femtossegundos(10)).unwrap();
    let e = u.atualizar_uint(1, &[]).unwrap();
    assert_eq!(e.expired.len(), 1);
    assert_eq!(e.remaining, 0);
    u.avancar_ate(Instante::de_femtossegundos(11)).unwrap();
}

#[test]
fn lote_fora_do_instante_e_identidade_duplicada_sao_rejeitados() {
    let mut u = Universo::novo();
    let cfg = Config { threshold: 10, refractory: 5 };
    u.registrar_uint(1, Voxel::novo(0, 0, 0), cfg).unwrap();
    assert_eq!(u.registrar_uint(1, Voxel::novo(1, 0, 0), cfg), Err(ErroUint::IdDuplicado));
    assert!(matches!(u.atualizar_uint(1, &[incidencia(1, 1, 5)]),
        Err(ErroUint::Integracao(Fault::WrongTimestamp))));
    let e = u.atualizar_uint(1, &[incidencia(1, 0, 5)]).unwrap();
    assert_eq!(e.integrated, 1);
}
