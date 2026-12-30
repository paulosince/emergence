//! S208: propagação regenerativa pela malha material ESTÁTICA.
//! Redução candidata das entradas duplicadas; a primeira chegada a
//! cada soma e toda passagem em ponta de saída continuam efetivas.
//! Cada trecho mantém seu próprio quantum S117 (não distância reta).
//! Não inclui dispersão extracelular ou alteração de forma durante
//! o intervalo. Injetar outras entradas antes de avançar o horizonte;
//! não aplicar cache estático a uma rede mutável sem revalidação.
use std::{cmp::Reverse,collections::{BinaryHeap,BTreeMap}};
use crate::Instante;
use super::{ustr_plano_regional::{PlanoRegionalCandidato,ErroPlanoRegional},ustr_trilhos::PontaRef};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroOnda{Plano(ErroPlanoRegional),Capacidade,Retroativa}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum EfeitoOnda{Soma(u64),Ponta(PontaRef)}
#[derive(Default)]
pub struct OndaTrilhosCandidata{
    chegadas:BinaryHeap<Reverse<(Instante,u64)>>,
    pontas:BinaryHeap<Reverse<(Instante,PontaRef)>>,
    melhores:BTreeMap<u64,Instante>,
    efetivas:BTreeMap<u64,Instante>,
    ultimo:Option<Instante>,
}
impl OndaTrilhosCandidata{
    pub fn nova()->Self{Self::default()}
    /// Entradas múltiplas do mesmo sinal preservam a primeira chegada.
    /// Diferentes sinais precisam de ondas/identidades independentes.
    pub fn entrada(&mut self,ustr:u64,t:Instante)->Result<(),ErroOnda>{
        if self.ultimo.is_some_and(|v|t<v){return Err(ErroOnda::Retroativa);}
        if self.efetivas.contains_key(&ustr){return Ok(());}
        if self.melhores.get(&ustr).is_none_or(|&a|t<a){
            self.melhores.insert(ustr,t);self.chegadas.push(Reverse((t,ustr)));
        }Ok(())
    }
    fn limpar(&mut self){
        while let Some(&Reverse((t,id)))=self.chegadas.peek(){
            if self.efetivas.contains_key(&id)||self.melhores.get(&id)!=Some(&t){self.chegadas.pop();}else{break;}
        }
    }
    pub fn proximo(&mut self)->Option<Instante>{
        self.limpar();
        match(self.chegadas.peek(),self.pontas.peek()){
            (Some(Reverse((a,_))),Some(Reverse((b,_))))=>Some((*a).min(*b)),
            (Some(Reverse((a,_))),None)=>Some(*a),
            (None,Some(Reverse((b,_))))=>Some(*b),_=>None,
        }
    }
    /// Processa só um quantum; a agenda geral deve intercalar outros
    /// mecanismos em ordem. Não publicar a onda inteira de antemão.
    pub fn passo(&mut self,p:&PlanoRegionalCandidato)->Result<Option<(Instante,Vec<EfeitoOnda>)>,ErroOnda>{
        let Some(t)=self.proximo()else{return Ok(None);};
        let mut out=vec![];
        loop{
            self.limpar();
            let Some(&Reverse((a,id)))=self.chegadas.peek()else{break;};if a!=t{break;}
            self.chegadas.pop();self.efetivas.insert(id,t);out.push(EfeitoOnda::Soma(id));
            for pr in p.pontas(id).map_err(ErroOnda::Plano)?{
                let r=p.trilho(pr).map_err(ErroOnda::Plano)?;
                let s=t.somar(r.duracao).ok_or(ErroOnda::Capacidade)?;
                self.pontas.push(Reverse((s,pr)));
                if let Some((q,j))=r.juncao{
                    let qt=p.trilho(q).map_err(ErroOnda::Plano)?;
                    let chegou=s.somar(j).and_then(|x|x.somar(qt.duracao)).ok_or(ErroOnda::Capacidade)?;
                    self.entrada(q.ustr,chegou)?;
                }
            }
        }
        while let Some(&Reverse((a,pr)))=self.pontas.peek(){if a!=t{break;}self.pontas.pop();out.push(EfeitoOnda::Ponta(pr));}
        self.ultimo=Some(t);out.sort_unstable();Ok(Some((t,out)))
    }
    pub fn quantidade_estacoes(&self)->usize{self.efetivas.len()}
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{Duracao,tempo::agenda::Agenda};
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_transporte_candidato::{ProcessadorUstrCandidato,Evento,RegraTempo},ustr_encaminhamento::{Recepcao,Sinal,Ida}};
    #[test]
    fn s208_onda_equivalente_a_eventos_materiais_ate_horizonte(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let ids=[0,z.quantidade() as u64/2,z.quantidade() as u64-1];
        let p=PlanoRegionalCandidato::novo(z.clone(),RegraTempo::TetoGeometricoDiretoFs);
        let mut process=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs));
        let mut a=Agenda::nova();let mut o=OndaTrilhosCandidata::nova();
        let s=Sinal::Ida(Ida{upro:99,ramo:0,emissao:0});
        for (i,id) in ids.into_iter().enumerate(){
            let t=Instante::ZERO.somar(Duracao::de_femtossegundos(i as u128*200_000_000_000_000)).unwrap();
            a.agendar(t,Evento::ChegadaEstacao{ustr:id,s}).unwrap();o.entrada(id,t).unwrap();
        }
        let horizonte=Instante::de_femtossegundos(3_000_000_000_000_000);
        let(mut l,mut r,mut eventos_literais)=(Vec::new(),Vec::new(),0);
        while a.proximo().is_some_and(|t|t<=horizonte){
            let x=a.abrir_proximo().unwrap().unwrap();let b=process.preparar(x.instante,x.eventos).unwrap();
            for &(t,e) in b.futuros(){a.agendar(t,e).unwrap();}
            a.fechar().unwrap();
            for e in process.confirmar(b).unwrap(){
                eventos_literais+=1;
                match e.evento{Evento::ChegadaEstacao{ustr,..} if e.encaminhar==Some(Recepcao::Encaminhar)=>l.push((e.tempo,EfeitoOnda::Soma(ustr))),
                    Evento::SaidaPonta{p,..}=>l.push((e.tempo,EfeitoOnda::Ponta(p))),_=>{}}
            }
        }
        while o.proximo().is_some_and(|t|t<=horizonte){let (t,x)=o.passo(&p).unwrap().unwrap();r.extend(x.into_iter().map(|e|(t,e)));}
        l.sort_unstable();r.sort_unstable();assert_eq!(l,r);assert!(o.proximo().is_some());
        println!("S208 horizonte=3s entradas=3 estações={} efeitos_exatos={} eventos_literais={} sem encerrar onda (somente trilhos estáticos)",o.quantidade_estacoes(),r.len(),eventos_literais);
    }
}
