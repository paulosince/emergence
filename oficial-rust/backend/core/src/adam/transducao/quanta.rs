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

/// S205: relógio da borda em índice absoluto INTEIRO e fase binária
/// local. 10^15/48000 = 62.500.000.000/3 fs. A fase ainda é a
/// aproximação dinâmica V18 (referência certificada permanece
/// independente), mas não perde quanta ao somar segundos absolutos.
/// (ig-1+fr)*62.500.000.000/3 -> primeiro quantum não anterior
/// à fração binária efetivamente produzida.
pub fn teto_amostra_fs(ig:i64,fr_bits:u64)->Result<TempoQuantizado,ErroQuantizar>{
    if ig<0{return Err(ErroQuantizar::Negativo);}
    let mag=fr_bits&0x7fff_ffff_ffff_ffff;
    let e=((mag>>52)&0x7ff) as i32;
    if e==0x7ff{return Err(ErroQuantizar::NaoFinito);}
    if fr_bits>>63!=0&&mag!=0{return Err(ErroQuantizar::Negativo);}
    if mag>1.0f64.to_bits(){return Err(ErroQuantizar::Capacidade);}
    const P:u128=62_500_000_000;
    let base=(i128::from(ig)-1).checked_mul(P as i128).ok_or(ErroQuantizar::Capacidade)?;
    let q=base.div_euclid(3);let r=base.rem_euclid(3) as u128;
    let (extra,arredondado)=if mag==0{(u128::from(r!=0),r!=0)}else{
        let f=mag&((1u64<<52)-1);
        let(m,k)=if e==0{(u128::from(f),1074u32)}else{(u128::from(f|(1u64<<52)),(1023+52-e) as u32)};
        let n=m.checked_mul(P).ok_or(ErroQuantizar::Capacidade)?;
        // Se k >126, n/2^k <1 (m<=2^53, P<2^36);
        // 0 < r+n/2^k <3, teto unitário.
        if k>126{(1,true)}else{
            let den=1u128<<k;let num=r.checked_mul(den).and_then(|x|x.checked_add(n)).ok_or(ErroQuantizar::Capacidade)?;
            let d=3*den;let resto=num%d;(num/d+u128::from(resto!=0),resto!=0)
        }
    };
    let fs=q.checked_add(i128::try_from(extra).map_err(|_|ErroQuantizar::Capacidade)?).ok_or(ErroQuantizar::Capacidade)?;
    Ok(TempoQuantizado{instante:Instante::de_femtossegundos(u128::try_from(fs).map_err(|_|ErroQuantizar::Negativo)?),arredondado})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s205_relogio_amostral_preserva_fs_ao_deslocar_horas(){
        let salto=8*3600*48000i64;let fs=8*3600*1_000_000_000_000_000u128;
        for i in 1..301{for f in [0.,0.125,0.25,0.5,0.75,1.0,f64::from_bits(1),f64::from_bits(1.0f64.to_bits()-1)]{
            let a=teto_amostra_fs(i,f.to_bits()).unwrap();let b=teto_amostra_fs(i+salto,f.to_bits()).unwrap();
            assert_eq!(b.instante.femtossegundos()-a.instante.femtossegundos(),fs);assert_eq!(a.arredondado,b.arredondado);
        }}
        assert_eq!(teto_amostra_fs(1,0.5f64.to_bits()).unwrap().instante.femtossegundos(),10_416_666_667);
        assert_eq!(teto_amostra_fs(1,0.75f64.to_bits()).unwrap().instante.femtossegundos(),15_625_000_000);
        assert!(!teto_amostra_fs(1,0.75f64.to_bits()).unwrap().arredondado);
        assert_eq!(teto_amostra_fs(0,1.0f64.to_bits()).unwrap().instante,Instante::ZERO);
        assert_eq!(teto_amostra_fs(0,0.5f64.to_bits()),Err(ErroQuantizar::Negativo));
        println!("S205 2400 fases deslocadas 8h com diferença exata em fs, sem segundo absoluto float");
    }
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
