//! S154: prova conservadora de separação material de percursos Upro.
//! Um cilindro fechado está contido na cápsula do seu segmento axial.
//! Cápsulas disjuntas provam cilindros disjuntos; cápsulas próximas
//! NÃO provam colisão material. Não desviar por falso positivo, nem
//! autorizar crescimento sem resolver o caso. AABB inteiro primeiro,
//! cálculo racional exato só no caso inconclusivo.
use crate::{Voxel,medidas::raiz_inteira_teto};
use super::upro_geometria::TrechoUpro;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SeparacaoMaterial{SeparadaPorCaixas,SeparadaPorCapsulas,EnvelopesTangentesOuSobrepostos,Indeterminada}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EnvelopeSegmento{pub inicio:Voxel,pub fim:Voxel,pub raio2_pm2:u128}
impl From<TrechoUpro> for EnvelopeSegmento{
    fn from(t:TrechoUpro)->Self{Self{inicio:t.inicio(),fim:t.fim(),raio2_pm2:t.espessura().raio2_pm2()}}
}
pub fn separar(a:EnvelopeSegmento,b:EnvelopeSegmento)->SeparacaoMaterial{
    if a.inicio==a.fim||b.inicio==b.fim{return SeparacaoMaterial::Indeterminada;}
    let soma=raiz_inteira_teto(a.raio2_pm2).checked_add(raiz_inteira_teto(b.raio2_pm2));
    let Some(r)=soma.and_then(|x|i128::try_from(x).ok())else{return SeparacaoMaterial::Indeterminada;};
    for (a0,a1,b0,b1) in [(a.inicio.x,a.fim.x,b.inicio.x,b.fim.x),
        (a.inicio.y,a.fim.y,b.inicio.y,b.fim.y),(a.inicio.z,a.fim.z,b.inicio.z,b.fim.z)]{
        let gap=(i128::from(a0.min(a1))-i128::from(b0.max(b1))).max(i128::from(b0.min(b1))-i128::from(a0.max(a1)));
        if gap>r{return SeparacaoMaterial::SeparadaPorCaixas;}
    }
    #[cfg(feature="certificacao-numerica")]
    {return exato::separar_exato(a,b);}
    #[cfg(not(feature="certificacao-numerica"))]
    {SeparacaoMaterial::Indeterminada}
}
#[cfg(feature="certificacao-numerica")]
mod exato{
    use super::*;
    use rug::{Integer,Rational};
    fn sub(a:Voxel,b:Voxel)->[Integer;3]{
        [Integer::from(i128::from(a.x)-i128::from(b.x)),Integer::from(i128::from(a.y)-i128::from(b.y)),Integer::from(i128::from(a.z)-i128::from(b.z))]
    }
    fn dot(a:&[Integer;3],b:&[Integer;3])->Integer{
        let mut n=Integer::new();
        for i in 0..3{n+=Integer::from(&a[i]*&b[i]);}n
    }
    // Distância exata ponto-segmento, incluindo as duas extremidades.
    fn ponto_segmento(p:Voxel,a:Voxel,b:Voxel)->Rational{
        let u=sub(b,a);let w=sub(p,a);
        let uu=dot(&u,&u);let x=dot(&u,&w);let ww=dot(&w,&w);
        if x<=0||uu==0{return Rational::from(ww);}
        if x>=uu{let v=sub(p,b);return Rational::from(dot(&v,&v));}
        let n=ww* &uu-Integer::from(&x*&x);
        Rational::from((n,uu))
    }
    pub(super) fn distancia2(a:EnvelopeSegmento,b:EnvelopeSegmento)->Rational{
        let mut menor=ponto_segmento(a.inicio,b.inicio,b.fim);
        for q in [ponto_segmento(a.fim,b.inicio,b.fim),
            ponto_segmento(b.inicio,a.inicio,a.fim),ponto_segmento(b.fim,a.inicio,a.fim)]{
            if q<menor{menor=q;}
        }
        // Candidatos de fronteira acima e mínimo interior do quadrado
        // convexo em [0,1]². Paralelismo não requer solução interior.
        let u=sub(a.fim,a.inicio);let v=sub(b.fim,b.inicio);let w=sub(a.inicio,b.inicio);
        let aa=dot(&u,&u);let bb=dot(&u,&v);let cc=dot(&v,&v);let dd=dot(&u,&w);let ee=dot(&v,&w);
        let det=Integer::from(&aa*&cc)-Integer::from(&bb*&bb);
        if det>0{
            let s=Integer::from(&bb*&ee)-Integer::from(&cc*&dd);
            let t=Integer::from(&aa*&ee)-Integer::from(&bb*&dd);
            if s>=0&&s<=det&&t>=0&&t<=det{
                // no ótimo d²=|w|²+s*d−t*e, s e t são as
                // razões dos numeradores acima pelo determinante.
                let n=dot(&w,&w)*&det+s*dd-t*ee;
                let q=Rational::from((n,det));if q<menor{menor=q;}
            }
        }
        menor
    }
    pub(super) fn separar_exato(a:EnvelopeSegmento,b:EnvelopeSegmento)->SeparacaoMaterial{
        let d2=distancia2(a,b);
        let r1=Integer::from(a.raio2_pm2);let r2=Integer::from(b.raio2_pm2);
        // d² > (sqrt(r1)+sqrt(r2))² <=> q>0 e q²>4*r1*r2.
        // Não arredondar os raios de bifurcação.
        let soma=Integer::from(&r1+&r2);let q=d2-Rational::from(soma);
        if q<=0{return SeparacaoMaterial::EnvelopesTangentesOuSobrepostos;}
        let lim=Rational::from(r1*r2*4u32);
        if q.clone()*q>lim{SeparacaoMaterial::SeparadaPorCapsulas}else{SeparacaoMaterial::EnvelopesTangentesOuSobrepostos}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn s(a:[i64;3],b:[i64;3],r:u128)->EnvelopeSegmento{EnvelopeSegmento{inicio:Voxel::novo(a[0],a[1],a[2]),fim:Voxel::novo(b[0],b[1],b[2]),raio2_pm2:r}}
    #[test]
    fn s154_caixas_provam_separacao_sem_float(){
        let u=s([0,0,0],[37_000_000_000,0,0],160_000_000_000);
        let v=s([0,800_001,0],[37_000_000_000,800_001,0],160_000_000_000);
        assert_eq!(separar(u,v),SeparacaoMaterial::SeparadaPorCaixas);
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s154_capsulas_prova_distancia_e_nao_confunde_colisao(){
        use rug::Rational;
        let a=s([0,0,0],[100,100,0],1);
        let b=s([0,10,0],[100,110,0],1);
        assert_eq!(exato::distancia2(a,b),Rational::from(50));
        assert_eq!(separar(a,b),SeparacaoMaterial::SeparadaPorCapsulas);
        let c=s([0,100,0],[100,0,0],1);
        assert_eq!(exato::distancia2(a,c),Rational::from(0));
        assert_eq!(separar(a,c),SeparacaoMaterial::EnvelopesTangentesOuSobrepostos);
        let d=s([50,0,20],[50,0,-20],4);
        let e=s([0,0,0],[100,0,0],4);
        assert_eq!(exato::distancia2(d,e),Rational::from(0));
        let f=s([50,7,20],[50,7,-20],4);
        assert_eq!(exato::distancia2(f,e),Rational::from(49));
        assert_eq!(separar(f,e),SeparacaoMaterial::SeparadaPorCaixas);
        let longa=s([0,0,0],[37_000_000_000,37_000_000_000,0],160_000_000_000);
        let paralela=s([0,2_000_000,0],[37_000_000_000,37_002_000_000,0],80_000_000_000);
        assert_eq!(exato::distancia2(longa,paralela),Rational::from(2_000_000_000_000u64));
        assert_eq!(separar(longa,paralela),SeparacaoMaterial::SeparadaPorCapsulas);
    }
}
