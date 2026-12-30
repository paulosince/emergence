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
/// S267: um eixo inteiro separador basta para provar a separação
/// de DUAS cápsulas. A direção candidata não precisa ser ótima:
/// qualquer vetor não nulo cuja projeção satisfaça desigualdade
/// estrita de suportes certifica volumes disjuntos. Nenhum float,
/// nenhuma tolerância, resultado inconclusivo nunca concede espaço.
pub fn provar_separacao_projetada(a:EnvelopeSegmento,b:EnvelopeSegmento)->bool{
    fn sub(a:Voxel,b:Voxel)->[i128;3]{[i128::from(a.x)-i128::from(b.x),i128::from(a.y)-i128::from(b.y),i128::from(a.z)-i128::from(b.z)]}
    fn cruz(a:[i128;3],b:[i128;3])->Option<[i128;3]>{
        let x=a[1].checked_mul(b[2])?.checked_sub(a[2].checked_mul(b[1])?)?;
        let y=a[2].checked_mul(b[0])?.checked_sub(a[0].checked_mul(b[2])?)?;
        let z=a[0].checked_mul(b[1])?.checked_sub(a[1].checked_mul(b[0])?)?;
        Some([x,y,z])
    }
    fn dot(a:[i128;3],b:[i128;3])->Option<i128>{
        a.into_iter().zip(b).try_fold(0i128,|s,(x,y)|s.checked_add(x.checked_mul(y)?))
    }
    // Reduzir a ESCOLHA do eixo não aproxima a comparação: depois
    // de reduzir usa-se o vetor inteiro resultante como um eixo
    // genuíno, com seus próprios suportes materiais exatos.
    fn eixo(mut n:[i128;3])->[i128;3]{
        while n.iter().any(|x|x.unsigned_abs()>1<<20){n=n.map(|x|x/2);}
        n
    }
    let Some(r)=raiz_inteira_teto(a.raio2_pm2).checked_add(raiz_inteira_teto(b.raio2_pm2))else{return false;};
    let u=sub(a.fim,a.inicio);let v=sub(b.fim,b.inicio);
    if u==[0;3]||v==[0;3]{return false;}
    let (a0,a1,b0,b1)=([0;3],u,sub(b.inicio,a.inicio),sub(b.fim,a.inicio));
    let mut ns=vec![[1,0,0],[0,1,0],[0,0,1],b0,b1,sub(b.inicio,a.fim),sub(b.fim,a.fim)];
    if let Some(n)=cruz(u,v){ns.push(n);}
    for w in [b0,b1]{if let Some(n)=cruz(w,u).and_then(|x|cruz(u,x)){ns.push(n);}}
    for p in [a.inicio,a.fim]{let w=sub(p,b.inicio);if let Some(n)=cruz(w,v).and_then(|x|cruz(v,x)){ns.push(n);}}
    for n in ns{
        let n=eixo(n);if n==[0;3]{continue;}
        let (Some(x0),Some(x1),Some(y0),Some(y1))=(dot(n,a0),dot(n,a1),dot(n,b0),dot(n,b1))else{continue;};
        let Some(ab)=x0.min(x1).checked_sub(y0.max(y1))else{continue;};
        let Some(ba)=y0.min(y1).checked_sub(x0.max(x1))else{continue;};
        let g=ab.max(ba);if g<=0{continue;}
        let Some(lhs)=g.unsigned_abs().checked_pow(2)else{continue;};
        let Some(nn)=dot(n,n).and_then(|x|u128::try_from(x).ok())else{continue;};
        let Some(rhs)=r.checked_pow(2).and_then(|x|x.checked_mul(nn))else{continue;};
        if lhs>rhs{return true;}
    }
    false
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
    // S267: suporte estrito em eixo inteiro prova separação de
    // cápsulas no motor enxuto. Inconclusivo mantém o caminho anterior.
    if provar_separacao_projetada(a,b){return SeparacaoMaterial::SeparadaPorCapsulas;}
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
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s267_eixos_inteiros_contra_distancia_racional(){
        // Oráculo independente de distância de segmentos completos.
        // Compare apenas a prova positiva; inconclusivo não é erro.
        let mut x=7u64;let mut rnd=||{x=x.wrapping_mul(6364136223846793005).wrapping_add(1);((x>>16)%100_000_001) as i64-50_000_000};
        let(mut provadas,mut extras,mut inconclusivas)=(0,0,0);
        for k in 0..8192{
            let mut p=[[0;3];4];for a in &mut p{for x in a{*x=rnd();}}
            if k%3==0{p[1][0]=p[0][0]+1;p[1][1]=p[0][1]-1;p[1][2]=p[0][2]+1;}
            if p[0]==p[1]||p[2]==p[3]{continue;}
            let a=s(p[0],p[1],160_000_000_000);let b=s(p[2],p[3],640_000_000_000);
            let prova=provar_separacao_projetada(a,b);
            let ex=exato::separar_exato(a,b);
            if prova{assert_eq!(ex,SeparacaoMaterial::SeparadaPorCapsulas);provadas+=1;
                if separar(a,b)!=SeparacaoMaterial::SeparadaPorCaixas{extras+=1;}
            }else{inconclusivas+=1;}
        }
        let a=s([0,0,0],[100,100,0],1);let b=s([0,10,0],[100,110,0],1);
        assert!(provar_separacao_projetada(a,b));
        let c=s([0,100,0],[100,0,0],1);assert!(!provar_separacao_projetada(a,c));
        println!("S267 8192 casos racionais: certificados={} além das AABB={} inconclusivos={}",provadas,extras,inconclusivas);
    }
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
