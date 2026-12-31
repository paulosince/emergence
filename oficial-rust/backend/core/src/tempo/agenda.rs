//! Agenda serial comum: prazos no tempo do universo, não tempo de parede.
//! Não fornece semântica causal de um mecanismo. Um lote é completo para os
//! eventos já agendados: o coordenador precisa resolver qualquer efeito local
//! no mesmo instante pelas regras próprias antes de fechar o lote.
use std::collections::BTreeMap;
use crate::{Duracao,Instante,Universo,ErroRelogio};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAgenda { Passado, InstanteFechado, LoteAberto, SemLote, PrazoPendente(Instante), Relogio(ErroRelogio) }

#[derive(Debug)]
pub struct Lote<E>{pub instante:Instante,pub eventos:Vec<E>}

pub struct Agenda<E>{
    universo:Universo,
    fila:BTreeMap<Instante,Vec<E>>,
    aberto:Option<Instante>,
    ultimo_fechado:Option<Instante>,
}
impl<E> Agenda<E>{
    pub fn nova()->Self{Self{universo:Universo::novo(),fila:BTreeMap::new(),aberto:None,ultimo_fechado:None}}
    pub fn instante(&self)->Instante{self.universo.instante()}
    pub fn proximo(&self)->Option<Instante>{self.fila.first_key_value().map(|(&t,_)|t)}
    /// Inspeção sem abrir lote nem avançar relógio, para provar
    /// independência de eventos num horizonte já guardado.
    pub fn eventos_ate(&self,t:Instante)->impl Iterator<Item=(Instante,&E)>{
        self.fila.range(..=t).flat_map(|(&d,es)|es.iter().map(move |e|(d,e)))
    }
    pub fn agendar(&mut self,t:Instante,e:E)->Result<(),ErroAgenda>{
        if t<self.instante(){return Err(ErroAgenda::Passado);}
        if self.ultimo_fechado.is_some_and(|f|t<=f){return Err(ErroAgenda::InstanteFechado);}
        self.fila.entry(t).or_default().push(e);
        Ok(())
    }
    /// Admissão atômica quanto à validade temporal. O lote é validado
    /// inteiro antes de inserir qualquer evento; não desloca relógio,
    /// não aceita passado ou instante já fechado.
    pub fn agendar_lote(&mut self,eventos:Vec<(Instante,E)>)->Result<(),ErroAgenda>{
        for (t,_) in &eventos{
            if *t<self.instante(){return Err(ErroAgenda::Passado);}
            if self.ultimo_fechado.is_some_and(|f|*t<=f){return Err(ErroAgenda::InstanteFechado);}
        }
        for (t,e) in eventos{self.fila.entry(t).or_default().push(e);}
        Ok(())
    }
    pub fn agendar_apos(&mut self,d:Duracao,e:E)->Result<(),ErroAgenda>{
        let t=self.instante().somar(d).ok_or(ErroAgenda::Relogio(ErroRelogio::CapacidadeExcedida))?;
        self.agendar(t,e)
    }
    /// Abre o próximo instante e devolve os eventos simultâneos conhecidos.
    /// O chamador NÃO deve tratar a ordem do vetor como ordem causal.
    pub fn abrir_proximo(&mut self)->Result<Option<Lote<E>>,ErroAgenda>{
        if self.aberto.is_some(){return Err(ErroAgenda::LoteAberto);}
        let Some(t)=self.proximo() else{return Ok(None);};
        self.universo.avancar_ate(t).map_err(ErroAgenda::Relogio)?;
        self.aberto=Some(t);
        Ok(Some(Lote{instante:t,eventos:self.fila.remove(&t).expect("prazo extraído da fila")}))
    }
    /// Recupera eventos adicionais do mesmo instante (ex.: efeito local).
    /// Antes de fechar, o coordenador deve completar a semântica de simultaneidade.
    pub fn retirar_subsequentes(&mut self)->Result<Vec<E>,ErroAgenda>{
        let t=self.aberto.ok_or(ErroAgenda::SemLote)?;
        Ok(self.fila.remove(&t).unwrap_or_default())
    }
    pub fn fechar(&mut self)->Result<(),ErroAgenda>{
        let t=self.aberto.ok_or(ErroAgenda::SemLote)?;
        if self.fila.contains_key(&t){return Err(ErroAgenda::PrazoPendente(t));}
        self.aberto=None;self.ultimo_fechado=Some(t);Ok(())
    }
    /// Avançar sem evento não pode saltar um prazo, nem um lote aberto.
    pub fn avancar_sem_eventos(&mut self,t:Instante)->Result<(),ErroAgenda>{
        if self.aberto.is_some(){return Err(ErroAgenda::LoteAberto);}
        if let Some(p)=self.proximo(){if p<=t{return Err(ErroAgenda::PrazoPendente(p));}}
        self.universo.avancar_ate(t).map_err(ErroAgenda::Relogio)
    }
}


/// Checkpoint explicitamente versionado e independente de
/// arquitetura. A agenda só pode ser congelada entre lotes;
/// um evento retirado de um lote aberto está nas mãos do
/// coordenador, portanto a agenda sozinha seria incompleta.
/// Este codec NÃO afirma restaurar os demais componentes do
/// motor. O chamador define um codec canônico para E.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCheckpointAgenda{LoteAberto,Formato,Limite,Ordem,Evento,Relogio(ErroRelogio)}
const MAGIC_AGENDA:&[u8;8]=b"V21AGD01";
impl<E> Agenda<E>{
    pub fn checkpoint<F>(&self,limite_bytes:usize,limite_eventos:u64,mut codificar:F)->Result<Vec<u8>,ErroCheckpointAgenda>
    where F:FnMut(&E)->Result<Vec<u8>,ErroCheckpointAgenda>{
        use ErroCheckpointAgenda::*;
        if self.aberto.is_some(){return Err(LoteAberto);}
        let mut b=Vec::new();
        let anexar=|b:&mut Vec<u8>,p:&[u8]|->Result<(),ErroCheckpointAgenda>{
            if b.len().checked_add(p.len()).is_none_or(|v|v>limite_bytes){return Err(Limite);}
            b.extend_from_slice(p);Ok(())
        };
        anexar(&mut b,MAGIC_AGENDA)?;
        anexar(&mut b,&self.instante().femtossegundos().to_le_bytes())?;
        match self.ultimo_fechado{None=>anexar(&mut b,&[0])?,Some(t)=>{anexar(&mut b,&[1])?;anexar(&mut b,&t.femtossegundos().to_le_bytes())?;}}
        anexar(&mut b,&u64::try_from(self.fila.len()).map_err(|_|Limite)?.to_le_bytes())?;
        let mut total=0u64;
        for (&t,es) in &self.fila{
            if t<self.instante()||self.ultimo_fechado.is_some_and(|x|t<=x)||es.is_empty(){return Err(Ordem);}
            let n=u64::try_from(es.len()).map_err(|_|Limite)?;
            total=total.checked_add(n).ok_or(Limite)?;if total>limite_eventos{return Err(Limite);}
            anexar(&mut b,&t.femtossegundos().to_le_bytes())?;
            anexar(&mut b,&n.to_le_bytes())?;
            for e in es{
                let p=codificar(e)?;
                anexar(&mut b,&u64::try_from(p.len()).map_err(|_|Limite)?.to_le_bytes())?;
                anexar(&mut b,&p)?;
            }
        }
        Ok(b)
    }
    pub fn restaurar<F>(dados:&[u8],limite_bytes:usize,limite_eventos:u64,mut decodificar:F)->Result<Self,ErroCheckpointAgenda>
    where F:FnMut(&[u8])->Result<E,ErroCheckpointAgenda>{
        use ErroCheckpointAgenda::*;
        if dados.len()>limite_bytes{return Err(Limite);}
        let mut off=0usize;
        let ler=|off:&mut usize,n:usize|->Result<&[u8],ErroCheckpointAgenda>{
            let fim=off.checked_add(n).ok_or(Limite)?;
            let r=dados.get(*off..fim).ok_or(Formato)?;*off=fim;Ok(r)
        };
        let u64le=|off:&mut usize|->Result<u64,ErroCheckpointAgenda>{Ok(u64::from_le_bytes(ler(off,8)?.try_into().map_err(|_|Formato)?))};
        let tempo=|off:&mut usize|->Result<Instante,ErroCheckpointAgenda>{Ok(Instante::de_femtossegundos(u128::from_le_bytes(ler(off,16)?.try_into().map_err(|_|Formato)?)))};
        if ler(&mut off,8)?!=MAGIC_AGENDA{return Err(Formato);}
        let agora=tempo(&mut off)?;
        let ultimo_fechado=match ler(&mut off,1)?[0]{0=>None,1=>Some(tempo(&mut off)?),_=>return Err(Formato)};
        if ultimo_fechado.is_some_and(|t|t>agora){return Err(Ordem);}
        let n=u64le(&mut off)?;if n>limite_eventos{return Err(Limite);}
        let mut fila=BTreeMap::new();let mut anterior=None;let mut total=0u64;
        for _ in 0..n{
            let t=tempo(&mut off)?;
            if t<agora||ultimo_fechado.is_some_and(|x|t<=x)||anterior.is_some_and(|x|t<=x){return Err(Ordem);}
            anterior=Some(t);
            let k=u64le(&mut off)?;
            if k==0{return Err(Formato);}
            total=total.checked_add(k).ok_or(Limite)?;if total>limite_eventos{return Err(Limite);}
            let mut es=Vec::new();
            for _ in 0..k{
                let m=usize::try_from(u64le(&mut off)?).map_err(|_|Limite)?;
                es.push(decodificar(ler(&mut off,m)?)?);
            }
            fila.insert(t,es);
        }
        if off!=dados.len(){return Err(Formato);}
        let mut universo=Universo::novo();universo.avancar_ate(agora).map_err(Relogio)?;
        Ok(Self{universo,fila,aberto:None,ultimo_fechado})
    }
}

#[cfg(test)]
mod checkpoint_testes{
    use super::*;
    const BYTES:usize=1<<20;
    const EVENTOS:u64=10000;
    fn codificar(e:&u64)->Result<Vec<u8>,ErroCheckpointAgenda>{Ok(e.to_le_bytes().to_vec())}
    fn decodificar(e:&[u8])->Result<u64,ErroCheckpointAgenda>{Ok(u64::from_le_bytes(e.try_into().map_err(|_|ErroCheckpointAgenda::Evento)?))}
    fn t(x:u128)->Instante{Instante::de_femtossegundos(x)}
    fn preparar()->Agenda<u64>{
        let mut a=Agenda::nova();a.agendar_lote(vec![(t(0),1),(t(0),2),(t(20),7),(t(20),5),(t(20),7),(t(42),9),(t(1u128<<80),42)]).unwrap();
        let l=a.abrir_proximo().unwrap().unwrap();assert_eq!(l.eventos,vec![1,2]);
        assert_eq!(a.checkpoint(BYTES,EVENTOS,codificar),Err(ErroCheckpointAgenda::LoteAberto));
        a.agendar(t(0),3).unwrap();assert_eq!(a.retirar_subsequentes().unwrap(),vec![3]);a.fechar().unwrap();
        a.avancar_sem_eventos(t(13)).unwrap();a
    }
    fn executar(mut a:Agenda<u64>)->Vec<u8>{
        let mut out=vec![];
        while let Some(l)=a.abrir_proximo().unwrap(){
            out.extend_from_slice(&l.instante.femtossegundos().to_le_bytes());
            out.extend_from_slice(&(l.eventos.len() as u64).to_le_bytes());
            for e in l.eventos{
                out.extend_from_slice(&e.to_le_bytes());
                if e%5==0{a.agendar(l.instante,e+100).unwrap();}
                if e<10{a.agendar_apos(Duracao::de_femtossegundos(3),e+1).unwrap();}
            }
            let xs=a.retirar_subsequentes().unwrap();
            out.extend_from_slice(&(xs.len() as u64).to_le_bytes());for x in xs{out.extend_from_slice(&x.to_le_bytes());}
            a.fechar().unwrap();
        }
        assert_eq!(a.agendar(a.instante(),999),Err(ErroAgenda::InstanteFechado));
        out.extend_from_slice(&a.checkpoint(BYTES,EVENTOS,codificar).unwrap());out
    }
    #[test]
    fn s456_checkpoint_agenda(){
        use std::path::PathBuf;
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();
        let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(PathBuf::from);
        if modo=="retomar"{
            let pasta=pasta.unwrap();
            let dados=std::fs::read(pasta.join("agenda.bin")).unwrap();
            let esperado=std::fs::read(pasta.join("continuo.bin")).unwrap();
            let a=Agenda::restaurar(&dados,BYTES,EVENTOS,decodificar).unwrap();
            assert_eq!(a.instante(),t(13));assert_eq!(a.proximo(),Some(t(20)));
            assert_eq!(executar(a),esperado);
            println!("S456 retomada em processo separado: traço restante e estado final idênticos byte a byte");return;
        }
        let a=preparar();let dados=a.checkpoint(BYTES,EVENTOS,codificar).unwrap();
        assert_eq!(Agenda::restaurar(&dados,BYTES,EVENTOS,decodificar).unwrap().checkpoint(BYTES,EVENTOS,codificar).unwrap(),dados);
        for n in 0..dados.len(){assert!(Agenda::restaurar(&dados[..n],BYTES,EVENTOS,decodificar).is_err());}
        let mut ruim=dados.clone();ruim.push(0);assert!(Agenda::restaurar(&ruim,BYTES,EVENTOS,decodificar).is_err());
        assert!(Agenda::restaurar(&dados,BYTES,1,decodificar).is_err());
        assert!(a.checkpoint(8,EVENTOS,codificar).is_err());
        let continuo=executar(a);
        assert_eq!(executar(Agenda::restaurar(&dados,BYTES,EVENTOS,decodificar).unwrap()),continuo);
        if modo=="produzir"{
            let pasta=pasta.unwrap();std::fs::create_dir_all(&pasta).unwrap();
            std::fs::write(pasta.join("agenda.bin"),dados).unwrap();std::fs::write(pasta.join("continuo.bin"),continuo).unwrap();
        }
        println!("S456 checkpoint versão 1: lote aberto recusado, truncamentos/budget recusados, ordem e relógio inteiros preservados, referência contínua");
    }
}
