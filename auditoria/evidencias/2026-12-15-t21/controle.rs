include!("original.rs");
fn gcd(mut a:i128,mut b:i128)->i128{
    while b!=0{let r=a%b;a=b;b=r;}a.abs()
}
fn rescue(p:[P;4],radius:i64)->R<Ordering>{
    // Eliminate global translation and divide only by the exact common divisor.
    // No rounding, no change in physical decision and no Float64 fallback.
    let local=p.map(|q|diff(q,p[0]));
    let mut g=radius as i128;
    for q in local{for x in q{g=gcd(g,x.abs());}}
    if g==0{g=1;}
    let mut q=[[0i64;3];4];
    for i in 0..4{for j in 0..3{q[i][j]=i64::try_from(local[i][j]/g).map_err(|_|())?;}}
    exact(q,i64::try_from(radius as i128/g).map_err(|_|())?)
}
fn alternate(){
    let cases=read("fixtures.csv");
    println!("case,direct,rescue");
    for c in &cases{
        let a=exact(c.p,c.pad);
        let b=rescue(c.p,c.pad);
        println!("{},{},{}",c.name,a.map(n).unwrap_or(9),b.map(n).unwrap_or(9));
    }
}
fn boxbench(){
    let cases=read("fixtures.csv");
    println!("scale,kind,rep,eligible,total,ops,ns,count");
    for scale in [1,1000,1000000]{
        let eligible:Vec<_>=cases.iter().filter(|c|c.scale==scale&&c.profile!="overflow").filter_map(|c|{
            let (p,r)=float(c);let i=aabb(c.p,c.pad).ok()?;
            if i==aabbf(p,r){Some((c.p,c.pad,p,r,i))}else{None}
        }).collect();
        let total=cases.iter().filter(|c|c.scale==scale&&c.profile!="overflow").count();
        let inputs_i:Vec<_>=eligible.iter().map(|x|(x.0,x.1)).collect();
        let inputs_f:Vec<_>=eligible.iter().map(|x|(x.2,x.3)).collect();
        let checksum=eligible.iter().filter(|x|x.4).count() as u64*1500;
        for rep in 0..11{
            let order=if rep%2==0{["int","float"]}else{["float","int"]};
            for kind in order{
                let mut sum=0u64;let start=Instant::now();
                for _ in 0..1500{if kind=="int"{
                    for &(p,r) in &inputs_i{sum+=u64::from(black_box(aabb(black_box(p),r).unwrap()));}
                }else{
                    for &(p,r) in &inputs_f{sum+=u64::from(black_box(aabbf(black_box(p),r)));}
                }}
                let ns=start.elapsed().as_nanos();assert_eq!(sum,checksum);
                println!("{},{},{},{},{},{},{},{}",scale,kind,rep,eligible.len(),total,eligible.len()*1500,ns,sum);
            }
        }
    }
}
fn main(){if env::args().nth(1).as_deref()==Some("box"){boxbench()}else{alternate()}}
