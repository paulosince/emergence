// T21: predicados geométricos locais; somente bancada, não altera o motor.
use std::{cmp::Ordering,fs,env,hint::black_box,time::Instant};
type P=[i64;3];type I=[i128;3];type F=[f64;3];
#[derive(Clone)]struct Case {name:String,profile:String,scale:i64,pad:i64,p:[P;4]}
type R<T>=Result<T,()>;
fn add(a:i128,b:i128)->R<i128>{a.checked_add(b).ok_or(())}
fn sub(a:i128,b:i128)->R<i128>{a.checked_sub(b).ok_or(())}
fn mul(a:i128,b:i128)->R<i128>{a.checked_mul(b).ok_or(())}
fn diff(a:P,b:P)->I{[a[0] as i128-b[0] as i128,a[1] as i128-b[1] as i128,a[2] as i128-b[2] as i128]}
fn dot(a:I,b:I)->R<i128>{add(add(mul(a[0],b[0])?,mul(a[1],b[1])?)?,mul(a[2],b[2])?)}
fn cross(a:I,b:I)->R<I>{Ok([sub(mul(a[1],b[2])?,mul(a[2],b[1])?)?,sub(mul(a[2],b[0])?,mul(a[0],b[2])?)?,sub(mul(a[0],b[1])?,mul(a[1],b[0])?)?])}
fn sq(a:i128)->R<i128>{mul(a,a)}
fn point_segment(p:P,a:P,b:P,r2:i128)->R<Ordering>{
    let v=diff(b,a);let q=diff(p,a);let vv=dot(v,v)?;let qv=dot(q,v)?;
    if qv<=0||vv==0{return Ok(dot(q,q)?.cmp(&r2))}
    if qv>=vv{let z=diff(p,b);return Ok(dot(z,z)?.cmp(&r2))}
    // use cross product (squared norm) / vv, no division or sqrt
    let c=cross(q,v)?;
    Ok(dot(c,c)?.cmp(&mul(r2,vv)?))
}
fn exact(p:[P;4],pad:i64)->R<Ordering>{
    if pad<0{return Err(())}
    let [a,b,c,d]=p;let r2=sq(pad as i128)?;
    let mut best=Ordering::Greater;
    for (p,q,s) in [(a,c,d),(b,c,d),(c,a,b),(d,a,b)]{
        best=best.min(point_segment(p,q,s,r2)?);
        if best==Ordering::Less{return Ok(best)}
    }
    let v=diff(b,a);let w=diff(d,c);let r=diff(a,c);
    let n=cross(v,w)?;let det=dot(n,n)?;
    if det!=0 {
        let aa=dot(v,v)?;let bb=dot(v,w)?;let cc=dot(w,w)?;
        let dd=dot(v,r)?;let ee=dot(w,r)?;
        let s=sub(mul(bb,ee)?,mul(cc,dd)?)?;
        let t=sub(mul(aa,ee)?,mul(bb,dd)?)?;
        if s>=0&&s<=det&&t>=0&&t<=det {
            let h=dot(r,n)?;
            best=best.min(sq(h)?.cmp(&mul(r2,det)?));
        }
    }
    Ok(best)
}
fn aabb(p:[P;4],pad:i64)->R<bool>{
    if pad<0{return Err(())}let [a,b,c,d]=p;let pad=pad as i128;
    Ok((0..3).all(|i|(a[i].min(b[i]) as i128)<=c[i].max(d[i]) as i128+pad && (c[i].min(d[i]) as i128)<=a[i].max(b[i]) as i128+pad))
}
fn subf(a:F,b:F)->F{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn dotf(a:F,b:F)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn crossf(a:F,b:F)->F{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn ord(a:f64,b:f64)->Option<Ordering>{a.partial_cmp(&b)}
fn segf(p:F,a:F,b:F,r2:f64)->Option<Ordering>{
    let v=subf(b,a);let q=subf(p,a);let vv=dotf(v,v);let qv=dotf(q,v);
    if qv<=0.||vv==0.{return ord(dotf(q,q),r2)}
    if qv>=vv{let z=subf(p,b);return ord(dotf(z,z),r2)}
    let c=crossf(q,v);ord(dotf(c,c),r2*vv)
}
fn algebra(p:[F;4],pad:f64)->Option<Ordering>{
    let [a,b,c,d]=p;let r2=pad*pad;let mut best=Ordering::Greater;
    for (p,q,s) in [(a,c,d),(b,c,d),(c,a,b),(d,a,b)]{
        best=best.min(segf(p,q,s,r2)?);if best==Ordering::Less{return Some(best)}
    }
    let v=subf(b,a);let w=subf(d,c);let r=subf(a,c);
    let n=crossf(v,w);let det=dotf(n,n);
    if det!=0.{
        let aa=dotf(v,v);let bb=dotf(v,w);let cc=dotf(w,w);
        let dd=dotf(v,r);let ee=dotf(w,r);
        let s=bb*ee-cc*dd;let t=aa*ee-bb*dd;
        if s>=0.&&s<=det&&t>=0.&&t<=det{let h=dotf(r,n);best=best.min(ord(h*h,r2*det)?);}
    }
    Some(best)
}
// Port T04: the same formula and absolute determinant cutoff as V20.4.
fn historical(p:[F;4],epsilon:f64)->f64{
    let [a,b,c,d]=p;let v=subf(b,a);let w=subf(d,c);let r=subf(a,c);
    let aa=dotf(v,v);let bb=dotf(v,w);let cc=dotf(w,w);let dd=dotf(v,r);let ee=dotf(w,r);
    let sq=|x:f64|x*x;let cl=|x:f64|x.min(1.).max(0.);
    let f=|s:f64,t:f64|sq(r[0]+s*v[0]-t*w[0])+sq(r[1]+s*v[1]-t*w[1])+sq(r[2]+s*v[2]-t*w[2]);
    let mut best=f(0.,cl(if cc!=0.{ee/cc}else{0.})).min(f(1.,cl(if cc!=0.{(ee+bb)/cc}else{0.}))).min(f(cl(if aa!=0.{-dd/aa}else{0.}),0.)).min(f(cl(if aa!=0.{(bb-dd)/aa}else{0.}),1.));
    let det=aa*cc-bb*bb;
    if det>epsilon{
        let s=(bb*ee-cc*dd)/det;let t=(aa*ee-bb*dd)/det;
        if (0. ..=1.).contains(&s)&&(0. ..=1.).contains(&t){best=best.min(f(s,t));}
    }best
}
fn aabbf(p:[F;4],pad:f64)->bool{
    let [a,b,c,d]=p;(0..3).all(|i|a[i].min(b[i])<=c[i].max(d[i])+pad&&c[i].min(d[i])<=a[i].max(b[i])+pad)
}
fn float(c:&Case)->([F;4],f64){(c.p.map(|p|p.map(|x|x as f64/c.scale as f64)),c.pad as f64/c.scale as f64)}
fn read(path:&str)->Vec<Case>{
    fs::read_to_string(path).unwrap().lines().map(|l|{let p:Vec<_>=l.split(',').collect();assert_eq!(p.len(),16);
        let mut coords=[[0;3];4];for i in 0..12{coords[i/3][i%3]=p[4+i].parse().unwrap();}
        Case{name:p[0].into(),profile:p[1].into(),scale:p[2].parse().unwrap(),pad:p[3].parse().unwrap(),p:coords}
    }).collect()
}
fn n(o:Ordering)->i8{match o{Ordering::Less=>-1,Ordering::Equal=>0,Ordering::Greater=>1}}
fn trace(c:&Case){
    let (p,r)=float(c);let x=exact(c.p,c.pad).map(n).map_or(9,|x|x);
    let a=aabb(c.p,c.pad).map(|x|x as i8).unwrap_or(9);let b=aabbf(p,r) as i8;
    let h=historical(p,1e-12);let z=historical(p,0.);
    let alg=algebra(p,r).map(n).unwrap_or(9);
    println!("{},{},{},{},{},{},{},{},{}",c.name,x,a,b,h.to_bits(),z.to_bits(),n(h.partial_cmp(&(r*r)).unwrap()),n(z.partial_cmp(&(r*r)).unwrap()),alg);
}
fn bench(cases:&[Case],reverse:bool){
    for scale in [1,1000,1000000]{
        for profile in ["point","parallel","cross","random"]{
            let selected:Vec<_>=cases.iter().filter(|c|c.scale==scale&&c.profile==profile).filter_map(|c|{
                let (p,r)=float(c);let a=exact(c.p,c.pad).ok()?;
                let b=historical(p,1e-12)<r*r;
                let d=algebra(p,r)?==Ordering::Less;
                if (a==Ordering::Less)==b&&b==d&&aabb(c.p,c.pad).ok()?==aabbf(p,r){Some((c.p,c.pad,p,r,b))}else{None}
            }).collect();
            let total=cases.iter().filter(|c|c.scale==scale&&c.profile==profile).count();
            if selected.is_empty(){continue}
            let inputs_i:Vec<_>=selected.iter().map(|s|(s.0,s.1)).collect();
            let inputs_f:Vec<_>=selected.iter().map(|s|(s.2,s.3)).collect();
            let expected=selected.iter().filter(|s|s.4).count() as u64;let repeat=1000u64;
            for rep in 0..9{
                let order=if ((rep%2)==0)^reverse{["int","algebra","historical"]}else{["historical","algebra","int"]};
                for kind in order{
                    let start=Instant::now();let mut count=0u64;
                    for _ in 0..repeat{
                        match kind{
                            "int"=>for &(p,r) in &inputs_i{count+=u64::from(black_box(exact(black_box(p),r).unwrap())==Ordering::Less);},
                            "algebra"=>for &(p,r) in &inputs_f{count+=u64::from(black_box(algebra(black_box(p),r).unwrap())==Ordering::Less);},
                            _=>for &(p,r) in &inputs_f{count+=u64::from(black_box(historical(black_box(p),1e-12))<r*r);}
                        }
                    }
                    let ns=start.elapsed().as_nanos();assert_eq!(count,expected*repeat);
                    println!("{},{},{},{},{},{},{},{},{}",profile,scale,kind,rep,selected.len(),total,selected.len() as u64*repeat,ns,count);
                }
            }
        }
    }
}
fn original_main(){
    let args:Vec<_>=env::args().collect();let cases=read(&args[2]);
    if args[1]=="trace"{println!("case,exact,aabb_int,aabb_float,hist_bits,noepsilon_bits,hist_cmp,noepsilon_cmp,alg_cmp");for c in &cases{trace(c);}}
    else{println!("profile,scale,kind,rep,eligible,total,ops,ns,count");bench(&cases,args.get(3).is_some_and(|s|s=="reverse"))}
}
