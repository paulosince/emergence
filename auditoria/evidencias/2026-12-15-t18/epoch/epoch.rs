//! T18: representação temporal. Fixtures não constituem parâmetro científico.
//! Somente em bancada: o arquivo u128 é derivado mecanicamente de uint.rs.
#[path="uint.rs"] mod uint64;
#[path="uint128.rs"] mod uint128;
use uint64::{Arrival,Config,Tick,Uint};
use std::{collections::BTreeMap,hint::black_box,time::Instant};
type Step=(Tick,Vec<Arrival>);
#[derive(Clone,Copy)] struct Spec{name:&'static str,n:u64,cycles:u64,reps:usize,cfg:Config,kind:u8}
const C:Config=Config{threshold:u64::MAX,refractory:2300};
fn specs()->Vec<Spec>{vec![
 Spec{name:"steady_1",n:1,cycles:8192,reps:8,cfg:C,kind:0},
 Spec{name:"steady_64",n:64,cycles:8192,reps:6,cfg:C,kind:0},
 Spec{name:"steady_4096",n:4096,cycles:8192,reps:4,cfg:C,kind:0},
 Spec{name:"frequent_fire",n:8,cycles:4096,reps:4,cfg:Config{threshold:64,refractory:2300},kind:1},
 Spec{name:"cluster_expiry",n:64,cycles:8,reps:4,cfg:C,kind:2},
]}
fn schedule(s:Spec)->Vec<Step>{
 // Coordenadas instrumentais em ns inteiros, exatamente representáveis nas quatro resoluções.
 let base=1_000_000_000u64;let mut input=BTreeMap::<u64,Vec<Arrival>>::new();
 let mut id=0;let mut seed=0x91f3e527u32;
 let mut add=|t,d,m|{id+=1;input.entry(t).or_default().push(Arrival{id,origin:id%17,emission:id/3,branch:id%59,at:t,duration:d,magnitude:m});};
 for i in 0..s.cycles {
  match s.kind{
   0=>add(base+i*100,s.n*100,1+i%7),
   1=>for _ in 0..s.n{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);add(base+i*100,(1+((seed>>5)%31)as u64)*100,((seed>>17)%9)as u64)},
   2=>for p in 0..64{for _ in 0..s.n{add(base+(i*256+p)*100,(128-p)*100,1)}},
   _=>unreachable!()
  }
 }
 let mut x=Uint::new(s.cfg,None).unwrap();let mut next=input.into_iter().peekable();let mut out=vec![];
 loop{
  let a=next.peek().map(|x|x.0);let b=x.next_wake();
  let t=match(a,b){(Some(a),Some(b))=>a.min(b),(Some(a),None)|(None,Some(a))=>a,(None,None)=>break};
  let arrivals=if a==Some(t){next.next().unwrap().1}else{vec![]};
  x.step(t,&arrivals).unwrap();out.push((t,arrivals))
 }
 assert_eq!(x.remaining(),0);assert_eq!(x.next_wake(),None);out
}
#[derive(Debug,PartialEq,Eq)] struct Canon {
 at:u64, expired:Vec<Arrival>, consumed:BTreeMap<u64,Vec<Arrival>>, released:bool,fired:bool,
 integrated:u64,remaining:u64,next:Option<u64>,refractory:Option<u64>,
}
type Bench=Box<dyn FnMut(usize)->(u128,u64)>;
macro_rules! shim {
 ($name:ident,$module:ident)=>{
 mod $name {
  use super::*;
  use crate::$module::{Arrival as A,Config as C,Tick as T,Uint as U,Fault};
  fn cv(n:u64,f:u128)->T{T::try_from(u128::from(n).checked_mul(f).unwrap()).expect("fixture fora da largura")}
  fn norm(n:T,f:u128)->u64{let x=n as u128;assert_eq!(x%f,0);u64::try_from(x/f).unwrap()}
  fn cfg(c:Config,f:u128)->C{C{threshold:c.threshold,refractory:cv(c.refractory,f)}}
  fn convert(a:&Arrival,f:u128)->A{A{id:a.id,origin:a.origin,emission:a.emission,branch:a.branch,at:cv(a.at,f),duration:cv(a.duration,f),magnitude:a.magnitude}}
  fn inverse(a:&A,f:u128)->Arrival{Arrival{id:a.id,origin:a.origin,emission:a.emission,branch:a.branch,at:norm(a.at,f),duration:norm(a.duration,f),magnitude:a.magnitude}}
  fn convert_steps(steps:&[Step],f:u128)->Vec<(T,Vec<A>)>{
   steps.iter().map(|(t,aa)|(cv(*t,f),aa.iter().map(|a|convert(a,f)).collect())).collect()
  }
  pub fn verify(s:Spec,steps:&[Step],f:u128)->Vec<Canon>{
   let c=cfg(s.cfg,f);let mut x=U::new(c,None).unwrap();let mut out=vec![];
   let (mut received,mut removed)=(0u128,0u128);
   for (t,aa) in convert_steps(steps,f){
    let e=x.step(t,&aa).unwrap();
    received+=aa.iter().map(|a|a.magnitude as u128).sum::<u128>();
    removed+=e.expired.iter().chain(e.consumed.values().flatten()).map(|a|a.magnitude as u128).sum::<u128>();
    assert_eq!(received,removed+e.remaining as u128);
    out.push(Canon{at:norm(e.at,f),expired:e.expired.iter().map(|a|inverse(a,f)).collect(),
     consumed:e.consumed.iter().map(|(&end,v)|(norm(end,f),v.iter().map(|a|inverse(a,f)).collect())).collect(),
     released:e.released,fired:e.fired,integrated:e.integrated,remaining:e.remaining,
     next:e.next_wake.map(|v|norm(v,f)),refractory:x.refractory_until().map(|v|norm(v,f))});
   }
   assert_eq!(x.remaining(),0);assert_eq!(x.next_wake(),None);out
  }
  pub fn bench(s:Spec,steps:&[Step],f:u128)->Bench{
   let c=cfg(s.cfg,f);let z=convert_steps(steps,f);
   let exec=move ||{
    let mut x=U::new(c,None).unwrap();let mut sum=0u64;
    for(t,a)in black_box(&z){let e=x.step(*t,black_box(a)).unwrap();
     sum=sum.wrapping_add(e.integrated).wrapping_add(e.remaining).wrapping_add(e.fired as u64);
     black_box(&e);}
    assert_eq!(x.remaining(),0);assert_eq!(x.next_wake(),None);black_box(sum)
   };
   black_box(exec()); // warmup outside timing
   Box::new(move|reps|{let start=Instant::now();let mut checksum=0u64;
    for _ in 0..reps{checksum=checksum.wrapping_add(exec())}
    (start.elapsed().as_nanos(),checksum)})
  }
  pub fn boundary(label:&str){
   assert!(T::try_from(-1i128).is_err());assert!("-1".parse::<T>().is_err());
   assert_eq!(T::MAX.checked_add(1),None);
   // Adjacência de um tick perto de MAX, sem uso de floats, atraso estritamente positivo.
   let mut x=U::new(C{threshold:u64::MAX,refractory:2},None).unwrap();
   let p=|id,at,duration|A{id,origin:9,emission:id,branch:3,at,duration,magnitude:1};
   let t=T::MAX-3;
   let a=x.step(t,&[p(1,t,2)]).unwrap();assert_eq!(a.integrated,1);assert_eq!(a.next_wake,Some(t+2));
   let b=x.step(t+1,&[p(2,t+1,2)]).unwrap();assert_eq!(b.integrated,2);assert_ne!(a.at,b.at);
   let c=x.step(t+2,&[]).unwrap();assert_eq!(c.expired[0].id,1);assert_eq!(c.remaining,1);
   let d=x.step(t+3,&[]).unwrap();assert_eq!(d.expired[0].id,2);assert_eq!(d.remaining,0);assert_eq!(d.at,T::MAX);
   // Recusar antes de alterar estado: vencimento e fim refratário além do limite.
   let mut q=U::new(C{threshold:u64::MAX,refractory:2},None).unwrap();
   assert!(matches!(q.step(T::MAX-1,&[p(1,T::MAX-1,2)]),Err(Fault::Overflow)));
   assert_eq!(q.remaining(),0);assert_eq!(q.next_wake(),None);
   let mut q=U::new(C{threshold:0,refractory:2},None).unwrap();
   assert!(matches!(q.step(T::MAX-1,&[p(1,T::MAX-1,1)]),Err(Fault::Overflow)));
   assert_eq!(q.remaining(),0);assert_eq!(q.next_wake(),None);
   assert!(matches!(q.step(T::MAX-1,&[p(1,T::MAX-1,0)]),Err(Fault::ZeroDuration)));
   // No wrap: a chegada após rejeição pode ainda ser processada com validade normal.
   let mut q=U::new(C{threshold:0,refractory:1},None).unwrap();
   let e=q.step(T::MAX-1,&[p(1,T::MAX-1,1)]).unwrap();assert!(e.fired);assert_eq!(e.next_wake,Some(T::MAX));
   let e=q.step(T::MAX,&[]).unwrap();assert!(e.released);assert!(!e.fired);assert_eq!(e.next_wake,None);
   println!("BOUNDARY,{label},ok,{},{}",std::mem::size_of::<T>(),std::mem::size_of::<A>());
  }
 }
 }
}
shim!(w64,uint64);shim!(w128,uint128);
const UNITS:[(&str,u128);4]=[("ns",1),("ps",1000),("fs",1000000),("as",1000000000)];
fn shift_steps(steps:&[Step],offset:u64)->Vec<Step>{
 steps.iter().map(|(t,aa)|(t.checked_add(offset).unwrap(),aa.iter().map(|a|Arrival{at:a.at.checked_add(offset).unwrap(),..*a}).collect())).collect()
}
fn shift_canon(c:&Canon,offset:u64)->Canon{
 let sa=|a:&Arrival|Arrival{at:a.at.checked_add(offset).unwrap(),..*a};
 Canon{at:c.at+offset,expired:c.expired.iter().map(sa).collect(),
 consumed:c.consumed.iter().map(|(&t,v)|(t+offset,v.iter().map(sa).collect())).collect(),
 released:c.released,fired:c.fired,integrated:c.integrated,remaining:c.remaining,
 next:c.next.map(|x|x+offset),refractory:c.refractory.map(|x|x+offset)}
}
fn main(){
 for s in specs().into_iter().filter(|s|["steady_64","steady_4096","frequent_fire"].contains(&s.name)){
  let z=schedule(s);let base=w64::verify(s,&z,1);
  let mut jobs:Vec<(String,Bench)>=vec![];
  for(epoch,seconds) in [("1s",1u64),("29h",104400),("100y",3153600000)]{
   let off=(seconds-1).checked_mul(1000000000).unwrap();
   let zz=shift_steps(&z,off);
   let expected:Vec<_>=base.iter().map(|c|shift_canon(c,off)).collect();
   assert_eq!(expected,w64::verify(s,&zz,1));
   assert_eq!(expected,w128::verify(s,&zz,1));
   assert_eq!(expected,w128::verify(s,&zz,1000000000));
   let high=u128::from(zz[0].0)*1000000000>u128::from(u64::MAX);
   assert_eq!(high,epoch!="1s");
   println!("EPOCH_VERIFY,{},{epoch},{},{high}",s.name,zz.len());
   jobs.push((format!("{epoch}_u64_ns"),w64::bench(s,&zz,1)));
   jobs.push((format!("{epoch}_u128_ns"),w128::bench(s,&zz,1)));
   jobs.push((format!("{epoch}_u128_as"),w128::bench(s,&zz,1000000000)));
  }
  let n=jobs.len();
  for sample in 0..11{
   let mut expected=None;
   for j in 0..n{
    let (name,run)=&mut jobs[(sample+j)%n];let(t,sum)=run(s.reps);
    if let Some(e)=expected{assert_eq!(sum,e)}else{expected=Some(sum)}
    println!("SAMPLE,{},{},{sample},{},{},{t},{sum}",s.name,name,s.reps,z.len());
   }
  }
 }
}

