//! S311: referência de encontro com disco móvel durante comprimento
//! contínuo guardado. Não confundir o instante da incidência com
//! o nascimento de um centro inteiro. Comprimento prefixo vem da
//! Upro real (Cpro inclusa), velocidade de condução e crescimento
//! separadas. Primeiro fs não anterior ao encontro físico.
use rug::{Rational,Integer};
use crate::{Instante,Duracao,espaco::influencia::VelocidadeLimite};
use super::{upro_tempo::LimitesComprimento,upro_crescimento_tempo::FS_PM_BASAL};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroEncontroCurvo{Tempo,Capacidade,Refinar,JaAnterior}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EncontroCurvo{Disco{instante:Instante,elapsed:u128},Reavaliar{instante:Instante}}
fn rat(n:u128,d:u128)->Rational{Rational::from((Integer::from(n),Integer::from(d)))}
/// O trecho, curvo ou reto, cresce a uma taxa de comprimento
/// guardada; para t = inicio+x, s=x/FS_PM_BASAL. A frente de
/// condução alcança a ponta quando
/// (inicio+x-fonte)*num/den >= L_prefixo+x/FS_PM_BASAL.
/// Isolar x usando racionais, sem somar atraso arredondado.
pub(crate) fn encontro_curvo(prefixo:&LimitesComprimento,inicio:Instante,fonte:Instante,pm:u64,fs_pm:u128)->Result<EncontroCurvo,ErroEncontroCurvo>{
    let duracao=u128::from(pm).checked_mul(fs_pm).ok_or(ErroEncontroCurvo::Capacidade)?;
    encontro_fracionario(prefixo,0,inicio,fonte,duracao,fs_pm)
}
/// S345: comprimento integral já certificado mais comprimento
/// contínuo acumulado em quanta de crescimento. Somar antes de
/// determinar quantum da condução; não arredondar cada metade.
pub(crate) fn encontro_fracionario(prefixo:&LimitesComprimento,parcial_fs:u128,inicio:Instante,fonte:Instante,duracao_fs:u128,fs_pm:u128)->Result<EncontroCurvo,ErroEncontroCurvo>{
    if duracao_fs==0||fs_pm==0{return Err(ErroEncontroCurvo::Tempo);}
    let (num,den)=VelocidadeLimite::CONDUCAO_UPRO.razao_pm_fs();
    let g=Rational::from(Integer::from(fs_pm));let num=Rational::from(num);let den=Rational::from(den);
    let coef=Rational::from(&num*&g)-&den;if coef<=0{return Err(ErroEncontroCurvo::Tempo);}
    let delta=Rational::from(Integer::from(inicio.femtossegundos())-Integer::from(fonte.femtossegundos()));
    let k=Rational::from(&delta*&num)*&g;
    let escala=Rational::from(&den*&g);
    let fim=duracao_fs;let parte=rat(parcial_fs,fs_pm);
    for &(b,l,h) in prefixo.intervalos(){
        let d=1u128.checked_shl(b).ok_or(ErroEncontroCurvo::Capacidade)?;
        let lo=((rat(l,d)+&parte)*&escala-&k)/&coef;
        let hi=((rat(h,d)+&parte)*&escala-&k)/&coef;
        if hi<0{return Err(ErroEncontroCurvo::JaAnterior);}
        if lo<0{continue;}
        let a=lo.ceil().numer().to_u128().ok_or(ErroEncontroCurvo::Capacidade)?;
        let b=hi.ceil().numer().to_u128().ok_or(ErroEncontroCurvo::Capacidade)?;
        if a>fim{return Ok(EncontroCurvo::Reavaliar{instante:inicio.somar(Duracao::de_femtossegundos(fim)).ok_or(ErroEncontroCurvo::Capacidade)?});}
        if a==b{return Ok(EncontroCurvo::Disco{instante:inicio.somar(Duracao::de_femtossegundos(a)).ok_or(ErroEncontroCurvo::Capacidade)?,elapsed:a});}
    }
    Err(ErroEncontroCurvo::Refinar)
}
/// Instante de chegada a um disco estacionário depois de um
/// corte: norma estática e parte racional no mesmo teto causal.
pub(crate) fn atraso_estacionario_fracionario(prefixo:&LimitesComprimento,parcial_fs:u128,fs_pm:u128)->Result<Duracao,ErroEncontroCurvo>{
    if fs_pm==0{return Err(ErroEncontroCurvo::Tempo);}
    let (num,den)=VelocidadeLimite::CONDUCAO_UPRO.razao_pm_fs();let v=Rational::from((den,num));let p=rat(parcial_fs,fs_pm);
    for &(b,l,h) in prefixo.intervalos(){
        let d=1u128.checked_shl(b).ok_or(ErroEncontroCurvo::Capacidade)?;
        let a=((rat(l,d)+&p)*&v).ceil().numer().to_u128().ok_or(ErroEncontroCurvo::Capacidade)?;
        let z=((rat(h,d)+&p)*&v).ceil().numer().to_u128().ok_or(ErroEncontroCurvo::Capacidade)?;
        if a==z{return Ok(Duracao::de_femtossegundos(a));}
    }Err(ErroEncontroCurvo::Refinar)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s345_conducao_fracionaria_sem_soma_de_tetos(){
        let g=FS_PM_BASAL;let t=Instante::de_femtossegundos;
        let p=LimitesComprimento::novo(&[]);
        assert_eq!(atraso_estacionario_fracionario(&p,g/2,g).unwrap().femtossegundos(),1352);
        assert_eq!(atraso_estacionario_fracionario(&p,g,g).unwrap().femtossegundos(),2703);
        let ini=100_000_000_000_000_000u128;let mut n=0;
        for l in [0u128,1,37_000_000,3_000_000_000]{
            let p=LimitesComprimento::novo(&[l*l]);
            for parte in [1,g/3,g/2,g-1,g+1]{
                let len=Rational::from(Integer::from(l))+rat(parte,g);
                let atraso=(len.clone()*Rational::from((100000,37))).ceil().numer().to_u128().unwrap();
                assert_eq!(atraso_estacionario_fracionario(&p,parte,g).unwrap().femtossegundos(),atraso);
                for q in [1,2,10000,g/4,g/2,g]{
                    let src=ini-atraso+q;let dur=g/2;
                    let at=|x:u128|Rational::from((Integer::from(ini+x)-Integer::from(src),Integer::from(100000)))*37>=len.clone()+rat(x,g);
                    match encontro_fracionario(&p,parte,t(ini),t(src),dur,g).unwrap(){
                        EncontroCurvo::Disco{elapsed,instante}=>{assert_eq!(instante,t(ini+elapsed));assert!(at(elapsed));if elapsed>0{assert!(!at(elapsed-1));}assert!(elapsed<=dur);},
                        EncontroCurvo::Reavaliar{instante}=>{assert_eq!(instante,t(ini+dur));assert!(!at(dur));}
                    }n+=1;
                }
            }
        }
        println!("S345 {} encontros/reavaliações com resíduo fracionário e condução certificada; duas meias extensões somam 2703fs e não 2704fs",n);
    }
    #[test]
    fn s311_encontro_no_quantum_nao_anterior(){
        let t=Instante::de_femtossegundos;let g=FS_PM_BASAL;
        let p=LimitesComprimento::novo(&[]);
        assert_eq!(encontro_curvo(&p,t(100),t(100),1,g).unwrap(),EncontroCurvo::Disco{instante:t(100),elapsed:0});
        // Avanço físico durante 1fs, não centro inteiro congelado.
        assert_eq!(encontro_curvo(&p,t(100),t(101),1,g).unwrap(),EncontroCurvo::Disco{instante:t(102),elapsed:2});
        assert_eq!(encontro_curvo(&p,t(100),t(99),1,g),Err(ErroEncontroCurvo::JaAnterior));
        assert_eq!(encontro_curvo(&p,t(100),t(100+g),1,g).unwrap(),EncontroCurvo::Reavaliar{instante:t(100+g)});
        let src=t(100+g-2703);
        assert_eq!(encontro_curvo(&p,t(100),src,1,g).unwrap(),EncontroCurvo::Disco{instante:t(100+g),elapsed:g});
        let mut n=0;
        for l in [1u128,37000,37_000_000,3_000_000_000]{
            let p=LimitesComprimento::novo(&[l*l]);let ini=100_000_000_000_000_000u128;
            let base=(l*100000)/37;
            for q in [0,1,2,10000,g/2,g-2]{
                let src=ini-base+q;
                let e=encontro_curvo(&p,t(ini),t(src),1,g).unwrap();
                if let EncontroCurvo::Disco{elapsed,..}=e{
                    let atingiu=|x:u128|rat((ini+x-src)*37,100000)>=Rational::from(Integer::from(l))+rat(x,g);
                    assert!(atingiu(elapsed));if elapsed>0{assert!(!atingiu(elapsed-1));}n+=1;
                }
            }
        }
        println!("S311 {} encontros com disco móvel comprovados por desigualdade em dois quanta adjacentes; 1fs após início não estaciona ponta",n);
    }
}
