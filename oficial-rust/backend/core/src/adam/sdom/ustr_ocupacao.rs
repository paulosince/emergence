//! S103: classificação candidata de centros de voxels de soma/frusto integral.
//! A forma é a referência S101; não rasteriza volumes nem autoriza conexões.
//! A política da fronteira continua explícita (S102), sem valor padrão.
//! Raízes algébricas são limitadas por intervalos inteiros refináveis;
//! se não se pode decidir sem arredondamento, devolve Indeterminado.
use crate::{Voxel,medidas::raiz_limites_escalada};
use super::parametros::*;
use super::ustr_contato_voxel::Fronteira;

const R:i128=(USTR_DIAMETRO_PM/2) as i128;
const RB:i128=(USTR_PROTUBERANCIA_BASE_DIAM_PM/2) as i128;
const RT:i128=(USTR_PROTUBERANCIA_PONTA_DIAM_PM/2) as i128;
const ALC:i128=USTR_CREATION_RADIUS_PM as i128;
const MIN:i128=USTR_PONTA_DIST_MIN_S95_PM as i128;
const K:i128=R*R-RB*RB;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OcupacaoCandidata{Fora,Dentro,Indeterminado}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroOcupacao{Geometria}
fn delta(a:Voxel,b:Voxel)->[i128;3]{
    [i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]
}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn chave(p:Voxel)->(i64,i64,i64){(p.x,p.y,p.z)}
/// Retorna [floor(sqrt(x)*2^bits), ceil(...)] via resto inteiro.
/// Não materializa x*2^(2bits); nenhuma raiz ou conversão float.
fn raiz_limites(x:u128,bits:u32)->Option<(i128,i128)>{
    let(lo,hi)=raiz_limites_escalada(x,bits)?;
    Some((i128::try_from(lo).ok()?,i128::try_from(hi).ok()?))
}
pub fn classificar_soma(centro:Voxel,p:Voxel)->OcupacaoCandidata{
    let d=delta(centro,p);
    if d.iter().any(|x|x.abs()>R) || dot(d,d)>R*R {OcupacaoCandidata::Fora}
    else{OcupacaoCandidata::Dentro}
}
/// F = RB*(N−2h)+2RT*h−2RT*sqrt(NK)
///     −sqrt(P)*(sqrt(N)−2sqrt(K)), P=N*||p-a||²−h².
/// O centro está na seção do frusto quando F>=0. Todos os comprimentos
/// e produtos são inteiros em pm; os limites de F usam escala 2^(2b).
/// Aritmética verificada; nenhum overflow se transforma em decisão.
fn limites_f(n:i128,h:i128,p:i128,b:u32)->Option<(i128,i128)>{
    let s=1i128.checked_shl(b)?;let s2=s.checked_mul(s)?;
    let (nl,nu)=raiz_limites(n as u128,b)?;
    let (kl,ku)=raiz_limites(K as u128,b)?;
    let (pl,pu)=raiz_limites(p as u128,b)?;
    let (ql,qu)=raiz_limites(n.checked_mul(K)? as u128,b)?;
    let c=(RB.checked_mul(n.checked_sub(2*h)?)?.checked_add((2*RT).checked_mul(h)?)?).checked_mul(s2)?;
    let eixo_lo=nl.checked_sub(2*ku)?.max(0);
    let eixo_hi=nu.checked_sub(2*kl)?;
    if eixo_hi<0{return None;}
    let razao= (2*RT).checked_mul(s)?;
    let lo=c.checked_sub(razao.checked_mul(qu)?)?.checked_sub(pu.checked_mul(eixo_hi)?)?;
    let hi=c.checked_sub(razao.checked_mul(ql)?)?.checked_sub(pl.checked_mul(eixo_lo)?)?;
    Some((lo,hi))
}
/// Classifica material candidato do prolongamento de A rumo a B.
/// O centro terminal geométrico é a bissetriz (a+b)/2. O disco da base
/// tem raio RB, posição axial sqrt(K) e está contido na esfera do soma.
/// Quem pode ocupar centros da interface depende do parâmetro separado.
/// Se a célula está no soma também, o chamador deve unir as duas formas
/// da MESMA unidade, nunca contar duas unidades ocupantes.
pub fn classificar_frusto(a:Voxel,b:Voxel,p:Voxel,fronteira:Fronteira)->Result<OcupacaoCandidata,ErroOcupacao>{
    let dono=match fronteira{Fronteira::Vazia=>false,Fronteira::Menor=>chave(a)<chave(b),Fronteira::Maior=>chave(a)>chave(b)};
    classificar_eixo(a,delta(a,b),p,dono)
}
/// S112: extremidade livre do prolongamento, em índice de voxel inteiro.
/// Não inventa uma Ustr parceira: o dobro do vetor até a ponta só
/// parametriza a mesma geometria radial. Células terminais pertencem
/// ao próprio prolongamento se livres; exclusão de outro corpo é responsabilidade
/// da consulta material e da operação de crescimento.
pub fn classificar_frusto_livre(a:Voxel,ponta:Voxel,p:Voxel)->Result<OcupacaoCandidata,ErroOcupacao>{
    classificar_eixo(a,delta(a,ponta).map(|v|2*v),p,true)
}
fn classificar_eixo(a:Voxel,n:[i128;3],p:Voxel,dono_terminal:bool)->Result<OcupacaoCandidata,ErroOcupacao>{
    use OcupacaoCandidata::*;
    if n.iter().any(|x|x.abs()>2*ALC){return Err(ErroOcupacao::Geometria);}
    let nn=dot(n,n);
    if nn<4*MIN*MIN || nn+4*RT*RT>4*ALC*ALC{return Err(ErroOcupacao::Geometria);}
    let v=delta(a,p);
    if v.iter().any(|x|x.abs()>ALC){return Ok(Fora);}
    let vv=dot(v,v);
    if vv>ALC*ALC{return Ok(Fora);}
    let h=dot(v,n);
    if h<=0||2*h>nn||h*h<nn*K{return Ok(Fora);}
    let pp=nn*vv-h*h;
    if pp>RB*RB*nn{return Ok(Fora);}
    if 2*h==nn{
        return Ok(if dono_terminal && pp<=RT*RT*nn{Dentro}else{Fora});
    }
    if h*h==nn*K || pp<=RT*RT*nn{return Ok(Dentro);}
    for b in [0,8,16,24]{
        if let Some((lo,hi))=limites_f(nn,h,pp,b){
            if lo>=0{return Ok(Dentro);}
            if hi<0{return Ok(Fora);}
        }
    }
    Ok(Indeterminado)
}
/// S191: prova conservadora de caixa sem matéria do frusto. Os
/// intervalos de produto e produto vetorial são calculados sobre
/// TODOS os centros da caixa, não apenas cantos fora. Indeterminado
/// significa subdividir/verificar, nunca permitir passagem por matéria.
pub(crate) fn caixa_fora_frusto(centro:Voxel,n:[i128;3],a:Voxel,b:Voxel)->bool{
    let da=delta(centro,a);let db=delta(centro,b);
    let lo=std::array::from_fn::<_,3,_>(|i|da[i].min(db[i]));
    let hi=std::array::from_fn::<_,3,_>(|i|da[i].max(db[i]));
    let intervalo=|coef:[i128;3]|->(i128,i128){
        let(mut l,mut h)=(0,0);for i in 0..3{let a=lo[i]*coef[i];let b=hi[i]*coef[i];l+=a.min(b);h+=a.max(b);} (l,h)
    };
    fora_frusto_por_projecoes(n,intervalo)
}
/// S288: as mesmas desigualdades de frusto aplicadas a limites
/// conservadores de produto linear sobre uma caixa de coordenadas
/// inteiras ortogonais. O chamador prova a cobertura dos centros.
pub(crate) fn fora_frusto_por_projecoes(n:[i128;3],intervalo:impl Fn([i128;3])->(i128,i128))->bool{
    let minimo_abs=|l:i128,h:i128|if l<=0&&h>=0{0}else{l.abs().min(h.abs())};
    let mv=[[1,0,0],[0,1,0],[0,0,1]].into_iter().map(|e|{let(l,h)=intervalo(e);minimo_abs(l,h).pow(2)}).sum::<i128>();
    if mv>ALC*ALC{return true;}
    let nn=dot(n,n);let(hlo,hhi)=intervalo(n);
    if hhi<=0||2*hlo>nn||hhi*hhi<nn*K{return true;}
    let pp=[ [0,n[2],-n[1]],[-n[2],0,n[0]],[n[1],-n[0],0] ].into_iter().map(|v|{
        let(a,b)=intervalo(v);minimo_abs(a,b).pow(2)
    }).sum::<i128>();
    if pp>RB*RB*nn{return true;}
    // F decresce com h e P; h mínimo e produto vetorial mínimo
    // dão limite superior de todo o frusto naquela caixa.
    for bits in [0,8,16,24]{if let Some((_,hi))=limites_f(nn,hlo.max(0),pp,bits){if hi<0{return true;}}}
    false
}
pub(crate) fn caixa_fora_soma(centro:Voxel,a:Voxel,b:Voxel)->bool{
    let da=delta(centro,a);let db=delta(centro,b);
    da.into_iter().zip(db).map(|(a,b)|{
        let(l,h)=(a.min(b),a.max(b));if l<=0&&h>=0{0}else{l.abs().min(h.abs()).pow(2)}
    }).sum::<i128>()>R*R
}
#[cfg(test)]
mod tests{
    use super::*;
    use OcupacaoCandidata::*;
    use std::fmt::Write;
    #[test]
    fn raiz_intervalos_exatos(){
        for x in [0,1,2,3,4,9,10,100_000_000_000_000_000_000_000_000_000u128]{
            for b in [0,1,8,16]{
                let (lo,hi)=raiz_limites(x,b).unwrap();
                assert!(hi>=lo&&hi-lo<=1);
                // Comparação por quadrado escalado apenas quando cabe.
                if let Some(y)=x.checked_mul(1u128<<(2*b)){
                    assert!((lo as u128)*(lo as u128)<=y);
                    if let Some(q)=(hi as u128).checked_mul(hi as u128){assert!(q>=y);}
                }
            }
        }
    }
    #[test]
    fn ocupacao_fronteiras_e_extremos(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(42_000_000,0,0);
        let q=Voxel::novo(21_000_000,125_000,0);
        assert_eq!(classificar_frusto(a,b,q,Fronteira::Menor),Ok(Dentro));
        assert_eq!(classificar_frusto(b,a,q,Fronteira::Menor),Ok(Fora));
        assert_eq!(classificar_frusto(a,b,q,Fronteira::Maior),Ok(Fora));
        assert_eq!(classificar_frusto(b,a,q,Fronteira::Maior),Ok(Dentro));
        assert_eq!(classificar_frusto(a,b,q,Fronteira::Vazia),Ok(Fora));
        assert_eq!(classificar_frusto(a,b,Voxel::novo(21_000_000,125_001,0),Fronteira::Menor),Ok(Fora));
        assert_eq!(classificar_soma(a,Voxel::novo(4_000_000,0,0)),Dentro);
        assert_eq!(classificar_soma(a,Voxel::novo(4_000_001,0,0)),Fora);
        assert_eq!(classificar_soma(a,Voxel::novo(i64::MIN,0,0)),Fora);
        assert_eq!(classificar_frusto(a,b,Voxel::novo(i64::MAX,0,0),Fronteira::Menor),Ok(Fora));
        assert_eq!(classificar_frusto(a,a,q,Fronteira::Menor),Err(ErroOcupacao::Geometria));
    }

    #[test]
    fn ponta_livre_sem_parceiro_imaginario(){
        let a=Voxel::novo(i64::MAX-25_000_000,0,0);
        let ponta=a.deslocar(20_000_000,0,0).unwrap();
        assert_eq!(classificar_frusto_livre(a,ponta,ponta),Ok(Dentro));
        assert_eq!(classificar_frusto_livre(a,ponta,ponta.deslocar(1,0,0).unwrap()),Ok(Fora));
        assert_eq!(classificar_frusto_livre(a,ponta,ponta.deslocar(0,125_000,0).unwrap()),Ok(Dentro));
        assert_eq!(classificar_frusto_livre(a,ponta,ponta.deslocar(0,125_001,0).unwrap()),Ok(Fora));
        // Mesmo se o ponto fictício a+2*(ponta-a) excederia i64, ele
        // jamais é construído como Voxel ou identidade de vizinho.
        assert!(a.deslocar(40_000_000,0,0).is_none());
    }

    #[test]
    fn varredura_oraculo_integral(){
        let a=Voxel::novo(-23,-47,59);
        let mut trace=String::from("USTR_OCUPACAO_REF/1\n");
        let mut totals=[0usize;3];
        for d in [[42_000_000,0,0],[42_000_001,0,0],[21_000_000,21_000_000,21_000_000],
            [21_321_033,-20_514_007,20_992_999],[-41_999_999,300_001,200_007]]{
            let b=a.deslocar(d[0],d[1],d[2]).unwrap();
            let m=d[0].abs().max(d[1].abs()).max(1);
            let mut ps=Vec::new();
            for t in -1..=26{
                let c=a.deslocar(d[0]*t/50,d[1]*t/50,d[2]*t/50).unwrap();
                for r in [0,124_999,125_000,125_001,200_000,350_000,500_000,799_999,800_000,800_001,1_000_000]{
                    ps.push(c.deslocar(-d[1]*r/m,d[0]*r/m,0).unwrap());
                }
            }
            // Varredura próxima à superfície radial: busca de vizinhança
            // inteira, sem presumir que a própria busca certifica a resposta.
            for t in 5..=24{
                let c=a.deslocar(d[0]*t/50,d[1]*t/50,d[2]*t/50).unwrap();
                let point=|r|c.deslocar(-d[1]*r/m,d[0]*r/m,0).unwrap();
                let (mut lo,mut hi)=(0,900_000);
                while hi-lo>1{
                    let r=(lo+hi)/2;
                    if classificar_frusto(a,b,point(r),Fronteira::Menor).unwrap()==Dentro{lo=r;}else{hi=r;}
                }
                for r in lo.saturating_sub(2)..=hi+2{ps.push(point(r));}
            }
            for p in ps{
                for f in [Fronteira::Vazia,Fronteira::Menor,Fronteira::Maior]{
                    let r=classificar_frusto(a,b,p,f).unwrap();
                    let ri=match r{Fora=>0,Dentro=>1,Indeterminado=>2};totals[ri]+=1;
                    let fi=match f{Fronteira::Vazia=>0,Fronteira::Menor=>1,Fronteira::Maior=>2};
                    writeln!(trace,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        a.x,a.y,a.z,b.x,b.y,b.z,p.x,p.y,p.z,fi,ri).unwrap();
                }
            }
        }
        writeln!(trace,"RES\t{}\t{}\t{}",totals[0],totals[1],totals[2]).unwrap();
        if let Ok(path)=std::env::var("USTR_OCUP_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S103 fora={} dentro={} indeterminado={}",totals[0],totals[1],totals[2]);
    }
}
