//! Exportação de leitura da casca estática de Adam. Não é estado simulado.
use emergence_core::{Voxel, adam::corpo::{AdamCasca, Forma}};

fn ponto(v: Voxel) -> String {
    format!("[\"{}\",\"{}\",\"{}\"]", v.x, v.y, v.z)
}
fn forma(f: Forma) -> String {
    match f {
        Forma::Caixa { centro, semi_eixos } => format!(
            "{{\"tipo\":\"caixa\",\"centro_pm\":{},\"semi_eixos_pm\":{}}}",
            ponto(centro), ponto(semi_eixos)),
        Forma::Cilindro { inicio, fim, raio_pm } => format!(
            "{{\"tipo\":\"cilindro\",\"inicio_pm\":{},\"fim_pm\":{},\"raio_pm\":\"{}\"}}",
            ponto(inicio), ponto(fim), raio_pm),
        Forma::Capsula { inicio, fim, raio_pm } => format!(
            "{{\"tipo\":\"capsula\",\"inicio_pm\":{},\"fim_pm\":{},\"raio_pm\":\"{}\"}}",
            ponto(inicio), ponto(fim), raio_pm),
        Forma::Esfera { centro, raio_pm } => format!(
            "{{\"tipo\":\"esfera\",\"centro_pm\":{},\"raio_pm\":\"{}\"}}",
            ponto(centro), raio_pm),
        Forma::Marco => "{\"tipo\":\"marco\"}".to_owned(),
    }
}
fn main() {
    let corpo = AdamCasca::nova(Voxel::novo(0,0,0));
    let partes = corpo.partes().iter().map(|parte| {
        // Nomes são identificadores estáticos do código, não entradas externas.
        let p = corpo.posicao_neutra(parte.nome).expect("geometria íntegra");
        format!("{{\"nome\":\"{}\",\"posicao_pm\":{},\"forma\":{}}}",
            parte.nome, ponto(p), forma(parte.forma))
    }).collect::<Vec<_>>().join(",");
    println!("{{\"schema\":\"emergence.adam.casca.v1\",\"unidade\":\"pm\",\"origem\":\"centro_tronco\",\"partes\":[{}]}}", partes);
}
