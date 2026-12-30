//! S138: produto escalar FIR binário EXATO, sem FFT dependente de lote.
//! A amostra e o coeficiente binário64 congelado são diádicos exatos.
//! Cada produto tem até 106 bits; acumuladores inteiros separados por
//! sinal preservam todos os bits antes de uma única conversão dirigida.
//! O tamanho do acumulador deriva dos expoentes e número de parcelas,
//! nunca da magnitude desejada do evento.
use rug::{Integer,Rational,integer::Order};
use super::numerica_certificada::{Intervalo,ErroNumerico as E};
#[derive(Clone,Copy,Debug)]
struct Diadico{m:u64,e:i32,neg:bool}
fn decompor(v:f64)->Result<Diadico,E>{
    if !v.is_finite(){return Err(E::Dados);}
    let b=v.to_bits();let exp=((b>>52)&2047) as i32;let fr=b&((1u64<<52)-1);
    let (mut m,mut e)=if exp==0{(fr,-1074)}else{(fr|(1u64<<52),exp-1023-52)};
    if m!=0{let k=m.trailing_zeros();m>>=k;e+=k as i32;}
    Ok(Diadico{m,e,neg:b>>63!=0})
}
fn faixa(v:&[Diadico])->Option<(i32,i32)>{
    let mut it=v.iter().filter(|x|x.m!=0).map(|x|x.e);
    let f=it.next()?;Some(it.fold((f,f),|(l,h),x|(l.min(x),h.max(x))))
}
fn add(v:&mut [u64],mut i:usize,mut x:u64)->Result<(),E>{
    while x!=0{
        let y=v.get_mut(i).ok_or(E::Capacidade)?;
        let(z,c)=y.overflowing_add(x);*y=z;x=u64::from(c);i+=1;
    }Ok(())
}
fn add_shift(v:&mut [u64],p:u128,sh:usize)->Result<(),E>{
    let j=sh/64;let s=sh%64;
    let l=p as u64;let h=(p>>64) as u64;
    if s==0{add(v,j,l)?;add(v,j+1,h)?;}
    else{
        add(v,j,l<<s)?;
        add(v,j+1,(h<<s)|(l>>(64-s)))?;
        add(v,j+2,h>>(64-s))?;
    }Ok(())
}
/// Preparar UMA vez para uma pressão e uma faixa de hardware. Não há
/// mudança por bloco: y[i] = sum_j x[i-j]*h[j], com zero prévio.
pub struct FirExata{pressao:Vec<Diadico>,kernel:Vec<Diadico>,exp:i32,limbs:usize}
impl FirExata{
    pub fn nova(pressao:&[f64],kernel:&[f64])->Result<Self,E>{
        if pressao.is_empty()||kernel.is_empty(){return Err(E::Dados);}
        let x=pressao.iter().map(|&v|decompor(v)).collect::<Result<Vec<_>,E>>()?;
        let h=kernel.iter().map(|&v|decompor(v)).collect::<Result<Vec<_>,E>>()?;
        let (exp,limbs)=match(faixa(&x),faixa(&h)){
            (Some((xl,xh)),Some((hl,hh)))=>{
                let e=xl+hl;let b=(xh+hh-e) as usize+106+usize::BITS as usize-h.len().leading_zeros() as usize+1;
                (e,b.div_ceil(64)+1)
            },
            _=>(0,3)
        };
        Ok(Self{pressao:x,kernel:h,exp,limbs})
    }
    fn dot(&self,i:usize,positivos:&mut[u64],negativos:&mut[u64])->Result<Rational,E>{
        positivos.fill(0);negativos.fill(0);
        if i>=self.pressao.len(){return Err(E::Dados);}
        for j in 0..self.kernel.len().min(i+1){
            let a=self.pressao[i-j];let b=self.kernel[j];
            if a.m==0||b.m==0{continue;}
            let m=u128::from(a.m)*u128::from(b.m);
            let sh=usize::try_from(a.e+b.e-self.exp).map_err(|_|E::Dados)?;
            if a.neg^b.neg{add_shift(negativos,m,sh)?;}else{add_shift(positivos,m,sh)?;}
        }
        let mut n=Integer::from_digits(positivos,Order::Lsf)-Integer::from_digits(negativos,Order::Lsf);
        if self.exp>=0{n<<=self.exp as u32;Ok(Rational::from(n))}
        else{let d=Integer::from(1)<<(-self.exp) as u32;Ok(Rational::from((n,d)))}
    }
    pub fn calcular(&self,p:u32)->Result<Vec<Intervalo>,E>{
        let mut a=vec![0;self.limbs];let mut b=vec![0;self.limbs];
        (0..self.pressao.len()).map(|i|Intervalo::de_racional(&self.dot(i,&mut a,&mut b)?,p)).collect()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s136_produto_fir_exato_contra_racionais_independentes(){
        let x=[0.,1.,-2.3,1e-90,1e-300,1e100,-1e100,1.2345678901234567,-0.000001];
        let h=[-3.7,0.,2.1,1e-120,1e-200,1.,-0.23,0.4];
        let fir=FirExata::nova(&x,&h).unwrap();let out=fir.calcular(256).unwrap();
        for(i,y)in out.iter().enumerate(){
            let mut ref_=Rational::new();
            for j in 0..h.len().min(i+1){ref_+=Rational::try_from(x[i-j]).unwrap()*Rational::try_from(h[j]).unwrap();}
            let(lo,hi)=y.extremos_racionais();assert!(lo<=ref_&&ref_<=hi);
        }
        let f=FirExata::nova(&[1.,1.,1.],&[1.,1.,1.]).unwrap().calcular(64).unwrap();
        assert_eq!(f[2].extremos_racionais(),(Rational::from(3),Rational::from(3)));
    }
}
