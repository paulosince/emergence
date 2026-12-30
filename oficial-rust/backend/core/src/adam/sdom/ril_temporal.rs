//! S146: régua temporotopológica local utilizável pela PCRT RIL.
//! Não agrupa todos os eventos do observador, não escolhe referência
//! futura mais próxima, não atribui voxel, nem determina disparo.
//! Requer eventos de um grupo local cuja proveniência física venha do
//! transporte Upro. A regra de formação do grupo ainda deve ser ligada
//! ao mecanismo causal; o tipo abaixo é um contrato, não tal certificado.
use std::collections::BTreeSet;
use crate::{Instante,Duracao};
use crate::adam::transducao::transdutor_candidato::OrigemTransdutiva;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroRil{GrupoVazio,EmissaoDuplicada,Causalidade,AnteriorIncompativel,DuracaoInvalida,Capacidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IncidenciaLocalRil{
    pub origem:OrigemTransdutiva,pub emissao:u64,
    pub fonte:Instante,pub chegada:Instante,pub duracao:Duracao,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RegistroRil{
    pub atual:IncidenciaLocalRil,
    /// Incidência imediatamente anterior na fonte, da MESMA origem,
    /// cuja chegada já está no contexto local quando o grupo é medido.
    /// Ausência é desconhecido; não consultar log global.
    pub anterior:Option<IncidenciaLocalRil>,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum IntervaloChegada{
    /// Ordem da fonte preservada na chegada.
    Direto(Duracao),
    Simultaneo,
    /// A emissão anterior na fonte chegou depois da atual, mas ambas
    /// são conhecidas no instante do grupo. Não reordenar nem esconder.
    Invertido(Duracao),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MedidaRil{
    pub origem:OrigemTransdutiva,pub emissao:u64,
    pub fonte:Instante,pub chegada:Instante,
    pub atraso:Duracao,pub i_fonte:Option<Duracao>,pub i_chegada:Option<IntervaloChegada>,
    /// Defasagem relativa ao primeiro instante do GRUPO. Preserva
    /// todas diferenças entre membros sem escolher pares ou direção
    /// causal pela identidade da linha.
    pub l_fonte:Duracao,pub l_chegada:Duracao,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct GrupoLocalMedido{
    pub medidas:Vec<MedidaRil>,
    pub instante_fonte_min:Instante,pub instante_chegada_min:Instante,
    /// Interseção das contribuições efetivas: [início, fim).
    /// Só possibilidade de coatividade. Não é decisão de disparo,
    /// nascimento nem critério suficiente de equivalência representacional.
    pub intersecao:Option<(Instante,Instante)>,
}
fn delta(a:Instante,b:Instante)->Result<Duracao,ErroRil>{
    a.femtossegundos().checked_sub(b.femtossegundos()).map(Duracao::de_femtossegundos).ok_or(ErroRil::Causalidade)
}
pub fn medir_grupo(grupo:&[RegistroRil])->Result<GrupoLocalMedido,ErroRil>{
    let a=grupo.iter().map(|x|x.atual.fonte).min().ok_or(ErroRil::GrupoVazio)?;
    let b=grupo.iter().map(|x|x.atual.chegada).min().ok_or(ErroRil::GrupoVazio)?;
    let inicio=grupo.iter().map(|x|x.atual.chegada).max().ok_or(ErroRil::GrupoVazio)?;
    let mut fim=None;let mut vistos=BTreeSet::new();let mut medidas=Vec::with_capacity(grupo.len());
    for x in grupo{
        let e=x.atual;
        if !vistos.insert((e.origem,e.emissao)){return Err(ErroRil::EmissaoDuplicada);}
        let atraso=delta(e.chegada,e.fonte)?;
        if e.duracao.femtossegundos()==0{return Err(ErroRil::DuracaoInvalida);}
        let limite=e.chegada.somar(e.duracao).ok_or(ErroRil::Capacidade)?;
        fim=Some(fim.map_or(limite,|f:Instante|f.min(limite)));
        let(i_fonte,i_chegada)=if let Some(p)=x.anterior{
            if p.origem!=e.origem||p.emissao==e.emissao||p.fonte>=e.fonte||p.chegada>inicio||p.chegada<p.fonte{return Err(ErroRil::AnteriorIncompativel);}
            (Some(delta(e.fonte,p.fonte)?),Some(if e.chegada>p.chegada{IntervaloChegada::Direto(delta(e.chegada,p.chegada)?)}else if e.chegada==p.chegada{IntervaloChegada::Simultaneo}else{IntervaloChegada::Invertido(delta(p.chegada,e.chegada)?) }))
        }else{(None,None)};
        medidas.push(MedidaRil{origem:e.origem,emissao:e.emissao,fonte:e.fonte,chegada:e.chegada,atraso,i_fonte,i_chegada,l_fonte:delta(e.fonte,a)?,l_chegada:delta(e.chegada,b)?});
    }
    // A ordem dos registros de simultaneidade é apenas canônica, não
    // uma ordenação causal entre emissões no mesmo instante.
    medidas.sort_by_key(|m|(m.chegada,m.origem,m.emissao));
    let fim=fim.ok_or(ErroRil::GrupoVazio)?;
    Ok(GrupoLocalMedido{medidas,instante_fonte_min:a,instante_chegada_min:b,intersecao:if inicio<fim{Some((inicio,fim))}else{None}})
}
#[cfg(test)]
mod testes{
    use super::*;
    use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
    fn t(x:u128)->Instante{Instante::de_femtossegundos(x)}
    fn e(p:u32,id:u64,fonte:u128,chegada:u128)->IncidenciaLocalRil{
        IncidenciaLocalRil{origem:OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:10,ponto:p},emissao:id,fonte:t(fonte),chegada:t(chegada),duracao:Duracao::de_femtossegundos(5)}
    }
    #[test]
    fn s146_grupo_tres_origens_com_tempos_distintos(){
        let a=RegistroRil{atual:e(0,12,10,17),anterior:Some(e(0,11,5,12))};
        let b=RegistroRil{atual:e(1,21,13,17),anterior:Some(e(1,20,10,14))};
        let c=RegistroRil{atual:e(2,30,16,18),anterior:None};
        let m=medir_grupo(&[a,b,c]).unwrap();
        assert_eq!(m,medir_grupo(&[c,a,b]).unwrap());
        assert_eq!(m.intersecao,Some((t(18),t(22))));
        assert_eq!(m.medidas[0].i_chegada,m.medidas[0].i_fonte.map(IntervaloChegada::Direto));
        assert_eq!(m.medidas[1].l_fonte.femtossegundos(),3);
        assert_eq!(m.medidas[1].l_chegada.femtossegundos(),0);
        assert_eq!(m.medidas[2].l_fonte.femtossegundos(),6);
        assert_eq!(m.medidas[2].i_fonte,None);
        assert_eq!(medir_grupo(&[a,b,a]),Err(ErroRil::EmissaoDuplicada));
        let d=RegistroRil{atual:e(3,40,20,22),anterior:None};
        assert!(medir_grupo(&[a,b,d]).unwrap().intersecao.is_none());
        let a_invertido=RegistroRil{atual:a.atual,anterior:Some(e(0,11,5,18))};
        let inv=medir_grupo(&[a_invertido,b,c]).unwrap();
        assert_eq!(inv.medidas[0].i_chegada,Some(IntervaloChegada::Invertido(Duracao::de_femtossegundos(1))));
        let a_futuro=RegistroRil{atual:a.atual,anterior:Some(e(0,11,5,19))};
        assert_eq!(medir_grupo(&[a_futuro,b,c]),Err(ErroRil::AnteriorIncompativel));
        println!("S146 grupo ABC preserva L da fonte e da chegada; I invariante somente no atraso igual; nenhuma seleção de Uint");
    }
}
