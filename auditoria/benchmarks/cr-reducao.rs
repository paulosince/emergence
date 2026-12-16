//! Protocolo T21/T22 §5 + continuidade §6 — Ensaio C: redução inteira de magnitudes e traço Uint.
//! Bancada; não altera o motor. Inclui `uint.rs` (auditoria/nucleo-local, sem modificação) como referência
//! do contrato T16/T17/T20. Execução somente no GitHub Actions.
//!
//! Reduções (todas exatas ou com erro de capacidade explícito; nenhuma converte capacidade em "não disparo"):
//!   seq_checked  u64 checked_add sequencial (o que uint.rs faz)            -> None se a soma passar de u64
//!   seq_u128     acumulador u128 (n < 2^64 parcelas nunca transborda)      -> None se o total passar de u64
//!   lanes4/8     4/8 acumuladores u128 independentes, junção ao final
//!   tree         pares recursivos (u128)
//!   split32      partes alta/baixa de 32 bits somadas em u64 (vetorizável): cada soma <= n(2^32-1) < 2^64
//!                para n <= 2^32 (provado; acima disso, erro de capacidade explícito); total = alta*2^32 + baixa (u128)
//!   threads_k    k fatias contíguas em threads de escopo, cada uma split32, junção u128 no fim
#[path="uint.rs"] mod uint;
use std::{env,fs,hint::black_box,time::Instant,collections::BTreeMap};

#[no_mangle] #[inline(never)] fn cr_seq_checked(v:&[u64])->Option<u64>{let mut s=0u64;for &x in v{s=s.checked_add(x)?;}Some(s)}
#[no_mangle] #[inline(never)] fn cr_seq_u128(v:&[u64])->u128{let mut s=0u128;for &x in v{s+=x as u128;}s}
#[no_mangle] #[inline(never)] fn cr_lanes4(v:&[u64])->u128{let mut a=[0u128;4];let c=v.chunks_exact(4);let r=c.remainder();
    for k in c{for i in 0..4{a[i]+=k[i] as u128;}}for (i,&x) in r.iter().enumerate(){a[i]+=x as u128;}a.iter().sum()}
#[no_mangle] #[inline(never)] fn cr_lanes8(v:&[u64])->u128{let mut a=[0u128;8];let c=v.chunks_exact(8);let r=c.remainder();
    for k in c{for i in 0..8{a[i]+=k[i] as u128;}}for (i,&x) in r.iter().enumerate(){a[i]+=x as u128;}a.iter().sum()}
#[no_mangle] #[inline(never)] fn cr_tree(v:&[u64])->u128{match v.len(){0=>0,1=>v[0] as u128,n=>{let m=n/2;cr_tree(&v[..m])+cr_tree(&v[m..])}}}
const SPLIT_MAX:usize=1usize<<32;
#[no_mangle] #[inline(never)] fn cr_split32(v:&[u64])->Option<u128>{
    if v.len()>SPLIT_MAX{return None} // fora do domínio provado: capacidade explícita
    let (mut lo,mut hi)=(0u64,0u64);for &x in v{lo=lo.wrapping_add(x&0xFFFF_FFFF);hi=hi.wrapping_add(x>>32);}
    Some(((hi as u128)<<32)+lo as u128) // wrapping não ocorre: cada soma <= len*(2^32-1) < 2^64
}
fn cr_threads(v:&[u64],k:usize)->Option<u128>{
    if k<=1||v.len()<k{return cr_split32(v)}
    let ch=v.len().div_ceil(k);
    std::thread::scope(|s|{
        let hs:Vec<_>=v.chunks(ch).map(|c|s.spawn(move||cr_split32(c))).collect();
        let mut t=0u128;for h in hs{t+=h.join().unwrap()?;}Some(t)
    })
}
fn to64(x:u128)->Option<u64>{u64::try_from(x).ok()}
// Resultado de cada método: Some(total) se cabe em u64 (capacidade do estado), None = capacidade insuficiente (explícito).
fn metodo(m:&str,v:&[u64])->Option<u64>{
    match m{"seq_checked"=>cr_seq_checked(v),"seq_u128"=>to64(cr_seq_u128(v)),"lanes4"=>to64(cr_lanes4(v)),"lanes8"=>to64(cr_lanes8(v)),
        "tree"=>to64(cr_tree(v)),"split32"=>cr_split32(v).and_then(to64),
        "threads2"=>cr_threads(v,2).and_then(to64),"threads4"=>cr_threads(v,4).and_then(to64),_=>panic!("{m}")}
}
const METODOS:[&str;8]=["seq_checked","seq_u128","lanes4","lanes8","tree","split32","threads2","threads4"];

// ---------------- C1: somas com limiar estrito (entradas T22 + extremos) ----------------
// Linha: nome;limiares(sep ;);valores(sep ;) -> imprime nome,método,total|CAP,decisões
fn somas(path:&str){
    println!("case,method,total,decisions");
    for l in fs::read_to_string(path).unwrap().lines(){
        let p:Vec<&str>=l.split(',').collect();
        let th:Vec<u64>=p[1].split(';').map(|x|x.parse().unwrap()).collect();
        let v:Vec<u64>=if p[2].is_empty(){vec![]}else{p[2].split(';').map(|x|x.parse().unwrap()).collect()};
        for m in METODOS{
            match metodo(m,&v){
                Some(s)=>println!("{},{m},{s},{}",p[0],th.iter().map(|&t|if s>t{"1"}else{"0"}).collect::<Vec<_>>().join(";")),
                None=>println!("{},{m},CAP,CAP",p[0]),
            }
        }
    }
}

// ---------------- C2: traço Uint (contrato T16/T17/T20) ----------------
// UintR: mesma semântica de uint.rs, com a soma do lote calculada por um método de redução escolhido e a
// contabilidade em u128 (expirações subtraídas, chegadas somadas; capacidade conferida no fim).
struct UintR{th:u64,refr:u64,last:Option<u64>,ru:Option<u64>,exp:BTreeMap<u64,Vec<(u64,u64)>>,sum:u64}
#[derive(Debug,PartialEq)] enum FR{Overflow,Invariant,Skipped}
impl UintR{
    fn step(&mut self,t:u64,arr:&[(u64,u64,u64)],m:&str)->Result<(u64,u64,bool,bool,Vec<u64>,Vec<u64>,Option<u64>),FR>{
        if let Some(nw)=self.next_wake(){if nw<t{return Err(FR::Skipped)}}
        let ex=self.exp.get(&t).cloned().unwrap_or_default();
        let exm:Vec<u64>=ex.iter().map(|a|a.1).collect();let arm:Vec<u64>=arr.iter().map(|a|a.2).collect();
        let es=metodo_u128(m,&exm).ok_or(FR::Overflow)?;let as_=metodo_u128(m,&arm).ok_or(FR::Overflow)?;
        let base=(self.sum as u128).checked_sub(es).ok_or(FR::Invariant)?;
        let integ=u64::try_from(base+as_).map_err(|_|FR::Overflow)?;
        for a in arr{t.checked_add(a.1).ok_or(FR::Overflow)?;}
        let released=self.ru==Some(t);let cur=if released{None}else{self.ru};
        let fired=cur.is_none()&&integ>self.th;
        let fut=if fired{Some(t.checked_add(self.refr).ok_or(FR::Overflow)?)}else{cur};
        self.exp.remove(&t);
        for a in arr{self.exp.entry(t+a.1).or_default().push((a.0,a.2));}
        let consumed:Vec<u64>=if fired{let c=self.exp.values().flatten().map(|a|a.0).collect();self.exp.clear();c}else{vec![]};
        self.sum=if fired{0}else{integ};self.ru=fut;self.last=Some(t);
        Ok((integ,self.sum,fired,released,ex.iter().map(|a|a.0).collect(),consumed,self.next_wake()))
    }
    fn next_wake(&self)->Option<u64>{match (self.exp.keys().next().copied(),self.ru){(Some(a),Some(b))=>Some(a.min(b)),(a,b)=>a.or(b)}}
}
fn metodo_u128(m:&str,v:&[u64])->Option<u128>{
    match m{"seq_checked"=>cr_seq_checked(v).map(|x|x as u128),"seq_u128"=>Some(cr_seq_u128(v)),"lanes4"=>Some(cr_lanes4(v)),
        "lanes8"=>Some(cr_lanes8(v)),"tree"=>Some(cr_tree(v)),"split32"=>cr_split32(v),
        _=>match m.strip_prefix("threads"){Some(k)=>cr_threads(v,k.parse().unwrap()),None=>panic!("método {m}")}}
}
fn ids(mut v:Vec<u64>)->String{v.sort_unstable();v.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(";")}
// Formato: C,nome,limiar,refratário,inicial(0=nenhum),passos ; A,t,id,duração,magnitude
struct Caso{nome:String,th:u64,refr:u64,ini:u64,passos:u64,arr:Vec<(u64,u64,u64,u64)>}
fn ler(path:&str)->Vec<Caso>{
    let mut v:Vec<Caso>=vec![];
    for l in fs::read_to_string(path).unwrap().lines(){let p:Vec<&str>=l.split(',').collect();
        match p[0]{"C"=>v.push(Caso{nome:p[1].into(),th:p[2].parse().unwrap(),refr:p[3].parse().unwrap(),ini:p[4].parse().unwrap(),passos:p[5].parse().unwrap(),arr:vec![]}),
            "A"=>v.last_mut().unwrap().arr.push((p[1].parse().unwrap(),p[2].parse().unwrap(),p[3].parse().unwrap(),p[4].parse().unwrap())),_=>panic!()}}
    v
}
fn tracos(path:&str){
    println!("case,impl,t,integrated,remaining,fired,released,next,expired,consumed");
    for c in ler(path){
        // Referência: uint.rs inalterado (lote do instante entregue de uma vez).
        let mut u=uint::Uint::new(uint::Config{threshold:c.th,refractory:c.refr},if c.ini==0{None}else{Some(c.ini)}).unwrap();
        for t in 0..c.passos{
            let a:Vec<uint::Arrival>=c.arr.iter().filter(|a|a.0==t).map(|a|uint::Arrival{id:a.1,origin:a.1,emission:a.1,branch:a.1,at:t,duration:a.2,magnitude:a.3}).collect();
            match u.step(t,&a){
                Ok(e)=>println!("{},uint,{t},{},{},{},{},{},{},{}",c.nome,e.integrated,e.remaining,e.fired as u8,e.released as u8,e.next_wake.map_or("-".into(),|x|x.to_string()),ids(e.expired.iter().map(|a|a.id).collect()),ids(e.consumed.values().flatten().map(|a|a.id).collect())),
                Err(f)=>{println!("{},uint,{t},FALHA:{f:?},,,,,,",c.nome);break}
            }
        }
        for m in METODOS{
            let mut u=UintR{th:c.th,refr:c.refr,last:None,ru:if c.ini==0{None}else{Some(c.ini)},exp:BTreeMap::new(),sum:0};
            for t in 0..c.passos{
                let a:Vec<(u64,u64,u64)>=c.arr.iter().filter(|a|a.0==t).map(|a|(a.1,a.2,a.3)).collect();
                match u.step(t,&a,m){
                    Ok((i,r,f,rl,ex,co,nw))=>println!("{},{m},{t},{i},{r},{},{},{},{},{}",c.nome,f as u8,rl as u8,nw.map_or("-".into(),|x|x.to_string()),ids(ex),ids(co)),
                    Err(e)=>{println!("{},{m},{t},FALHA:{e:?},,,,,,",c.nome);break}
                }
            }
        }
    }
}

// ---------------- Desempenho ----------------
fn lcg(x:&mut u64)->u64{*x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);*x>>11}
fn bench(reverse:bool,nproc:usize){
    println!("kind,size,method,rep,reps_por_lote,ns,ok");
    let mut seed=0xC0DE_C0DEu64;
    for &n in &[1usize,2,4,8,16,64,256,1024,4096,65536,1<<20,1<<24]{
        // Magnitudes até 2^40 (soma de até 2^24 parcelas cabe em u64): mesmo vetor para todos os métodos.
        let v:Vec<u64>=(0..n).map(|_|lcg(&mut seed)>>13).collect();
        let exp=v.iter().map(|&x|x as u128).sum::<u128>();
        let mut ms:Vec<String>=METODOS.iter().map(|s|s.to_string()).collect();
        for k in [8usize,nproc]{if k>4&&!ms.contains(&format!("threads{k}")){ms.push(format!("threads{k}"));}}
        let reps=((1usize<<24)/n).clamp(1,1<<20);
        for m in &ms{let _=run(m,&v,1);}
        for rep in 0..9usize{for j in 0..ms.len(){
            let k=if reverse{ms.len()-1-j}else{j};let m=&ms[(rep+k)%ms.len()];
            // Threads criadas a cada redução (custo real de criação/junção incluído): limitar repetições.
            let rp=if m.starts_with("threads")&&n>=2{reps.min(200)}else{reps};
            let st=Instant::now();let r=run(m,&v,rp);let ns=st.elapsed().as_nanos();
            assert_eq!(r,exp*rp as u128,"{m} n={n}");
            println!("reduce,{n},{m},{rep},{rp},{ns},1");
        }}
    }
    // Muitas unidades independentes: U unidades com lote b cada; um passo (instante) por rodada; threads por partição de unidades.
    // A junção por rodada é instrumento da bancada (contagem), não barreira constitutiva do motor.
    for &(u,b) in &[(10_000usize,1usize),(10_000,4),(10_000,16),(1_000,64),(100,1024)]{
        let lotes:Vec<Vec<u64>>=(0..u).map(|_|(0..b).map(|_|lcg(&mut seed)>>13).collect()).collect();
        let th:Vec<u64>=lotes.iter().map(|l|l.iter().sum::<u64>()-1+(lcg(&mut seed)&1)).collect();
        let exp:u64=lotes.iter().zip(&th).filter(|(l,&t)|l.iter().sum::<u64>()>t).count() as u64;
        let mut ks=vec![1usize,2,4];if nproc>4{ks.push(nproc)}
        let reps=(2_000_000/(u*b)).max(3);
        for rep in 0..9usize{for j in 0..ks.len(){
            let k=ks[if (rep%2==0)^reverse{j}else{ks.len()-1-j}];
            let st=Instant::now();let mut f=0u64;
            for _ in 0..reps{f+=unidades(&lotes,&th,k);}
            let ns=st.elapsed().as_nanos();assert_eq!(f,exp*reps as u64);
            println!("units:{u}x{b},{},threads{k},{rep},{reps},{ns},1",u*b);
        }}
    }
    // uint.rs completo (com estruturas de expiração), lote de b chegadas por instante, 4096 instantes.
    for &b in &[1usize,4,16,64,256]{
        let steps=4096u64;let arr:Vec<Vec<uint::Arrival>>=(0..steps).map(|t|(0..b as u64).map(|i|uint::Arrival{id:t*1000+i+1,origin:1,emission:1,branch:1,at:t,duration:1+(i%7),magnitude:1+(i%5)}).collect()).collect();
        for rep in 0..9usize{
            let st=Instant::now();let mut u=uint::Uint::new(uint::Config{threshold:(b as u64)*3,refractory:3},None).unwrap();let mut f=0u64;
            for t in 0..steps{f+=black_box(u.step(t,black_box(&arr[t as usize])).unwrap()).fired as u64;}
            println!("uint_step,{b},uint.rs,{rep},{steps},{},{f}",st.elapsed().as_nanos());
        }
    }
}
fn run(m:&str,v:&[u64],reps:usize)->u128{let mut t=0u128;for _ in 0..reps{t+=black_box(metodo_u128(m,black_box(v)).unwrap());}t}
fn unidades(l:&[Vec<u64>],th:&[u64],k:usize)->u64{
    let f=|ls:&[Vec<u64>],ts:&[u64]|ls.iter().zip(ts).filter(|(x,&t)|cr_seq_checked(black_box(x)).unwrap()>t).count() as u64;
    if k==1{return f(l,th)}
    let ch=l.len().div_ceil(k);
    std::thread::scope(|s|{let hs:Vec<_>=l.chunks(ch).zip(th.chunks(ch)).map(|(a,b)|s.spawn(move||f(a,b))).collect();hs.into_iter().map(|h|h.join().unwrap()).sum()})
}
// ---------------- Continuidade §7: comprimento -> atraso (viabilidade; não é regra do motor) ----------------
// Política candidata de teto (exemplo do protocolo §6): menor n >= 0 com (n p)^2 >= Q q^2, sendo Q a distância²
// em unidades espaciais², p/q a velocidade em unidades espaciais por tick (p,q > 0). Sem raiz em ponto flutuante,
// sem arredondar o comprimento. Prova: para inteiro k >= 0, k^2 >= X <=> k >= ceil(sqrt(X)) = m; e n p >= m <=> n >= ceil(m/p).
fn ceil_isqrt(x:u128)->u128{let r=x.isqrt();if r*r==x{r}else{r+1}}
#[no_mangle] #[inline(never)] fn ca_exato(q2:u128,p:u64,q:u64)->Option<u64>{
    if p==0||q==0{return None}
    let x=q2.checked_mul((q as u128)*(q as u128))?; // capacidade explícita: Q q^2 < 2^128
    u64::try_from(ceil_isqrt(x).div_ceil(p as u128)).ok()
}
// Controle 1: duas quantizações (comprimento arredondado ao mais próximo, depois teto do atraso).
#[no_mangle] #[inline(never)] fn ca_duas(q2:u128,p:u64,q:u64)->Option<u64>{
    let r=q2.isqrt();let l=if q2-r*r>r{r+1}else{r}; // round(sqrt(Q)) com meio para cima: Q - r^2 > r <=> sqrt(Q) > r + 1/2
    u64::try_from((l.checked_mul(q as u128)?).div_ceil(p as u128)).ok()
}
// Controle 2: Float64 direto.
#[no_mangle] #[inline(never)] fn ca_float(q2:u128,p:u64,q:u64)->Option<u64>{
    let v=((q2 as f64).sqrt()*q as f64/p as f64).ceil();if v.is_finite()&&v>=0.0&&v<1.8e19{Some(v as u64)}else{None}
}
fn atraso(path:&str){
    println!("case,exato,duas,float,chegada");
    for l in fs::read_to_string(path).unwrap().lines(){
        let c:Vec<&str>=l.split(',').collect();let q2:u128=c[1].parse().unwrap();let p:u64=c[2].parse().unwrap();let q:u64=c[3].parse().unwrap();let t0:u64=c[4].parse().unwrap();
        let o=|x:Option<u64>|x.map_or("CAP".to_string(),|v|v.to_string());
        let e=ca_exato(q2,p,q);let ch=e.and_then(|n|t0.checked_add(n));
        println!("{},{},{},{},{}",c[0],o(e),o(ca_duas(q2,p,q)),o(ca_float(q2,p,q)),o(ch));
    }
}
fn atraso_bench(reverse:bool){
    let mut s=0xA7A5u64;let n=1<<16;
    for &(nome,bits) in &[("Q<2^40",40u32),("Q<2^62",62),("Q<2^100",100)]{
        let v:Vec<(u128,u64,u64)>=(0..n).map(|_|{let a=lcg(&mut s) as u128;let b=lcg(&mut s) as u128;(((a<<53)|b)&((1u128<<bits)-1),1+(lcg(&mut s)%10000),1+(lcg(&mut s)%7))}).collect();
        let ms=["exato","duas","float"];
        for rep in 0..9usize{for j in 0..3{let k=if reverse{2-j}else{j};let m=ms[(rep+k)%3];
            let st=Instant::now();let mut d=0u64;
            for _ in 0..16{for &(a,p,q) in &v{d=d.wrapping_add(black_box(match m{"exato"=>ca_exato(black_box(a),p,q),"duas"=>ca_duas(black_box(a),p,q),_=>ca_float(black_box(a),p,q)}).unwrap_or(0));}}
            println!("atraso:{nome},{n},{m},{rep},16,{},{d}",st.elapsed().as_nanos());
        }}
    }
}
fn main(){
    let a:Vec<String>=env::args().collect();
    match a[1].as_str(){
        "somas"=>somas(&a[2]),"tracos"=>tracos(&a[2]),"atraso"=>atraso(&a[2]),
        "atraso-bench"=>atraso_bench(a.get(2).is_some_and(|s|s=="reverse")),
        "bench"=>bench(a.get(2).is_some_and(|s|s=="reverse"),a.get(3).map_or(1,|s|s.parse().unwrap())),
        _=>panic!("modo"),
    }
}
