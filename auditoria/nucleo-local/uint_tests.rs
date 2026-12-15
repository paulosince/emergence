use super::*;

fn u(threshold: u64, refractory: u64, initial: Option<u64>) -> Uint {
    Uint::new(Config { threshold, refractory }, initial).unwrap()
}
fn a(id:u64,at:u64,duration:u64,magnitude:u64)->Arrival {
    Arrival{id,origin:id,emission:id,branch:id,at,duration,magnitude}
}
fn take(e:&Effect)->Vec<Id>{
    let mut ids:Vec<_>=e.consumed.values().flatten().map(|a|a.id).collect();
    ids.sort_unstable();ids
}
fn trace(label:&str,e:&Effect){
    println!("{label}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}",e.at,e.integrated,e.remaining,e.fired,e.released,e.expired.iter().map(|a|a.id).collect::<Vec<_>>(),take(e),e.next_wake);
}
fn step(u:&mut Uint,t:Tick,a:&[Arrival])->Effect{u.step(t,a).unwrap()}
fn permute<T:Copy>(v:&mut[T],i:usize,check:&mut impl FnMut(&[T])){
    if i==v.len(){check(v);return}
    for j in i..v.len(){v.swap(i,j);permute(v,i+1,check);v.swap(i,j)}
}

// T05: contraprovas históricas já observadas na V19, agora lado novo
// no componente que será usado pelo bloco B. Não reproduzir a regra errada.
#[test]
fn t05_limiar_e_regra_b(){
    // Mesma escala da bancada histórica: oitavos, limiar 12 = 1,5.
    for (m,fire) in [(10,false),(12,false),(16,true)] {
        let mut x=u(12,50,None);
        let e=step(&mut x,106,&[a(101,106,30,m)]);
        assert_eq!((e.integrated,e.fired),(m,fire));
        trace("isolada",&e);
    }
    for (m1,m2,fire) in [(1,4,false),(4,8,false),(4,16,true)] {
        let mut x=u(12,50,None);
        let p=Arrival{origin:0,emission:101,branch:2,..a(1,112,30,m1)};
        let q=Arrival{origin:0,emission:101,branch:0,..a(2,120,30,m2)};
        assert!(!step(&mut x,112,&[p]).fired);
        let e=step(&mut x,120,&[q]);
        assert_eq!((e.integrated,e.fired),(m1+m2,fire));
        if fire {assert_eq!(take(&e),vec![1,2]);}
        trace("mesma_emissao",&e);
    }
    let mut x=u(12,50,None);
    let b=Arrival{origin:0,emission:102,branch:0,..a(2,115,30,8)};
    step(&mut x,110,&[a(1,110,30,8)]);
    let e=step(&mut x,115,&[b]);assert!(e.fired);trace("controle_duas_emissoes",&e);
}

#[test]
fn t05_fim_refratario(){
    let mut x=u(12,50,Some(130));
    assert!(!step(&mut x,110,&[a(1,110,30,8)]).fired);
    assert!(!step(&mut x,115,&[a(2,115,30,8)]).fired);
    assert_eq!(x.next_wake(),Some(130));
    let e=step(&mut x,130,&[]);
    assert_eq!((e.integrated,e.fired,e.released,e.remaining),(16,true,true,0));
    assert_eq!(take(&e),vec![1,2]);trace("fim_sem_chegada",&e);
}

#[test]
fn t05_janela_e_consumo(){
    let mut x=u(12,50,None);
    let e=step(&mut x,110,&[a(1,110,20,8)]);
    assert_eq!((e.integrated,e.remaining),(8,8));trace("contribui_constante",&e);
    let e=step(&mut x,115,&[a(2,115,30,8)]);
    assert!(e.fired);assert_eq!(e.remaining,0);trace("consome",&e);
    step(&mut x,120,&[a(3,120,70,8)]);
    step(&mut x,125,&[a(4,125,70,8)]);
    let e=step(&mut x,130,&[]); // wake-up antigo, não remove contribuição nova
    assert!(e.expired.is_empty());assert_eq!((e.remaining,e.fired),(16,false));trace("sem_subtracao_dupla",&e);
    let e=step(&mut x,165,&[]);
    assert!(e.fired);assert_eq!(take(&e),vec![3,4]);trace("segunda_emissao",&e);
}

#[test]
fn b07_incidencia_isolada(){
    let mut x=u(12,50,None);
    let e=step(&mut x,10,&[a(1,10,5,7)]);
    assert_eq!((e.integrated,e.remaining,e.next_wake),(7,7,Some(15)));trace("T07_chegada",&e);
    let e=step(&mut x,15,&[]);
    assert_eq!((e.integrated,e.remaining,e.next_wake),(0,0,None));
    assert_eq!(e.expired,vec![a(1,10,5,7)]);trace("T07_expira",&e);
}

#[test]
fn b08_sobreposicao(){
    let mut x=u(30,50,None);
    let e=step(&mut x,10,&[a(1,10,5,5)]);assert_eq!(e.remaining,5);
    let e=step(&mut x,12,&[a(2,12,8,3),a(3,12,8,0)]);assert_eq!(e.remaining,8);trace("T08_sobrepoe",&e);
    let e=step(&mut x,15,&[]);assert_eq!(e.remaining,3);trace("T08_expira1",&e);
    let e=step(&mut x,20,&[]);assert_eq!(e.remaining,0);assert_eq!(e.expired.len(),2);trace("T08_expira2",&e);
}

#[test]
fn b09_simultaneidade(){
    let mut v=[a(1,10,5,7),a(2,10,7,1),a(3,10,9,4),a(4,10,3,1)];
    let mut n=0;
    permute(&mut v,0,&mut |p|{
        let mut x=u(12,10,None);let e=step(&mut x,10,p);
        assert_eq!((e.integrated,e.remaining,e.fired),(13,0,true));assert_eq!(take(&e),vec![1,2,3,4]);n+=1;
    });
    assert_eq!(n,24);println!("T09\t{n} permutações, único disparo em cada");
    let mut x=u(12,50,None);
    let e=step(&mut x,10,&[a(1,10,3,5),a(2,10,7,7)]);
    assert!(!e.fired);assert_eq!(e.remaining,12);trace("T09_controle",&e);
}

#[test]
fn b10_estrito(){
    for (m,fire) in [(11,false),(12,false),(13,true)] {
        let mut x=u(12,50,None);let e=step(&mut x,0,&[a(1,0,5,m)]);
        assert_eq!(e.fired,fire);trace("T10",&e);
    }
}

#[test]
fn b11_consumo(){
    let mut x=u(12,20,None);
    let e=step(&mut x,10,&[a(1,10,5,7),a(2,10,8,6)]);
    assert_eq!(take(&e),vec![1,2]);assert_eq!(e.remaining,0);assert_eq!(e.next_wake,Some(30));trace("T11_dispara",&e);
    step(&mut x,11,&[a(3,11,25,4)]);
    for t in [15,18]{
        let e=step(&mut x,t,&[]);assert!(e.expired.is_empty());assert_eq!(e.remaining,4);trace("T11_wakeup_obsoleto",&e);
    }
    let e=step(&mut x,30,&[]);assert!(!e.fired);assert_eq!(e.remaining,4);
    let e=step(&mut x,36,&[]);assert_eq!(e.remaining,0);assert_eq!(e.expired[0].id,3);
}

#[test]
fn b12_integra_refratario(){
    let mut x=u(12,20,Some(30));
    let e=step(&mut x,10,&[a(1,10,30,8)]);assert_eq!(e.remaining,8);assert!(!e.fired);
    let e=step(&mut x,11,&[a(2,11,30,7)]);assert_eq!(e.remaining,15);assert!(!e.fired);trace("T12",&e);
}

#[test]
fn b13_bloqueia_emissao(){
    let mut x=u(12,20,None);
    assert!(step(&mut x,10,&[a(1,10,100,13)]).fired);
    for t in 11..30 {
        let e=step(&mut x,t,&[a(t,t,100,13)]);
        assert!(!e.fired,"refratário em {t}");
        assert_eq!(e.remaining,13*(t-10));
    }
    let e=step(&mut x,30,&[]);assert!(e.fired);assert_eq!(take(&e).len(),19);trace("T13_fim",&e);
}

#[test]
fn b14_fim_suficiente(){
    let mut x=u(12,20,Some(30));
    step(&mut x,10,&[a(1,10,40,13)]);
    assert_eq!(x.next_wake(),Some(30));
    let e=step(&mut x,30,&[]);
    assert!(e.released&&e.fired);assert_eq!(e.integrated,13);trace("T14",&e);
}

#[test]
fn b15_fim_insuficiente(){
    for m in [4,12]{
        let mut x=u(12,20,Some(30));
        step(&mut x,10,&[a(1,10,20,9),a(2,10,40,m)]);
        let e=step(&mut x,30,&[]);assert!(e.released&&!e.fired);assert_eq!(e.remaining,m);trace("T15_fim",&e);
        let e=step(&mut x,31,&[a(3,31,5,13-m)]);assert!(e.fired);trace("T15_retomada",&e);
    }
}

#[test]
fn b16_fronteira(){
    for (m,fire) in [(3,false),(4,false),(6,true)]{
        let mut v=[a(3,30,30,m-1),a(4,30,30,1)];let mut n=0;
        permute(&mut v,0,&mut |p|{
            let mut x=u(12,20,Some(30));
            step(&mut x,10,&[a(1,10,20,8),a(2,10,40,8)]);
            let e=step(&mut x,30,p);
            assert_eq!((e.released,e.integrated,e.fired),(true,8+m,fire));
            assert_eq!(e.expired,vec![a(1,10,20,8)]);
            if fire{assert_eq!(take(&e),vec![2,3,4]);}else{assert_eq!(e.remaining,8+m);}
            trace("T16",&e);n+=1;
        });assert_eq!(n,2);
    }
}

#[test]
fn b17_ciclos_e_oraculo(){
    // Oráculo de varredura intencionalmente simples, apenas NO TESTE.
    // O componente operacional não o usa. Geração fixa e exata.
    let mut x=u(12,13,None);
    let mut live=Vec::<Arrival>::new();let mut rf=None;let mut seed=0x91f3e527u32;
    let mut id=0;let mut fires=0;let mut expired_n=0;let mut consumed_n=0;let mut total_in=0;let mut total_consumed=0;let mut total_expired=0;
    for t in 0..20000u64 {
        let mut arrivals=Vec::new();
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if t<19900 {
            let n=(seed>>29) as u64;
            for _ in 0..n{
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);id+=1;
                let m=((seed>>17)%9) as u64;
                let duration=1+((seed>>5)%31) as u64;
                arrivals.push(a(id,t,duration,m));total_in+=m;
            }
        }
        let mut expired=Vec::new();
        live.retain(|a|{if a.at+a.duration==t{expired.push(*a);false}else{true}});
        let released=rf==Some(t);if released{rf=None;}
        live.extend(arrivals.iter().copied());
        let sum=live.iter().map(|a|a.magnitude).sum::<u64>();
        let fire=rf.is_none()&&sum>12;
        let mut consumed=Vec::new();
        if fire{consumed=std::mem::take(&mut live);rf=Some(t+13);fires+=1;}
        let e=step(&mut x,t,&arrivals);
        assert_eq!((e.integrated,e.fired,e.released,e.remaining),(sum,fire,released,if fire{0}else{sum}),"t={t}");
        assert_eq!(x.refractory_until(),rf,"t={t}");
        let mut observed:Vec<_>=e.expired.iter().map(|a|a.id).collect();observed.sort_unstable();
        let mut expected:Vec<_>=expired.iter().map(|a|a.id).collect();expected.sort_unstable();
        assert_eq!(observed,expected,"expira t={t}");
        let mut expected:Vec<_>=consumed.iter().map(|a|a.id).collect();expected.sort_unstable();
        assert_eq!(take(&e),expected,"consome t={t}");
        expired_n+=expired.len();consumed_n+=consumed.len();
        total_expired+=expired.iter().map(|a|a.magnitude).sum::<u64>();
        total_consumed+=consumed.iter().map(|a|a.magnitude).sum::<u64>();
        assert_eq!(total_in,total_expired+total_consumed+x.remaining(),"conservação t={t}");
        println!("T17\t{t}\t{}\t{sum}\t{fire}\t{}\t{}\t{}",arrivals.len(),expired.len(),consumed.len(),e.remaining);
    }
    assert!(fires>1000);assert_eq!(x.remaining(),0);assert_eq!(x.next_wake(),None);
    assert_eq!(id as usize,expired_n+consumed_n);
    println!("T17_RESUMO\t{id}\t{fires}\t{expired_n}\t{consumed_n}\t{total_in}\t{total_expired}\t{total_consumed}");
}

#[test]
fn b17_controles_de_integridade(){
    let mut x=u(12,50,None);
    let p=a(1,10,5,8);
    assert!(matches!(x.step(10,&[p,p]),Err(Fault::DuplicateIncidence(1))));
    assert_eq!(x.remaining(),0);
    step(&mut x,10,&[p]);
    assert!(matches!(x.step(11,&[a(1,11,5,8)]),Err(Fault::DuplicateIncidence(1))));
    assert!(matches!(x.step(10,&[p]),Err(Fault::LateOrRepeatedBatch)));
    assert!(matches!(x.step(16,&[]),Err(Fault::SkippedDeadline(15))));
    assert_eq!(x.remaining(),8);
    step(&mut x,15,&[]);
    assert_eq!(x.remaining(),0);
    let mut x=u(u64::MAX,50,None);
    assert!(matches!(x.step(0,&[a(1,0,1,u64::MAX),a(2,0,1,1)]),Err(Fault::Overflow)));
    assert_eq!(x.remaining(),0);assert_eq!(x.next_wake(),None);
    assert!(matches!(x.step(0,&[a(1,0,0,1)]),Err(Fault::ZeroDuration)));
    assert!(matches!(x.step(0,&[a(1,1,1,1)]),Err(Fault::WrongTimestamp)));
    let mut x=u(0,50,None);
    assert!(matches!(x.step(u64::MAX-1,&[a(1,u64::MAX-1,1,1)]),Err(Fault::Overflow)));
    assert_eq!(x.remaining(),0);
    println!("T17_integridade\tduplicação, salto, lote repetido, overflow e parâmetros inválidos recusados sem mutar estoque");
}
