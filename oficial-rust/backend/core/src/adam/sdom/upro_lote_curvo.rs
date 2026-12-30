//! S328: lote simultâneo de tateamento sem prioridade de ID.
//! Propostas são somente hipóteses: material e ângulo confirmado
//! não mudam até admissão conjunta e fronteira no relógio.
use std::collections::{BTreeMap,BTreeSet};
use crate::Instante;
use super::{upro_peca_universo::{PecaUniverso,primeiro_conflito,ConflitoTemporal,ErroPeca},
    upro_tateamento::{Tateador,Sonda,ResultadoSonda},upro_direcao_local::Permissao};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EstadoSonda{pub tat:Tateador,pub teto:u64,pub lado_inicial:u64}
#[derive(Clone,Debug)]
pub struct PropostaLoteCurvo{pub upro:u64,pub tat:Tateador,pub sonda:Sonda,pub peca:PecaUniverso}
#[derive(Clone,Debug)]
pub struct RejeicaoConjunta{pub a:u64,pub b:u64,pub primeiro:Instante,pub sa:Sonda,pub sb:Sonda}
#[derive(Clone,Debug)]
pub enum LoteCurvo{Pronto{propostas:Vec<PropostaLoteCurvo>,rejeicoes:Vec<RejeicaoConjunta>},
    Pendente{estados:BTreeMap<u64,EstadoSonda>,rejeicoes:Vec<RejeicaoConjunta>,refinar:bool}}
/// A consulta local deve provar Ustr e matéria existente no
/// instante; NÃO excluir outra proposta por ordem de ID. Depois
/// da primeira rodada, só os participantes de conflitos reavaliam
/// simultaneamente. Indeterminação não vira colisão. O lote
/// conserva as escolhas de lado (mesmo em hipótese não confirmada).
pub fn resolver_lote_curvo<F>(mut estados:BTreeMap<u64,EstadoSonda>,t:Instante,max_caixas:u64,mut consultar:F)->Result<LoteCurvo,ErroPeca>
where F:FnMut(u64,Sonda)->Result<(Permissao,Option<PecaUniverso>),ErroPeca>{
    let mut rejeitadas=BTreeSet::<(u64,u64)>::new();
    let mut regerar=estados.keys().copied().collect::<BTreeSet<_>>();
    let mut propostas=BTreeMap::<u64,PropostaLoteCurvo>::new();let mut rejeicoes=vec![];
    loop{
        for u in std::mem::take(&mut regerar){
            let st=estados.get_mut(&u).ok_or(ErroPeca::Geometria)?;
            let mut peca=None;let mut erro=None;
            let res=st.tat.propor_ate(st.teto,||st.lado_inicial,|s|{
                if rejeitadas.contains(&(u,s.grau)){return Permissao::Impedida;}
                match consultar(u,s){
                    Ok((p,a))=>{peca=a;p},
                    Err(e)=>{erro=Some(e);Permissao::Indeterminada}
                }
            }).map_err(|_|ErroPeca::Geometria)?;
            if let Some(e)=erro{return Err(e);}
            let ResultadoSonda::Proposta(s)=res else{
                // Não publicar nada de um lote incompleto. Desfazer
                // somente propostas hipotéticas, não posição/tempo.
                for (u,p) in &propostas{estados.get_mut(u).ok_or(ErroPeca::Geometria)?.tat.rejeitar_proposta(p.sonda).map_err(|_|ErroPeca::Geometria)?;}
                return Ok(LoteCurvo::Pendente{estados,rejeicoes,refinar:matches!(res,ResultadoSonda::Refinar(_))});
            };
            let a=peca.ok_or(ErroPeca::Geometria)?;
            if a.identidade().1!=u||a.inicio()?!=t{return Err(ErroPeca::Geometria);}
            propostas.insert(u,PropostaLoteCurvo{upro:u,tat:st.tat,sonda:s,peca:a});
        }
        let mut afetados=BTreeSet::new();let n=propostas.values().collect::<Vec<_>>();let mut inc=false;
        for i in 0..n.len(){for j in i+1..n.len(){
            let(a,b)=(n[i],n[j]);
            if a.peca.fim()?!=b.peca.fim()?{return Err(ErroPeca::Tempo);}
            match primeiro_conflito(&a.peca,&b.peca,a.peca.fim()?,max_caixas)?{
                ConflitoTemporal::LivreAte(_)=>{},
                ConflitoTemporal::Refinar{..}=>inc=true,
                ConflitoTemporal::Colisao{primeiro,..}=>{
                    afetados.insert(a.upro);afetados.insert(b.upro);
                    rejeicoes.push(RejeicaoConjunta{a:a.upro,b:b.upro,primeiro,sa:a.sonda,sb:b.sonda});
                }
            }
        }}
        if inc{
            for (u,p) in &propostas{estados.get_mut(u).ok_or(ErroPeca::Geometria)?.tat.rejeitar_proposta(p.sonda).map_err(|_|ErroPeca::Geometria)?;}
            return Ok(LoteCurvo::Pendente{estados,rejeicoes,refinar:true});
        }
        if afetados.is_empty(){return Ok(LoteCurvo::Pronto{propostas:propostas.into_values().collect(),rejeicoes});}
        for u in afetados{
            let p=propostas.remove(&u).ok_or(ErroPeca::Geometria)?;
            rejeitadas.insert((u,p.sonda.grau));
            estados.get_mut(&u).ok_or(ErroPeca::Geometria)?.tat.rejeitar_proposta(p.sonda).map_err(|_|ErroPeca::Geometria)?;
            regerar.insert(u);
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;use crate::Voxel;use super::super::{upro_geometria::Espessura,upro_tateamento::EscalaAngular,upro_pose_curva::{TrajetoAnalitico,QuadroCurvo,PassoPose}};
    #[test]
    fn s328_ambos_reavaliam_lote_simultaneo(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let t=Instante::de_femtossegundos(100);
        let qa=QuadroCurvo::de_eixos([[1,0,0],[0,-1,0],[0,0,1]]).unwrap();
        let qb=QuadroCurvo::de_eixos([[-1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let mut est=BTreeMap::new();for u in [11,10]{est.insert(u,EstadoSonda{tat:Tateador::novo(esc),teto:1,lado_inicial:u});}
        let mut seq=BTreeMap::<u64,Vec<u64>>::new();
        let ret=resolver_lote_curvo(est,t,100000,|u,s|{
            seq.entry(u).or_default().push(s.grau);
            let (p,q)=if u==10{(Voxel::novo(0,0,0),qa.clone())}else{(Voxel::novo(2,800000,0),qb.clone())};
            // As duas matérias iniciais são discos separados,
            // nenhuma Ustr no controle. A prova conjunta testa
            // as regiões materiais novas, não reservas.
            let a=PecaUniverso::nova(u,u,0,t,TrajetoAnalitico::novo(p,esc,e),PassoPose{quadro:q,k0:0,k1:s.grau,pm:1})?;
            Ok((Permissao::Livre,Some(a)))
        }).unwrap();
        let LoteCurvo::Pronto{propostas,rejeicoes}=ret else{panic!("lote não resolvido {:?}",ret);};
        assert_eq!(seq[&10],vec![0,1]);assert_eq!(seq[&11],vec![0,1]);
        assert_eq!(rejeicoes.len(),1);assert_eq!((rejeicoes[0].a,rejeicoes[0].b),(10,11));
        for p in propostas{assert_eq!(p.tat.estado().grau,0);assert_eq!(p.sonda.grau,1);let mut tat=p.tat;tat.confirmar_avanco(p.sonda).unwrap();assert_eq!(tat.estado().grau,1);}
        println!("S328 ambos rejeitaram grau zero, escolheram curva grau um sem rerrolar; ángulos confirmados só após fronteira modelada");
    }
}
