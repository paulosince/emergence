//! S301: referência matemática independente para UM quantum de
//! comprimento da corda. Ângulo de início/fim racional, comprimento
//! de arco exatamente 1 pm; R = 1/|Δθ|, não raio arbitrado.
//! MPFR só certifica limites; não publica coordenada arredondada.
//! A posição analítica é auxiliar geométrica, matéria são voxels
//! inteiros. Ainda não é guarda volumétrica nem deslocamento real.
use rug::{Float,Rational,float::Round};
use super::{upro_tateamento::EscalaAngular,upro_geometria::Espessura};
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ErroArcoCert{Angulo,Precisao,Capacidade}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ValidadeRaio{Livre,Impedida,Refinar}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ArcoCertificado{
    pub raiz:ValidadeRaio,pub delta_theta:(Rational,Rational),
    pub raio:(Rational,Rational),
    pub longitudinal:(Rational,Rational),pub lateral:(Rational,Rational)
}
fn rat(a:u128,b:u128)->Rational{Rational::from((rug::Integer::from(a),rug::Integer::from(b)))}
/// Arco de comprimento exatamente um pm, em plano local preferência/lateral.
/// Para giro zero, usar crescimento retilíneo, não inventar raio infinito.
pub fn certificar_arco(escala:EscalaAngular,k0:u64,k1:u64,e:Espessura,bits:u32)->Result<ArcoCertificado,ErroArcoCert>{
    if bits<32{return Err(ErroArcoCert::Precisao);}
    if k0==k1{return Err(ErroArcoCert::Angulo);}
    let a=escala.tangente(k0).map_err(|_|ErroArcoCert::Angulo)?;
    let b=escala.tangente(k1).map_err(|_|ErroArcoCert::Angulo)?;
    let d=u128::from(escala.max());
    // atan(b)-atan(a)=atan((b-a)/(1+a*b)), ambos em [0,1].
    let q=rat(d.checked_mul(u128::from(k0.abs_diff(k1))).ok_or(ErroArcoCert::Capacidade)?,
        d.checked_mul(d).and_then(|x|x.checked_add(u128::from(k0)*u128::from(k1))).ok_or(ErroArcoCert::Capacidade)?);
    let mut lo=Float::with_val_round(bits,&q,Round::Down).0;
    let mut hi=Float::with_val_round(bits,&q,Round::Up).0;
    lo.atan_round(Round::Down);hi.atan_round(Round::Up);
    let mut theta_lo=lo.to_rational().ok_or(ErroArcoCert::Precisao)?;theta_lo*=2;
    let mut theta_hi=hi.to_rational().ok_or(ErroArcoCert::Precisao)?;theta_hi*=2;
    if theta_lo<=0||theta_lo>theta_hi{return Err(ErroArcoCert::Precisao);}
    let rlo=Rational::from(1)/&theta_hi;let rhi=Rational::from(1)/&theta_lo;
    let r2=Rational::from(rug::Integer::from(e.raio2_pm2()));
    let raiz=if Rational::from(&rlo*&rlo)>r2{ValidadeRaio::Livre}else if Rational::from(&rhi*&rhi)<=r2{ValidadeRaio::Impedida}else{ValidadeRaio::Refinar};
    let mut x=rat(b.lateral,b.den)-rat(a.lateral,a.den);
    let mut y=rat(a.longitudinal,a.den)-rat(b.longitudinal,b.den);
    if k1<k0{x=-x;y=-y;}
    if x<0||y<0{return Err(ErroArcoCert::Angulo);}
    Ok(ArcoCertificado{raiz,delta_theta:(theta_lo,theta_hi),raio:(rlo.clone(),rhi.clone()),
        longitudinal:(Rational::from(&rlo*&x),Rational::from(&rhi*&x)),
        lateral:(Rational::from(&rlo*&y),Rational::from(&rhi*&y))})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s301_um_pm_e_raio_sem_inventar_posicao(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let d=esc.max();
        let mut n=0;let mut impedidos=0;
        for k in [0,1,2,100,d/100,d/4,d/2,d-100,d-2,d-1]{
            for passo in [1,2,3,17]{
                if k+passo>d{continue;}
                for (a,b) in [(k,k+passo),(k+passo,k)]{
                    let x=certificar_arco(esc,a,b,e,96).unwrap();let y=certificar_arco(esc,a,b,e,192).unwrap();
                    assert_eq!(x.raiz,y.raiz);
                    for (a,b) in [(&x.delta_theta,&y.delta_theta),(&x.raio,&y.raio),(&x.longitudinal,&y.longitudinal),(&x.lateral,&y.lateral)]{
                        assert!(a.0<=b.0&&a.1>=b.1);
                    }
                    let rev=certificar_arco(esc,b,a,e,192).unwrap();assert_eq!(y,rev);
                    assert!(y.longitudinal.0>=0&&y.lateral.0>=0);
                    // Chord <= 1 pm, arc is exact 1 pm by definition.
                    assert!(Rational::from(&y.longitudinal.1*&y.longitudinal.1)+Rational::from(&y.lateral.1*&y.lateral.1)<=1);
                    if passo==1{assert_eq!(y.raiz,ValidadeRaio::Livre);}
                    if y.raiz==ValidadeRaio::Impedida{impedidos+=1;}
                    n+=1;
                }
            }
        }
        assert!(impedidos>0);let a=certificar_arco(esc,0,1,e,192).unwrap();
        assert!(a.longitudinal.0>0&&a.longitudinal.1<1&&a.lateral.0>0&&a.lateral.1<1);
        println!("S301 {} arcos de comprimento 1pm certificados 96/192 bits; {} ângulos fisicamente impedidos pelo raio do corpo; retorno angular conserva deslocamento positivo",n,impedidos);
    }
}
