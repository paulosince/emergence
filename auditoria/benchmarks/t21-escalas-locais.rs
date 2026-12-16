//! Complemento T21: coordenadas dimensionadas e predicados locais com limites provados.
//! Cópia do T21 incluída pela bancada, sem modificação do componente original.
include!("original.rs");
// D = max(span de cada eixo, pad). Todas as diferenças <= D.
// |dot|<=3D²; |cross_i|<=2D²; dot(cross,cross)<=12D⁴;
// numeradores de parâmetros <=18D⁴; |triple|<=6D³;
// triple²<=36D⁶, pad²*det<=12D⁶. D=512 e D=1e6 cabem em i64/i128.
// Operações normais APENAS após prova de faixa. Build controle overflow-checks=yes.
macro_rules! kernel {
    ($m:ident,$t:ty) => {mod $m {
        use std::cmp::Ordering;
        type P=[$t;3];
        #[inline] fn sub(a:P,b:P)->P{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
        #[inline] fn dot(a:P,b:P)->$t{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
        #[inline] fn cross(a:P,b:P)->P{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
        #[inline] fn ps(p:P,a:P,b:P,r2:$t)->Ordering{
            let v=sub(b,a);let q=sub(p,a);let vv=dot(v,v);let qv=dot(q,v);
            if qv<=0||vv==0{return dot(q,q).cmp(&r2)}
            if qv>=vv{let z=sub(p,b);return dot(z,z).cmp(&r2)}
            let c=cross(q,v);dot(c,c).cmp(&(r2*vv))
        }
        pub fn pred(p:[P;4],rad:$t)->Ordering{
            let [a,b,c,d]=p;let r2=rad*rad;let mut best=Ordering::Greater;
            for (p,q,s) in [(a,c,d),(b,c,d),(c,a,b),(d,a,b)]{
                best=best.min(ps(p,q,s,r2));if best==Ordering::Less{return best}
            }
            let v=sub(b,a);let w=sub(d,c);let r=sub(a,c);
            let n=cross(v,w);let det=dot(n,n);
            if det!=0 {
                let aa=dot(v,v);let bb=dot(v,w);let cc=dot(w,w);let dd=dot(v,r);let ee=dot(w,r);
                let s=bb*ee-cc*dd;let t=aa*ee-bb*dd;
                if s>=0&&s<=det&&t>=0&&t<=det{
                    let h=dot(r,n);best=best.min((h*h).cmp(&(r2*det)));
                }
            }best
        }
    }}
}
kernel!(k64,i64);kernel!(k128,i128);
#[derive(Clone,Copy)]enum Prepared{N64([P;4],i64),N128([[i128;3];4],i128),Checked([P;4],i64)}
impl Prepared{
    fn kind(self)->u8{match self{Self::N64(..)=>64,Self::N128(..)=>128,Self::Checked(..)=>0}}
    fn eval(self)->R<Ordering>{match self{Self::N64(p,r)=>Ok(k64::pred(p,r)),Self::N128(p,r)=>Ok(k128::pred(p,r)),Self::Checked(p,r)=>exact(p,r)}}
}
fn prepare(p:[P;4],r:i64)->R<Prepared>{
    if r<0{return Err(())}
    let mut low=p[0];let mut high=p[0];
    for a in &p[1..]{for i in 0..3{low[i]=low[i].min(a[i]);high[i]=high[i].max(a[i]);}}
    // i128 subtraction exact for any i64 endpoints. Local D includes radius.
    let mut d=r as i128;
    for i in 0..3{d=d.max(high[i] as i128-low[i] as i128);}
    if d<=512{
        // Difference is 0..512, so i64 subtraction cannot overflow.
        Ok(Prepared::N64(p.map(|q|[q[0]-low[0],q[1]-low[1],q[2]-low[2]]),r))
    }else if d<=1_000_000{
        Ok(Prepared::N128(p.map(|q|diff(q,low)),r as i128))
    }else{Ok(Prepared::Checked(p,r))}
}
fn trace_all(cases:&[Case]){
    println!("case,width,checked,bounded,aabb_int,float_ticks,float_um,float_aabb");
    for c in cases{
        let pr=prepare(c.p,c.pad).unwrap();
        let a=exact(c.p,c.pad).map(n).unwrap_or(9);
        let b=pr.eval().map(n).unwrap_or(9);
        let (p,r)=float(c);
        let t=c.p.map(|q|q.map(|x|x as f64));
        let v=algebra(t,c.pad as f64).map(n).unwrap_or(9);
        let f=algebra(p,r).map(n).unwrap_or(9);
        println!("{},{},{},{},{},{},{},{}",c.name,pr.kind(),a,b,aabb(c.p,c.pad).unwrap() as u8,v,f,aabbf(p,r) as u8);
    }
}
fn perf(cases:&[Case],reverse:bool){
    for scale in [1,10,100,1000]{
        for profile in ["points","parallel","cross","random","large"]{
            let full:Vec<_>=cases.iter().filter(|c|c.scale==scale&&c.profile==profile).collect();
            if full.is_empty(){continue}
            let mut a=Vec::new();let mut b=Vec::new();let mut pr=Vec::new();let mut outcomes=0u64;let mut n64=0;
            // Exact decision tested outside the timer; float uses same integer coordinate values converted to f64.
            for c in &full{
                let p=prepare(c.p,c.pad).unwrap();
                let q=c.p.map(|x|x.map(|y|y as f64));let rad=c.pad as f64;
                if let (Ok(x),Some(y))=(p.eval(),algebra(q,rad)){
                    if x==y&&exact(c.p,c.pad).ok()==Some(x){
                        outcomes+=u64::from(x==Ordering::Less);
                        if p.kind()==64{n64+=1}
                        a.push((c.p,c.pad));b.push((q,rad));pr.push(p);
                    }
                }
            }
            if a.is_empty(){continue}
            let loops=1000u64;let expected=outcomes*loops;
            for rep in 0..9{
                let order=if ((rep%2)==0)^reverse{["checked","bounded","prepared","float"]}else{["float","prepared","bounded","checked"]};
                for kind in order{
                    let mut count=0u64;let start=Instant::now();
                    for _ in 0..loops{
                        match kind{
                            "checked"=>for &(p,r) in &a{count+=u64::from(black_box(exact(black_box(p),r).unwrap())==Ordering::Less);},
                            "bounded"=>for &(p,r) in &a{count+=u64::from(black_box(prepare(black_box(p),r).unwrap().eval().unwrap())==Ordering::Less);},
                            "prepared"=>for &p in &pr{count+=u64::from(black_box(black_box(p).eval().unwrap())==Ordering::Less);},
                            _=>for &(p,r) in &b{count+=u64::from(black_box(algebra(black_box(p),r).unwrap())==Ordering::Less);}
                        }
                    }
                    let ns=start.elapsed().as_nanos();assert_eq!(count,expected);
                    println!("{},{},{},{},{},{},{},{},{},{}",profile,scale,kind,rep,a.len(),full.len(),n64,a.len() as u64*loops,ns,count);
                }
            }
        }
    }
}
fn main(){
    let args:Vec<_>=env::args().collect();let cases=read(&args[2]);
    if args[1]=="trace"{trace_all(&cases);}
    else{println!("profile,scale,kind,rep,eligible,total,n64,ops,ns,count");perf(&cases,args.get(3).is_some_and(|s|s=="reverse"));}
}
