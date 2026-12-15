//! T19: bancada dimensional. Não é módulo operacional nem escolha de quantum.
use std::{hint::black_box,io::{self,BufRead},time::Instant};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Fault{Invalid,Intermediate,Range}
#[derive(Clone,Copy,Debug)] struct Case{d:u128,unit:u128,vn:u128,vd:u128,tps:u128}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct Rounds{floor:u128,near:u128,ceil:u128}
fn valid(c:Case)->bool{
 c.vn!=0&&c.vd!=0&&[1,1000,1000000,1000000000,1000000000000].contains(&c.unit)
 &&[1000000000,1000000000000,1000000000000000,1000000000000000000].contains(&c.tps)
}
fn gcd(mut a:u128,mut b:u128)->u128{while b!=0{let r=a%b;a=b;b=r}a}
fn reduce(mut n:[u128;3],mut d:[u128;2])->Result<(u128,u128),Fault>{
 for a in &mut n{for b in &mut d{let g=gcd(*a,*b);if g>1{*a/=g;*b/=g;}}}
 let n=n.into_iter().try_fold(1u128,|x,y|x.checked_mul(y).ok_or(Fault::Intermediate))?;
 let d=d.into_iter().try_fold(1u128,|x,y|x.checked_mul(y).ok_or(Fault::Intermediate))?;
 Ok((n,d))
}
fn ratio(c:Case)->Result<(u128,u128),Fault>{
 if !valid(c){return Err(Fault::Invalid)}
 if c.d==0{return Ok((0,1))}
 // Via comum sem gcd; fallback reduz fatores antes da multiplicação.
 if let (Some(n),Some(d))=(c.d.checked_mul(c.vd).and_then(|x|x.checked_mul(c.tps)),c.unit.checked_mul(c.vn)){return Ok((n,d))}
 reduce([c.d,c.vd,c.tps],[c.unit,c.vn])
}
fn rounds(n:u128,d:u128)->Result<Rounds,Fault>{
 let q=n/d;let r=n%d;
 let ceil=q.checked_add(u128::from(r!=0)).ok_or(Fault::Range)?;
 // Não calcular 2*r: poderia transbordar; empate arredonda para par.
 let up=r>d-r||(r==d-r&&q%2==1);
 let near=q.checked_add(u128::from(up)).ok_or(Fault::Range)?;
 Ok(Rounds{floor:q,near,ceil})
}
fn exact(c:Case)->Result<Rounds,Fault>{let(n,d)=ratio(c)?;rounds(n,d)}
fn ceiling(c:Case)->Result<u128,Fault>{let(n,d)=ratio(c)?;let q=n/d;let r=n%d;q.checked_add(u128::from(r!=0)).ok_or(Fault::Range)}
#[derive(Clone,Copy,Debug)]struct Prepared{n:u128,d:u128}
fn prepare(c:Case)->Result<Prepared,Fault>{
 if !valid(c){return Err(Fault::Invalid)}
 let(n,d)=reduce([1,c.vd,c.tps],[c.unit,c.vn])?;Ok(Prepared{n,d})
}
fn prepared_ceil(p:Prepared,len:u128)->Result<u128,Fault>{
 if let Some(n)=len.checked_mul(p.n){let q=n/p.d;let r=n%p.d;return q.checked_add(u128::from(r!=0)).ok_or(Fault::Range)}
 let g=gcd(len,p.d);let n=(len/g).checked_mul(p.n).ok_or(Fault::Intermediate)?;let d=p.d/g;
 let q=n/d;let r=n%d;q.checked_add(u128::from(r!=0)).ok_or(Fault::Range)
}
fn f64_ceil(c:Case)->Result<u128,Fault>{
 if !valid(c){return Err(Fault::Invalid)}
 let q=((c.d as f64/c.unit as f64)/(c.vn as f64/c.vd as f64)*c.tps as f64).ceil();
 // Rejeitar antes do cast: em Rust cast fora do intervalo saturaria silenciosamente.
 if !q.is_finite()||q<0.0||q>=2.0f64.powi(128){return Err(Fault::Range)}
 Ok(q as u128)
}
// Um atraso zero matemático não autoriza uma interação sem percurso.
// Esta função hipotética de entrega aceita apenas atraso estritamente positivo.
fn arrival(t:u128,delay:u128,max:u128)->Result<u128,Fault>{
 if delay==0||t>max{return Err(Fault::Invalid)}
 t.checked_add(delay).filter(|&x|x<=max).ok_or(Fault::Range)
}
fn fmt(r:Result<u128,Fault>)->String{match r{Ok(v)=>v.to_string(),Err(f)=>format!("ERR_{f:?}")}}
fn checks(){
 assert!(matches!(arrival(0,0,u64::MAX as u128),Err(Fault::Invalid)));
 assert_eq!(arrival(u64::MAX as u128-1,1,u64::MAX as u128),Ok(u64::MAX as u128));
 assert_eq!(arrival(u64::MAX as u128,1,u64::MAX as u128),Err(Fault::Range));
 assert_eq!(arrival(u128::MAX-1,1,u128::MAX),Ok(u128::MAX));
 assert_eq!(arrival(u128::MAX,1,u128::MAX),Err(Fault::Range));
 assert!("-1".parse::<u128>().is_err());assert!(u128::try_from(-1i128).is_err());
 assert_eq!(rounds(1,2).unwrap(),Rounds{floor:0,near:0,ceil:1});
 assert_eq!(rounds(3,2).unwrap(),Rounds{floor:1,near:2,ceil:2});
 assert_eq!(rounds(u128::MAX,u128::MAX).unwrap(),Rounds{floor:1,near:1,ceil:1});
 println!("BOUNDARY,ok");
}
fn verify(){
 checks();
 for l in io::stdin().lock().lines(){
  let l=l.unwrap();let a:Vec<_>=l.split(',').collect();
  let n=|i:usize|a[i].parse::<u128>().unwrap();
  let c=Case{d:n(1),unit:n(2),vn:n(3),vd:n(4),tps:n(5)};
  let p=prepare(c).and_then(|p|prepared_ceil(p,c.d));
  let f=f64_ceil(c);
  match exact(c){
   Ok(r)=>{
    if c.d>0{assert!(r.ceil>0)}
    assert_eq!(ceiling(c),Ok(r.ceil));
    if let Ok(p)=p{assert_eq!(p,r.ceil)}
    println!("CASE,{},{},{},{},{},{}",a[0],r.floor,r.near,r.ceil,fmt(p),fmt(f))
   }
   Err(e)=>println!("CASE,{},ERR_{e:?},-,-,{},{}",a[0],fmt(p),fmt(f))
  }
 }
}
struct Work{cs:Vec<Case>,ps:Vec<Prepared>,name:&'static str}
fn work(name:&'static str,kind:u8)->Work{
 let mut seed=0x91f3e527u64;let mut cs=vec![];
 for i in 0..16384u128{
  seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
  let d=1+(seed>>16)as u128%1_000_000_000u128;
  let (unit,vn,vd,tps)=match kind{
   0=>(1_000_000,4,5,1_000_000_000), // um; velocidade instrumental 4/5 m/s
   1=>(1_000_000_000_000,17+i%41,1+i%17,1_000_000_000_000_000_000), // ps de comprimento, as de tempo
   2=>(1_000_000_000,1_000_000+i%17,1,1_000_000_000_000),
   _=>unreachable!()
  };
  cs.push(Case{d,unit,vn,vd,tps});
 }
 let ps=cs.iter().map(|&c|prepare(c).unwrap()).collect::<Vec<_>>();
 let mut mismatches=0;let mut early=0;let mut late=0;let mut zero=0;
 for(&c,&p)in cs.iter().zip(&ps){
   let e=ceiling(c).unwrap();let f=f64_ceil(c).unwrap();assert_eq!(prepared_ceil(p,c.d),Ok(e));
   mismatches+=usize::from(e!=f);early+=usize::from(f<e);late+=usize::from(f>e);zero+=usize::from(f==0&&c.d>0);
 }
 println!("WORK,{name},{},{mismatches},{early},{late},{zero}",cs.len());
 Work{cs,ps,name}
}
fn calc(w:&Work,mode:&str)->u128{
 let mut sum=0u128;
 // Mesmo loop por entrada; Prepared inclui leitura do fator externo precomputado.
 match mode{
  "exact_dynamic"=>for &c in black_box(&w.cs){sum=sum.wrapping_add(black_box(ceiling(black_box(c)).unwrap()));},
  "exact_prepared"=>for (&c,&p) in black_box(&w.cs).iter().zip(black_box(&w.ps)){sum=sum.wrapping_add(black_box(prepared_ceil(black_box(p),black_box(c.d)).unwrap()));},
  "float64"=>for &c in black_box(&w.cs){sum=sum.wrapping_add(black_box(f64_ceil(black_box(c)).unwrap()));},
  _=>panic!(),
 }
 black_box(sum)
}
fn bench(reverse:bool){
 let modes=["exact_dynamic","exact_prepared","float64"];
 for w in [work("fixed",0),work("variable",1),work("fast",2)]{
  for mode in modes{black_box(calc(&w,mode));}
  for s in 0..11{
   for j in 0..3{
    let k=if reverse{2-j}else{j};let mode=modes[(s+k)%3];let reps=32;
    let st=Instant::now();let mut sum=0u128;
    for _ in 0..reps{sum=sum.wrapping_add(calc(&w,mode))}
    println!("SAMPLE,{},{mode},{s},{reps},{},{},{sum}",w.name,w.cs.len(),st.elapsed().as_nanos());
   }
  }
 }
}
fn use_group(cs:&[Case],group:usize,prepared:bool)->u128{
 let mut sum=0u128;
 if prepared{
  for batch in black_box(cs).chunks(group){
   let p=prepare(black_box(batch[0])).unwrap();
   for &c in batch{sum=sum.wrapping_add(black_box(prepared_ceil(black_box(p),black_box(c.d)).unwrap()));}
  }
 }else{
  for &c in black_box(cs){sum=sum.wrapping_add(black_box(ceiling(black_box(c)).unwrap()));}
 }
 black_box(sum)
}
fn main(){
 for reuse in [1usize,4,16,64,256,1024]{
  let mut seed=0x19250103u64;let mut cs=vec![];
  for i in 0..16384usize{
   seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
   let g=(i/reuse)as u128;
   cs.push(Case{d:1+(seed>>16)as u128%1_000_000_000,unit:1_000_000_000_000,vn:17+g%41,vd:1+g%17,tps:1_000_000_000_000_000_000});
  }
  for b in cs.chunks(reuse){
   let p=prepare(b[0]).unwrap();
   for &c in b{
    assert_eq!((c.unit,c.vn,c.vd,c.tps),(b[0].unit,b[0].vn,b[0].vd,b[0].tps));
    assert_eq!(prepared_ceil(p,c.d),ceiling(c));
   }
  }
  assert_eq!(use_group(&cs,reuse,false),use_group(&cs,reuse,true));
  for sample in 0..11{
   for j in 0..2{
    let pre=(sample+j)%2==1;
    let start=Instant::now();let mut sum=0u128;let reps=32;
    for _ in 0..reps{sum=sum.wrapping_add(use_group(black_box(&cs),reuse,pre));}
    let elapsed=start.elapsed().as_nanos();
    println!("REUSE,{reuse},{sample},{pre},{reps},{},{elapsed},{sum}",cs.len());
   }
  }
 }
}

