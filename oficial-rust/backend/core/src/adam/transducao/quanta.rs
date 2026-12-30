//! S132: conversão auditável de segundos binários V18 em um instante
//! da grade de 1 fs. Sem multiplicação float ou tolerância. Teto é uma
//! convenção candidata explícita (nunca antecipar o instante da referência),
//! não autorização de alterar o universo oficial.
use crate::Instante;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroQuantizar{NaoFinito,Negativo,Capacidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TempoQuantizado{pub instante:Instante,pub arredondado:bool}
pub fn teto_fs(bits:u64)->Result<TempoQuantizado,ErroQuantizar>{
    let mag=bits&0x7fff_ffff_ffff_ffff;
    if mag==0{return Ok(TempoQuantizado{instante:Instante::ZERO,arredondado:false});}
    let e=((mag>>52)&0x7ff) as i32;
    if e==0x7ff{return Err(ErroQuantizar::NaoFinito);}
    if bits>>63!=0{return Err(ErroQuantizar::Negativo);}
    let frac=mag&((1u64<<52)-1);
    let (m,k)=if e==0{(u128::from(frac),-1074)}else{(u128::from(frac|(1u64<<52)),e-1023-52)};
    let n=m.checked_mul(1_000_000_000_000_000).ok_or(ErroQuantizar::Capacidade)?;
    let (q,resto)=if k>=0{
        let fator=1u128.checked_shl(k as u32).ok_or(ErroQuantizar::Capacidade)?;
        (n.checked_mul(fator).ok_or(ErroQuantizar::Capacidade)?,false)
    }else{
        let k=(-k) as u32;
        if k>=128{(1,true)}
        else{
            let q=n>>k;let r=n&((1u128<<k)-1);
            (q.checked_add(u128::from(r!=0)).ok_or(ErroQuantizar::Capacidade)?,r!=0)
        }
    };
    Ok(TempoQuantizado{instante:Instante::de_femtossegundos(q),arredondado:resto})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn conversao_sem_float_na_decisao(){
        assert_eq!(teto_fs(1.0f64.to_bits()).unwrap().instante.femtossegundos(),1_000_000_000_000_000);
        assert!(!teto_fs(0.5f64.to_bits()).unwrap().arredondado);
        assert_eq!(teto_fs(1).unwrap().instante.femtossegundos(),1);
        assert_eq!(teto_fs((-1.0f64).to_bits()),Err(ErroQuantizar::Negativo));
        assert_eq!(teto_fs(f64::INFINITY.to_bits()),Err(ErroQuantizar::NaoFinito));
        assert_eq!(teto_fs(f64::MAX.to_bits()),Err(ErroQuantizar::Capacidade));
    }
}
