//! S136: intervalos dirigidos na borda física, não aritmética float do Sdom.
//! O modelo de referência usa valores binários de hardware como constantes
//! exatas, e cada operação arredonda os extremos em direções opostas.
//! Refinar significa REEXECUTAR a expressão com maior precisão desde os
//! dados originais. Aumentar bits de um intervalo já obtido não o refina.
use rug::{Float,Rational,float::Round};
use crate::Instante;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroNumerico{Dados,Precisao,DivisorIncerto,Indeterminado,Capacidade,AnteriorAoUniverso}
#[derive(Clone,Debug)]
pub struct Intervalo{lo:Float,hi:Float}
impl Intervalo{
    fn valid(lo:Float,hi:Float)->Result<Self,ErroNumerico>{
        if !lo.is_finite()||!hi.is_finite()||lo>hi||lo.prec()!=hi.prec(){return Err(ErroNumerico::Dados);}
        Ok(Self{lo,hi})
    }
    pub fn bits(&self)->u32{self.lo.prec()}
    pub fn de_f64(x:f64,p:u32)->Result<Self,ErroNumerico>{
        if !x.is_finite()||p<2{return Err(ErroNumerico::Dados);}
        Self::valid(Float::with_val_round(p,x,Round::Down).0,Float::with_val_round(p,x,Round::Up).0)
    }
    pub fn de_i64(x:i64,p:u32)->Result<Self,ErroNumerico>{
        if p<2{return Err(ErroNumerico::Dados);}
        Self::valid(Float::with_val_round(p,x,Round::Down).0,Float::with_val_round(p,x,Round::Up).0)
    }
    pub fn de_racional(x:&Rational,p:u32)->Result<Self,ErroNumerico>{
        if p<2{return Err(ErroNumerico::Dados);}
        Self::valid(Float::with_val_round(p,x,Round::Down).0,Float::with_val_round(p,x,Round::Up).0)
    }
    pub fn extremos_racionais(&self)->(Rational,Rational){
        (self.lo.to_rational().unwrap(),self.hi.to_rational().unwrap())
    }
    fn p(&self,b:&Self)->u32{assert_eq!(self.bits(),b.bits(),"mistura de precisão");self.bits()}
    fn make(lo:Float,hi:Float)->Self{Self{lo,hi}}
    pub fn soma(&self,b:&Self)->Self{
        let p=self.p(b);Self::make(Float::with_val_round(p,&self.lo+&b.lo,Round::Down).0,Float::with_val_round(p,&self.hi+&b.hi,Round::Up).0)
    }
    pub fn sub(&self,b:&Self)->Self{
        let p=self.p(b);Self::make(Float::with_val_round(p,&self.lo-&b.hi,Round::Down).0,Float::with_val_round(p,&self.hi-&b.lo,Round::Up).0)
    }
    pub fn neg(&self)->Self{Self::make(-self.hi.clone(),-self.lo.clone())}
    pub fn mul(&self,b:&Self)->Self{
        let p=self.p(b);
        // Caso comum com sinais definidos requer dois produtos.
        let (l0,l1,h0,h1)=if self.lo>=0&&b.lo>=0{(&self.lo,&b.lo,&self.hi,&b.hi)}
        else if self.hi<=0&&b.hi<=0{(&self.hi,&b.hi,&self.lo,&b.lo)}
        else if self.hi<=0&&b.lo>=0{(&self.lo,&b.hi,&self.hi,&b.lo)}
        else if self.lo>=0&&b.hi<=0{(&self.hi,&b.lo,&self.lo,&b.hi)}
        else{
            let mut lo=Float::with_val_round(p,&self.lo*&b.lo,Round::Down).0;
            let mut hi=Float::with_val_round(p,&self.lo*&b.lo,Round::Up).0;
            for (a,b) in [(&self.lo,&b.hi),(&self.hi,&b.lo),(&self.hi,&b.hi)]{
                let l=Float::with_val_round(p,a*b,Round::Down).0;
                let h=Float::with_val_round(p,a*b,Round::Up).0;
                if l<lo{lo=l;}if h>hi{hi=h;}
            }
            return Self::make(lo,hi);
        };
        Self::make(Float::with_val_round(p,l0*l1,Round::Down).0,Float::with_val_round(p,h0*h1,Round::Up).0)
    }
    pub fn div(&self,b:&Self)->Result<Self,ErroNumerico>{
        let p=self.p(b);if b.lo<=0&&b.hi>=0{return Err(ErroNumerico::DivisorIncerto);}
        let mut lo=Float::with_val_round(p,&self.lo/&b.lo,Round::Down).0;
        let mut hi=Float::with_val_round(p,&self.lo/&b.lo,Round::Up).0;
        for(a,b)in [(&self.lo,&b.hi),(&self.hi,&b.lo),(&self.hi,&b.hi)]{
            let l=Float::with_val_round(p,a/b,Round::Down).0;let h=Float::with_val_round(p,a/b,Round::Up).0;
            if l<lo{lo=l;}if h>hi{hi=h;}
        }
        Self::valid(lo,hi)
    }
    pub fn max(&self,b:&Self)->Self{
        self.p(b);Self::make(if self.lo>=b.lo{self.lo.clone()}else{b.lo.clone()},if self.hi>=b.hi{self.hi.clone()}else{b.hi.clone()})
    }
    pub fn min(&self,b:&Self)->Self{
        self.p(b);Self::make(if self.lo<=b.lo{self.lo.clone()}else{b.lo.clone()},if self.hi<=b.hi{self.hi.clone()}else{b.hi.clone()})
    }
    pub fn abs(&self)->Self{self.max(&self.neg())}
    pub fn sqrt(&self)->Result<Self,ErroNumerico>{
        if self.lo<0{return Err(ErroNumerico::Indeterminado);}
        let mut l=self.lo.clone();let mut h=self.hi.clone();
        l.sqrt_round(Round::Down);h.sqrt_round(Round::Up);Self::valid(l,h)
    }
    pub fn exp(&self)->Result<Self,ErroNumerico>{
        let mut l=self.lo.clone();let mut h=self.hi.clone();
        l.exp_round(Round::Down);h.exp_round(Round::Up);Self::valid(l,h)
    }
    pub fn ln(&self)->Result<Self,ErroNumerico>{
        if self.lo<=0{return Err(ErroNumerico::Indeterminado);}
        let mut l=self.lo.clone();let mut h=self.hi.clone();
        l.ln_round(Round::Down);h.ln_round(Round::Up);Self::valid(l,h)
    }
    pub fn log10(&self)->Result<Self,ErroNumerico>{
        if self.lo<=0{return Err(ErroNumerico::Indeterminado);}
        let mut l=self.lo.clone();let mut h=self.hi.clone();
        l.log10_round(Round::Down);h.log10_round(Round::Up);Self::valid(l,h)
    }
    /// Verdade de comparação estrita apenas quando todo o intervalo prova.
    pub fn menor(&self,b:&Self)->Result<bool,ErroNumerico>{
        self.p(b);if !self.lo.is_finite()||!self.hi.is_finite()||!b.lo.is_finite()||!b.hi.is_finite(){return Err(ErroNumerico::Dados);}
        if self.hi<b.lo{Ok(true)}else if self.lo>=b.hi{Ok(false)}else{Err(ErroNumerico::Indeterminado)}
    }
    pub fn unir(&self,b:&Self)->Self{
        self.p(b);Self::make(if self.lo<=b.lo{self.lo.clone()}else{b.lo.clone()},if self.hi>=b.hi{self.hi.clone()}else{b.hi.clone()})
    }
    pub fn ponto_exato(&self)->bool{self.lo==self.hi}
}
/// A amostra global i tem instante nominal i/48000 s. Como na V18, o
/// cruzamento fica em (i-1+fr)/48000. Os extremos MPFR são convertidos
/// em racionais EXATOS antes do teto; nem 1e15 nem 48000 viram floats.
pub fn quantum_fracao(i:u64,lo:&Rational,hi:&Rational)->Result<Instante,ErroNumerico>{
    if lo< &0||hi>&1||lo>hi{return Err(ErroNumerico::Dados);}
    fn teto(i:u64,fr:&Rational)->Result<u128,ErroNumerico>{
        let mut t=fr.clone();t+=i;t-=1;t*=1_000_000_000_000_000u64;t/=48000u32;
        if t<0{return Err(ErroNumerico::AnteriorAoUniverso);}
        let c=t.ceil();c.numer().to_u128().ok_or(ErroNumerico::Capacidade)
    }
    let l=teto(i,lo)?;let h=teto(i,hi)?;
    if l!=h{return Err(ErroNumerico::Indeterminado);}Ok(Instante::de_femtossegundos(l))
}
/// Não fabricar certificado a partir do timestamp binário64 antigo.
/// Exige limites certificados de acumulador, incremento e limiar.
/// Retorna None apenas se ausência de cruzamento for provada.
pub fn cruzamento(i:u64,acc:&Intervalo,inc:&Intervalo,limiar:&Intervalo)->Result<Option<Instante>,ErroNumerico>{
    if acc.soma(inc).menor(limiar)?{return Ok(None);}
    if !acc.menor(limiar)?{return Err(ErroNumerico::Dados);}
    let (al,ah)=acc.extremos_racionais();let(il,ih)=inc.extremos_racionais();let(ul,uh)=limiar.extremos_racionais();
    if il<=0{return Err(ErroNumerico::Indeterminado);}
    let lo=(ul-ah)/ih;let hi=(uh-al)/il;
    // Se a soma acima provou cruzamento, o limite exato superior pode
    // ser limitado a 1 pela própria condição física, sem arredondamento.
    let hi=if hi>1{Rational::from(1)}else{hi};
    quantum_fracao(i,&lo,&hi).map(Some)
}
/// Política de custo, não regra física. Ao atingir o orçamento, falhar
/// fechado; jamais publicar um quantum por aproximação.
pub fn refinar<T,F>(inicial:u32,maximo:u32,mut calcular:F)->Result<(T,u32),ErroNumerico>
where F:FnMut(u32)->Result<T,ErroNumerico>{
    if inicial<2||maximo<inicial{return Err(ErroNumerico::Dados);}
    let mut p=inicial;
    loop{
        match calcular(p){
            Ok(x)=>return Ok((x,p)),
            Err(ErroNumerico::Indeterminado|ErroNumerico::DivisorIncerto)=>{
                if p==maximo{return Err(ErroNumerico::Precisao);}
                p=p.saturating_mul(2).min(maximo);
            },
            Err(e)=>return Err(e),
        }
    }
}
#[cfg(test)]
mod testes{
    use super::*;
    #[test]
    fn s136_primeiro_quantum_nao_anterior_e_limite_exato(){
        let t=quantum_fracao(3,&Rational::from(1),&Rational::from(1)).unwrap();
        assert_eq!(t.femtossegundos(),62_500_000_000);
        let t=quantum_fracao(1,&Rational::from((1,2)),&Rational::from((1,2))).unwrap();
        assert_eq!(t.femtossegundos(),10_416_666_667);
        let f=Rational::from((6,125_000_000_000u64));
        let mut hi=f.clone();hi+=Rational::from((1,1_000_000_000_000_000u64));
        assert_eq!(quantum_fracao(1,&f,&hi),Err(ErroNumerico::Indeterminado));
        assert_eq!(quantum_fracao(0,&Rational::from((1,2)),&Rational::from((1,2))),Err(ErroNumerico::AnteriorAoUniverso));
    }
    #[test]
    fn s136_refina_expressao_real_em_vez_de_rearredondar(){
        let mut alvo=Rational::from((6,125_000_000_000u64));alvo+=Rational::from((1,1u128<<100));
        let mut tentativas=vec![];
        let (t,p)=refinar(16,256,|p|{
            tentativas.push(p);
            let x=Intervalo::de_racional(&alvo,p)?;
            let(lo,hi)=x.extremos_racionais();
            quantum_fracao(1,&lo,&hi)
        }).unwrap();
        assert_eq!(t.femtossegundos(),2); // f está logo após exatamente 1 fs
        assert!(p>16);assert!(tentativas.len()>1);
        assert_eq!(refinar::<(),_>(16,64,|_|Err(ErroNumerico::Indeterminado)),Err(ErroNumerico::Precisao));
    }
    #[test]
    fn s136_cruzamento_condicionado_a_intervalos(){
        let c=|x|Intervalo::de_f64(x,128).unwrap();
        assert_eq!(cruzamento(3,&c(0.),&c(1.),&c(1.)).unwrap().unwrap().femtossegundos(),62_500_000_000);
        assert_eq!(cruzamento(3,&c(0.),&c(0.5),&c(1.)).unwrap(),None);
        let a=Intervalo::de_racional(&Rational::from((1,3)),32).unwrap();
        let b=a.soma(&a).soma(&a);
        assert_eq!(b.menor(&Intervalo::de_i64(1,32).unwrap()),Err(ErroNumerico::Indeterminado));
    }
}
