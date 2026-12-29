use std::collections::BTreeMap;
use emergence_core::{Instante,Duracao};
use emergence_core::tempo::agenda::{Agenda,ErroAgenda};
use emergence_core::adam::sdom::integracao::{Uint,Arrival,Config};

fn t(v:u128)->Instante{Instante::de_femtossegundos(v)}
fn d(v:u128)->Duracao{Duracao::de_femtossegundos(v)}

#[test]
fn prazos_e_lotes(){
    let mut a=Agenda::nova();
    a.agendar(t(7),10).unwrap();a.agendar(t(5),20).unwrap();a.agendar(t(5),30).unwrap();
    assert_eq!(a.avancar_sem_eventos(t(7)),Err(ErroAgenda::PrazoPendente(t(5))));
    a.avancar_sem_eventos(t(4)).unwrap();
    let l=a.abrir_proximo().unwrap().unwrap();
    assert_eq!(l.instante,t(5));assert_eq!(l.eventos,vec![20,30]);
    assert!(matches!(a.abrir_proximo(),Err(ErroAgenda::LoteAberto)));
    a.agendar_apos(d(0),40).unwrap();
    assert_eq!(a.fechar(),Err(ErroAgenda::PrazoPendente(t(5))));
    assert_eq!(a.retirar_subsequentes().unwrap(),vec![40]);
    a.fechar().unwrap();
    assert_eq!(a.agendar(t(5),50),Err(ErroAgenda::InstanteFechado));
    assert_eq!(a.agendar(t(4),50),Err(ErroAgenda::Passado));
    assert_eq!(a.abrir_proximo().unwrap().unwrap().eventos,vec![10]);
    a.fechar().unwrap();assert!(a.abrir_proximo().unwrap().is_none());
}

#[test]
fn fronteira_capacidade(){
    let mut a=Agenda::<u64>::nova();a.avancar_sem_eventos(t(u128::MAX)).unwrap();
    assert!(matches!(a.agendar_apos(d(1),0),Err(ErroAgenda::Relogio(_))));
    assert!(a.proximo().is_none());
    a.agendar_apos(d(0),1).unwrap();
    assert_eq!(a.abrir_proximo().unwrap().unwrap().eventos,vec![1]);a.fechar().unwrap();
}

#[derive(Clone,Copy)]
enum Evento{Chegada(u64,Arrival),Prazo(u64)}
const MS:u128=1_000_000_000_000;
fn incidencia(id:u64,at:u128,mag:u64)->Arrival{Arrival{id,origin:id,emission:id,branch:id,at,duration:MS,magnitude:mag}}
fn cenario(inverter:bool)->Vec<(u128,u64,bool,u64,Vec<u64>)>{
    let mut a=Agenda::nova();
    let cfg=Config{threshold:30,refractory:700_000_000_000};
    let mut uints=BTreeMap::from([(1,Uint::new(cfg,None).unwrap()),(2,Uint::new(cfg,None).unwrap())]);
    let mut entradas=vec![
        (0,Evento::Chegada(1,incidencia(1,0,20))),
        (0,Evento::Chegada(1,incidencia(2,0,20))),
        (0,Evento::Chegada(2,incidencia(3,0,30))),
        (MS/5,Evento::Chegada(1,incidencia(4,MS/5,35))),
        (MS,Evento::Chegada(2,incidencia(5,MS,31))),
    ];
    if inverter{entradas.reverse();}
    for (at,e) in entradas{a.agendar(t(at),e).unwrap();}
    let mut trace=Vec::new();
    while let Some(l)=a.abrir_proximo().unwrap(){
        let at=l.instante.femtossegundos();
        let mut lotes:BTreeMap<u64,Vec<Arrival>>=BTreeMap::new();
        for e in l.eventos{
            match e{
                Evento::Chegada(id,x)=>{lotes.entry(id).or_default().push(x);}
                Evento::Prazo(id)=>{if uints[&id].next_wake()==Some(at){lotes.entry(id).or_default();}}
            }
        }
        for (id,entradas) in lotes{
            let effect=uints.get_mut(&id).unwrap().step(at,&entradas).unwrap();
            let mut ids:Vec<_>=effect.consumed.values().flatten().map(|a|a.id).collect();ids.sort_unstable();
            trace.push((at,id,effect.fired,effect.remaining,ids));
            if let Some(prox)=effect.next_wake{a.agendar(t(prox),Evento::Prazo(id)).unwrap();}
        }
        a.fechar().unwrap();
    }
    trace
}
#[test]
fn duas_uints_mesmo_relogio(){
    let trace=cenario(false);assert_eq!(trace,cenario(true));
    let disparos:Vec<_>=trace.iter().filter(|x|x.2).map(|x|(x.0,x.1,x.4.clone())).collect();
    assert_eq!(disparos,vec![(0,1,vec![1,2]),(700_000_000_000,1,vec![4]),(MS,2,vec![5])]);
    assert!(trace.contains(&(0,2,false,30,vec![])));
    assert!(trace.contains(&(MS/5,1,false,35,vec![])));
}
