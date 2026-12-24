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

