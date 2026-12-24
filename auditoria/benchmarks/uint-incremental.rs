//! Bancada de comparação; nenhuma implementação de produção alterada.
#[path = "uint.rs"] mod uint;
#[path = "tree_scan.rs"] mod tree_scan;
use uint::{Arrival,Config,Effect,Fault,Id,Magnitude,Tick,Uint};
use tree_scan::TreeScan;
use std::{collections::{BTreeMap,HashSet},hint::black_box,time::Instant};

trait Engine: Sized {
    fn new(cfg:Config,rf:Option<Tick>)->Result<Self,Fault>;
    fn step(&mut self,t:Tick,a:&[Arrival])->Result<Effect,Fault>;
    fn next(&self)->Option<Tick>;
    fn remaining(&self)->Magnitude;
    fn refractory(&self)->Option<Tick>;
}
impl Engine for Uint {
    fn new(c:Config,r:Option<Tick>)->Result<Self,Fault>{Uint::new(c,r)}
    fn step(&mut self,t:Tick,a:&[Arrival])->Result<Effect,Fault>{Uint::step(self,t,a)}
    fn next(&self)->Option<Tick>{self.next_wake()}
    fn remaining(&self)->Magnitude{self.remaining()}
    fn refractory(&self)->Option<Tick>{self.refractory_until()}
}
impl Engine for TreeScan {
    fn new(c:Config,r:Option<Tick>)->Result<Self,Fault>{TreeScan::new(c,r)}
    fn step(&mut self,t:Tick,a:&[Arrival])->Result<Effect,Fault>{TreeScan::step(self,t,a)}
    fn next(&self)->Option<Tick>{self.next_wake()}
    fn remaining(&self)->Magnitude{self.remaining()}
    fn refractory(&self)->Option<Tick>{self.refractory_until()}
}

// Controle contíguo, oráculo de procedimento alternativo. Sem somas incrementais.
// A agenda mínima é recalculada no percurso; a API e as validações são as mesmas.
struct Flat {
    cfg:Config,last:Option<Tick>,rf:Option<Tick>,live:Vec<Arrival>,
    ids:HashSet<Id>,sum:Magnitude,min_expiry:Option<Tick>,
}
impl Engine for Flat {
    fn new(cfg:Config,rf:Option<Tick>)->Result<Self,Fault>{
        if cfg.refractory==0{return Err(Fault::ZeroRefractory)}
        Ok(Self{cfg,last:None,rf,live:vec![],ids:HashSet::new(),sum:0,min_expiry:None})
    }
    fn next(&self)->Option<Tick>{match(self.min_expiry,self.rf){
        (Some(a),Some(b))=>Some(a.min(b)),(Some(a),None)|(None,Some(a))=>Some(a),_=>None}}
    fn remaining(&self)->Magnitude{self.sum}
    fn refractory(&self)->Option<Tick>{self.rf}
    fn step(&mut self,t:Tick,arrivals:&[Arrival])->Result<Effect,Fault>{
        if self.last.is_some_and(|p|t<=p){return Err(Fault::LateOrRepeatedBatch)}
        if let Some(n)=self.next(){if n<t{return Err(Fault::SkippedDeadline(n))}}
        let mut integrated=0u64;
        let mut next_expiry=None;
        for a in &self.live{
            let end=a.at+a.duration;
            if end==t{continue}
            integrated=integrated.checked_add(a.magnitude).ok_or(Fault::Invariant)?;
            next_expiry=Some(next_expiry.map_or(end,|x:u64|x.min(end)));
        }
        let mut batch=HashSet::with_capacity(arrivals.len());
        for a in arrivals{
            if a.at!=t{return Err(Fault::WrongTimestamp)}
            if a.duration==0{return Err(Fault::ZeroDuration)}
            if self.ids.contains(&a.id)||!batch.insert(a.id){return Err(Fault::DuplicateIncidence(a.id))}
            let end=t.checked_add(a.duration).ok_or(Fault::Overflow)?;
            integrated=integrated.checked_add(a.magnitude).ok_or(Fault::Overflow)?;
            next_expiry=Some(next_expiry.map_or(end,|x:u64|x.min(end)));
        }
        let released=self.rf==Some(t);
        let current=if released{None}else{self.rf};
        let fired=current.is_none()&&integrated>self.cfg.threshold;
        let future=if fired{Some(t.checked_add(self.cfg.refractory).ok_or(Fault::Overflow)?)}else{current};
        let mut expired=Vec::new();
        self.live.retain(|a|{if a.at+a.duration==t{expired.push(*a);self.ids.remove(&a.id);false}else{true}});
        for a in arrivals{self.ids.insert(a.id);self.live.push(*a);}
        let mut consumed=BTreeMap::<Tick,Vec<Arrival>>::new();
        if fired{
            for a in std::mem::take(&mut self.live){consumed.entry(a.at+a.duration).or_default().push(a);}
            self.ids.clear();
        }
        self.min_expiry=if fired{None}else{next_expiry};
        self.sum=if fired{0}else{integrated};self.rf=future;self.last=Some(t);
        Ok(Effect{at:t,expired,consumed,released,fired,integrated,remaining:self.sum,next_wake:self.next()})
    }
}

#[derive(Clone,Copy)] struct Spec{name:&'static str,kind:u32,n:u64,cycles:u64,reps:usize,cfg:Config}
const NEVER:Config=Config{threshold:u64::MAX,refractory:31};
fn specs()->Vec<Spec>{
    let mut s=vec![];
    for (name,n,reps) in [("steady_1",1,12),("steady_8",8,12),("steady_32",32,8),
        ("steady_64",64,8),("steady_256",256,4),("steady_1024",1024,2),("steady_4096",4096,1)]{
        s.push(Spec{name,kind:0,n,cycles:16384,reps,cfg:NEVER})
    }
    s.extend([
        Spec{name:"sparse",kind:1,n:4,cycles:8192,reps:12,cfg:NEVER},
        Spec{name:"mixed_batch",kind:2,n:16,cycles:2048,reps:4,cfg:NEVER},
        Spec{name:"cluster_expiry",kind:3,n:64,cycles:8,reps:4,cfg:NEVER},
        Spec{name:"frequent_fire",kind:4,n:8,cycles:4096,reps:4,cfg:Config{threshold:64,refractory:23}},
        Spec{name:"dense_refractory",kind:5,n:4,cycles:8192,reps:1,cfg:Config{threshold:2,refractory:1024}},
    ]);s
}
type Step=(Tick,Vec<Arrival>);
fn inputs(s:Spec)->Vec<Step>{
    let mut rows=BTreeMap::<Tick,Vec<Arrival>>::new();
    let mut id=0;let mut seed=0x91f3e527u32;
    let mut add=|t,d,m|{
        id+=1;let x=Arrival{id,origin:id%17,emission:id/3,branch:id%59,at:t,duration:d,magnitude:m};
        rows.entry(t).or_default().push(x);
    };
    for i in 0..s.cycles{
        match s.kind{
            0=>add(i,s.n,1+(i%7)),
            1=>add(i*32,s.n,1),
            2=>for j in 0..s.n{add(i*4,1+(j*7+i*3)%127,1+j%11)},
            3=>for p in 0..64{for _j in 0..s.n{add(i*256+p,128-p,1)}},
            4=>for _ in 0..s.n{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                add(i,1+((seed>>5)%31)as u64,((seed>>17)%9)as u64)},
            5=>for _ in 0..s.n{add(i,2048,3)},
            _=>unreachable!()
        }
    }
    rows.into_iter().collect()
}

fn schedule(s:Spec)->Vec<Step>{
    // Scheduler externo de bancada, a agenda é preparada fora de qualquer cronômetro.
    // O oráculo Flat define chamadas necessárias (incluindo expiração e fim refratário).
    let input=inputs(s);let mut pos=0;let mut x=Flat::new(s.cfg,None).unwrap();let mut result=vec![];
    loop{
        let a=input.get(pos).map(|r|r.0);let b=x.next();
        let t=match(a,b){(Some(a),Some(b))=>a.min(b),(Some(a),None)|(None,Some(a))=>a,(None,None)=>break};
        let arrivals=if a==Some(t){let z=input[pos].1.clone();pos+=1;z}else{vec![]};
        let e=x.step(t,&arrivals).unwrap();assert_eq!(e.next_wake,x.next());
        result.push((t,arrivals));
    }
    assert_eq!(x.remaining(),0);assert_eq!(x.refractory(),None);result
}
fn eq(a:&Effect,b:&Effect){
    assert_eq!((a.at,a.released,a.fired,a.integrated,a.remaining,a.next_wake),
               (b.at,b.released,b.fired,b.integrated,b.remaining,b.next_wake));
    assert_eq!(a.expired,b.expired);assert_eq!(a.consumed,b.consumed);
}
fn verify(s:Spec,steps:&[Step]){
    let mut a=Uint::new(s.cfg,None).unwrap();let mut b=TreeScan::new(s.cfg,None).unwrap();let mut c=Flat::new(s.cfg,None).unwrap();
    let(mut n,mut live,mut peak,mut occupancy,mut fired,mut expired,mut consumed,mut wake,mut expiry_steps,mut both,mut arrival_only)=(0usize,0usize,0usize,0u128,0usize,0usize,0usize,0usize,0usize,0usize,0usize);
    let(mut total_in,mut total_out)=(0u128,0u128);
    for (t,arr) in steps{
        let ea=a.step(*t,arr).unwrap();let eb=b.step(*t,arr).unwrap();let ec=c.step(*t,arr).unwrap();
        eq(&ea,&eb);eq(&ea,&ec);assert_eq!(a.refractory_until(),b.refractory_until());assert_eq!(a.refractory_until(),c.refractory());
        assert_eq!(a.next_wake(),b.next_wake());assert_eq!(a.next_wake(),c.next());
        let cn=ea.consumed.values().map(Vec::len).sum::<usize>();
        n+=arr.len();fired+=ea.fired as usize;expired+=ea.expired.len();consumed+=cn;
        if arr.is_empty(){wake+=1;}
        if !ea.expired.is_empty(){expiry_steps+=1;if !arr.is_empty(){both+=1}}
        if !arr.is_empty()&&ea.expired.is_empty()&&!ea.fired{arrival_only+=1;}
        // Occupação antes do consumo, após expiração+chegadas.
        live=live+arr.len()-ea.expired.len();
        peak=peak.max(live);occupancy+=live as u128;live-=cn;
        total_in+=arr.iter().map(|x|x.magnitude as u128).sum::<u128>();
        total_out+=ea.expired.iter().chain(ea.consumed.values().flatten()).map(|x|x.magnitude as u128).sum::<u128>();
        assert_eq!(total_in,total_out+ea.remaining as u128);
    }
    assert_eq!(live,0);assert_eq!(n,expired+consumed);assert_eq!(a.remaining(),0);
    println!("VERIFY,{},{},{},{},{:.3},{},{},{},{},{},{},{}",s.name,steps.len(),n,peak,occupancy as f64/steps.len() as f64,fired,expired,consumed,wake,expiry_steps,both,arrival_only);
}
fn invalid<E:Engine>(){
    assert!(matches!(E::new(Config{threshold:1,refractory:0},None),Err(Fault::ZeroRefractory)));
    let mut x=E::new(Config{threshold:u64::MAX,refractory:50},None).unwrap();
    let p=Arrival{id:1,origin:0,emission:1,branch:0,at:10,duration:5,magnitude:8};
    assert!(matches!(x.step(10,&[p,p]),Err(Fault::DuplicateIncidence(1))));
    assert_eq!(x.remaining(),0);assert_eq!(x.next(),None);
    x.step(10,&[p]).unwrap();
    assert!(matches!(x.step(11,&[Arrival{at:11,..p}]),Err(Fault::DuplicateIncidence(1))));
    assert!(matches!(x.step(10,&[]),Err(Fault::LateOrRepeatedBatch)));
    assert!(matches!(x.step(16,&[]),Err(Fault::SkippedDeadline(15))));
    assert!(matches!(x.step(11,&[Arrival{id:2,..p}]),Err(Fault::WrongTimestamp)));
    assert!(matches!(x.step(11,&[Arrival{id:2,at:11,duration:0,..p}]),Err(Fault::ZeroDuration)));
    assert_eq!(x.remaining(),8);assert_eq!(x.next(),Some(15));
    assert_eq!(x.step(15,&[]).unwrap().remaining,0);
    let q=Arrival{id:2,at:16,duration:1,magnitude:u64::MAX,..p};
    assert!(matches!(x.step(16,&[q,Arrival{id:3,magnitude:1,..q}]),Err(Fault::Overflow)));
    assert_eq!(x.remaining(),0);assert_eq!(x.next(),None);
}
fn run<E:Engine>(s:Spec,steps:&[Step])->u64{
    let mut x=E::new(s.cfg,None).unwrap();let mut checksum=0u64;
    for(t,arr)in steps{
        let e=x.step(*t,black_box(arr)).unwrap();
        checksum=checksum.wrapping_add(e.integrated).wrapping_add(e.remaining).wrapping_add(e.fired as u64);
        black_box(&e);
    }
    assert_eq!(x.remaining(),0);assert_eq!(x.next(),None);black_box(checksum)
}
fn measure<E:Engine>(name:&str,s:Spec,steps:&[Step],sample:usize){
    let start=Instant::now();let mut sum=0u64;
    for _ in 0..s.reps{sum=sum.wrapping_add(run::<E>(s,black_box(steps)));}
    let elapsed=start.elapsed().as_nanos();
    println!("SAMPLE,{},{name},{sample},{},{},{elapsed},{sum}",s.name,s.reps,steps.len());
}
fn call(name:&str,s:Spec,steps:&[Step],sample:usize){
    match name{"incremental"=>measure::<Uint>(name,s,steps,sample),"tree_scan"=>measure::<TreeScan>(name,s,steps,sample),"flat_scan"=>measure::<Flat>(name,s,steps,sample),_=>panic!()}
}
fn phase_run<E:Engine>(name:&str,s:Spec,steps:&[Step]){
    let mut x=E::new(s.cfg,None).unwrap();
    for(t,arr)in steps{
        let before=Instant::now();let e=x.step(*t,arr).unwrap();
        let kind=if e.fired{"fire"}else if !e.expired.is_empty(){if arr.is_empty(){"expiry_only"}else{"arrival_expiry"}}
            else if !arr.is_empty(){"arrival_only"}else{"wake_only"};
        black_box(&e);drop(e);let ns=before.elapsed().as_nanos();println!("LATENCY,{},{name},{kind},{ns}",s.name);
    }
}
fn main(){
    let args:Vec<_>=std::env::args().collect();
    if args.get(1).is_some_and(|x|x=="rss"){
        let s=specs().into_iter().find(|x|x.name==args[2]).unwrap();let steps=schedule(s);
        match args[3].as_str(){"incremental"=>{run::<Uint>(s,&steps);},"tree_scan"=>{run::<TreeScan>(s,&steps);},"flat_scan"=>{run::<Flat>(s,&steps);},_=>panic!()}
        return
    }
    let reverse=args.get(1).is_some_and(|x|x=="reverse");
    invalid::<Uint>();invalid::<TreeScan>();invalid::<Flat>();println!("FAULTS,ok");
    for s in specs(){
        let steps=schedule(s);verify(s,&steps);
        // Uma execução completa de cada motor antes das amostras.
        run::<Uint>(s,&steps);run::<TreeScan>(s,&steps);run::<Flat>(s,&steps);
        let engines=["incremental","tree_scan","flat_scan"];
        for sample in 0..11{
            // Rodízio de ordem, reverte a sequência na segunda VM.
            for j in 0..3{
                let k=if reverse{2-j}else{j};call(engines[(sample+k)%3],s,&steps,sample);
            }
        }
        // Ensaio separado de latência instrumentada (não contamina os lotes).
        if ["steady_1","steady_64","steady_1024","steady_4096","cluster_expiry","frequent_fire","dense_refractory","sparse"].contains(&s.name){
            phase_run::<Uint>("incremental",s,&steps);phase_run::<TreeScan>("tree_scan",s,&steps);phase_run::<Flat>("flat_scan",s,&steps);
        }
    }
}
