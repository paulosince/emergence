//! S-84: memória LOCAL de encaminhamento de uma Ustr, por identidade causal.
//! Não cria rotas, não seleciona parceiros, não transporta partículas.
//! A volta da Uint tem identidade própria mesmo associada à mesma ida (S-11).
use crate::tempo::Instante;
use std::collections::BTreeMap;

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct Ida { pub upro: u64, pub ramo: u64, pub emissao: u64 }

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub enum Sinal {
    Ida(Ida),
    Volta { uint: u64, emissao: u64, responde_a: Ida },
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Recepcao {
    Encaminhar,
    JaEncaminhado { primeira: Instante },
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroRecepcao { ForaDeOrdem }

/// Pertence a UMA Ustr. Sem estado global de visitados nem prazo de esquecimento
/// arbitrário: remoção exige regra explícita de término do sinal e persistência.
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct Encaminhamentos {
    vistos: BTreeMap<Sinal, Instante>,
    ultimo: Option<Instante>,
}
impl Encaminhamentos {
    /// A chamada registra o encaminhamento autorizado na chegada causal.
    /// O motor deve efetuar as consequências em uma transação única;
    /// repetir a chamada não autoriza nova emissão. Empates temporais não
    /// selecionam caminho nem alteram o instante de primeira recepção.
    pub fn receber(&mut self, sinal: Sinal, agora: Instante) -> Result<Recepcao, ErroRecepcao> {
        if self.ultimo.is_some_and(|t| agora < t) {
            return Err(ErroRecepcao::ForaDeOrdem);
        }
        self.ultimo=Some(agora);
        use std::collections::btree_map::Entry;
        match self.vistos.entry(sinal) {
            Entry::Occupied(e) => Ok(Recepcao::JaEncaminhado { primeira: *e.get() }),
            Entry::Vacant(e) => { e.insert(agora); Ok(Recepcao::Encaminhar) }
        }
    }
}

/// S168: delta local de uma transação. Não copia o mapa histórico
/// da estação nem o conjunto inteiro de estações. As decisões leem
/// tanto o estado confirmado como as novas recepções do mesmo lote.
#[derive(Default,Debug,Clone)]
pub(crate) struct DeltaEncaminhamentos{
    novos:BTreeMap<Sinal,Instante>,
    ultimo:Option<Instante>,
}
impl DeltaEncaminhamentos{
    pub(crate) fn receber(&mut self,base:&Encaminhamentos,s:Sinal,agora:Instante)->Result<Recepcao,ErroRecepcao>{
        if self.ultimo.or(base.ultimo).is_some_and(|t|agora<t){return Err(ErroRecepcao::ForaDeOrdem);}
        self.ultimo=Some(agora);
        if let Some(&primeira)=self.novos.get(&s).or_else(||base.vistos.get(&s)){
            Ok(Recepcao::JaEncaminhado{primeira})
        }else{self.novos.insert(s,agora);Ok(Recepcao::Encaminhar)}
    }
    /// Aplicar somente após o coordenador confirmar a geração. O
    /// estado base não pode ter mudado desde a preparação.
    pub(crate) fn confirmar(self,base:&mut Encaminhamentos){
        base.vistos.extend(self.novos);if self.ultimo.is_some(){base.ultimo=self.ultimo;}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    fn t(n:u128)->Instante { Instante::de_femtossegundos(n) }
    fn ida(n:u64)->Ida { Ida{upro:7,ramo:1,emissao:n} }
    #[test]
    fn s168_delta_equivalente_ao_estado_integral(){
        let mut base=Encaminhamentos::default();let mut referencia=base.clone();
        for lote in 0..100u128{
            let mut d=DeltaEncaminhamentos::default();
            for j in 0..200u64{
                let id=ida((j*17+(lote as u64)*31)%453);
                let s=if j%3==0{Sinal::Volta{uint:j%4,emissao:j%9,responde_a:id}}else{Sinal::Ida(id)};
                let agora=t(lote*10+1);
                assert_eq!(d.receber(&base,s,agora),referencia.receber(s,agora));
            }
            assert_eq!(d.receber(&base,Sinal::Ida(ida(999)),t(lote*10)),Err(ErroRecepcao::ForaDeOrdem));
            d.confirmar(&mut base);assert_eq!(base,referencia);
        }
        println!("S168 20000 recepções e retornos, delta contém mesmas identidades e primeiros instantes");
    }
    #[test]
    fn volta_nao_e_recircular() {
        let mut u=Encaminhamentos::default();
        let a=ida(1);
        let i=Sinal::Ida(a);
        let v=Sinal::Volta{uint:7,emissao:1,responde_a:a};
        assert_eq!(u.receber(i,t(1)),Ok(Recepcao::Encaminhar));
        assert_eq!(u.receber(i,t(2)),Ok(Recepcao::JaEncaminhado{primeira:t(1)}));
        assert_eq!(u.receber(v,t(3)),Ok(Recepcao::Encaminhar));
        assert_eq!(u.receber(v,t(4)),Ok(Recepcao::JaEncaminhado{primeira:t(3)}));
        assert_eq!(u.receber(Sinal::Ida(ida(2)),t(4)),Ok(Recepcao::Encaminhar));
        assert_eq!(u.receber(Sinal::Volta{uint:8,emissao:1,responde_a:a},t(4)),Ok(Recepcao::Encaminhar));
        assert_eq!(u.receber(i,t(2)),Err(ErroRecepcao::ForaDeOrdem));
    }
    #[test]
    fn rede_ciclica_nao_recircular_sinal() {
        // Grafo instrumental: anel com caminho adicional. O tempo unitário
        // é somente para exercitar S-84, NÃO é velocidade de Ustr.
        let adj = [vec![1,3,2],vec![0,2],vec![0,1,3],vec![0,2]];
        let mut us:Vec<_>=(0..4).map(|_|Encaminhamentos::default()).collect();
        let a=ida(1);
        let i=Sinal::Ida(a);
        let v=Sinal::Volta{uint:15,emissao:1,responde_a:a};
        for (s,start,base) in [(i,0usize,0u128),(v,2,100),(Sinal::Ida(ida(2)),0,200)] {
            let mut fila=VecDeque::from([(start,base)]);
            let mut enviados=[0;4];let mut chegadas=0;
            while let Some((n,agora))=fila.pop_front(){
                chegadas+=1;assert!(chegadas<=11);
                if us[n].receber(s,t(agora))==Ok(Recepcao::Encaminhar) {
                    enviados[n]+=1;
                    for &viz in &adj[n]{fila.push_back((viz,agora+1));}
                }
            }
            assert_eq!(enviados,[1;4]);assert_eq!(chegadas,11);
        }
    }
}
