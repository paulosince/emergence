//! T23 — resolução temporotopológica efetiva (PROTOCOLO-T23-RESOLUCAO-TEMPOROTOPOLOGICA.md, 16/12/2026).
//! Bancada de auditoria: não altera motor, `uint.rs`, predicados T21/T22, regras de contato nem versões publicadas.
//! Inclui sem edição: `cgmod.rs` (cg-geometria.rs com `main` renomeado no job: E2, E, AABB, contador de alocações)
//! e `uint.rs` (contrato Uint). Nenhum Float64 decide colisão, crescimento ou propagação; `f64`/`f64-acum` são
//! controles de atraso, nunca caminho autorizado.
//! Modos: geo | tempo | atraso-cam | atraso504 | integrado | bench.
include!("cgmod.rs");
#[path = "uint.rs"]
#[allow(dead_code)]
mod uint;
fn main(){t23::main()}

mod t23{
use super::*;
use crate::uint::{Uint,Config,Arrival,Fault,Effect};
use std::collections::BTreeMap;
use std::fmt::Write as _;
type Pt=[i64;3];

struct Sai{on:bool,s:String}
macro_rules! w{($o:expr,$($a:tt)*)=>{if $o.on{writeln!($o.s,$($a)*).unwrap();}}}

fn kind(f:&Fault)->String{format!("{:?}",f).split('(').next().unwrap().to_string()}
fn pu(s:&str)->u128{s.parse().unwrap()}
fn pi(s:&str)->i64{s.parse().unwrap()}
fn pt(c:&[&str])->Pt{[pi(c[0]),pi(c[1]),pi(c[2])]}
fn join(x:&[u64])->String{x.iter().map(|i|i.to_string()).collect::<Vec<_>>().join(":")}
fn arr(id:u64,t:u64,d:u64,m:u64)->Arrival{Arrival{id,origin:0,emission:0,branch:0,at:t,duration:d,magnitude:m}}
fn passo(e:&Effect)->String{
    let mut ex:Vec<u64>=e.expired.iter().map(|a|a.id).collect();ex.sort();
    let mut co:Vec<u64>=e.consumed.values().flatten().map(|a|a.id).collect();co.sort();
    format!("{},{},{},{},{},{},{},{}",e.at,e.integrated,e.remaining,e.fired as u8,e.released as u8,
        e.next_wake.map_or("-".to_string(),|w|w.to_string()),join(&ex),join(&co))
}

// ======================= geo: E2 (decisão), E (contraprova), AABB, rota =======================
fn geo(path:&str){
    controls();controls2();
    let mut o=String::new();
    for c in read(path){
        let (e2,r2)=cg_e2(c.p,c.pad);let (e,re)=cg_exact(c.p,c.pad);
        let ab=aabb(c.p,c.pad).map(|x|x as i8).unwrap_or(9);
        writeln!(o,"{},{},{},{},{},{}",c.name,code(e2),r2,code(e),re,ab).unwrap();
    }
    print!("{o}");
}

// ======================= tempo: contrato Uint dirigido por eventos =======================
struct Blk{name:String,th:u128,r:u128,ini:Option<u128>,arr:Vec<(u128,u128,u128,u128)>} // (t,id,dur,mag)
fn ler_tempo(path:&str)->Vec<Blk>{
    let mut v:Vec<Blk>=Vec::new();
    for l in fs::read_to_string(path).unwrap().lines(){
        let c:Vec<&str>=l.split(',').collect();
        match c[0]{
            "C"=>v.push(Blk{name:c[1].into(),th:pu(c[2]),r:pu(c[3]),ini:if c[4]=="-"{None}else{Some(pu(c[4]))},arr:vec![]}),
            "A"=>v.last_mut().unwrap().arr.push((pu(c[1]),pu(c[2]),pu(c[3]),pu(c[4]))),
            _=>panic!("linha {l}"),
        }
    }
    v
}
fn tempo(path:&str){
    const M:u128=u64::MAX as u128;
    let mut o=String::new();
    for b in ler_tempo(path){
        let big=b.th>M||b.r>M||b.ini.is_some_and(|x|x>M)||b.arr.iter().any(|a|a.0>M||a.1>M||a.2>M||a.3>M);
        if big{writeln!(o,"{},CAP,entrada",b.name).unwrap();continue}
        let mut u=match Uint::new(Config{threshold:b.th as u64,refractory:b.r as u64},b.ini.map(|x|x as u64)){
            Ok(u)=>u,Err(f)=>{writeln!(o,"{},-,FALHA:{}",b.name,kind(&f)).unwrap();continue}};
        let mut pend:BTreeMap<u64,Vec<Arrival>>=BTreeMap::new();
        for &(t,id,d,m) in &b.arr{pend.entry(t as u64).or_default().push(arr(id as u64,t as u64,d as u64,m as u64));}
        loop{
            let a=pend.first_key_value().map(|(&t,_)|t);let wk=u.next_wake();
            let t=match (a,wk){(Some(x),Some(y))=>x.min(y),(Some(x),None)|(None,Some(x))=>x,(None,None)=>break};
            let batch=pend.remove(&t).unwrap_or_default();
            match u.step(t,&batch){
                Ok(e)=>writeln!(o,"{},{}",b.name,passo(&e)).unwrap(),
                Err(f)=>{writeln!(o,"{},{},FALHA:{}",b.name,t,kind(&f)).unwrap();break}
            }
        }
    }
    print!("{o}");
}

// ======================= atraso: políticas por segmento, resíduo local, controles =======================
const SUB:u128=1<<20;
fn ceil_isqrt(x:u128)->u128{let r=x.isqrt();if r*r==x{r}else{r+1}}
// Política de teto (T22 §7): menor n >= 0 com (n p)^2 >= Q q^2.
fn ca_exato(q2:u128,p:u64,q:u64)->Option<u64>{
    if p==0||q==0{return None}
    let x=q2.checked_mul((q as u128)*(q as u128))?;
    u64::try_from(ceil_isqrt(x).div_ceil(p as u128)).ok()
}
// Controle: duas quantizações (comprimento ao mais próximo, meio para cima; depois teto).
fn ca_duas(q2:u128,p:u64,q:u64)->Option<u64>{
    let r=q2.isqrt();let l=if q2-r*r>r{r+1}else{r};
    u64::try_from((l.checked_mul(q as u128)?).div_ceil(p as u128)).ok()
}
// Controle: Float64 direto.
fn ca_float(q2:u128,p:u64,q:u64)->Option<u64>{
    let v=((q2 as f64).sqrt()*q as f64/p as f64).ceil();if v.is_finite()&&v>=0.0&&v<1.8e19{Some(v as u64)}else{None}
}
#[derive(Clone,Copy)] enum Pol{Teto,TetoSub,Arred,Piso,Duas,F64,F64Acum}
const POLS:[(&str,Pol);7]=[("teto",Pol::Teto),("teto-sub",Pol::TetoSub),("arred",Pol::Arred),("piso",Pol::Piso),
    ("duas",Pol::Duas),("f64",Pol::F64),("f64-acum",Pol::F64Acum)];
fn seg_q(a:Pt,b:Pt)->Option<u128>{
    let mut s:u128=0;
    for i in 0..3{let d=(b[i] as i128-a[i] as i128).unsigned_abs();s=s.checked_add(d.checked_mul(d)?)?;}
    Some(s)
}
// Chegada absoluta após cada segmento; None = capacidade (e todos os seguintes).
fn politica<F:FnMut(Option<u64>)>(pol:Pol,qs:&[Option<u128>],p:u64,q:u64,t0:u64,mut f:F){
    let (pp,qq)=(p as u128,q as u128);
    let mut acc:u64=0;let mut acs:u128=0;let mut acf:f64=0.0;let mut cap=false;
    for &qi in qs{
        if cap{f(None);continue}
        let r:Option<u64>=(||{
            let qi=qi?;
            let tot=match pol{
                Pol::Teto=>{acc=acc.checked_add(ca_exato(qi,p,q)?)?;acc}
                Pol::TetoSub=>{let y=qi.checked_mul(qq*qq)?.checked_mul(SUB*SUB)?;acs=acs.checked_add(ceil_isqrt(y).div_ceil(pp))?;
                    u64::try_from(acs.div_ceil(SUB)).ok()?}
                Pol::Arred=>{let y=qi.checked_mul(qq*qq)?.checked_mul(4)?;let n=u64::try_from((y.isqrt()+pp)/(2*pp)).ok()?;
                    acc=acc.checked_add(n)?;acc}
                Pol::Piso=>{let x=qi.checked_mul(qq*qq)?;let n=u64::try_from(x.isqrt()/pp).ok()?;acc=acc.checked_add(n)?;acc}
                Pol::Duas=>{acc=acc.checked_add(ca_duas(qi,p,q)?)?;acc}
                Pol::F64=>{acc=acc.checked_add(ca_float(qi,p,q)?)?;acc}
                Pol::F64Acum=>{acf=acf+(qi as f64).sqrt()*q as f64/p as f64;let v=acf.ceil();
                    if v.is_finite()&&v>=0.0&&v<1.8e19{v as u64}else{return None}}
            };
            t0.checked_add(tot)
        })();
        if r.is_none(){cap=true}
        f(r);
    }
}
fn reportados(k:usize)->Vec<usize>{
    if k<=100{return (1..=k).collect()}
    let mut v=vec![1];let mut j=100;while j<=k{v.push(j);j+=100;}if *v.last().unwrap()!=k{v.push(k)}v
}
struct Cam{name:String,cap:bool,p:u64,q:u64,t0:u64,pts:Vec<Pt>}
fn ler_cam(path:&str)->Vec<Cam>{
    let mut v:Vec<Cam>=Vec::new();
    for l in fs::read_to_string(path).unwrap().lines(){
        let c:Vec<&str>=l.split(',').collect();
        match c[0]{
            "P"=>{let cap=c[2]=="CAP";v.push(Cam{name:c[1].into(),cap,p:if cap{0}else{c[2].parse().unwrap()},
                q:if cap{0}else{c[3].parse().unwrap()},t0:if cap{0}else{c[4].parse().unwrap()},pts:vec![]})}
            "X"=>v.last_mut().unwrap().pts.push(pt(&c[1..4])),
            _=>panic!("linha {l}"),
        }
    }
    v
}
fn atraso_cam(path:&str){
    let mut o=String::new();
    for c in ler_cam(path){
        if c.cap{for (n,_) in POLS{writeln!(o,"{},{},CAP",c.name,n).unwrap();}continue}
        let qs:Vec<Option<u128>>=c.pts.windows(2).map(|w|seg_q(w[0],w[1])).collect();
        let rep=reportados(qs.len());
        for (n,pol) in POLS{
            let mut v:Vec<Option<u64>>=Vec::with_capacity(qs.len());politica(pol,&qs,c.p,c.q,c.t0,|x|v.push(x));
            let s:Vec<String>=rep.iter().map(|&j|format!("{}={}",j,v[j-1].map_or("CAP".to_string(),|x|x.to_string()))).collect();
            writeln!(o,"{},{},{}",c.name,n,s.join(":")).unwrap();
        }
    }
    print!("{o}");
}
// Regressão do controle de 504 casos (T21/T22 §7): mesmo formato de saída do preservado.
fn atraso504(path:&str){
    let mut o=String::from("case,exato,duas,float,chegada\n");
    for l in fs::read_to_string(path).unwrap().lines(){
        let c:Vec<&str>=l.split(',').collect();
        let q2:u128=c[1].parse().unwrap();let p:u64=c[2].parse().unwrap();let q:u64=c[3].parse().unwrap();let t0:u64=c[4].parse().unwrap();
        let s=|x:Option<u64>|x.map_or("CAP".to_string(),|v|v.to_string());
        let e=ca_exato(q2,p,q);let ch=e.and_then(|n|t0.checked_add(n));
        writeln!(o,"{},{},{},{},{}",c[0],s(e),s(ca_duas(q2,p,q)),s(ca_float(q2,p,q)),s(ch)).unwrap();
    }
    print!("{o}");
}

// ======================= integrado: Utrd (fontes) / Upro (percurso, contato, atraso) / Uint =======================
struct Up{id:u64,de:u64,para:u64,p:u64,q:u64,dur:u64,mag:u64,pts:Vec<Pt>,cands:Vec<Pt>,obst:Vec<(Pt,Pt,i64)>,soma:Option<(Pt,i64)>}
struct Rede{name:String,rev:bool,uints:Vec<(u64,u64,u64)>,fontes:Vec<(u64,Vec<u64>)>,upros:Vec<Up>}
fn ler_redes(path:&str)->Vec<Rede>{
    let mut v:Vec<Rede>=Vec::new();
    for l in fs::read_to_string(path).unwrap().lines(){
        let c:Vec<&str>=l.split(',').collect();
        match c[0]{
            "N"=>v.push(Rede{name:c[1].into(),rev:c[2]=="1",uints:vec![],fontes:vec![],upros:vec![]}),
            "U"=>v.last_mut().unwrap().uints.push((c[1].parse().unwrap(),c[2].parse().unwrap(),c[3].parse().unwrap())),
            "F"=>v.last_mut().unwrap().fontes.push((c[1].parse().unwrap(),c[2].split(':').filter(|s|!s.is_empty()).map(|s|s.parse().unwrap()).collect())),
            "P"=>{let n:Vec<u64>=c[1..8].iter().map(|s|s.parse().unwrap()).collect();
                v.last_mut().unwrap().upros.push(Up{id:n[0],de:n[1],para:n[2],p:n[3],q:n[4],dur:n[5],mag:n[6],pts:vec![],cands:vec![],obst:vec![],soma:None})}
            "X"=>v.last_mut().unwrap().upros.last_mut().unwrap().pts.push(pt(&c[1..4])),
            "K"=>v.last_mut().unwrap().upros.last_mut().unwrap().cands.push(pt(&c[1..4])),
            "O"=>v.last_mut().unwrap().upros.last_mut().unwrap().obst.push((pt(&c[1..4]),pt(&c[4..7]),pi(c[7]))),
            "S"=>v.last_mut().unwrap().upros.last_mut().unwrap().soma=Some((pt(&c[1..4]),pi(c[4]))),
            "E"=>{}
            _=>panic!("linha {l}"),
        }
    }
    v
}
// Predicado operacional: E2 (ternário exato; -1 = colisão).
fn pred(p:[Pt;4],r:i64)->(i8,u8){let (o,c)=cg_e2(p,r);(code(o),c)}
fn atraso_teto(path:&[Pt],p:u64,q:u64)->Option<u64>{
    let mut tot:u64=0;
    for w in path.windows(2){tot=tot.checked_add(ca_exato(seg_q(w[0],w[1])?,p,q)?)?;}
    Some(tot)
}
struct Lig{esc:String,cont:String,lig:bool,d:Option<u64>,rot:String}
// Seleção: primeira proposta segura (não colisão) contra todos os obstáculos, na ordem declarada (regra T21/V20.4).
// Contato sintético de bancada: distância (último segmento, soma) < r, mesma relação estrita do `safe` da V20.4.
fn ligar(up:&Up)->Lig{
    let mut rot=String::new();let mut path=up.pts.clone();let mut esc="-".to_string();
    if !up.cands.is_empty(){
        esc="X".into();let tip=*path.last().unwrap();
        for (ci,c) in up.cands.iter().enumerate(){
            let mut seguro=true;
            for &(a,b,r) in &up.obst{let (o,rt)=pred([tip,*c,a,b],r);rot.push((b'0'+rt) as char);if o==-1{seguro=false;break}}
            if seguro{esc=ci.to_string();path.push(*c);break}
        }
        if esc=="X"{return Lig{esc,cont:"-".into(),lig:false,d:None,rot}}
    }
    let mut cont="-".to_string();let mut lig=true;
    if let Some((s,r))=up.soma{let n=path.len();let (o,rt)=pred([path[n-2],path[n-1],s,s],r);rot.push((b'0'+rt) as char);cont=o.to_string();lig=o==-1;}
    let d=atraso_teto(&path,up.p,up.q);
    Lig{esc,cont,lig,d,rot}
}
type Caixa=BTreeMap<u64,BTreeMap<u64,Vec<Arrival>>>;
fn emite(name:&str,src:u64,t:u64,de:&BTreeMap<u64,Vec<&Up>>,info:&BTreeMap<u64,(bool,Option<u64>)>,
         cnt:&mut BTreeMap<u64,u64>,cx:&mut Caixa,o:&mut Sai)->Result<(),String>{
    if let Some(v)=de.get(&src){
        for up in v{
            let (lig,d)=info[&up.id];if !lig{continue}
            let d=d.ok_or("CapacidadeAtraso")?;if d==0{return Err("AtrasoZero".into())}
            let ta=t.checked_add(d).ok_or("CapacidadeChegada")?;
            let k=cnt.entry(up.id).or_insert(0);let kk=*k;*k+=1;let aid=(up.id<<32)|kk;
            w!(o,"{},emit,{},{},{},{}",name,up.id,kk,t,ta);
            cx.get_mut(&up.para).unwrap().entry(ta).or_default().push(arr(aid,ta,up.dur,up.mag));
        }
    }
    Ok(())
}
// Escalonador instrumental: varre o menor próximo instante local (fontes, caixas, agendas das Uints). Sequencial;
// não é proposta de organização multicore nem estado global do modelo.
fn rede(r:&Rede,o:&mut Sai)->u64{
    let mut ups:Vec<&Up>=r.upros.iter().collect();ups.sort_by_key(|u|u.id);
    let mut info:BTreeMap<u64,(bool,Option<u64>)>=BTreeMap::new();
    for up in &ups{
        let l=ligar(up);
        w!(o,"{},lig,{},{},{},{},{},{}",r.name,up.id,l.esc,l.cont,l.lig as u8,
           match l.d{Some(v)=>v.to_string(),None=>if l.lig{"CAP".to_string()}else{"-".to_string()}},l.rot);
        info.insert(up.id,(l.lig,l.d));
    }
    let mut us:BTreeMap<u64,Uint>=BTreeMap::new();
    for &(id,th,rr) in &r.uints{
        match Uint::new(Config{threshold:th,refractory:rr},None){Ok(u)=>{us.insert(id,u);},Err(f)=>{w!(o,"{},fim,FALHA:{}",r.name,kind(&f));return 0}}
    }
    let mut cx:Caixa=us.keys().map(|&k|(k,BTreeMap::new())).collect();
    let mut fe:BTreeMap<u64,Vec<u64>>=BTreeMap::new();
    let mut fo:Vec<&(u64,Vec<u64>)>=r.fontes.iter().collect();fo.sort_by_key(|f|f.0);
    for f in fo{for &t in &f.1{fe.entry(t).or_default().push(f.0);}}
    let mut de:BTreeMap<u64,Vec<&Up>>=BTreeMap::new();for up in &ups{de.entry(up.de).or_default().push(up);}
    let mut cnt:BTreeMap<u64,u64>=BTreeMap::new();let mut passos=0u64;
    let uids:Vec<u64>=us.keys().copied().collect();
    let res:Result<(),String>='l: loop{
        let mut c:Option<u64>=fe.keys().next().copied();
        for uid in &uids{
            if let Some((&t,_))=cx[uid].first_key_value(){c=Some(c.map_or(t,|x|x.min(t)));}
            if let Some(wk)=us[uid].next_wake(){c=Some(c.map_or(wk,|x|x.min(wk)));}
        }
        let Some(t)=c else{break 'l Ok(())};
        if let Some(mut v)=fe.remove(&t){
            v.sort();
            for fid in v{if let Err(e)=emite(&r.name,fid,t,&de,&info,&mut cnt,&mut cx,o){break 'l Err(e)}}
        }
        for &uid in &uids{
            if !(cx[&uid].contains_key(&t)||us[&uid].next_wake()==Some(t)){continue}
            let mut b=cx.get_mut(&uid).unwrap().remove(&t).unwrap_or_default();
            b.sort_by_key(|a|a.id);if r.rev{b.reverse()}
            match us.get_mut(&uid).unwrap().step(t,&b){
                Ok(e)=>{
                    passos+=1;w!(o,"{},passo,{},{}",r.name,uid,passo(&e));
                    if e.fired{if let Err(x)=emite(&r.name,uid,t,&de,&info,&mut cnt,&mut cx,o){break 'l Err(x)}}
                }
                Err(f)=>break 'l Err(kind(&f)),
            }
        }
    };
    match res{Ok(())=>w!(o,"{},fim,ok",r.name),Err(e)=>w!(o,"{},fim,FALHA:{}",r.name,e)}
    passos
}
fn integrado(path:&str){
    let mut o=Sai{on:true,s:String::new()};
    for r in ler_redes(path){rede(&r,&mut o);}
    print!("{}",o.s);
}

// ======================= bench (§10) =======================
// Condição 1 (mesma sequência): consultas/segmentos idênticos para todas as variantes de um grupo.
// Condição 2 (dinâmica representativa): rede densa completa em cada combinação de grades (sequência própria da grade).
const LOTES:usize=15;
fn bench(fa:&str,fc:&str,fd:&str,reverse:bool){
    let mut o=String::from("kind,grupo,modo,lote,ns,unidades,aloc\n");
    writeln!(o,"info,ordem,{}",if reverse{"reverse"}else{"forward"}).unwrap();
    writeln!(o,"info,rss_kb_inicio,{}",rss_kb()).unwrap();
    // --- geo ---
    let cs=read(fa);
    let mut grupos:BTreeMap<String,Vec<([Pt;4],i64)>>=BTreeMap::new();
    for c in &cs{
        let ps:Vec<&str>=c.name.split('|').collect();
        if ps.len()==3&&ps[2]=="ne"&&!ps[0].starts_with("tr:"){
            grupos.entry(format!("{}:todos",ps[1])).or_default().push((c.p,c.pad));
            if ps[0].starts_with("env:"){grupos.entry(format!("{}:envelope-v204",ps[1])).or_default().push((c.p,c.pad));}
        }
    }
    type Fg=fn(&[Pt;4],i64)->i8;
    let mut modos:Vec<(&str,Fg)>=Vec::new();
    modos.push(("nada",cgb_nada as Fg));modos.push(("aabb",cgb_aabb as Fg));modos.push(("e2",cgb_e2 as Fg));
    modos.push(("e",cgb_e as Fg));modos.push(("f64-controle",cgb_fc as Fg));
    if reverse{modos.reverse()}
    for (g,v) in &grupos{
        let mut rt=[0u64;10];for (p,r) in v{rt[cg_e2(*p,*r).1 as usize]+=1;}
        writeln!(o,"info,rotas-e2:{g},1={} 2={} 3={} 4={}",rt[1],rt[2],rt[3],rt[4]).unwrap();
        for lote in 0..=LOTES{
            for &(m,f) in &modos{
                let a0=aloc();let st=Instant::now();let mut s=0i64;
                for (p,r) in v{s+=black_box(f(black_box(p),black_box(*r))) as i64;}
                black_box(s);let ns=st.elapsed().as_nanos();let al=aloc()-a0;
                writeln!(o,"geo,{g},{m},{},{ns},{},{al}",if lote==0{"aquec".to_string()}else{lote.to_string()},v.len()).unwrap();
            }
        }
    }
    // --- atraso ---
    let cams=ler_cam(fc);
    let mut gc:BTreeMap<String,Vec<(Vec<Option<u128>>,u64,u64,u64)>>=BTreeMap::new();
    for c in &cams{
        if c.cap{continue}
        let k=c.name.splitn(2,'|').nth(1).unwrap().to_string();
        gc.entry(k).or_default().push((c.pts.windows(2).map(|w|seg_q(w[0],w[1])).collect(),c.p,c.q,c.t0));
    }
    let mut pols:Vec<(&str,Pol)>=POLS.to_vec();if reverse{pols.reverse()}
    for (g,v) in &gc{
        let segs:usize=v.iter().map(|x|x.0.len()).sum();
        for lote in 0..=LOTES{
            for &(m,pol) in &pols{
                let a0=aloc();let st=Instant::now();let mut s=0u64;
                for (qs,p,q,t0) in v{politica(pol,black_box(qs),black_box(*p),black_box(*q),black_box(*t0),|x|{s=s.wrapping_add(x.unwrap_or(1));});}
                black_box(s);let ns=st.elapsed().as_nanos();let al=aloc()-a0;
                writeln!(o,"atraso,{g},{m},{},{ns},{segs},{al}",if lote==0{"aquec".to_string()}else{lote.to_string()}).unwrap();
            }
        }
    }
    // --- integrado (rede densa e esparsa; componentes: ligação/contato/atraso e simulação completa) ---
    let redes:Vec<Rede>=ler_redes(fd).into_iter().filter(|r|r.name.starts_with("d6:")).collect();
    for r in &redes{
        let mut sai=Sai{on:false,s:String::new()};let passos=rede(r,&mut sai);
        for lote in 0..=7usize{
            let lt=if lote==0{"aquec".to_string()}else{lote.to_string()};
            let ordem:[u8;2]=if reverse{[1,0]}else{[0,1]};
            for m in ordem{
                let a0=aloc();let st=Instant::now();
                let un=if m==0{let mut n=0u64;for up in &r.upros{let l=ligar(black_box(up));n+=l.lig as u64;black_box(l);}black_box(n);r.upros.len() as u64}
                       else{let mut s=Sai{on:false,s:String::new()};black_box(rede(black_box(r),&mut s))};
                let ns=st.elapsed().as_nanos();let al=aloc()-a0;
                writeln!(o,"integrado,{},{},{lt},{ns},{},{al}",r.name,if m==0{"ligacao"}else{"completo-por-passo"},un.max(1)).unwrap();
            }
        }
        writeln!(o,"info,passos:{},{passos}",r.name).unwrap();
    }
    writeln!(o,"info,rss_kb_fim,{}",rss_kb()).unwrap();
    print!("{o}");
}

pub fn main(){
    let a:Vec<String>=env::args().collect();
    match a[1].as_str(){
        "geo"=>geo(&a[2]),
        "tempo"=>tempo(&a[2]),
        "atraso-cam"=>atraso_cam(&a[2]),
        "atraso504"=>atraso504(&a[2]),
        "integrado"=>integrado(&a[2]),
        "bench"=>bench(&a[2],&a[3],&a[4],a.get(5).is_some_and(|s|s=="reverse")),
        _=>panic!("modo desconhecido"),
    }
}
}
