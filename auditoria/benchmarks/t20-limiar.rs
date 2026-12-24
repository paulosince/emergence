//! T20: candidato inteiro inalterado e comparador Float64 derivado mecanicamente.
mod uint;
mod uint_float;
use std::{fs,env,time::Instant,hint::black_box};
#[derive(Clone)]
struct Input { t:u64,id:u64,duration:u64,mag:u64 }
struct Case { name:String, scale:u64, threshold:u64, refractory:u64, initial:u64, steps:u64, inputs:Vec<Input> }
fn parse(path:&str)->Vec<Case>{
    let mut v=Vec::<Case>::new();
    for row in fs::read_to_string(path).unwrap().lines(){
        let p:Vec<_>=row.split(',').collect();
        match p[0]{
            "C"=>v.push(Case{name:p[1].into(),scale:p[2].parse().unwrap(),threshold:p[3].parse().unwrap(),refractory:p[4].parse().unwrap(),initial:p[5].parse().unwrap(),steps:p[6].parse().unwrap(),inputs:vec![]}),
            "A"=>v.last_mut().unwrap().inputs.push(Input{t:p[1].parse().unwrap(),id:p[2].parse().unwrap(),duration:p[3].parse().unwrap(),mag:p[4].parse().unwrap()}),
            _=>panic!("bad input")
        }
    } v
}
fn ids<I:Iterator<Item=u64>>(it:I)->String { let mut v:Vec<_>=it.collect(); v.sort_unstable(); v.iter().map(u64::to_string).collect::<Vec<_>>().join(";") }
fn fmt_wake(x:Option<u64>)->String{x.map_or("-".into(),|v|v.to_string())}
fn trace(c:&Case, kind:&str){
    macro_rules! run {($module:ident,$conv:expr,$format:expr)=>{
        let mut u=$module::Uint::new($module::Config{threshold:($conv)(c.threshold),refractory:c.refractory},if c.initial==0{None}else{Some(c.initial)}).unwrap();
        for t in 0..c.steps {
            let arr:Vec<_>=c.inputs.iter().filter(|a|a.t==t).map(|a|$module::Arrival{id:a.id,origin:a.id,emission:a.id,branch:a.id,at:t,duration:a.duration,magnitude:($conv)(a.mag)}).collect();
            let e=u.step(t,&arr).expect("trace");
            println!("{},{},{},{},{},{},{},{},{},{}",c.name,kind,t,($format)(e.integrated),($format)(e.remaining),u8::from(e.fired),u8::from(e.released),fmt_wake(e.next_wake),ids(e.expired.iter().map(|a|a.id)),ids(e.consumed.values().flatten().map(|a|a.id)));
        }
    }}
    if kind=="int" {run!(uint,|x:u64|x,|x:u64|x.to_string());}
    else {run!(uint_float,|x:u64|x as f64/c.scale as f64,|x:f64|x.to_bits().to_string());}
}
fn controls(){
    use uint::*;
    let a=|id,at,mag|Arrival{id,origin:id,emission:id,branch:id,at,duration:3,magnitude:mag};
    let mut u=Uint::new(Config{threshold:u64::MAX,refractory:2},None).unwrap();
    u.step(0,&[a(1,0,u64::MAX)]).unwrap();
    assert_eq!(u.step(1,&[a(2,1,1)]).unwrap_err(),Fault::Overflow);
    assert_eq!(u.remaining(),u64::MAX);
    assert_eq!(u.next_wake(),Some(3));
    let e=u.step(3,&[]).unwrap();assert_eq!(e.remaining,0);assert!(!e.fired);assert_eq!(e.expired.len(),1);
    let mut v=Uint::new(Config{threshold:0,refractory:2},None).unwrap();
    assert!(v.step(0,&[a(1,0,1)]).unwrap().fired);
    eprintln!("CONTROL overflow recusado sem mutacao; expiracao exata de MAX; 1 > 0");
}
fn bench(profile:&str,scale:u64,duration:u64,fire:bool,reverse:bool){
    let n=32768u64;
    let threshold=if fire {scale} else {u64::MAX/4};
    // 1/4 em todas as escalas de bancada: magnitude e limiar binariamente exatos.
    let mag=scale/4;
    assert_eq!(mag*4,scale);
    let a:Vec<_>=(0..n).map(|t|uint::Arrival{id:t+1,origin:1,emission:t+1,branch:1,at:t,duration,magnitude:mag}).collect();
    let b:Vec<_>=a.iter().map(|x|uint_float::Arrival{id:x.id,origin:x.origin,emission:x.emission,branch:x.branch,at:x.at,duration:x.duration,magnitude:0.25}).collect();
    // No perfil sem disparos, limiar acima de toda ocupação; para comparação exata, limiar 32768.
    let th=if fire {threshold} else {32768*scale};
    let cfg=uint::Config{threshold:th,refractory:7};
    let fcfg=uint_float::Config{threshold:th as f64/scale as f64,refractory:7};
    // Confronto integral antes do cronômetro.
    let mut u=uint::Uint::new(cfg,None).unwrap();let mut v=uint_float::Uint::new(fcfg,None).unwrap();
    for t in 0..n as usize{
        let x=u.step(t as u64,&a[t..t+1]).unwrap();let y=v.step(t as u64,&b[t..t+1]).unwrap();
        assert_eq!((x.fired,x.released,x.next_wake,x.expired.len(),x.consumed.values().map(Vec::len).sum::<usize>()),(y.fired,y.released,y.next_wake,y.expired.len(),y.consumed.values().map(Vec::len).sum::<usize>()));
        assert_eq!(x.integrated as f64/scale as f64,y.integrated);assert_eq!(x.remaining as f64/scale as f64,y.remaining);
        assert_eq!(ids(x.expired.iter().map(|a|a.id)),ids(y.expired.iter().map(|a|a.id)));
        assert_eq!(ids(x.consumed.values().flatten().map(|a|a.id)),ids(y.consumed.values().flatten().map(|a|a.id)));
    }
    for rep in 0..9{
        let order=if ((rep%2)==0)^reverse{["int","float"]}else{["float","int"]};
        for kind in order{
            let start=Instant::now();let mut digest=0u64;let mut fires=0u64;
            if kind=="int"{
                let mut u=uint::Uint::new(cfg,None).unwrap();
                for t in 0..n as usize{let e=black_box(u.step(t as u64,black_box(&a[t..t+1])).unwrap());fires+=e.fired as u64;digest=digest.wrapping_add(e.remaining/(scale/4)).wrapping_add(e.expired.len() as u64);}
            } else {
                let mut u=uint_float::Uint::new(fcfg,None).unwrap();
                for t in 0..n as usize{let e=black_box(u.step(t as u64,black_box(&b[t..t+1])).unwrap());fires+=e.fired as u64;digest=digest.wrapping_add((e.remaining*4.0) as u64).wrapping_add(e.expired.len() as u64);}
            }
            let ns=start.elapsed().as_nanos();black_box(digest);
            println!("{},{},{},{},{},{},{},{}",profile,scale,kind,rep,n,ns,digest,fires);
        }
    }
}
fn main(){
    let args:Vec<_>=env::args().collect();
    match args[1].as_str(){
        "trace"=>{controls();println!("case,kind,t,integrated,remaining,fired,released,next,expired,consumed");for c in parse(&args[2]){trace(&c,"int");trace(&c,"float");}},
        "bench"=>{let reverse=args.get(2).is_some_and(|s|s=="reverse");println!("profile,scale,kind,rep,steps,ns,digest,fires");for scale in [1000,1_000_000,1_000_000_000]{for (p,d,f) in [("tiny",1,false),("medium",32,false),("dense",256,false),("fire",32,true)]{bench(p,scale,d,f,reverse);}}},
        _=>panic!("unknown")
    }
}
