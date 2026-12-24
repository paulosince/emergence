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

