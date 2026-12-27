//! Estrutura geométrica estática com deslocamentos inteiros em picômetros.
//! Eixos: x à frente, y à esquerda, z para cima. Origem: centro do tronco.
//! A referência não prova equivalência física nem cinemática com MuJoCo.
use crate::espaco::Voxel;

const PM_POR_MM: i64 = 1_000_000_000;
const fn mm(v: i64) -> i64 { v * PM_POR_MM }
const fn p(x: i64, y: i64, z: i64) -> Voxel { Voxel::novo(mm(x), mm(y), mm(z)) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eixo { X, Y, YNegativo, Z, Esferica }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Articulacao {
    pub nome: &'static str,
    pub eixo: Eixo,
    /// Limites em milirradianos; None significa que a referência não fixa limite.
    pub limites_mrad: Option<(i32, i32)>,
}

/// Geometria relativa à origem local da parte. Comprimentos em picômetros.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forma {
    Caixa { centro: Voxel, semi_eixos: Voxel },
    Cilindro { inicio: Voxel, fim: Voxel, raio_pm: i64 },
    Capsula { inicio: Voxel, fim: Voxel, raio_pm: i64 },
    Esfera { centro: Voxel, raio_pm: i64 },
    /// Referência de posição sem geometria nem sensor funcional.
    Marco,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parte {
    pub nome: &'static str,
    pub pai: Option<&'static str>,
    pub deslocamento: Voxel,
    pub forma: Forma,
    pub articulacoes: Vec<Articulacao>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErroGeometria { ParteNaoEncontrada, PaiNaoEncontrado, Ciclo, CapacidadeExcedida }

#[derive(Clone, Debug)]
pub struct AdamCasca {
    /// Posição do centro do tronco na grade do universo.
    origem: Voxel,
    partes: Vec<Parte>,
}

fn junta(nome: &'static str, eixo: Eixo, limites_mrad: Option<(i32, i32)>) -> Articulacao {
    Articulacao { nome, eixo, limites_mrad }
}
fn parte(nome: &'static str, pai: Option<&'static str>, deslocamento: Voxel, forma: Forma,
         articulacoes: Vec<Articulacao>) -> Parte {
    Parte { nome, pai, deslocamento, forma, articulacoes }
}

impl AdamCasca {
    /// Monta a pose de referência a partir de uma origem escolhida pelo cenário.
    /// Antebraços projetados para a frente mantêm mãos e dedos acima do piso;
    /// isto altera a pose histórica, sem implementar dinâmica ou juntas móveis.
    /// Uma origem no chão deve colocar o centro do tronco a 150 mm de altura.
    pub fn nova(origem: Voxel) -> Self {
        let mut v = vec![
            parte("tronco", None, p(0,0,0),
                Forma::Caixa { centro: p(0,0,0), semi_eixos: p(125,125,125) }, vec![]),
            parte("pescoco", Some("tronco"), p(0,0,125),
                Forma::Capsula { inicio: p(0,0,0), fim: p(0,0,35), raio_pm: mm(15) },
                vec![junta("guinada",Eixo::Z,Some((-1600,1600))),
                     junta("arfagem",Eixo::Y,Some((-800,800))),
                     junta("rolagem",Eixo::X,Some((-800,800)))]),
            parte("cabeca", Some("pescoco"), p(0,0,80),
                Forma::Caixa { centro: p(0,0,0), semi_eixos: p(40,50,45) }, vec![]),
            parte("olho_esquerdo", Some("cabeca"), p(40,28,12),
                Forma::Cilindro { inicio: p(0,0,0), fim: p(30,0,0), raio_pm: mm(12) },
                vec![junta("guinada",Eixo::Z,Some((-600,600))),junta("arfagem",Eixo::Y,Some((-600,600)))]),
            parte("olho_direito", Some("cabeca"), p(40,-28,12),
                Forma::Cilindro { inicio: p(0,0,0), fim: p(30,0,0), raio_pm: mm(12) },
                vec![junta("guinada",Eixo::Z,Some((-600,600))),junta("arfagem",Eixo::Y,Some((-600,600)))]),
            parte("orelha_esquerda", Some("cabeca"), p(0,50,0), Forma::Marco, vec![]),
            parte("orelha_direita", Some("cabeca"), p(0,-50,0), Forma::Marco, vec![]),
            parte("roda_esquerda", Some("tronco"), p(35,155,-75),
                Forma::Cilindro { inicio:p(0,-25,0), fim:p(0,25,0), raio_pm:mm(75) },
                vec![junta("giro",Eixo::Y,None)]),
            parte("roda_direita", Some("tronco"), p(35,-155,-75),
                Forma::Cilindro { inicio:p(0,-25,0), fim:p(0,25,0), raio_pm:mm(75) },
                vec![junta("giro",Eixo::Y,None)]),
            // Zs históricos arredondados a 0,01 mm no MJCF original.
            parte("rodinha_frontal", Some("tronco"), Voxel::novo(mm(155),0,-112_490_000_000),
                Forma::Esfera { centro:p(0,0,0), raio_pm:mm(20) },
                vec![junta("livre",Eixo::Esferica,None)]),
            parte("rodinha_traseira", Some("tronco"), Voxel::novo(mm(-155),0,-101_910_000_000),
                Forma::Esfera { centro:p(0,0,0), raio_pm:mm(20) },
                vec![junta("livre",Eixo::Esferica,None)]),
            parte("suporte_frontal", Some("tronco"), p(0,0,0),
                Forma::Capsula { inicio:p(125,0,-105), fim:Voxel::novo(mm(155),0,-88_490_000_000), raio_pm:mm(5) }, vec![]),
            parte("suporte_traseiro", Some("tronco"), p(0,0,0),
                Forma::Capsula { inicio:p(-125,0,-105), fim:Voxel::novo(mm(-155),0,-77_910_000_000), raio_pm:mm(5) }, vec![]),
        ];
        for (esq, braco, antebraco, mao, dedos) in [
            (true,"braco_esquerdo","antebraco_esquerdo","mao_esquerda",
             [("dedo_e1_prox","dedo_e1_dist"),("dedo_e2_prox","dedo_e2_dist"),("dedo_e3_prox","dedo_e3_dist")]),
            (false,"braco_direito","antebraco_direito","mao_direita",
             [("dedo_d1_prox","dedo_d1_dist"),("dedo_d2_prox","dedo_d2_dist"),("dedo_d3_prox","dedo_d3_dist")])
        ] {
            let lado = if esq { 1 } else { -1 };
            let abd = if esq { (-300,2600) } else { (-2600,300) };
            v.push(parte(braco,Some("tronco"),p(105,145*lado,100),
                Forma::Capsula{inicio:p(0,0,0),fim:p(0,0,-120),raio_pm:mm(12)},
                vec![junta("flexao",Eixo::Y,Some((-3100,1200))),
                     junta("abducao",Eixo::X,Some(abd)),
                     junta("rotacao",Eixo::Z,Some((-1600,1600)))]));
            v.push(parte(antebraco,Some(braco),p(0,0,-120),
                Forma::Capsula{inicio:p(0,0,0),fim:p(120,0,0),raio_pm:10_800_000_000},
                vec![junta("cotovelo",Eixo::Y,Some((-2600,0)))]));
            v.push(parte(mao,Some(antebraco),p(120,0,0),
                Forma::Caixa{centro:p(0,0,-25),semi_eixos:p(8,20,25)},
                vec![junta("flexao_punho",Eixo::Y,Some((-1400,1400))),
                     junta("desvio_punho",Eixo::X,Some((-600,600)))]));
            for (i,(prox,dist)) in dedos.into_iter().enumerate() {
                let (x,y)=match i {0=>(6,0),1=>(-6,10),_=>(-6,-10)};
                let eixo = if i == 0 { Eixo::YNegativo } else { Eixo::Y };
                v.push(parte(prox,Some(mao),p(x,y,-50),
                    Forma::Capsula{inicio:p(0,0,0),fim:p(0,0,-12),raio_pm:mm(4)},
                    vec![junta("falange_proximal",eixo,Some((0,1400)))]));
                v.push(parte(dist,Some(prox),p(0,0,-12),
                    Forma::Capsula{inicio:p(0,0,0),fim:p(0,0,-12),raio_pm:mm(4)},
                    vec![junta("falange_distal",eixo,Some((0,1400)))]));
            }
        }
        Self { origem, partes:v }
    }

    pub fn partes(&self) -> &[Parte] { &self.partes }
    pub fn parte(&self, nome: &str) -> Option<&Parte> {
        self.partes.iter().find(|p| p.nome == nome)
    }

    /// Posição da origem da parte na pose neutra (sem rotações das articulações).
    pub fn posicao_neutra(&self, nome: &str) -> Result<Voxel, ErroGeometria> {
        let mut atual = self.parte(nome).ok_or(ErroGeometria::ParteNaoEncontrada)?;
        let mut pos = self.origem;
        for _ in 0..self.partes.len() {
            pos = pos.deslocar(atual.deslocamento.x, atual.deslocamento.y, atual.deslocamento.z)
                .ok_or(ErroGeometria::CapacidadeExcedida)?;
            match atual.pai {
                None => return Ok(pos),
                Some(pai) => atual = self.parte(pai).ok_or(ErroGeometria::PaiNaoEncontrado)?,
            }
        }
        Err(ErroGeometria::Ciclo)
    }
}
