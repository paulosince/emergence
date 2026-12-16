//! Protocolo T21/T22 (16/12) — Ensaios A e B: predicado geométrico F / E / H.
//! Bancada; não altera motor, fontes T19–T22, regras de contato nem versões publicadas.
//! Inclui `escalas.rs` (T21-escalas com `main` renomeado), que inclui `original.rs`
//! (T21-geometria com `main` renomeado): reutiliza `Case`, `read`, `exact` (i128 checked),
//! `algebra` (Float64 do T21), `aabb` e `aabbf` sem alteração.
//!
//! F: `algebra` em ticks (Float64 não certificado) — controle e contraprova, sem autorização operacional.
//! E: `exact` (i128 checked do T21); se recusar por overflow, `exact512` (inteiro de 512 bits).
//! H: `filtro` (Float64 com limite de erro rigoroso por operação); se não certificar, E.
//! Semântica idêntica à do T21: relação ternária entre a menor distância² e pad²; mesmos ramos,
//! mesma saída antecipada em Less. Nenhuma tolerância geométrica nova. Prova: CG-PROVA.md.
include!("escalas.rs");

// ---------------- Inteiro de 512 bits (complemento de dois, limbs u64 little-endian) ----------------
// Domínio provado (CG-PROVA.md §3): toda grandeza intermediária tem |x| < 2^393 para entradas i64,
// logo soma, diferença e produto são exatos módulo 2^512 e o sinal é lido sem ambiguidade.
#[derive(Clone,Copy,PartialEq,Eq)] struct W([u64;8]);
impl W{
    fn from_i128(x:i128)->W{let e=if x<0{u64::MAX}else{0};W([x as u64,(x>>64) as u64,e,e,e,e,e,e])}
    fn add(self,o:W)->W{let mut r=[0u64;8];let mut c=0u64;
        for i in 0..8{let (s1,c1)=self.0[i].overflowing_add(o.0[i]);let (s2,c2)=s1.overflowing_add(c);r[i]=s2;c=(c1|c2) as u64;}W(r)}
    fn neg(self)->W{let mut r=[0u64;8];for i in 0..8{r[i]=!self.0[i]}W(r).add(W::from_i128(1))}
    fn sub(self,o:W)->W{self.add(o.neg())}
    // Produto módulo 2^512: em complemento de dois coincide com o produto verdadeiro quando este cabe.
    fn mul(self,o:W)->W{let mut r=[0u64;8];
        for i in 0..8{if self.0[i]==0{continue}let mut carry:u128=0;
            for j in 0..(8-i){let cur=r[i+j] as u128+(self.0[i] as u128)*(o.0[j] as u128)+carry;r[i+j]=cur as u64;carry=cur>>64;}}
        W(r)}
    fn sign(self)->Ordering{if self.0[7]>>63==1{Ordering::Less}else if self.0==[0u64;8]{Ordering::Equal}else{Ordering::Greater}}
    fn cmpw(self,o:W)->Ordering{self.sub(o).sign()}
}
type V5=[W;3];
fn wdiff(a:P,b:P)->V5{[0,1,2].map(|i|W::from_i128(a[i] as i128-b[i] as i128))}
fn wdot(a:V5,b:V5)->W{a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]))}
fn wcross(a:V5,b:V5)->V5{[a[1].mul(b[2]).sub(a[2].mul(b[1])),a[2].mul(b[0]).sub(a[0].mul(b[2])),a[0].mul(b[1]).sub(a[1].mul(b[0]))]}
// Espelho literal de `point_segment` do T21.
fn wps(p:P,a:P,b:P,r2:W)->Ordering{
    let v=wdiff(b,a);let q=wdiff(p,a);let vv=wdot(v,v);let qv=wdot(q,v);
    if qv.sign()!=Ordering::Greater||vv.sign()==Ordering::Equal{return wdot(q,q).cmpw(r2)}
    if qv.cmpw(vv)!=Ordering::Less{let z=wdiff(p,b);return wdot(z,z).cmpw(r2)}
    let c=wcross(q,v);wdot(c,c).cmpw(r2.mul(vv))
}
// Espelho literal de `exact` do T21, sem limite de largura no domínio i64.
fn exact512(p:[P;4],pad:i64)->R<Ordering>{
    if pad<0{return Err(())}
    let [a,b,c,d]=p;let rr=W::from_i128(pad as i128);let r2=rr.mul(rr);let mut best=Ordering::Greater;
    for (p,q,s) in [(a,c,d),(b,c,d),(c,a,b),(d,a,b)]{
        best=best.min(wps(p,q,s,r2));if best==Ordering::Less{return Ok(best)}
    }
    let v=wdiff(b,a);let w=wdiff(d,c);let r=wdiff(a,c);
    let n=wcross(v,w);let det=wdot(n,n);
    if det.sign()!=Ordering::Equal{
        let aa=wdot(v,v);let bb=wdot(v,w);let cc=wdot(w,w);let dd=wdot(v,r);let ee=wdot(w,r);
        let s=bb.mul(ee).sub(cc.mul(dd));let t=aa.mul(ee).sub(bb.mul(dd));
        if s.sign()!=Ordering::Less&&s.cmpw(det)!=Ordering::Greater&&t.sign()!=Ordering::Less&&t.cmpw(det)!=Ordering::Greater{
            let h=wdot(r,n);best=best.min(h.mul(h).cmpw(r2.mul(det)));
        }
    }
    Ok(best)
}
// E: caminho exato completo. Caminho 1 = i128 checked (T21); 2 = 512 bits após recusa do i128.
fn cg_exact(p:[P;4],pad:i64)->(R<Ordering>,u8){
    if pad<0{return (Err(()),9)}
    match exact(p,pad){Ok(o)=>(Ok(o),1),Err(())=>(exact512(p,pad),2)}
}

// ---------------- Filtro Float64 certificado ----------------
// T = (v, e): v é o valor Float64 calculado; e é um limite superior rigoroso de |v - valor exato|.
// Hipóteses (CG-PROVA.md §2): IEEE 754 binary64, arredondamento ao mais próximo (padrão, não alterado),
// sem fast-math nem contração (Rust não funde nem reassocia), entradas inteiras |x| <= 2^53.
#[derive(Clone,Copy)] struct T{v:f64,e:f64}
const TWO53:f64=9007199254740992.0; // 2^53
const U:f64=1.0/TWO53;              // u = 2^-53
// Arredondamento para cima de somas/produtos de não negativos: next_up(fl(x)) >= x (prova §2.3).
#[inline] fn up_add(x:f64,y:f64)->f64{if x==0.0{y}else if y==0.0{x}else{(x+y).next_up()}}
#[inline] fn up_mul(x:f64,y:f64)->f64{if x==0.0||y==0.0{0.0}else{(x*y).next_up()}}
// Erro de arredondamento da própria operação: 0 se |v| < 2^53 (resultado inteiro exato, §2.2), senão u|v| (§2.1).
#[inline] fn rnd(v:f64)->f64{let a=v.abs();if a<TWO53{0.0}else{a*U}}
#[inline] fn tadd(a:T,b:T)->T{let v=a.v+b.v;T{v,e:up_add(up_add(a.e,b.e),rnd(v))}}
#[inline] fn tsub(a:T,b:T)->T{let v=a.v-b.v;T{v,e:up_add(up_add(a.e,b.e),rnd(v))}}
#[inline] fn tmul(a:T,b:T)->T{let v=a.v*b.v;
    let p=up_add(up_add(up_mul(a.v.abs(),b.e),up_mul(b.v.abs(),a.e)),up_mul(a.e,b.e));T{v,e:up_add(p,rnd(v))}}
// Sinal certificado; None = não certificado (inclui não finitos). Igualdade só com e == 0 (valor exato).
#[inline] fn tsign(a:T)->Option<Ordering>{
    if !(a.v.is_finite()&&a.e.is_finite()){return None}
    if a.v>a.e{Some(Ordering::Greater)}else if a.v< -a.e{Some(Ordering::Less)}
    else if a.e==0.0&&a.v==0.0{Some(Ordering::Equal)}else{None}
}
#[inline] fn tcmp(a:T,b:T)->Option<Ordering>{tsign(tsub(a,b))}
type TV=[T;3];
#[inline] fn tdot(a:TV,b:TV)->T{tadd(tadd(tmul(a[0],b[0]),tmul(a[1],b[1])),tmul(a[2],b[2]))}
#[inline] fn tcross(a:TV,b:TV)->TV{[tsub(tmul(a[1],b[2]),tmul(a[2],b[1])),tsub(tmul(a[2],b[0]),tmul(a[0],b[2])),tsub(tmul(a[0],b[1]),tmul(a[1],b[0]))]}
#[inline] fn tneg(a:TV)->TV{a.map(|x|T{v:-x.v,e:x.e})}
// Espelho de `point_segment`: q = p-a, v = b-a, z = p-b (diferenças exatas, e = 0).
#[inline] fn tps(q:TV,v:TV,z:TV,r2:T)->Option<Ordering>{
    // vv == 0 sse v == 0: decidido exatamente sobre as diferenças inteiras exatas.
    if v.iter().all(|x|x.v==0.0){return tcmp(tdot(q,q),r2)}
    let qv=tdot(q,v);
    if tsign(qv)?!=Ordering::Greater{return tcmp(tdot(q,q),r2)}
    let vv=tdot(v,v);
    if tcmp(qv,vv)?!=Ordering::Less{return tcmp(tdot(z,z),r2)}
    let c=tcross(q,v);tcmp(tdot(c,c),tmul(r2,vv))
}
const LIM:u128=1u128<<53;
// Translação para origem local: diferenças em i128 (exatas) ANTES da conversão; |d| <= 2^53 converte sem perda.
#[inline] fn tdiff(a:P,b:P)->Option<TV>{
    let mut o=[T{v:0.0,e:0.0};3];
    for k in 0..3{let x=a[k] as i128-b[k] as i128;if x.unsigned_abs()>LIM{return None}o[k]=T{v:x as f64,e:0.0};}
    Some(o)
}
fn filtro(p:[P;4],pad:i64)->Option<Ordering>{
    if pad<0||pad as u128>LIM{return None}
    let [a,b,c,d]=p;
    let ba=tdiff(b,a)?;let dc=tdiff(d,c)?;let ac=tdiff(a,c)?;let ad=tdiff(a,d)?;let bc=tdiff(b,c)?;let bd=tdiff(b,d)?;
    let rr=T{v:pad as f64,e:0.0};let r2=tmul(rr,rr);
    let mut best=Ordering::Greater;
    // (p,a',b') = (a,c,d),(b,c,d),(c,a,b),(d,a,b) com q=p-a', v=b'-a', z=p-b'
    for (q,v,z) in [(ac,dc,ad),(bc,dc,bd),(tneg(ac),ba,tneg(bc)),(tneg(ad),ba,tneg(bd))]{
        best=best.min(tps(q,v,z,r2)?);if best==Ordering::Less{return Some(best)}
    }
    let (v,w,r)=(ba,dc,ac);
    let n=tcross(v,w);
    // det = |n|^2 != 0 sse n != 0: certificado por componente.
    let mut nonzero=false;let mut allzero=true;
    for x in n{match tsign(x){Some(Ordering::Equal)=>{},Some(_)=>{nonzero=true},None=>{allzero=false}}}
    if !nonzero&&!allzero{return None}
    if nonzero{
        let det=tdot(n,n);
        let aa=tdot(v,v);let bb=tdot(v,w);let cc=tdot(w,w);let dd=tdot(v,r);let ee=tdot(w,r);
        let s=tsub(tmul(bb,ee),tmul(cc,dd));let t=tsub(tmul(aa,ee),tmul(bb,dd));
        if tsign(s)?!=Ordering::Less&&tcmp(s,det)?!=Ordering::Greater&&tsign(t)?!=Ordering::Less&&tcmp(t,det)?!=Ordering::Greater{
            let h=tdot(r,n);best=best.min(tcmp(tmul(h,h),tmul(r2,det))?);
        }
    }
    Some(best)
}
// H: caminho completo. 0 = decisão certificada pelo filtro; 1/2 = recurso a E (i128 / 512 bits).
fn cg_hybrid(p:[P;4],pad:i64)->(R<Ordering>,u8){
    if pad<0{return (Err(()),9)}
    match filtro(p,pad){Some(o)=>(Ok(o),0),None=>cg_exact(p,pad)}
}
fn ticks(c:&Case)->([F;4],f64){(c.p.map(|q|q.map(|x|x as f64)),c.pad as f64)}
fn cg_float(c:&Case)->i8{let (t,r)=ticks(c);if c.pad<0{return 9}algebra(t,r).map(n).unwrap_or(9)}
fn code(r:R<Ordering>)->i8{r.map(n).unwrap_or(9)}

// ---------------- Controles do inteiro de 512 bits (falham o job se errados) ----------------
fn controls(){
    let x=W::from_i128(-123456789012345678901234567890);let y=W::from_i128(98765432109876543210);
    assert_eq!(x.add(y).sub(y).0,x.0);assert_eq!(x.mul(W::from_i128(-1)).0,W::from_i128(123456789012345678901234567890).0);
    let big=W::from_i128(i128::MAX);let sq=big.mul(big); // (2^127-1)^2 > 0, cabe em 512 bits
    assert_eq!(sq.sign(),Ordering::Greater);assert_eq!(sq.cmpw(big),Ordering::Greater);
    assert_eq!(W::from_i128(i128::MIN).mul(W::from_i128(i128::MIN)).sign(),Ordering::Greater);
    assert_eq!(W::from_i128(-5).cmpw(W::from_i128(3)),Ordering::Less);assert_eq!(W::from_i128(7).cmpw(W::from_i128(7)),Ordering::Equal);
    // limites inteiros e conversão exata em 2^53
    assert_eq!((LIM as i128) as f64,TWO53);assert_eq!(((LIM as i128)-1) as f64,TWO53-1.0);
    eprintln!("CONTROLES 512 bits e conversão: ok");
}

fn cg_trace(cases:&[Case]){
    println!("case,F,E,E_path,H,H_path,aabb_int,aabb_ticks");
    for c in cases{
        let (e,ep)=cg_exact(c.p,c.pad);let (h,hp)=cg_hybrid(c.p,c.pad);
        let (t,r)=ticks(c);
        let ai=aabb(c.p,c.pad).map(|x|x as i8).unwrap_or(9);
        let af=if c.pad<0{9}else{aabbf(t,r) as i8};
        println!("{},{},{},{},{},{},{},{}",c.name,cg_float(c),code(e),ep,code(h),hp,ai,af);
    }
}

// ---------------- Ensaio B: custo do caminho completo ----------------
fn cg_bench(cases:&[Case],reverse:bool){
    println!("group,mode,rep,n,loops,ns,digest");
    let mut groups:Vec<String>=cases.iter().map(|c|c.profile.clone()).collect();groups.sort();groups.dedup();
    for g in groups{
        let sel:Vec<([P;4],i64)>=cases.iter().filter(|c|c.profile==g&&c.pad>=0).map(|c|(c.p,c.pad)).collect();
        if sel.is_empty(){continue}
        let fsel:Vec<([F;4],f64)>=cases.iter().filter(|c|c.profile==g&&c.pad>=0).map(ticks).collect();
        // Fora do cronômetro: caminhos de H e digest de referência de E.
        let (mut fast,mut fb1,mut fb2)=(0u64,0u64,0u64);let mut dig_e=0u64;
        for &(p,r) in &sel{let (e,_)=cg_exact(p,r);let (h,hp)=cg_hybrid(p,r);assert_eq!(code(e),code(h));
            dig_e+=(code(e)+1) as u64;match hp{0=>fast+=1,1=>fb1+=1,_=>fb2+=1}}
        println!("{g},paths,-,{},{fast},{fb1},{fb2}",sel.len());
        let loops=(50_000+sel.len()-1)/sel.len();let modes=["F","E","H"];
        for rep in 0..9usize{
            for j in 0..3{
                let k=if reverse{2-j}else{j};let mode=modes[(rep+k)%3];
                let st=Instant::now();let mut dig=0u64;
                for _ in 0..loops{match mode{
                    "F"=>for &(p,r) in &fsel{dig+=(black_box(algebra(black_box(p),r)).map(n).unwrap_or(8)+1) as u64;},
                    "E"=>for &(p,r) in &sel{dig+=(code(black_box(cg_exact(black_box(p),r)).0)+1) as u64;},
                    _=>for &(p,r) in &sel{dig+=(code(black_box(cg_hybrid(black_box(p),r)).0)+1) as u64;},
                }}
                let ns=st.elapsed().as_nanos();
                if mode!="F"{assert_eq!(dig,dig_e*loops as u64,"digest {mode} {g}")}
                println!("{g},{mode},{rep},{},{loops},{ns},{dig}",sel.len());
            }
        }
    }
}
fn main(){
    controls();
    let a:Vec<String>=env::args().collect();
    match a[1].as_str(){
        "trace"=>cg_trace(&read(&a[2])),
        "bench"=>cg_bench(&read(&a[2]),a.get(3).is_some_and(|s|s=="reverse")),
        _=>panic!("modo desconhecido"),
    }
}
