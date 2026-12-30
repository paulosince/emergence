//! S137: dinâmica de emissão pré-porta da V18 com decisões numéricas
//! certificadas (inclui reservas Utrd). Não simula Upro virtual.
//! Constantes do hardware são dados exatos da calibração binária congelada;
//! relógio amostral 48 kHz é racional. Não derivar quanta de timestamp f64.
//! A fonte de comandos deve reconstruir intervalos desde os dados originais
//! na precisão solicitada; este módulo não certifica sozinho a cóclea.
use rug::Rational;
use crate::Instante;
use super::{motor_v18::{Calibracao,Ponto},numerica_certificada::{Intervalo as I,ErroNumerico as E,cruzamento,refinar}};
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EmissaoFaixaCertificada{ponto:u32,instante:Instante}
impl EmissaoFaixaCertificada{
    pub fn ponto(&self)->u32{self.ponto}
    pub fn instante(&self)->Instante{self.instante}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ResultadoFaixa{pub emissoes:Vec<EmissaoFaixaCertificada>,pub bloqueadas_reserva:u64,pub precisao_bits:u32}
struct C{u:I,emax:I,td:I,m:I,ttau:I,dtau:I,dt:I,zero:I,um:I,quatro:I,dois:I,eps:I,tau0:I,tau3:I}
impl C{
    fn nova(a:Calibracao,p:u32)->Result<Self,E>{
        let f=|x|I::de_f64(x,p);let z=f(0.)?;let um=f(1.)?;let quatro=f(4.)?;
        if [a.u,a.td_u,a.m_u,a.ttau_u,a.tc_u3,a.tau0_u].iter().any(|x|!x.is_finite()||*x<=0.){return Err(E::Dados);}
        Ok(Self{u:f(a.u)?,emax:f(a.emax)?,td:f(a.td_u)?,m:f(a.m_u)?,ttau:f(a.ttau_u)?,dtau:f(a.dtau_u)?,
            dt:I::de_racional(&Rational::from((1,48000)),p)?,zero:z,um,quatro,dois:f(2.)?,eps:f(1e-9)?,tau0:f(a.tau0_u)?,tau3:f(a.tc_u3)?})
    }
    fn tau(&self,area:u8)->Result<&I,E>{match area{1|2=>Ok(&self.tau0),3=>Ok(&self.tau3),_=>Err(E::Dados)}}
}
struct Estado{acc:I,last:Option<u64>,q:I,s:I,tau:I,iu:u64}
impl Estado{
    fn novo(c:&C,t:&I)->Self{Self{acc:c.zero.clone(),last:None,q:c.quatro.clone(),s:c.um.clone(),tau:t.clone(),iu:0}}
}
fn repouso(e:&Estado,t:&I,c:&C)->Result<bool,E>{
    // A condição histórica de repouso é preservada como regra do
    // integrador V18, não como margem para fazer a comparação passar.
    Ok(e.q.sub(&c.quatro).abs().menor(&c.eps)?&&e.s.sub(&c.um).abs().menor(&c.eps)?&&e.tau.sub(t).abs().menor(&c.eps)?)
}
fn um_passo(e:&mut Estado,t0:&I,c:&C)->Result<(),E>{
    let fl=c.quatro.mul(&e.s).sub(&e.q).div(&e.tau)?;
    // Mesma expressão REAL de Euler da V18, rearranjada para evitar
    // duplicar dependências do intervalo da reserva em q+dt*(-q/tau).
    let r=c.dt.div(&e.tau)?;
    let q=c.um.sub(&r).mul(&e.q).soma(&c.quatro.mul(&r).mul(&e.s));
    let z=r.div(&c.m)?;let w=c.dt.div(&c.td)?;
    let s=z.mul(&e.q).soma(&c.um.sub(&w).sub(&c.quatro.mul(&z)).mul(&e.s)).soma(&w);
    let v=c.dt.div(&c.ttau)?;
    let tau=c.um.sub(&v).mul(&e.tau).soma(&v.mul(t0)).soma(&c.dt.mul(&c.dtau).mul(&fl.max(&c.zero)));
    e.q=q;e.s=s;e.tau=tau;Ok(())
}
fn passo_longo(e:&mut Estado,t0:&I,h:&I,c:&C)->Result<(),E>{
    let a11=c.um.neg().div(&e.tau)?;
    let a12=c.quatro.div(&e.tau)?;
    let tm=e.tau.mul(&c.m);let a21=c.um.div(&tm)?;
    let a22=c.um.neg().div(&c.td)?.sub(&c.quatro.div(&tm)?);
    let tr=a11.soma(&a22);let det=a11.mul(&a22).sub(&a12.mul(&a21));
    let r=tr.mul(&tr).div(&c.quatro)?.sub(&det).sqrt()?;
    let meio=tr.div(&c.dois)?;let l1=meio.soma(&r);let l2=meio.sub(&r);
    let e1=l1.mul(h).exp()?;let e2=l2.mul(h).exp()?;let den=l1.sub(&l2);
    let c0=l1.mul(&e2).sub(&l2.mul(&e1)).div(&den)?;
    let c1=e1.sub(&e2).div(&den)?;
    let y0=e.q.sub(&c.quatro);let y1=e.s.sub(&c.um);
    let z0=c0.soma(&c1.mul(&a11)).mul(&y0).soma(&c1.mul(&a12).mul(&y1));
    let z1=c1.mul(&a21).mul(&y0).soma(&c0.soma(&c1.mul(&a22)).mul(&y1));
    let q=c.quatro.soma(&z0);let s=c.um.soma(&z1);
    let tau=t0.soma(&e.tau.sub(t0).mul(&h.neg().div(&c.ttau)?.exp()?)).soma(&c.dtau.mul(&q.sub(&e.q).max(&c.zero)));
    e.q=q;e.s=s;e.tau=tau;Ok(())
}
fn recuperar(e:&mut Estado,ig:u64,t0:&I,c:&C)->Result<(),E>{
    let gap=ig.checked_sub(e.iu).ok_or(E::Dados)?;
    if gap==1{um_passo(e,t0,c)?;}
    else if gap>1&&!repouso(e,t0,c)?{
        // 0,5 ms = 24 amostras; subpassos físicos, não teto de float.
        let n=gap/24+u64::from(gap%24!=0);
        let h=I::de_racional(&Rational::from((gap,48000u128*u128::from(n))),c.dt.bits())?;
        for _ in 0..n{
            passo_longo(e,t0,&h,c)?;
            if repouso(e,t0,c)?{break;}
        }
    }
    e.iu=ig;Ok(())
}
fn simular(d:&[I],pontos:&[Ponto],cal:Calibracao,p:u32,cap:usize)->Result<ResultadoFaixa,E>{
    if d.is_empty()||pontos.is_empty()||pontos.len()>u32::MAX as usize||d.iter().any(|x|x.bits()!=p)||cap==0
        ||pontos.windows(2).any(|x|x[0].theta>x[1].theta)||pontos.iter().any(|x|x.theta<=0.0||!x.theta.is_finite()){return Err(E::Dados);}
    let c=C::nova(cal,p)?;
    let mut est=pontos.iter().map(|x|Ok(Estado::novo(&c,c.tau(x.area)?))).collect::<Result<Vec<_>,E>>()?;
    let lim=pontos.iter().map(|x|I::de_f64(x.theta,p)).collect::<Result<Vec<_>,E>>()?;
    let mut out=vec![];let mut bloqueadas=0u64;let mut kmax=0;
    for (i,x) in d.iter().enumerate(){
        let ig=u64::try_from(i).map_err(|_|E::Capacidade)?;
        while kmax<lim.len()&&lim[kmax].menor(x)?{kmax+=1;}
        while kmax>0&&!lim[kmax-1].menor(x)?{kmax-=1;}
        for k in 0..kmax{
            let e=&mut est[k];
            if e.last!=ig.checked_sub(1)||e.last.is_none(){e.acc=c.zero.clone();}
            e.last=Some(ig);
            recuperar(e,ig,c.tau(pontos[k].area)?,&c)?;
            let excesso=x.div(&lim[k])?.sub(&c.um);
            let sat=if cal.emax<=0.0{excesso}else{c.emax.mul(&excesso).div(&c.emax.soma(&excesso))?};
            let inc=sat.mul(&c.dt).mul(&e.q.div(&c.quatro)?);
            let a=e.acc.soma(&inc);
            if a.menor(&c.u)?{e.acc=a;continue;}
            // Reserva insuficiente anula o cruzamento sem emissão na V18.
            if e.q.menor(&c.um)?{
                e.acc=c.zero.clone();bloqueadas=bloqueadas.checked_add(1).ok_or(E::Capacidade)?;continue;
            }
            let t=cruzamento(ig,&e.acc,&inc,&c.u)?.ok_or(E::Dados)?;
            e.acc=c.zero.clone();e.q=e.q.sub(&c.um);
            if out.len()>=cap{return Err(E::Capacidade);}
            out.push(EmissaoFaixaCertificada{ponto:k as u32,instante:t});
        }
    }
    Ok(ResultadoFaixa{emissoes:out,bloqueadas_reserva:bloqueadas,precisao_bits:p})
}
/// A cada tentativa, reexecuta a faixa inteira a partir do repouso e a
/// fonte original. Nenhum estado parcial/quantum é publicado se incerto.
pub fn certificar_faixa<F>(pontos:&[Ponto],cal:Calibracao,inicial:u32,maximo:u32,cap:usize,mut fonte:F)->Result<ResultadoFaixa,E>
where F:FnMut(u32)->Result<Vec<I>,E>{
    refinar(inicial,maximo,|p|simular(&fonte(p)?,pontos,cal,p,cap)).map(|(v,_)|v)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s136_faixa_emissao_e_replay(){
        let cal=Calibracao{u:1e-5,emax:0.,tc_u:0.003,td_u:0.003,m_u:8.,tc_u3:0.004,tc_g:0.003,td_g:0.003,m_g:8.,f_g:0.1,tau0_u:0.003,ttau_u:0.05,dtau_u:0.001};
        let pts=[Ponto{theta:1.,area:1,refr:0.001},Ponto{theta:1.6,area:3,refr:0.001}];
        // Inicial silêncio para não antecipar o início do universo.
        let d:Vec<_>=(0..100).map(|i|if !(2..80).contains(&i)||i%11==0{0.0}else{2.0}).collect();
        let f=|p|d.iter().map(|x|I::de_f64(*x,p)).collect();
        let a=certificar_faixa(&pts,cal,64,512,1000,f).unwrap();
        let b=certificar_faixa(&pts,cal,256,512,1000,f).unwrap();
        assert!(!a.emissoes.is_empty());assert_eq!(a.emissoes,b.emissoes);assert_eq!(a.bloqueadas_reserva,b.bloqueadas_reserva);
        println!("S137 certificado a partir de comandos exatos: {} emissões; precisão {} vs {}",a.emissoes.len(),a.precisao_bits,b.precisao_bits);
    }
}
