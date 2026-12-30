//! S115: certificado candidato de continuidade material do trilho.
//! Prova uma cadeia face-a-face de voxels da própria forma; não define
//! distância por contagem de passos (S114 escolheu a régua geométrica).
//! Não afirma exclusividade global do Sdom, ocupação efetiva de outras
//! unidades, centro obrigatório da estação ou transmissão consumada.
use crate::{Voxel,medidas::DistanciaEntreVoxels};
use super::{parametros::{USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_PONTA_DIAM_PM,USTR_CREATION_RADIUS_PM},
    ustr_morfologia::{FormaUstr,ErroForma,Extremidade},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::OcupacaoCandidata};

const R:i128=(USTR_DIAMETRO_PM/2) as i128;
const RT:i128=(USTR_PROTUBERANCIA_PONTA_DIAM_PM/2) as i128;
const AL:i128=USTR_CREATION_RADIUS_PM as i128;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CertificadoTrilho{
    pub centro_soma:Voxel,pub terminal:Voxel,pub prolongamento:u8,
    /// Distância geométrica ao quadrado do segmento candidato.
    pub distancia:DistanciaEntreVoxels,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCertificado{Id,Forma(ErroForma),TerminalNaoContido,Limite,ContinuidadeNaoCertificada}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
/// Cadeia-testemunho sem enumerar milhões de células:
/// 1) passos dos componentes de sinal oposto ao eixo, se existirem, primeiro,
///    ainda dentro do soma;
/// 2) entre o ponto resultante e o terminal, entrelaçar passos unitários
///    ortogonais segundo o parâmetro de segmento (k/|delta_i|), desempatando
///    eventos mantendo um passo por vez. Cada centro discreto fica a
///    <= sqrt(3) < 2 pm da reta; projeção axial depois de 1) é monótona.
/// A cadeia serve para provar cobertura material, NÃO é a métrica de tempo.
/// A distância perpendicular máxima do segmento é limitada pelo máximo
/// da distância dos extremos ao eixo, mais 2 pm. Se <= RT, depois da base
/// há frusto; antes da base há soma (RT<=RB e base dentro da esfera).
/// A projeção nunca ultrapassa a do terminal. Se terminal está sobre a
/// fronteira, usa a propriedade exclusiva aprovada em S108.
/// Condição suficiente; falha não significa trilho fisicamente impossível.
pub fn certificar(forma:&FormaUstr,id:u8,terminal:Voxel)->Result<CertificadoTrilho,ErroCertificado>{
    let p=forma.prolongamentos().iter().find(|p|p.id==id).ok_or(ErroCertificado::Id)?;
    let c=forma.centro();let d=delta(c,terminal);
    let n=match p.extremidade{
        Extremidade::Livre{ponta}=>{
            if terminal!=ponta{return Err(ErroCertificado::TerminalNaoContido);}
            delta(c,ponta).map(|v|2*v)
        },
        Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho),
    };
    if d.iter().any(|v|v.abs()>AL)||n.iter().any(|v|v.abs()>2*AL){return Err(ErroCertificado::Limite);}
    let (_s,ps)=forma.material(terminal,USTR_FRONTEIRA_INICIAL).map_err(ErroCertificado::Forma)?;
    if !ps.iter().any(|(p,r)|*p==id&&*r==OcupacaoCandidata::Dentro){return Err(ErroCertificado::TerminalNaoContido);}
    let nn=dot(n,n);let dd=dot(d,d);let h=dot(n,d);
    if h<=0||2*h>nn{return Err(ErroCertificado::TerminalNaoContido);}
    let opp=d.iter().zip(n).filter(|(x,y)|**x* *y<0).map(|(x,_)|x.abs()).sum::<i128>();
    // Toda primeira etapa permanece no soma. A etapa intercalada é
    // conservadoramente limitada ao raio terminal com margem de 2 pm.
    let m=RT-2;
    if opp>m||opp>R||nn*dd-h*h>m*m*nn{return Err(ErroCertificado::ContinuidadeNaoCertificada);}
    let distancia=DistanciaEntreVoxels::medir(c,terminal).ok_or(ErroCertificado::Limite)?;
    Ok(CertificadoTrilho{centro_soma:c,terminal,prolongamento:id,distancia})
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_semeadura::semear,ustr_prolongamentos::certificar_interior,
        ustr_morfologia::Prolongamento,ustr_mapa_formas::MapaFormasCandidato,ustr_material_rede::ResultadoContato};
    #[test]
    fn certificados_de_trilhos_com_testemunhos_reais_da_bancada(){
        let mut total=0;
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
            let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
            let formas=us.iter().map(|&(id,c)|{
                let ps=certificar_interior(c,&refs).unwrap().into_iter().enumerate().map(|(i,p)|Prolongamento{id:i as u8,extremidade:Extremidade::ContatoCandidato{vizinho:p.vizinho}}).collect();
                (id,FormaUstr::nova(c,ps).unwrap())
            }).collect();
            let mapa=MapaFormasCandidato::novo(formas,25_000_000,1000).unwrap();
            for (i,&(a,_)) in us.iter().enumerate(){for &(b,_) in &us[i+1..]{
                if let ResultadoContato::Candidato(w)=mapa.contato_candidato(a,b).unwrap(){
                    for (id,p,t) in [(w.menor,w.prolong_menor,w.voxel_menor),(w.maior,w.prolong_maior,w.voxel_maior)]{
                        let f=mapa.forma(id).unwrap();
                        let r=certificar(f,p,t).unwrap();
                        assert_eq!(r.terminal,t);assert_eq!(r.prolongamento,p);
                        assert_eq!(mapa.consultar(t).unwrap().unico().unwrap().unidade,id);
                        total+=1;
                    }
                }
            }}
        }
        assert_eq!(total,2330);
        println!("S115 trilhos_continuidade_certificada={}",total);
    }
}
