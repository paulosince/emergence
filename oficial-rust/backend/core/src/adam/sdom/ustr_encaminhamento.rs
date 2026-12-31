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

/// S463 — representação binária explícita de sinal e memória
/// de revezamento. Não reconstruir vistos a partir de contagens.
pub(crate) struct LeitorSinal<'a>{d:&'a[u8],p:usize}
impl<'a> LeitorSinal<'a>{
    pub(crate) fn novo(d:&'a[u8])->Self{Self{d,p:0}}
    pub(crate) fn ler(&mut self,n:usize)->Option<&'a[u8]>{let e=self.p.checked_add(n)?;let b=self.d.get(self.p..e)?;self.p=e;Some(b)}
    pub(crate) fn u8(&mut self)->Option<u8>{Some(self.ler(1)?[0])}
    pub(crate) fn u64(&mut self)->Option<u64>{Some(u64::from_le_bytes(self.ler(8)?.try_into().ok()?))}
    pub(crate) fn i64(&mut self)->Option<i64>{Some(i64::from_le_bytes(self.ler(8)?.try_into().ok()?))}
    pub(crate) fn instante(&mut self)->Option<Instante>{Some(Instante::de_femtossegundos(u128::from_le_bytes(self.ler(16)?.try_into().ok()?)))}
    pub(crate) fn fim(&self)->bool{self.p==self.d.len()}
    fn ida(&mut self)->Option<Ida>{Some(Ida{upro:self.u64()?,ramo:self.u64()?,emissao:self.u64()?})}
    pub(crate) fn sinal(&mut self)->Option<Sinal>{
        match self.u8()?{0=>Some(Sinal::Ida(self.ida()?)),1=>Some(Sinal::Volta{uint:self.u64()?,emissao:self.u64()?,responde_a:self.ida()?}),_=>None}
    }
}
pub(crate) fn codificar_sinal(b:&mut Vec<u8>,s:Sinal){
    let ida=match s{Sinal::Ida(i)=>{b.push(0);i},Sinal::Volta{uint,emissao,responde_a}=>{b.push(1);b.extend(uint.to_le_bytes());b.extend(emissao.to_le_bytes());responde_a}};
    for x in [ida.upro,ida.ramo,ida.emissao]{b.extend(x.to_le_bytes());}
}
impl Encaminhamentos{
    pub(crate) fn checkpoint(&self)->Vec<u8>{
        let mut b=vec![];match self.ultimo{None=>b.push(0),Some(t)=>{b.push(1);b.extend(t.femtossegundos().to_le_bytes());}}
        b.extend((self.vistos.len() as u64).to_le_bytes());
        for(&s,&t)in &self.vistos{codificar_sinal(&mut b,s);b.extend(t.femtossegundos().to_le_bytes());}
        b
    }
    pub(crate) fn retomar(d:&[u8],max:u64)->Option<Self>{
        let mut l=LeitorSinal::novo(d);let ultimo=match l.u8()?{0=>None,1=>Some(l.instante()?),_=>return None};
        let n=l.u64()?;if n>max||(n==0)!=ultimo.is_none(){return None;}
        let mut vistos=BTreeMap::new();let mut ant=None;
        for _ in 0..n{let s=l.sinal()?;let t=l.instante()?;if ant.is_some_and(|x|s<=x)||ultimo.is_none_or(|u|t>u){return None;}ant=Some(s);vistos.insert(s,t);}
        l.fim().then_some(Self{vistos,ultimo})
    }
}
