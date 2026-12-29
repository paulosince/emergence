//! Ensaio instrumental, não constituição da malha. Todos os tempos são fs.
#[path = "integracao_guardada.rs"] mod local;
#[path = "../../backend/core/src/adam/sdom/integracao.rs"] mod official;
use local::{Arrival, Config, Uint};
use std::collections::{BTreeSet, BTreeMap};
const US: u128 = 1_000_000_000;
const REFRACT: u128 = 700 * US;
type Trace = Vec<(u128, Vec<u64>)>;
fn sim(inputs: &[Arrival], threshold: u64) -> Trace {
    let mut grouped: BTreeMap<u128, Vec<Arrival>> = BTreeMap::new();
    for a in inputs { grouped.entry(a.at).or_default().push(*a); }
    let mut u = Uint::new(Config { threshold, refractory: REFRACT }, None).unwrap();
    let mut trace = Vec::new();
    while let Some(t) = grouped.first_key_value().map(|(&x,_)|x).into_iter().chain(u.next_wake()).min() {
        let batch=grouped.remove(&t).unwrap_or_default();
        let effect=u.step(t,&batch).unwrap();
        if effect.fired {
            let mut ids: Vec<_>=effect.consumed.values().flatten().map(|a|a.id).collect();
            ids.sort_unstable(); trace.push((t,ids));
        }
    }
    trace
}
// Referência independente: reavalia lista viva inteira, em vez dos baldes de expiração.
fn oracle(inputs:&[Arrival], threshold:u64) -> Trace {
    let mut pending=inputs.to_vec(); pending.sort_by_key(|a|a.at);
    let mut alive:Vec<Arrival>=Vec::new();
    let mut ready:Option<u128>=None;
    let mut out=Vec::new();
    while let Some(t)=pending.first().map(|a|a.at).into_iter()
        .chain(alive.iter().map(|a|a.at.checked_add(a.duration).unwrap()))
        .chain(ready).min() {
        alive.retain(|a|a.at+a.duration>t);
        let k=pending.partition_point(|a|a.at==t);
        alive.extend(pending.drain(..k));
        if ready==Some(t) {ready=None;}
        let sum=alive.iter().map(|a|a.magnitude as u128).sum::<u128>();
        let origins=alive.iter().filter(|a|a.magnitude>0).map(|a|a.origin).collect::<BTreeSet<_>>();
        if ready.is_none() && sum>threshold as u128 && origins.len()>=2 {
            let mut ids=alive.iter().map(|a|a.id).collect::<Vec<_>>(); ids.sort_unstable();
            out.push((t,ids)); alive.clear(); ready=Some(t.checked_add(REFRACT).unwrap());
        }
    }
    out
}
fn cases(n:usize,mags:&[u64],reference:u64)->Vec<(String,Vec<(u64,u128,u64)>)>{
    let mut c=Vec::new();
    for spread in [0u128,200,800,1600,4000,8000] {
        for reverse in [false,true] {
            let rows=(0..n).map(|i| {
                let order=if reverse {n-1-i}else{i};
                (i as u64, spread*order as u128/(n-1) as u128, mags[i])
            }).collect();
            c.push((format!("full_spread_{}{}",spread,if reverse{"_reverse"}else{"_forward"}),rows));
        }
    }
    for scale in [25u64,50,200] {
        c.push((format!("full_level_{}",scale),(0..n).map(|i|(i as u64,0,mags[i]*scale/100)).collect()));
    }
    c.push(("partial_no_last".into(),(0..n-1).map(|i|(i as u64,0,mags[i])).collect()));
    c.push(("partial_no_first".into(),(1..n).map(|i|(i as u64,0,mags[i])).collect()));
    c.push(("partial_half".into(),(0..(n+1)/2).map(|i|(i as u64,0,mags[i])).collect()));
    c.push(("control_same_origin_burst".into(),(0..4).map(|i|(0,i*100,reference)).collect()));
    c.push(("control_separated".into(),(0..n).map(|i|(i as u64,i as u128*6000,mags[i])).collect()));
    c.push(("control_unconnected".into(),vec![]));
    c
}
fn main(){
    // Confirmar limitação do core atual isolado; não alterar o arquivo oficial.
    let mut u=official::Uint::new(official::Config{threshold:100,refractory:REFRACT},None).unwrap();
    let e=u.step(0,&[official::Arrival{id:1,origin:1,emission:1,branch:1,at:0,duration:1400*US,magnitude:200}]).unwrap();
    eprintln!("CORE_ORIGINAL_SINGLE_ORIGIN_FIRED={}",e.fired);
    println!("n,profile,duration_us,threshold_pct,case,reference,threshold,events,fires,first_fs,first_origins,full_same_fire,fragmented,trace");
    for n in [3usize,4,8,16]{
        for profile in ["equal","ramp","dominant"]{
            let mags=(0..n).map(|i|400u64*match profile {"equal"=>1,"ramp"=>(i+1) as u64,_=>if i==0 {n as u64}else{1}}).collect::<Vec<_>>();
            let reference=mags.iter().sum::<u64>();
            for dur in [400u128,1400,5300]{
                for pct in [10u64,30,50]{
                    assert_eq!((reference*pct)%100,0);
                    let theta=reference*pct/100;
                    for (label,rows) in cases(n,&mags,reference){
                        let ins=rows.iter().enumerate().map(|(i,&(o,t,m))|Arrival{id:i as u64+1,origin:o,emission:i as u64+1,branch:o,at:t*US,duration:dur*US,magnitude:m}).collect::<Vec<_>>();
                        let trace=sim(&ins,theta);
                        assert_eq!(trace,oracle(&ins,theta),"{} {} {} {} {}",n,profile,dur,pct,label);
                        let mut reversed=ins.clone(); reversed.reverse();
                        assert_eq!(trace,sim(&reversed,theta),"permutação: {}",label);
                        if label.starts_with("control_"){assert!(trace.is_empty(),"controle {}",label);}
                        let origins=|ids:&Vec<u64>|ids.iter().map(|id|ins.find_origin(*id)).collect::<BTreeSet<_>>();
                        let full=trace.iter().any(|(_,ids)|origins(ids).len()==n);
                        let first_count=trace.first().map(|(_,ids)|origins(ids).len()).unwrap_or(0);
                        let detail=trace.iter().map(|(t,ids)|format!("{}:{}",t,ids.iter().map(|x|x.to_string()).collect::<Vec<_>>().join("+"))).collect::<Vec<_>>().join("|");
                        println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{}",n,profile,dur,pct,label,reference,theta,ins.len(),trace.len(),trace.first().map(|(t,_)|t.to_string()).unwrap_or_default(),first_count,full as u8,(trace.len()>1) as u8,detail);
                    }
                }
            }
        }
    }
}
trait FindOrigin {fn find_origin(&self,id:u64)->u64;}
impl FindOrigin for Vec<Arrival>{fn find_origin(&self,id:u64)->u64{self.iter().find(|a|a.id==id).unwrap().origin}}
