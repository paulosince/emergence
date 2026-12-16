//! Protocolo T21/T22 (16/12) — Ensaios A e B: predicado geométrico F / E / H.
//! Bancada; não altera motor, fontes T19–T22, regras de contato nem versões publicadas.
//! Inclui `escalas.rs` (T21-escalas com `main` renomeado), que inclui `original.rs`
//! (T21-geometria com `main` renomeado): reutiliza `Case`, `read`, `exact` (i128 checked),
//! `algebra` (Float64 do T21), `aabb` e `aabbf` sem alteração.
//!
//! F: `algebra` em ticks (Float64 não certificado) — controle e contraprova, sem autorização operacional.
//! E: `exact` (i128 checked do T21); se recusar por overflow, `exact512` (inteiro de 512 bits).
//! H: `filtro` (Float64 com limite de erro rigoroso por operação); se não certificar, E.
//! Continuidade 16/12 (CONTINUIDADE-T21-T22-H2-E2.md): E2 (inteiro por faixa provada → E), H2 (filtro estático → E)
//! e H2-E2 (filtro estático → E2). Limites gerados por cg-limites.py; prova em CG-PROVA.md.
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


// ======================= Continuidade (16/12): E2, H2, H2-E2 =======================
// Limites gerados mecanicamente por cg-limites.py (aritmética racional exata) no próprio job.
mod h2k{include!("h2const.rs");}
use h2k::*;

// Caixa local: menor canto e D = max(amplitude por eixo, pad), em i128 (exato para extremidades i64).
#[inline] fn caixa(p:&[P;4],pad:i64)->([i64;3],i128){
    let mut lo=p[0];let mut hi=p[0];
    for q in &p[1..]{for i in 0..3{lo[i]=lo[i].min(q[i]);hi[i]=hi[i].max(q[i]);}}
    let mut d=pad as i128;for i in 0..3{d=d.max(hi[i] as i128-lo[i] as i128);}
    (lo,d)
}
// E2: inteiro por faixa provada (CG-PROVA.md §4). Coordenadas locais em [0,D]; toda grandeza do núcleo
// (sem verificação) tem |x| <= m*D^k <= 2^63-1 (D <= E2_D64) ou <= 2^127-1 (D <= E2_D128). Fora disso: E.
// Caminhos: 3 = i64 provado; 4 = i128 provado; 1/2 = E (i128 checked / 512 bits).
fn cg_e2(p:[P;4],pad:i64)->(R<Ordering>,u8){
    if pad<0{return (Err(()),9)}
    let (lo,d)=caixa(&p,pad);
    if d<=E2_D64{
        let l=p.map(|q|[0,1,2].map(|i|(q[i] as i128-lo[i] as i128) as i64));
        (Ok(k64::pred(l,pad)),3)
    }else if d<=E2_D128{
        let l=p.map(|q|[0,1,2].map(|i|q[i] as i128-lo[i] as i128));
        (Ok(k128::pred(l,pad as i128)),4)
    }else{cg_exact(p,pad)}
}
// H2: filtro estático (CG-PROVA.md §6). Limite de erro de cada comparação = e_C * D^k, calculado uma vez
// por consulta com arredondamento para cima; exatidão declarada se mm_C * D^k <= 2^53.
#[inline] fn upm(x:f64,y:f64)->f64{if x==0.0||y==0.0{0.0}else{(x*y).next_up()}}
#[inline] fn limiar(c:(f64,f64,usize),dk:&[f64;7])->f64{let p=dk[c.2];if upm(c.1,p)<=TWO53{0.0}else{upm(c.0,p)}}
#[inline] fn cert(z:f64,t:f64)->Option<Ordering>{
    if z>t{Some(Ordering::Greater)}else if z< -t{Some(Ordering::Less)}else if t==0.0&&z==0.0{Some(Ordering::Equal)}else{None}
}
// Espelho de `point_segment`; vetores de diferença exatos (coordenadas locais inteiras em [0,D], D <= 2^53).
#[inline] fn h2_ps(p:F,a:F,b:F,r2:f64,dk:&[f64;7])->Option<Ordering>{
    let v=subf(b,a);let q=subf(p,a);
    if v[0]==0.0&&v[1]==0.0&&v[2]==0.0{return cert(dotf(q,q)-r2,limiar(C_QQ,dk))} // vv==0 sse v==0 (exato)
    let qv=dotf(q,v);
    if cert(qv,limiar(C_QV,dk))?!=Ordering::Greater{return cert(dotf(q,q)-r2,limiar(C_QQ,dk))}
    let vv=dotf(v,v);
    if cert(qv-vv,limiar(C_QVVV,dk))?!=Ordering::Less{let z=subf(p,b);return cert(dotf(z,z)-r2,limiar(C_ZZ,dk))}
    let c=crossf(q,v);cert(dotf(c,c)-r2*vv,limiar(C_CC,dk))
}
fn h2_filtro(p:[P;4],pad:i64)->Option<Ordering>{
    if pad<0{return None}
    let (lo,d)=caixa(&p,pad);
    if d>LIM as i128{return None}
    let l:[F;4]=p.map(|q|[0,1,2].map(|i|(q[i] as i128-lo[i] as i128) as f64));
    let df=d as f64;let mut dk=[1.0f64;7];dk[1]=df;for k in 2..7{dk[k]=upm(dk[k-1],df);}
    let [a,b,c,dd]=l;let pf=pad as f64;let r2=pf*pf;let mut best=Ordering::Greater;
    for (x,y,z) in [(a,c,dd),(b,c,dd),(c,a,b),(dd,a,b)]{
        best=best.min(h2_ps(x,y,z,r2,&dk)?);if best==Ordering::Less{return Some(best)}
    }
    let v=subf(b,a);let w=subf(dd,c);let r=subf(a,c);let n=crossf(v,w);
    let tn=limiar(C_N,&dk);let mut nz=false;let mut todos=true;
    for x in n{match cert(x,tn){Some(Ordering::Equal)=>{},Some(_)=>nz=true,None=>todos=false}}
    if !nz&&!todos{return None}
    if nz{
        let det=dotf(n,n);let aa=dotf(v,v);let bb=dotf(v,w);let cc=dotf(w,w);let d2=dotf(v,r);let ee=dotf(w,r);
        let s=bb*ee-cc*d2;let t=aa*ee-bb*d2;
        if cert(s,limiar(C_S,&dk))?!=Ordering::Less&&cert(s-det,limiar(C_SD,&dk))?!=Ordering::Greater
          &&cert(t,limiar(C_T,&dk))?!=Ordering::Less&&cert(t-det,limiar(C_TD,&dk))?!=Ordering::Greater{
            let h=dotf(r,n);best=best.min(cert(h*h-r2*det,limiar(C_H,&dk))?);
        }
    }
    Some(best)
}
fn cg_h2(p:[P;4],pad:i64)->(R<Ordering>,u8){if pad<0{return (Err(()),9)}match h2_filtro(p,pad){Some(o)=>(Ok(o),0),None=>cg_exact(p,pad)}}
// SEL (continuidade §5, variante explícita, não adotada): seleção por faixa PROVADA de D, sem alterar respostas:
// D <= E2_D64 -> i64 provado; D <= E2_D128 -> i128 provado; senão filtro estático H2 -> E. Custo do seletor incluído.
fn cg_sel(p:[P;4],pad:i64)->(R<Ordering>,u8){
    if pad<0{return (Err(()),9)}
    let (_,d)=caixa(&p,pad);
    if d<=E2_D128{return cg_e2(p,pad)}
    match h2_filtro(p,pad){Some(o)=>(Ok(o),0),None=>cg_exact(p,pad)}
}
fn cg_h2e2(p:[P;4],pad:i64)->(R<Ordering>,u8){if pad<0{return (Err(()),9)}match h2_filtro(p,pad){Some(o)=>(Ok(o),0),None=>cg_e2(p,pad)}}

// ---------------- Contador de alocações (alocações dentro do laço cronometrado) ----------------
use std::alloc::{GlobalAlloc,Layout,System};
use std::sync::atomic::{AtomicU64,Ordering as AO};
struct Conta;static ALOC:AtomicU64=AtomicU64::new(0);
unsafe impl GlobalAlloc for Conta{
    unsafe fn alloc(&self,l:Layout)->*mut u8{ALOC.fetch_add(1,AO::Relaxed);System.alloc(l)}
    unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l)}
}
#[global_allocator] static GA:Conta=Conta;
fn aloc()->u64{ALOC.load(AO::Relaxed)}
fn rss_kb()->String{fs::read_to_string("/proc/self/status").ok().and_then(|s|s.lines().find(|l|l.starts_with("VmRSS")).map(|l|l.split_whitespace().nth(1).unwrap_or("?").to_string())).unwrap_or("?".into())}

// ---------------- Funções de bancada: não inlinadas e com nome fixo (para o histograma de assembly) ----------------
#[no_mangle] #[inline(never)] fn cgb_nada(p:&[P;4],r:i64)->i8{((p[0][0]^r)&1) as i8}
#[no_mangle] #[inline(never)] fn cgb_f(p:&[F;4],r:f64)->i8{algebra(*p,r).map(n).unwrap_or(8)}
#[no_mangle] #[inline(never)] fn cgb_fc(p:&[P;4],r:i64)->i8{algebra(p.map(|q|q.map(|x|x as f64)),r as f64).map(n).unwrap_or(8)}
#[no_mangle] #[inline(never)] fn cgb_aabb(p:&[P;4],r:i64)->i8{aabb(*p,r).map(|x|x as i8).unwrap_or(9)}
#[no_mangle] #[inline(never)] fn cgb_e(p:&[P;4],r:i64)->i8{code(cg_exact(*p,r).0)}
#[no_mangle] #[inline(never)] fn cgb_h(p:&[P;4],r:i64)->i8{code(cg_hybrid(*p,r).0)}
#[no_mangle] #[inline(never)] fn cgb_e2(p:&[P;4],r:i64)->i8{code(cg_e2(*p,r).0)}
#[no_mangle] #[inline(never)] fn cgb_h2(p:&[P;4],r:i64)->i8{code(cg_h2(*p,r).0)}
#[no_mangle] #[inline(never)] fn cgb_h2e2(p:&[P;4],r:i64)->i8{code(cg_h2e2(*p,r).0)}
#[no_mangle] #[inline(never)] fn cgb_sel(p:&[P;4],r:i64)->i8{code(cg_sel(*p,r).0)}
#[no_mangle] #[inline(never)] fn cgb_hfiltro(p:&[P;4],r:i64)->i8{filtro(*p,r).map(n).unwrap_or(6)}
#[no_mangle] #[inline(never)] fn cgb_h2filtro(p:&[P;4],r:i64)->i8{h2_filtro(*p,r).map(n).unwrap_or(6)}
#[no_mangle] #[inline(never)] fn cgb_i128_checked_mul(a:i128,b:i128)->Option<i128>{a.checked_mul(b)}
#[no_mangle] #[inline(never)] fn cgb_i128_wrapping_mul(a:i128,b:i128)->i128{a.wrapping_mul(b)}
#[no_mangle] #[inline(never)] fn cgb_w512_mul(a:&W,b:&W)->W{a.mul(*b)}

fn controls2(){
    // Coerência com as faixas já provadas no T21 (512 em i64, 1e6 em i128) e constantes finitas.
    assert!(E2_D64>=512&&E2_D128>=1_000_000,"limites E2 abaixo dos do T21");
    for c in [C_QV,C_QQ,C_QVVV,C_ZZ,C_CC,C_N,C_S,C_T,C_SD,C_TD,C_H]{assert!(c.0.is_finite()&&c.0>0.0&&c.1.is_finite()&&c.1>=1.0&&c.2<=6);}
    // Fumaça nas fronteiras das faixas: todas as combinações de cantos {0,D}^3 (no build overflow-checks, overflow = pânico).
    let mut k=0u64;
    for d in [E2_D64 as i64,E2_D128 as i64]{
        let cs:Vec<P>=(0..8).map(|m|[(m&1) as i64*d,((m>>1)&1) as i64*d,((m>>2)&1) as i64*d]).collect();
        for a in &cs{for b in &cs{for c in &cs{for e in &cs{for pad in [0,1,d/2,d]{
            let p=[*a,*b,*c,*e];let x=code(exact512(p,pad));
            assert_eq!(code(cg_e2(p,pad).0),x);assert_eq!(code(cg_h2e2(p,pad).0),x);assert_eq!(code(cg_h2(p,pad).0),x);assert_eq!(code(cg_sel(p,pad).0),x);k+=1;
        }}}}}
    }
    assert_eq!(cgb_i128_checked_mul(i128::MAX,2),None);assert_eq!(cgb_i128_wrapping_mul(3,4),12);
    assert_eq!(cgb_w512_mul(&W::from_i128(-3),&W::from_i128(4)).0,W::from_i128(-12).0);
    eprintln!("CONTROLES E2/H2: ok (E2_D64={E2_D64}, E2_D128={E2_D128}, {k} configurações de canto)");
}

fn cg_trace(cases:&[Case]){
    println!("case,F,E,E_path,H,H_path,E2,E2_path,H2,H2_path,H2E2,H2E2_path,SEL,SEL_path,aabb_int,aabb_ticks");
    for c in cases{
        let (e,ep)=cg_exact(c.p,c.pad);let (h,hp)=cg_hybrid(c.p,c.pad);
        let (e2,e2p)=cg_e2(c.p,c.pad);let (h2,h2p)=cg_h2(c.p,c.pad);let (x,xp)=cg_h2e2(c.p,c.pad);let (sl,slp)=cg_sel(c.p,c.pad);
        let (t,r)=ticks(c);
        let ai=aabb(c.p,c.pad).map(|x|x as i8).unwrap_or(9);
        let af=if c.pad<0{9}else{aabbf(t,r) as i8};
        println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",c.name,cg_float(c),code(e),ep,code(h),hp,code(e2),e2p,code(h2),h2p,code(x),xp,code(sl),slp,ai,af);
    }
}

// ---------------- Ensaio B (continuidade §4): custo do caminho completo, pareado na mesma VM ----------------
type Q=([P;4],i64);type QF=([F;4],f64);
fn lote(mode:&str,sel:&[Q],fsel:&[QF],loops:usize)->(u128,u64,u64){
    let a0=aloc();let st=Instant::now();let mut dig=0u64;
    macro_rules! run{($f:ident,$v:expr)=>{for _ in 0..loops{for (p,r) in $v.iter(){dig+=(black_box($f(black_box(p),*r))+1) as u64;}}}}
    match mode{
        "nada"=>run!(cgb_nada,sel),"F"=>run!(cgb_f,fsel),"Fc"=>run!(cgb_fc,sel),"AABB"=>run!(cgb_aabb,sel),
        "E"=>run!(cgb_e,sel),"H"=>run!(cgb_h,sel),"E2"=>run!(cgb_e2,sel),"H2"=>run!(cgb_h2,sel),"H2E2"=>run!(cgb_h2e2,sel),"SEL"=>run!(cgb_sel,sel),
        "Hfiltro"=>run!(cgb_hfiltro,sel),"H2filtro"=>run!(cgb_h2filtro,sel),_=>panic!("modo {mode}"),
    }
    (st.elapsed().as_nanos(),dig,aloc()-a0)
}
const DECISAO:[&str;6]=["E","H","E2","H2","H2E2","SEL"];
// 9 lotes; ordem dos modos rotacionada a cada lote (e invertida no job reverse); 1 lote de aquecimento descartado.
fn medir(g:&str,sel:&[Q],modes:&[&str],reverse:bool,alvo:usize){
    if sel.is_empty(){return}
    let fsel:Vec<QF>=sel.iter().map(|(p,r)|(p.map(|q|q.map(|x|x as f64)),*r as f64)).collect();
    let dig_e:u64=sel.iter().map(|&(p,r)|(code(cg_exact(p,r).0)+1) as u64).sum();
    let loops=alvo.div_ceil(sel.len());let m=modes.len();
    for md in modes{lote(md,sel,&fsel,1);}
    for rep in 0..9usize{for j in 0..m{
        let k=if reverse{m-1-j}else{j};let md=modes[(rep+k)%m];
        let (ns,dig,al)=lote(md,sel,&fsel,loops);
        if DECISAO.contains(&md){assert_eq!(dig,dig_e*loops as u64,"digest {md} {g}")}
        println!("lot,{g},{md},{rep},{},{loops},{ns},{dig},{al}",sel.len());
    }}
}
fn cg_bench(cases:&[Case],reverse:bool){
    println!("info,size_of_Q,{}",std::mem::size_of::<Q>());println!("info,size_of_QF,{}",std::mem::size_of::<QF>());
    println!("info,size_of_W,{}",std::mem::size_of::<W>());println!("info,size_of_T,{}",std::mem::size_of::<T>());
    println!("info,rss_inicio_kb,{}",rss_kb());
    let all=["nada","F","Fc","AABB","E","H","E2","H2","H2E2","SEL"];
    let mut groups:Vec<String>=cases.iter().map(|c|c.profile.clone()).collect();groups.sort();groups.dedup();
    for g in &groups{
        let sel:Vec<Q>=cases.iter().filter(|c|&c.profile==g&&c.pad>=0).map(|c|(c.p,c.pad)).collect();
        for &(p,r) in &sel{
            for (col,pth) in [("E",cg_exact(p,r).1),("H",cg_hybrid(p,r).1),("E2",cg_e2(p,r).1),("H2",cg_h2(p,r).1),("H2E2",cg_h2e2(p,r).1),("SEL",cg_sel(p,r).1)]{
                ROTAS.with(|m|*m.borrow_mut().entry((g.clone(),col,pth)).or_insert(0)+=1);
            }
        }
        medir(g,&sel,&all,reverse,50_000);
    }
    ROTAS.with(|m|for ((g,c,p),k) in m.borrow().iter(){println!("rota,{g},{c},{p},{k}");});
    // Estratos por rota, só no corpus original (20.493 válidas; pesos = contagens do corpus congelado).
    let orig:Vec<Q>=cases.iter().filter(|c|c.pad>=0&&!c.profile.starts_with("sup/")).map(|c|(c.p,c.pad)).collect();
    let estratos:Vec<(&str,Vec<Q>,Vec<&str>)>=vec![
        ("rota:E:i128_checked",filtra(&orig,|&(p,r):&Q|cg_exact(p,r).1==1),vec!["E","E2"]),
        ("rota:E:512",filtra(&orig,|&(p,r):&Q|cg_exact(p,r).1==2),vec!["E","E2"]),
        ("rota:E2:i64_provado",filtra(&orig,|&(p,r):&Q|cg_e2(p,r).1==3),vec!["E2","E","H2E2","SEL"]),
        ("rota:E2:i128_provado",filtra(&orig,|&(p,r):&Q|cg_e2(p,r).1==4),vec!["E2","E","H2E2","SEL"]),
        ("rota:E2:recurso_E",filtra(&orig,|&(p,r):&Q|matches!(cg_e2(p,r).1,1|2)),vec!["E2","E","H2","SEL"]),
        ("rota:H:certifica",filtra(&orig,|&(p,r):&Q|cg_hybrid(p,r).1==0),vec!["H","Hfiltro","E"]),
        ("rota:H:inconclusivo",filtra(&orig,|&(p,r):&Q|cg_hybrid(p,r).1!=0),vec!["H","Hfiltro","E"]),
        ("rota:H2:certifica",filtra(&orig,|&(p,r):&Q|cg_h2(p,r).1==0),vec!["H2","H2filtro","E","E2","H2E2"]),
        ("rota:H2:inconclusivo",filtra(&orig,|&(p,r):&Q|cg_h2(p,r).1!=0),vec!["H2","H2filtro","E","E2","H2E2"]),
        ("par:H_e_H2_certificam",filtra(&orig,|&(p,r):&Q|cg_hybrid(p,r).1==0&&cg_h2(p,r).1==0),vec!["Hfiltro","H2filtro","E","E2","F"]),
        ("todos:original",orig.clone(),all.to_vec()),
    ];
    for (g,sel,modes) in &estratos{println!("info,n_{g},{}",sel.len());medir(g,sel,modes,reverse,200_000);}
    // Conjunto grande (tráfego de memória): 1.000.000 consultas sorteadas do corpus original (LCG fixo), 3 passagens.
    let rss0=rss_kb();let mut x:u64=0x9E3779B97F4A7C15;let big:Vec<Q>=(0..1_000_000).map(|_|{x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);orig[((x>>33) as usize)%orig.len()]}).collect();
    println!("info,rss_antes_grande_kb,{rss0}");println!("info,rss_depois_grande_kb,{}",rss_kb());
    println!("info,bytes_grande,{}",big.len()*std::mem::size_of::<Q>());
    let fbig:Vec<QF>=big.iter().map(|(p,r)|(p.map(|q|q.map(|x|x as f64)),*r as f64)).collect();
    println!("info,rss_depois_grande_f64_kb,{}",rss_kb());
    let dig_e:u64=big.iter().map(|&(p,r)|(code(cg_exact(p,r).0)+1) as u64).sum();
    let modes=["F","E","E2","H","H2","H2E2","SEL"];
    for rep in 0..3usize{for j in 0..7{let k=if reverse{6-j}else{j};let md=modes[(rep+k)%7];
        let (ns,dig,al)=lote(md,&big,&fbig,1);
        if DECISAO.contains(&md){assert_eq!(dig,dig_e,"digest grande {md}")}
        println!("lot,grande:1e6,{md},{rep},{},1,{ns},{dig},{al}",big.len());
    }}
    println!("info,rss_fim_kb,{}",rss_kb());
}
fn filtra(o:&[Q],f:impl Fn(&Q)->bool)->Vec<Q>{o.iter().filter(|q|f(q)).copied().collect()}
thread_local!{static ROTAS:std::cell::RefCell<std::collections::BTreeMap<(String,&'static str,u8),u64>>=Default::default();}

// ---------------- Controles de 512 bits contra Python (entrada gerada por cg-oraculo.py w512-gen) ----------------
fn wh(s:&str)->W{assert_eq!(s.len(),128);let mut r=[0u64;8];for i in 0..8{r[i]=u64::from_str_radix(&s[128-16*(i+1)..128-16*i],16).unwrap();}W(r)}
fn hw(w:W)->String{(0..8).rev().map(|i|format!("{:016x}",w.0[i])).collect()}
fn w512(path:&str){
    for l in fs::read_to_string(path).unwrap().lines(){
        let v:Vec<&str>=l.split(' ').collect();let op=v[0];
        let s=match op{
            "fromi"=>hw(W::from_i128(v[1].parse().unwrap())),
            _=>{let a=wh(v[1]);let b=wh(v[2]);match op{
                "add"=>hw(a.add(b)),"sub"=>hw(a.sub(b)),"mul"=>hw(a.mul(b)),"neg"=>hw(a.neg()),
                "sign"=>n(a.sign()).to_string(),"cmp"=>n(a.cmpw(b)).to_string(),_=>panic!("op {op}")}}
        };
        println!("{op} {s}");
    }
}
fn main(){
    controls();controls2();
    let a:Vec<String>=env::args().collect();
    match a[1].as_str(){
        "trace"=>{let mut c=read(&a[2]);c.extend(read(&a[3]));cg_trace(&c)},
        "bench"=>{let mut c=read(&a[2]);c.extend(read(&a[3]));cg_bench(&c,a.get(4).is_some_and(|s|s=="reverse"))},
        "w512"=>w512(&a[2]),
        _=>panic!("modo desconhecido"),
    }
}
