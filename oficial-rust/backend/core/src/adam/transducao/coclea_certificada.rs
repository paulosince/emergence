//! S139: reflexo, FIR e SOS certificados. Os coeficientes do hardware
//! são os dados do modelo histórico. Nenhuma decisão depende de erro
//! de FFT, ordem de particionamento ou arredondamento para perto.
use std::collections::VecDeque;
use super::{hardware_v18::HardwareAuditivoV18,reflexo_v18::HardwareReflexo,coclea_v18::HardwareCoclea,
    fir_certificada::FirExata,numerica_certificada::{Intervalo as I,ErroNumerico as E}};
type Vetor=[I;2];type Matriz=[[I;2];2];
fn mv(a:&Matriz,x:&Vetor)->Vetor{
    [a[0][0].mul(&x[0]).soma(&a[0][1].mul(&x[1])),a[1][0].mul(&x[0]).soma(&a[1][1].mul(&x[1]))]
}
fn mm(a:&Matriz,b:&Matriz)->Matriz{
    std::array::from_fn(|i|std::array::from_fn(|j|a[i][0].mul(&b[0][j]).soma(&a[i][1].mul(&b[1][j]))))
}
/// A história do reflexo é compartilhada pelos dois ouvidos e faixas.
/// ramos subida/descida que se sobrepõem são encerrados por união, sem
/// escolher um lado. A eventual incerteza de emissão exige refinamento.
pub fn reflexo(hw:&HardwareReflexo,pressao:&[Vec<f64>;2],p:u32)->Result<Vec<I>,E>{
    let n=pressao[0].len();
    if n==0||pressao[1].len()!=n||hw.janela==0||hw.p_ref<=0.0{return Err(E::Dados);}
    let f=|x|I::de_f64(x,p);let zero=f(0.)?;let um=f(1.)?;let vinte=f(20.)?;let pref=f(hw.p_ref)?;
    let eps=f(1e-12)?;let up=f(hw.alpha_subida)?;let down=f(hw.alpha_descida)?;
    let j=I::de_i64(i64::try_from(hw.janela).map_err(|_|E::Capacidade)?,p)?;
    let mut total=[zero.clone(),zero.clone()];let mut hist=[VecDeque::from([zero.clone()]),VecDeque::from([zero.clone()])];
    let mut nivel=Vec::with_capacity(n);let mut prev:Option<I>=None;
    for i in 0..n{
        let mut best=zero.clone();
        for ear in 0..2{
            let v=f(pressao[ear][i])?;
            total[ear]=total[ear].soma(&v.mul(&v));
            if hist[ear].len()>hw.janela{hist[ear].pop_front();}
            let rms=total[ear].sub(hist[ear].front().ok_or(E::Dados)?).max(&zero).div(&j)?.sqrt()?;
            hist[ear].push_back(total[ear].clone());best=best.max(&rms);
        }
        let l=vinte.mul(&best.div(&pref)?.soma(&eps).log10()?);
        let y=if let Some(y)=prev.as_ref(){
            let mistura=|a:&I|a.mul(y).soma(&um.sub(a).mul(&l));
            match y.menor(&l){
                Ok(true)=>mistura(&up),Ok(false)=>mistura(&down),
                Err(E::Indeterminado)=>mistura(&up).unir(&mistura(&down)),Err(e)=>return Err(e),
            }
        }else{l.clone()};
        prev=Some(y.clone());nivel.push(y);
    }
    Ok(nivel)
}
fn atenuacao(hw:&HardwareReflexo,k:usize,nivel:&[I],p:u32)->Result<Vec<I>,E>{
    let a=hw.faixas.get(k).ok_or(E::Dados)?;let f=|x|I::de_f64(x,p);
    let (lim,atraso,max,incl,zero)=(f(hw.limiar)?,f(a.atraso_db)?,f(a.max_db)?,f(a.inclinacao)?,f(0.)?);
    Ok(nivel.iter().map(|l|incl.mul(&l.sub(&lim).sub(&atraso).max(&zero)).min(&max)).collect())
}
/// Forma direta II transposta da V18, reescrita como sistema linear
/// z'=Az+Bx, y=b0*x+z[0]. Para evitar explosão artificial de intervalos
/// pela realimentação, propaga-se o estado anterior por A^k. A dimensão
/// do bloco vem de prova de contração (norma infinito de A^k < 1).
fn sos(x:&[I],s:[f64;6],p:u32)->Result<Vec<I>,E>{
    if s[3]!=1.0{return Err(E::Dados);}
    let f=|x|I::de_f64(x,p);let (z,u)=(f(0.)?,f(1.)?);
    let (b0,b1,b2,a1,a2)=(f(s[0])?,f(s[1])?,f(s[2])?,f(s[4])?,f(s[5])?);
    let a=[[a1.neg(),u.clone()],[a2.neg(),z.clone()]];
    let b=[b1.sub(&a1.mul(&b0)),b2.sub(&a2.mul(&b0))];
    let id=[[u.clone(),z.clone()],[z.clone(),u.clone()]];
    let mut pot=vec![id];let mut impulse=vec![b.clone()];
    let mut bloco=None;
    for k in 1..=1024{
        let q=mm(&pot[k-1],&a);
        let fila=|i:usize|q[i][0].abs().soma(&q[i][1].abs());
        let contrai=matches!(fila(0).menor(&u),Ok(true))&&matches!(fila(1).menor(&u),Ok(true));
        impulse.push(mv(&q,&b));pot.push(q);
        if contrai{bloco=Some(k);break;}
    }
    let bloco=bloco.ok_or(E::Indeterminado)?;
    let mut estado=[z.clone(),z.clone()];let mut out=Vec::with_capacity(x.len());
    for trecho in x.chunks(bloco){
        // A^k*estado_inicial + soma A^(k-1-j)*B*x_j.
        let calcula=|k:usize,estado:&Vetor|{
            let mut y=mv(&pot[k],estado);
            for j in 0..k{for i in 0..2{y[i]=y[i].soma(&impulse[k-1-j][i].mul(&trecho[j]));}}
            y
        };
        for(k,v)in trecho.iter().enumerate(){let s=calcula(k,&estado);out.push(b0.mul(v).soma(&s[0]));}
        estado=calcula(trecho.len(),&estado);
    }
    Ok(out)
}
pub fn comando(hw:&HardwareCoclea,rf:&HardwareReflexo,faixa:usize,pressao:&[f64],nivel:&[I],p:u32)->Result<Vec<I>,E>{
    let h=hw.faixas.get(faixa).ok_or(E::Dados)?;
    if nivel.len()!=pressao.len()||h.kappa<=0.0||nivel.iter().any(|x|x.bits()!=p){return Err(E::Dados);}
    let fir=FirExata::nova(pressao,&h.fir)?.calcular(p)?;
    let at=atenuacao(rf,faixa,nivel,p)?;
    let f=|x|I::de_f64(x,p);let zero=f(0.)?;let vinte=f(20.)?;let dez=f(10.)?;
    // 10^(-at/20) = exp(ln(10)*(-at/20)). ln(10)=ln(2)*log2(10)
    // não usar constante aproximada. MPFR calcula ln com arredondamento.
    let ln10=dez.ln()?;
    let mut v=Vec::with_capacity(pressao.len());
    for (x,a)in fir.iter().zip(&at){
        let g=a.neg().div(&vinte)?.mul(&ln10).exp()?;
        v.push(x.mul(&g).max(&zero));
    }
    for s in &hw.sos{v=sos(&v,*s,p)?;}
    let k=f(h.kappa)?;
    v.iter().map(|x|x.div(&k)).collect()
}
/// Entrada física dos dois ouvidos distinta da pressão no microfone.
pub fn cadeia_faixa(hw:&HardwareAuditivoV18,faixa:usize,ear:usize,pre:&[Vec<f64>;2],micro:&[Vec<f64>;2],p:u32)->Result<Vec<I>,E>{
    if ear>1||micro[ear].len()!=pre[0].len(){return Err(E::Dados);}
    let n=reflexo(&hw.reflexo,pre,p)?;
    comando(&hw.coclea,&hw.reflexo,faixa,&micro[ear],&n,p)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s136_sos_contido_em_oraculo_racional(){
        use rug::Rational;
        // Filtro estável, mesmo estado e equações de referência.
        let s=[0.11,0.22,0.11,1.,-1.1,0.4];
        let vals:Vec<_>=(0..128).map(|i|if i%7==0{1.0}else if i%3==0{-0.3}else{0.0}).collect();
        let v=vals.iter().map(|x|I::de_f64(*x,96).unwrap()).collect::<Vec<_>>();
        let out=sos(&v,s,96).unwrap();
        let a=s.map(|x|Rational::try_from(x).unwrap());
        let mut z=[Rational::new(),Rational::new()];
        for (i,x)in vals.iter().enumerate(){
            let x=Rational::try_from(*x).unwrap();
            let y=a[0].clone()*&x+&z[0];
            z=[a[1].clone()*&x-a[4].clone()*&y+&z[1],a[2].clone()*&x-a[5].clone()*&y];
            let(l,h)=out[i].extremos_racionais();assert!(l<=y&&y<=h);
        }
    }
}
