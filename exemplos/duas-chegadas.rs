//! Duas chegadas, uma expiração e dois relógios.
//! Redução didática do caso d1b:7 do T23-D. Exercita a Uint autêntica.
//! Aqui os instantes de chegada já são dados. Não simulamos os caminhos,
//! as velocidades, o contato entre ramos nem a formação da rede.

#[path = "../auditoria/nucleo-local/uint.rs"]
pub mod uint;
use uint::{Arrival, Config, Fault, Tick, Uint};

const NS_EM_FS: Tick = 1_000_000;
const JANELA_FS: Tick = 10_000 * NS_EM_FS; // 10 microssegundos
const REFRATARIO_FS: Tick = 1_000_000 * NS_EM_FS; // 1 milissegundo

fn chegada(id: u64, instante: Tick, duracao: Tick) -> Arrival {
    Arrival {
        id,
        origin: id,
        emission: id,
        branch: id,
        at: instante,
        duration: duracao,
        magnitude: 1,
    }
}

// Apenas para os instantes positivos deste exemplo, sem casos de meio tick.
// O observador fornece o lote, mas somente Uint::step calcula a decisão.
fn observar(escala: &str, fs_por_tick: Tick, segunda_fs: Tick) -> Result<bool, Fault> {
    assert_eq!(JANELA_FS % fs_por_tick, 0);
    assert_eq!(REFRATARIO_FS % fs_por_tick, 0);
    let duracao = JANELA_FS / fs_por_tick;
    let t = (segunda_fs + fs_por_tick / 2) / fs_por_tick;
    let config = Config { threshold: 1, refractory: REFRATARIO_FS / fs_por_tick };
    let mut unidade = Uint::new(config, None)?;
    let a = unidade.step(0, &[chegada(1, 0, duracao)])?;
    assert_eq!((a.integrated, a.fired, a.next_wake), (1, false, Some(duracao)));
    let b = unidade.step(t, &[chegada(2, t, duracao)])?;
    println!(
        "{escala}  B no tick {t}  A vence no tick {duracao}  soma {}  disparou {}",
        b.integrated, b.fired
    );
    Ok(b.fired)
}

fn main() -> Result<(), Fault> {
    println!("B chega 1 fs antes da expiração de A");
    let antes = JANELA_FS - 1;
    assert!(observar("1 fs", 1, antes)?);
    assert!(!observar("1 ns", NS_EM_FS, antes)?);

    println!("Controle 1  |  B chega 1 ns antes e ambos os relógios distinguem a ordem");
    for (nome, escala) in [("1 fs", 1), ("1 ns", NS_EM_FS)] {
        assert!(observar(nome, escala, JANELA_FS - NS_EM_FS)?);
    }

    println!("Controle 2  |  A expira exatamente quando B chega");
    for (nome, escala) in [("1 fs", 1), ("1 ns", NS_EM_FS)] {
        assert!(!observar(nome, escala, JANELA_FS)?);
    }
    Ok(())
}
