//! S-101: certificado geométrico dos 14 prolongamentos na semeadura BCC.
//! Modelo de referência de frustos radiais, antes de ocupação dos voxels.
//! O disco comum está na bissetriz exata; seu centro é um numerador
//! geométrico dividido por 2, NÃO uma posição adicional do relógio/Sdom.
//! Não cria Ustr, território funcional, ligação lógica ou transmissão.
use crate::Voxel;
use super::parametros::*;

const R:i128=(USTR_DIAMETRO_PM/2) as i128;
const RB:i128=(USTR_PROTUBERANCIA_BASE_DIAM_PM/2) as i128;
const RT:i128=(USTR_PROTUBERANCIA_PONTA_DIAM_PM/2) as i128;
const ALC:i128=USTR_CREATION_RADIUS_PM as i128;
const MIN:i128=USTR_PONTA_DIST_MIN_S95_PM as i128;
const BUSCA:i128=2*ALC;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroProlongamento {
    CentrosDuplicados, CentroAusente, SomaSobreposto, NumeroVizinhos,
    Comprimento, FaceNaoCertificada, InterferenciaNaoCertificada,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ProlongamentoCandidato {
    /// Eixo radial orientado a partir do soma. Identidade canônica
    /// do vizinho nesta bancada: posição física, não ID de conexão.
    pub vizinho:Voxel,
    /// Numerador exato das coordenadas do centro do disco da interface.
    /// Denominador 2. NÃO converter arredondando para declarar contato.
    pub centro_disco_duplo:[i128;3],
    pub normal:[i128;3],
}
fn delta(a:Voxel,b:Voxel)->[i128;3] {
    [i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]
}
fn produto(a:[i128;3],b:[i128;3])->i128 {
    a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
}
/// Limita componentes ANTES de elevar ao quadrado. Todos os produtos
/// desta bancada cabem em i128: componentes <=50e6 pm, normas² <=7.5e15.
/// A comparação de separação angular usa fatores adimensionais 625/529.
fn local(a:Voxel,b:Voxel)->Option<([i128;3],i128)>{
    let x=delta(a,b);
    if x.iter().any(|v|v.abs()>BUSCA){return None;}
    let d2=produto(x,x);
    if d2>BUSCA*BUSCA{None}else{Some((x,d2))}
}
/// Condição suficiente: disco terminal inteiro no alcance de 25 µm,
/// e pelo menos 0,5 µm exposto ao longo do eixo. O centro do disco
/// fica em (a+b)/2; raio RT, perpendicular a b-a.
fn comprimento_valido(d2:i128)->bool{
    d2>=4*MIN*MIN && d2+4*RT*RT<=4*ALC*ALC
}
/// Certifica o disco contra a bissetriz de todo terceiro centro.
/// Para h perpendicular a n, ||h||<=RT, margem em 2(c-a)·(x-a)
/// é >= 2 RT ||c-a|| (limite conservador; sem sqrt).
/// Centros fora de 2*ALC não podem disputar o disco contido em ALC.
fn margem_face(n:[i128;3],v:[i128;3],v2:i128)->bool{
    let margem=v2-produto(v,n);
    margem>=0 && margem*margem>=4*RT*RT*v2
}
/// Dois frustos contidos nos cilindros radiais de raio RB não se
/// encontram fora do soma se seus eixos fizerem ângulo maior que
/// 2 asin(RB/R). RB/R=1/5 (S83). cos(2 asin(1/5))=23/25.
/// Não arredondar cosenos; não usar esta prova se dimensões mudarem.
pub(crate) fn separados(a:[i128;3],b:[i128;3])->bool{
    assert_eq!(5*RB,R);
    let dot=produto(a,b);
    dot<=0 || 625*dot*dot<529*produto(a,a)*produto(b,b)
}
/// Certifica um centro interior da referência inicial a partir de centros
/// EFETIVOS fornecidos pelo chamador. Exige a vizinhança material completa
/// relevante e exatamente 14 vizinhos no filtro radial. Não inventa
/// prolongamento para sítio ausente; bordas e domínio deformado têm outro
/// contrato. A região geométrica candidata é a interseção de semiespaços
/// de bissetrizes, limitada ao alcance; não é o território operacional.
/// O frusto é o casco convexo de dois discos perpendiculares ao eixo:
/// disco de base RB dentro da esfera soma (distância axial
/// sqrt(R²-RB²), definida simbolicamente), disco terminal RT na face.
/// Como os discos pertencem à região convexa, o frusto também pertence.
/// Ainda não prova ocupação discreta, ausência de outras unidades ou
/// dinâmica. Chamador NÃO pode transformar o resultado em conexão.
pub fn certificar_interior(centro:Voxel,todos:&[Voxel])->Result<Vec<ProlongamentoCandidato>,ErroProlongamento>{
    use std::collections::HashSet;
    let mut vistos=HashSet::with_capacity(todos.len());
    for &c in todos{if !vistos.insert(c){return Err(ErroProlongamento::CentrosDuplicados);}}
    if !vistos.contains(&centro){return Err(ErroProlongamento::CentroAusente);}
    let mut viz=Vec::new();
    for &c in todos{
        if c==centro{continue;}
        if let Some((n,d2))=local(centro,c){
            if d2<4*R*R{return Err(ErroProlongamento::SomaSobreposto);}
            viz.push((c,n,d2));
        }
    }
    if viz.len()!=USTR_PROTUBERANCIAS_N as usize{return Err(ErroProlongamento::NumeroVizinhos);}
    viz.sort_by_key(|(c,_,_)|(c.x,c.y,c.z));
    let mut res=Vec::with_capacity(viz.len());
    for (i,(b,n,d2)) in viz.iter().copied().enumerate(){
        if !comprimento_valido(d2){return Err(ErroProlongamento::Comprimento);}
        for (j,(_,v,v2)) in viz.iter().copied().enumerate(){
            if i==j{continue;}
            if !margem_face(n,v,v2){return Err(ErroProlongamento::FaceNaoCertificada);}
            if !separados(n,v){return Err(ErroProlongamento::InterferenciaNaoCertificada);}
        }
        res.push(ProlongamentoCandidato{vizinho:b,centro_disco_duplo:[
            i128::from(centro.x)+i128::from(b.x),
            i128::from(centro.y)+i128::from(b.y),
            i128::from(centro.z)+i128::from(b.z)],normal:n});
    }
    Ok(res)
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_semeadura::{semear,dentro_alcance_maximo};
    use std::fmt::Write;
    #[test]
    fn interiores_jitter_catorze_contatos_candidatos(){
        let mut trace=String::from("USTR_PROLONGAMENTOS_REF/1\n");
        let mut n=0usize;let mut p=0usize;
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let centros:Vec<_>=pts.iter().map(|p|p.centro).collect();
            writeln!(trace,"seed\t{}",seed).unwrap();
            for c in &centros{writeln!(trace,"C\t{}\t{}\t{}",c.x,c.y,c.z).unwrap();}
            for s in pts.iter().filter(|s|[-1..2,-1..2,-1..2].into_iter().zip([s.sitio.x,s.sitio.y,s.sitio.z]).all(|(r,i)|r.contains(&i))){
                let c=s.centro;
                let v=certificar_interior(c,&centros).unwrap();
                let mut rev=centros.clone();rev.reverse();
                assert_eq!(v,certificar_interior(c,&rev).unwrap());
                assert_eq!(v.len(),14);n+=1;
                for item in v{
                    let b=item.vizinho;let q=item.centro_disco_duplo;
                    writeln!(trace,"P\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",c.x,c.y,c.z,b.x,b.y,b.z,q[0],q[1],q[2]).unwrap();
                    assert_eq!(q,[i128::from(b.x)+i128::from(c.x),i128::from(b.y)+i128::from(c.y),i128::from(b.z)+i128::from(c.z)]);
                    p+=1;
                }
            }
        }
        assert_eq!((n,p),(270,3780));
        if let Ok(path)=std::env::var("USTR_PROP_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S101 interiores={} prolongamentos_candidatos={}",n,p);
    }
    #[test]
    fn nao_confundir_gatilho_com_disco_certificado(){
        assert!(comprimento_valido(9_000_000i128.pow(2)));
        assert!(!comprimento_valido(8_999_999i128.pow(2)));
        assert!(!comprimento_valido(50_000_000i128.pow(2)));
        let a=Voxel::novo(0,0,0);
        let b=Voxel::novo(52_000_000,0,0);
        let q=Voxel::novo(26_000_000,0,0);
        let d=Voxel::novo(26_000_000,20_000_000,0);
        assert!(!dentro_alcance_maximo(a,q)&&!dentro_alcance_maximo(b,q));
        assert!(dentro_alcance_maximo(d,q)); // só radial; não prova suporte.
        assert_eq!(certificar_interior(a,&[a,b]),Err(ErroProlongamento::NumeroVizinhos));
        assert_eq!(certificar_interior(a,&[a,a]),Err(ErroProlongamento::CentrosDuplicados));
        assert_eq!(certificar_interior(a,&[b]),Err(ErroProlongamento::CentroAusente));
        assert_eq!(certificar_interior(a,&[a,Voxel::novo(7_999_999,0,0)]),Err(ErroProlongamento::SomaSobreposto));
        assert!(local(Voxel::novo(i64::MAX,0,0),Voxel::novo(i64::MIN,0,0)).is_none());
    }
    #[test]
    fn face_e_eixos_tem_contraprovas(){
        let n=[40_000_000,0,0];let v=[20_000_000,0,0];
        assert!(!margem_face(n,v,produto(v,v))); // terceiro centro entre A e B.
        assert!(!separados(n,n));
        assert!(separados(n,[0,40_000_000,0]));
        assert!(separados(n,[-40_000_000,0,0]));
    }
}
