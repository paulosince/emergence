use emergence_core::{Voxel};
use emergence_core::adam::corpo::{AdamCasca, ErroGeometria, Forma};

const MM: i64 = 1_000_000_000;
fn p(x:i64,y:i64,z:i64)->Voxel { Voxel::novo(x*MM,y*MM,z*MM) }

#[test]
fn dimensoes_e_posicoes_da_referencia_em_pose_neutra() {
    let a=AdamCasca::nova(p(0,0,150));
    assert_eq!(a.posicao_neutra("cabeca"),Ok(p(0,0,355)));
    assert_eq!(a.posicao_neutra("orelha_esquerda"),Ok(p(0,50,355)));
    assert_eq!(a.posicao_neutra("orelha_direita"),Ok(p(0,-50,355)));
    assert_eq!(a.posicao_neutra("roda_esquerda"),Ok(p(35,155,75)));
    assert_eq!(a.posicao_neutra("mao_esquerda"),Ok(p(225,145,130)));
    assert_eq!(a.posicao_neutra("dedo_e1_dist"),Ok(p(231,145,68)));
    assert_eq!(a.parte("tronco").unwrap().forma,
        Forma::Caixa{centro:p(0,0,0),semi_eixos:p(125,125,125)});
    assert_eq!(a.partes().len(),31);
}

#[test]
fn partes_sao_unicas_e_ancestrais_se_resolvem() {
    let a=AdamCasca::nova(p(12,34,56));
    for item in a.partes() {
        assert_eq!(a.partes().iter().filter(|x|x.nome==item.nome).count(),1);
        assert!(a.posicao_neutra(item.nome).is_ok());
    }
    assert_eq!(a.posicao_neutra("inexistente"),Err(ErroGeometria::ParteNaoEncontrada));
}

#[test]
fn deslocamentos_alem_da_capacidade_sao_rejeitados() {
    let a=AdamCasca::nova(Voxel::novo(i64::MAX,0,0));
    assert_eq!(a.posicao_neutra("roda_esquerda"),Err(ErroGeometria::CapacidadeExcedida));
}

#[test]
fn dedos_ficam_acima_do_piso_na_pose_de_referencia() {
    let a=AdamCasca::nova(p(0,0,150));
    for parte in a.partes().iter().filter(|p| p.nome.starts_with("dedo_")) {
        let origem=a.posicao_neutra(parte.nome).unwrap();
        if let Forma::Capsula { inicio, fim, raio_pm }=parte.forma {
            let ponto_mais_baixo=origem.z + inicio.z.min(fim.z) - raio_pm;
            assert!(ponto_mais_baixo > 0, "{} cruza o piso", parte.nome);
        } else { panic!("Dedo sem cápsula: {}",parte.nome); }
    }
}
