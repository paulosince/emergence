//! T22: compilador e substratos — variantes Float64 explícitas e custo por build.
//! Bancada; não altera motor, fontes T19–T21, parâmetros nem versões publicadas.
//! Inclui `escalas.rs` (= t21-escalas-locais.rs com `main` renomeado), que inclui
//! `original.rs` (= t21-geometria.rs com `main` renomeado), como nos workflows T21.
include!("escalas.rs");

// Variantes do predicado algébrico Float64 do T21 (`algebra`). Mesma fórmula; muda só
// a forma de arredondar os produtos internos:
//  base: a0*b0+a1*b1+a2*b2 (esquerda p/ direita), x*y-z*w — deve coincidir bit a bit com `algebra`.
//  fma : produtos fundidos explícitos (`mul_add`, um arredondamento por par produto+soma).
//  rev : associação invertida do produto escalar (a2*b2+a1*b1+a0*b0).
// Rust não funde nem reassocia Float64 sozinho (sem fast-math); por isso a variação é explícita.
macro_rules! fvar {
    ($m:ident, $dot:expr, $cross:expr, $dif:expr) => { mod $m {
        use std::cmp::Ordering; type F=[f64;3];
        #[inline] fn sub(a:F,b:F)->F{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
        #[inline] fn dot(a:F,b:F)->f64{($dot)(a,b)}
        #[inline] fn cross(a:F,b:F)->F{($cross)(a,b)}
        #[inline] fn dif(x:f64,y:f64,z:f64,w:f64)->f64{($dif)(x,y,z,w)}
        #[inline] fn ord(a:f64,b:f64)->Option<Ordering>{a.partial_cmp(&b)}
        #[inline] fn seg(p:F,a:F,b:F,r2:f64)->Option<Ordering>{
            let v=sub(b,a);let q=sub(p,a);let vv=dot(v,v);let qv=dot(q,v);
            if qv<=0.||vv==0.{return ord(dot(q,q),r2)}
            if qv>=vv{let z=sub(p,b);return ord(dot(z,z),r2)}
            let c=cross(q,v);ord(dot(c,c),r2*vv)
        }
        pub fn pred(p:[F;4],pad:f64)->Option<Ordering>{
            let [a,b,c,d]=p;let r2=pad*pad;let mut best=Ordering::Greater;
            for (p,q,s) in [(a,c,d),(b,c,d),(c,a,b),(d,a,b)]{
                best=best.min(seg(p,q,s,r2)?);if best==Ordering::Less{return Some(best)}
            }
            let v=sub(b,a);let w=sub(d,c);let r=sub(a,c);
            let n=cross(v,w);let det=dot(n,n);
            if det!=0.{
                let aa=dot(v,v);let bb=dot(v,w);let cc=dot(w,w);
                let dd=dot(v,r);let ee=dot(w,r);
                let s=dif(bb,ee,cc,dd);let t=dif(aa,ee,bb,dd);
                if s>=0.&&s<=det&&t>=0.&&t<=det{let h=dot(r,n);best=best.min(ord(h*h,r2*det)?);}
            }
            Some(best)
        }
    }}
}
fvar!(fbase,
    |a:F,b:F|a[0]*b[0]+a[1]*b[1]+a[2]*b[2],
    |a:F,b:F|[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],
    |x:f64,y:f64,z:f64,w:f64|x*y-z*w);
fvar!(ffma,
    |a:F,b:F|a[0].mul_add(b[0],a[1].mul_add(b[1],a[2]*b[2])),
    |a:F,b:F|[a[1].mul_add(b[2],-(a[2]*b[1])),a[2].mul_add(b[0],-(a[0]*b[2])),a[0].mul_add(b[1],-(a[1]*b[0]))],
    |x:f64,y:f64,z:f64,w:f64|x.mul_add(y,-(z*w)));
fvar!(frev,
    |a:F,b:F|a[2]*b[2]+a[1]*b[1]+a[0]*b[0],
    |a:F,b:F|[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],
    |x:f64,y:f64,z:f64,w:f64|x*y-z*w);

fn ticks(c:&Case)->([F;4],f64){(c.p.map(|q|q.map(|x|x as f64)),c.pad as f64)}
fn code(o:Option<Ordering>)->i8{o.map(n).unwrap_or(9)}

// Trace geométrico: decisão ternária de cada variante, em ticks (como o Float64 de T21-escalas/100 pm)
// e em µm (conversão de T21 original). `orig` é a função `algebra` original, para provar base == orig.
fn geo_trace(cases:&[Case]){
    println!("case,exact,ticks_orig,ticks_base,ticks_fma,ticks_rev,um_orig,um_base,um_fma,um_rev");
    for c in cases{
        let x=exact(c.p,c.pad).map(n).unwrap_or(9);
        let (t,tr)=ticks(c);let (u,ur)=float(c);
        let row=[algebra(t,tr),fbase::pred(t,tr),ffma::pred(t,tr),frev::pred(t,tr),
                 algebra(u,ur),fbase::pred(u,ur),ffma::pred(u,ur),frev::pred(u,ur)].map(code);
        assert_eq!(row[0],row[1],"base != algebra (ticks) {}",c.name);
        assert_eq!(row[4],row[5],"base != algebra (um) {}",c.name);
        println!("{},{},{},{},{},{},{},{},{},{}",c.name,x,row[0],row[1],row[2],row[3],row[4],row[5],row[6],row[7]);
    }
}

// ---- Somas: ordem de redução, faixas (forma SIMD) e compensação ----
fn s_seq(x:&[f64])->f64{let mut s=0.0;for &v in x{s+=v}s}
fn s_rev(x:&[f64])->f64{let mut s=0.0;for &v in x.iter().rev(){s+=v}s}
fn s_pair(x:&[f64])->f64{match x.len(){0=>0.0,1=>x[0],n=>{let m=n/2;s_pair(&x[..m])+s_pair(&x[m..])}}}
fn s_lanes<const K:usize>(x:&[f64])->f64{
    let mut acc=[0.0f64;K];
    let mut ch=x.chunks_exact(K);
    for c in &mut ch{for j in 0..K{acc[j]+=c[j]}}
    for (j,&v) in ch.remainder().iter().enumerate(){acc[j]+=v}
    let mut s=0.0;for a in acc{s+=a}s
}
fn s_kahan(x:&[f64])->f64{let(mut s,mut c)=(0.0f64,0.0f64);for &v in x{let y=v-c;let t=s+y;c=(t-s)-y;s=t;}s}
fn s_sorted(x:&[f64])->f64{let mut v=x.to_vec();v.sort_by(f64::total_cmp);s_seq(&v)}
const SUMS:[(&str,fn(&[f64])->f64);7]=[("seq",s_seq),("rev",s_rev),("pairwise",s_pair),("lanes4",s_lanes::<4>),("lanes8",s_lanes::<8>),("kahan",s_kahan),("sorted",s_sorted)];

struct SumCase{name:String,scale:u64,thr:Vec<u64>,v:Vec<f64>}
fn read_sums(path:&str)->Vec<SumCase>{
    fs::read_to_string(path).unwrap().lines().map(|l|{
        let p:Vec<_>=l.split(',').collect();assert_eq!(p.len(),4);
        let scale:u64=p[1].parse().unwrap();
        // Mesma conversão do comparador Float64 de T20: inteiro -> f64, dividido pela escala -> f64.
        SumCase{name:p[0].into(),scale,thr:p[2].split(';').map(|s|s.parse().unwrap()).collect(),
            v:p[3].split(';').map(|s|s.parse::<u64>().unwrap() as f64/scale as f64).collect()}
    }).collect()
}
fn sum_trace(cs:&[SumCase]){
    println!("case,variant,bits,fire");
    for c in cs{
        for (k,f) in SUMS{
            let s=f(&c.v);
            let fire:String=c.thr.iter().map(|&t|if s>t as f64/c.scale as f64{'1'}else{'0'}).collect();
            println!("{},{},{},{}",c.name,k,s.to_bits(),fire);
        }
    }
}

// ---- Desempenho ----
fn geo_bench(cases:&[Case],reverse:bool){
    for scale in [1000i64,10000]{
        for group in ["local","wide"]{
            let local=["points","parallel","cross","random","large"];
            let full:Vec<_>=cases.iter().filter(|c|c.scale==scale&&if group=="wide"{c.profile.starts_with("wide_")}else{local.contains(&c.profile.as_str())}).collect();
            let mut a=Vec::new();let mut pr=Vec::new();let mut f=Vec::new();let mut expected=0u64;
            for c in &full{
                let (t,tr)=ticks(c);
                let x=match exact(c.p,c.pad){Ok(x)=>x,Err(_)=>continue};
                let p=match prepare(c.p,c.pad){Ok(p)=>p,Err(_)=>continue};
                if p.eval().ok()!=Some(x){continue}
                if [fbase::pred(t,tr),ffma::pred(t,tr),frev::pred(t,tr)].iter().any(|y|*y!=Some(x)){continue}
                expected+=u64::from(x==Ordering::Less);a.push((c.p,c.pad));pr.push(p);f.push((t,tr));
            }
            if a.is_empty(){continue}
            let loops=1000u64;let kinds=["checked","bounded","f_base","f_fma","f_rev"];
            for rep in 0..9usize{
                for j in 0..kinds.len(){
                    let k=if reverse{kinds.len()-1-j}else{j};let kind=kinds[(rep+k)%kinds.len()];
                    let mut count=0u64;let st=Instant::now();
                    for _ in 0..loops{match kind{
                        "checked"=>for &(p,r) in &a{count+=u64::from(black_box(exact(black_box(p),r).unwrap())==Ordering::Less);},
                        "bounded"=>for &(p,r) in &a{count+=u64::from(black_box(prepare(black_box(p),r).unwrap().eval().unwrap())==Ordering::Less);},
                        "f_base"=>for &(p,r) in &f{count+=u64::from(black_box(fbase::pred(black_box(p),r).unwrap())==Ordering::Less);},
                        "f_fma"=>for &(p,r) in &f{count+=u64::from(black_box(ffma::pred(black_box(p),r).unwrap())==Ordering::Less);},
                        _=>for &(p,r) in &f{count+=u64::from(black_box(frev::pred(black_box(p),r).unwrap())==Ordering::Less);},
                    }}
                    let ns=st.elapsed().as_nanos();assert_eq!(count,expected*loops);
                    println!("geo,{group},{scale},{kind},{rep},{},{},{},{ns}",a.len(),full.len(),a.len() as u64*loops);
                }
            }
        }
    }
}
fn sum_bench(reverse:bool){
    // Vetor fixo: 4096 magnitudes inteiras 1..=10^6 em escala 10^6 (LCG determinístico), convertidas antes do cronômetro.
    let mut seed=0x2222_5eedu64;let n=4096;let scale=1_000_000u64;
    let v:Vec<f64>=(0..n).map(|_|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);(1+(seed>>33)%scale) as f64/scale as f64}).collect();
    let kinds:Vec<_>=SUMS.iter().filter(|(k,_)|*k!="sorted").collect();
    let refs:Vec<u64>=kinds.iter().map(|(_,f)|f(&v).to_bits()).collect();
    let loops=2000u64;
    for rep in 0..9usize{
        for j in 0..kinds.len(){
            let k=if reverse{kinds.len()-1-j}else{j};let i=(rep+k)%kinds.len();let (name,f)=kinds[i];
            let st=Instant::now();let mut last=0u64;
            for _ in 0..loops{last=black_box(f(black_box(&v))).to_bits();}
            let ns=st.elapsed().as_nanos();assert_eq!(last,refs[i]);
            println!("sum,vec4096,{scale},{name},{rep},{n},{n},{},{ns}",n as u64*loops);
        }
    }
}
fn main(){
    let a:Vec<String>=env::args().collect();
    match a[1].as_str(){
        "geo-trace"=>geo_trace(&read(&a[2])),
        "sum-trace"=>sum_trace(&read_sums(&a[2])),
        "bench"=>{let rev=a.get(3).is_some_and(|s|s=="reverse");
            println!("part,group,scale,kind,rep,eligible,total,ops,ns");
            geo_bench(&read(&a[2]),rev);sum_bench(rev);}
        _=>panic!("modo desconhecido"),
    }
}
