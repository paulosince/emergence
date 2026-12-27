//! Comparação localizada: componente de auditoria em ticks de 1 ns versus
//! componente oficial em fs. Não demonstra equivalência do motor integrado.
#[path = "../../../../../../auditoria/nucleo-local/uint.rs"]
mod referencia;

use emergence_core::jarbas::sdom::integracao as nova;
const FS_POR_NS: u128 = 1_000_000;

fn antiga(id: u64, t: u64, duracao: u64) -> referencia::Arrival {
    referencia::Arrival { id, origin: id, emission: id, branch: id, at: t, duration: duracao, magnitude: 1 }
}
fn converter(a: referencia::Arrival) -> nova::Arrival {
    nova::Arrival {
        id: a.id, origin: a.origin, emission: a.emission, branch: a.branch,
        at: u128::from(a.at) * FS_POR_NS,
        duration: u128::from(a.duration) * FS_POR_NS,
        magnitude: a.magnitude,
    }
}
fn ids_antiga(e: &referencia::Effect) -> Vec<u64> {
    e.consumed.values().flatten().map(|a| a.id).collect()
}
fn ids_nova(e: &nova::Effect) -> Vec<u64> {
    e.consumed.values().flatten().map(|a| a.id).collect()
}

#[test]
fn traco_pareado_preserva_estado_e_prazos_apos_conversao() {
    let mut a = referencia::Uint::new(referencia::Config { threshold: 1, refractory: 5 }, None).unwrap();
    let mut b = nova::Uint::new(nova::Config { threshold: 1, refractory: 5 * FS_POR_NS }, None).unwrap();
    let etapas = [
        (0, vec![antiga(1, 0, 20)]),
        (5, vec![antiga(2, 5, 20)]),
        (10, vec![antiga(3, 10, 20)]),
        (30, vec![]),
    ];
    for (t, entradas) in etapas {
        let entradas_novas: Vec<_> = entradas.iter().copied().map(converter).collect();
        let ea = a.step(t, &entradas).unwrap();
        let eb = b.step(u128::from(t) * FS_POR_NS, &entradas_novas).unwrap();
        assert_eq!(eb.at, u128::from(ea.at) * FS_POR_NS);
        assert_eq!((eb.integrated, eb.remaining, eb.fired, eb.released),
                   (ea.integrated, ea.remaining, ea.fired, ea.released));
        assert_eq!(eb.next_wake, ea.next_wake.map(|n| u128::from(n) * FS_POR_NS));
        assert_eq!(eb.expired.iter().map(|x| x.id).collect::<Vec<_>>(),
                   ea.expired.iter().map(|x| x.id).collect::<Vec<_>>());
        assert_eq!(ids_nova(&eb), ids_antiga(&ea));
    }
}
