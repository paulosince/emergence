//! S126: régua/relógio da condução Upro (S74: 0,37 m/s).
//! Comprimento do trajeto material = soma das normas dos segmentos,
//! não distância entre começo/fim, nem contagem de faces. Atraso é
//! ceil(comprimento*den/num) em fs. Não somar tetos de cada segmento
//! de uma mesma condução: preservar limite da soma geométrica.
use crate::{Duracao,medidas::raiz_limites_escalada,espaco::influencia::VelocidadeLimite};
use super::upro_geometria::RamoGeometricoCandidato;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroTempoUpro{Capacidade,Indeterminado}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AtrasoCertificado{pub duracao:Duracao,pub precisao_bits:u32}
fn teto_div(a:u128,b:u128)->Option<u128>{(a/b).checked_add(u128::from(a%b!=0))}
/// S240: ceil(a*m/d) sem materializar a*m quando o resultado cabe.
/// Separar quociente exato e resto preserva o mesmo quantum até
/// em escalas de 64 bits e velocidades de crescimento muito lentas.
fn teto_mul_div(a:u128,m:u128,d:u128)->Option<u128>{
    if d==0{return None;}let q=a/d;let r=a%d;
    q.checked_mul(m)?.checked_add(teto_div(r.checked_mul(m)?,d)?)
}
fn limites(qs:&[u128],bits:u32,num:u128,den:u128)->Option<(u128,u128)>{
    let (mut lo,mut hi)=(0u128,0u128);
    for &q in qs{
        let (a,b)=raiz_limites_escalada(q,bits)?;
        lo=lo.checked_add(a)?;hi=hi.checked_add(b)?;
    }
    let divisor=num.checked_mul(1u128.checked_shl(bits)?)?;
    Some((teto_mul_div(lo,den,divisor)?,teto_mul_div(hi,den,divisor)?))
}
/// Certifica apenas o atraso de uma condução ao longo dos segmentos
/// fornecidos, não que o caminho efetivo esteja livre ou conectado.
/// Retorna indeterminado se os limites não bastam para provar o fs exato.
pub fn atraso_ramo(r:&RamoGeometricoCandidato)->Result<AtrasoCertificado,ErroTempoUpro>{
    let qs:Vec<_>=r.trechos().iter().map(|t|t.distancia().quadrado_pm2()).collect();
    atraso_por_quadrados(&qs,VelocidadeLimite::CONDUCAO_UPRO)
}
/// Mesma régua cumulativa, velocidade explicitamente selecionada
/// pelo mecanismo. Não misturar condução e crescimento na chamada.
pub(crate) fn atraso_por_quadrados(qs:&[u128],velocidade:VelocidadeLimite)->Result<AtrasoCertificado,ErroTempoUpro>{
    let (num,den)=velocidade.razao_pm_fs();
    let mut algum=false;
    for b in [0,8,16,24,32,48,64]{
        if let Some((lo,hi))=limites(qs,b,u128::from(num),u128::from(den)){
            algum=true;
            if lo==hi{return Ok(AtrasoCertificado{duracao:Duracao::de_femtossegundos(lo),precisao_bits:b});}
        }
    }
    Err(if algum{ErroTempoUpro::Indeterminado}else{ErroTempoUpro::Capacidade})
}
/// S170: cache dos LIMITES DE COMPRIMENTO de um trajeto estático.
/// Não cachear seu atraso arredondado para somar a outro atraso.
/// Uma extensão individual soma as normas antes de determinar o
/// quantum. A igualdade só decorre de geometria/escala verificadas.
#[derive(Clone,Debug)]
pub(crate) struct LimitesComprimento{escalas:Vec<(u32,u128,u128)>}
impl LimitesComprimento{
    pub(crate) fn novo(qs:&[u128])->Self{
        let mut escalas=vec![];
        for b in [0,8,16,24,32,48,64]{
            let soma=qs.iter().try_fold((0u128,0u128),|(l,h),&q|{
                let(a,z)=raiz_limites_escalada(q,b)?;Some((l.checked_add(a)?,h.checked_add(z)?))
            });
            if let Some((l,h))=soma{escalas.push((b,l,h));}
        }Self{escalas}
    }
    /// S180: materializar limites estáticos da soma inteira de normas,
    /// sem arredondar a duração. Reutilizáveis numa condução ulterior.
    pub(crate) fn com_prefixo(&self,qs:&[u128])->Self{
        let mut escalas=vec![];
        for &(b,l,h) in &self.escalas{
            let soma=qs.iter().try_fold((l,h),|(l,h),&q|{
                let(a,z)=raiz_limites_escalada(q,b)?;Some((l.checked_add(a)?,h.checked_add(z)?))
            });
            if let Some((l,h))=soma{escalas.push((b,l,h));}
        }Self{escalas}
    }
    pub(crate) fn intervalos(&self)->&[(u32,u128,u128)]{&self.escalas}
    pub(crate) fn de_intervalos(escalas:Vec<(u32,u128,u128)>)->Result<Self,ErroTempoUpro>{
        if escalas.is_empty()||escalas.iter().any(|&(b,l,h)|![0,8,16,24,32,48,64].contains(&b)||l>h)||escalas.windows(2).any(|x|x[0].0>=x[1].0){return Err(ErroTempoUpro::Indeterminado);}
        Ok(Self{escalas})
    }
    pub(crate) fn atraso_com(&self,qs:&[u128],v:VelocidadeLimite)->Result<AtrasoCertificado,ErroTempoUpro>{
        let (num,den)=v.razao_pm_fs();let mut algum=false;
        for &(b,l,h) in &self.escalas{
            let t=(||->Option<(u128,u128)>{
                let(s,z)=qs.iter().try_fold((l,h),|(l,h),&q|{
                    let(a,z)=raiz_limites_escalada(q,b)?;Some((l.checked_add(a)?,h.checked_add(z)?))
                })?;
                let div=u128::from(num).checked_mul(1u128<<b)?;
                Some((teto_mul_div(s,u128::from(den),div)?,teto_mul_div(z,u128::from(den),div)?))
            })();
            if let Some((s,z))=t{algum=true;if s==z{return Ok(AtrasoCertificado{duracao:Duracao::de_femtossegundos(s),precisao_bits:b});}}
        }
        Err(if algum{ErroTempoUpro::Indeterminado}else{ErroTempoUpro::Capacidade})
    }
}
/// S166: mesmas desigualdades do certificador de atraso, acumuladas
/// de uma só vez por precisão. Saída inclui prefixo vazio no índice 0.
/// Não soma tempos arredondados, e cada prefixo retém a primeira
/// precisão que o certificou. Falha fechada em capacidade/indeterminação.
pub(crate) fn atrasos_prefixos(qs:&[u128],velocidade:VelocidadeLimite)->Result<Vec<AtrasoCertificado>,ErroTempoUpro>{
    let (num,den)=velocidade.razao_pm_fs();let mut out=vec![None;qs.len()+1];
    out[0]=Some(AtrasoCertificado{duracao:Duracao::de_femtossegundos(0),precisao_bits:0});
    for b in [0,8,16,24,32,48,64]{
        let Some(div)=u128::from(num).checked_mul(1u128<<b)else{continue;};
        let(mut lo,mut hi)=(0u128,0u128);
        for (i,q) in qs.iter().enumerate(){
            let Some((a,z))=raiz_limites_escalada(*q,b)else{break;};
            let Some(l)=lo.checked_add(a)else{break;};lo=l;
            let Some(h)=hi.checked_add(z)else{break;};hi=h;
            if out[i+1].is_some(){continue;}
            let Some(a)=teto_mul_div(lo,u128::from(den),div)else{continue;};
            let Some(z)=teto_mul_div(hi,u128::from(den),div)else{continue;};
            if a==z{out[i+1]=Some(AtrasoCertificado{duracao:Duracao::de_femtossegundos(a),precisao_bits:b});}
        }
        if out.iter().all(Option::is_some){return Ok(out.into_iter().map(Option::unwrap).collect());}
    }
    Err(ErroTempoUpro::Indeterminado)
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::Voxel;
    use super::super::upro_geometria::Espessura;
    fn ramo(ps:Vec<Voxel>)->RamoGeometricoCandidato{RamoGeometricoCandidato::nova(1,2,Espessura::inicial(),ps).unwrap()}
    #[test]
    fn s240_atraso_sem_overflow_intermediario(){
        let a=(1u128<<120)+123;let m=75_000_000_000u128;let d=1u128<<64;
        assert!(a.checked_mul(m).is_none());
        assert_eq!(teto_mul_div(a,m,d),Some((1u128<<56)*m+1));
        let v=VelocidadeLimite::nova(1,75_000_000_000).unwrap();let mut n=0;
        for i in 0..1000u128{
            let a=100_000_000+i*997;let b=100_000_001+i*313;let c=100_000_003+i*17;
            let qs=[a*a,2*b*b,3*c*c];
            let x=atraso_por_quadrados(&qs,v).unwrap();let y=LimitesComprimento::novo(&qs[..1]).atraso_com(&qs[1..],v).unwrap();
            assert_eq!(x.duracao,y.duracao);
            #[cfg(feature="certificacao-numerica")]{
                use crate::adam::transducao::numerica_certificada::Intervalo as I;use rug::Rational;
                let z=I::de_i64(a as i64,256).unwrap().soma(&I::de_i64(b as i64,256).unwrap().mul(&I::de_i64(2,256).unwrap().sqrt().unwrap()))
                    .soma(&I::de_i64(c as i64,256).unwrap().mul(&I::de_i64(3,256).unwrap().sqrt().unwrap())).mul(&I::de_i64(m as i64,256).unwrap());
                let(l,h)=z.extremos_racionais();let q=x.duracao.femtossegundos();
                assert!(l>Rational::from(q-1)&&h<=Rational::from(q));
            }
            n+=1;
        }
        println!("S240 {} relógios de crescimento longo, soma de diagonais sem overflow intermediário",n);
    }
    #[test]
    fn comprimento_de_trajeto_nao_atalho_euclidiano(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(3_000_000,0,0);let c=Voxel::novo(3_000_000,4_000_000,0);
        let real=atraso_ramo(&ramo(vec![a,b,c])).unwrap().duracao.femtossegundos();
        let curto=atraso_ramo(&ramo(vec![a,c])).unwrap().duracao.femtossegundos();
        assert_eq!(real,18_918_918_919);assert_eq!(curto,13_513_513_514);assert!(real>curto);
        let d=Voxel::novo(150_000_000,0,0);
        assert_eq!(atraso_ramo(&ramo(vec![a,d])).unwrap().duracao.femtossegundos(),405_405_405_406);
        let b=Voxel::novo(1_000_001,1_000_001,1_000_001);let c=Voxel::novo(2_000_002,2_000_002,2_000_002);
        assert_eq!(atraso_ramo(&ramo(vec![a,b,c])).unwrap().duracao,atraso_ramo(&ramo(vec![a,c])).unwrap().duracao);
    }
    #[test]
    fn trajeto_para_oraculo_racional(){
        use std::fmt::Write;
        let mut tr=String::from("UPRO_ATRASO_REF/1\n");let mut total=0;
        for i in 1..=300i64{
            let a=Voxel::novo(0,0,0);
            let b=Voxel::novo(i*31_337,i*77_007+1,-i*19_991);
            let c=b.deslocar(i*11_113,-i*55_009-1,i*33_311).unwrap();
            let d=c.deslocar(i*2_003,i*901,-i*5_003).unwrap();
            let r=ramo(vec![a,b,c,d]);
            match atraso_ramo(&r){
                Ok(t)=>{
                    write!(tr,"{}\t{}",t.duracao.femtossegundos(),t.precisao_bits).unwrap();
                    for s in r.trechos(){write!(tr,"\t{}",s.distancia().quadrado_pm2()).unwrap();}
                    tr.push('\n');total+=1;
                },
                Err(e)=>panic!("sem certificado na grade candidata: {:?}",e),
            }
        }
        assert_eq!(total,300);
        if let Ok(p)=std::env::var("UPRO_ATRASO_TRACE"){std::fs::write(p,tr).unwrap();}
        println!("S126 trajetos_certificados={}",total);
    }
}
