//! S102: testemunho discreto local de contato face-a-face.
//! Avalia três políticas candidatas para células de 1 pm centradas em índices
//! inteiros. A fronteira geométrica analítica NÃO implica ocupação autoritativa.
//! Registra a diferença espacial entre políticas, sem eleger uma por resultado.
//! O conjunto examinado é subconjunto certificado dos frustos terminais,
//! não rasterização integral, ocupação efetiva do universo ou registro de ligação.
use crate::Voxel;
use super::parametros::*;

const R:i128=(USTR_DIAMETRO_PM/2) as i128;
const RT:i128=(USTR_PROTUBERANCIA_PONTA_DIAM_PM/2) as i128;
const ALC:i128=USTR_CREATION_RADIUS_PM as i128;
const MIN:i128=USTR_PONTA_DIST_MIN_S95_PM as i128;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Fronteira { Vazia, Menor, Maior }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroContato { Centros, FronteiraNumerica }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Testemunho {pub menor:Voxel,pub maior:Voxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Resultado {
    pub primeiro:Option<Testemunho>,
    pub faces:u32,
    pub voxels_menor:u32,
    pub voxels_maior:u32,
    pub voxels_empate:u32,
}
fn coord(p:Voxel)->[i128;3]{[i128::from(p.x),i128::from(p.y),i128::from(p.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn chave(p:Voxel)->(i64,i64,i64){(p.x,p.y,p.z)}
fn ponto(x:[i128;3])->Result<Voxel,ErroContato>{
    let conv=|v|i64::try_from(v).map_err(|_|ErroContato::FronteiraNumerica);
    Ok(Voxel::novo(conv(x[0])?,conv(x[1])?,conv(x[2])?))
}
/// A e B ordenados por coordenada (não ID nem ordem de registro).
/// Para p próximo ao disco terminal, v=2p−(a+b), n=b−a.
/// Sinal de v·n determina lado, dist² ao eixo <= RT² prova que p
/// está dentro do cilindro mínimo dos frustos. Projeção radial >= R
/// garante que p está além da base (contida no soma). A célula candidata
/// por convenção é ocupada como unidade se o seu CENTRO está neste sólido.
/// Os casos v·n=0 precisam de uma política explícita: não pertencem
/// simultaneamente a ambos. Ainda se deve decidir a convenção de ocupação.
pub fn testemunhar(a:Voxel,b:Voxel,fronteira:Fronteira)->Result<Resultado,ErroContato>{
    let (a,b)=if chave(a)<=chave(b){(a,b)}else{(b,a)};
    let a=coord(a);let b=coord(b);
    let n=std::array::from_fn::<_,3,_>(|i|b[i]-a[i]);
    if n.iter().any(|t|t.abs()>2*ALC){return Err(ErroContato::Centros);}
    let nn=dot(n,n);
    if nn<4*MIN*MIN || nn+4*RT*RT>4*ALC*ALC{return Err(ErroContato::Centros);}
    let q2=std::array::from_fn::<_,3,_>(|i|a[i]+b[i]);
    let base=q2.map(|x|x.div_euclid(2));
    // Janela simétrica em torno da metade inferior inteira; 4³ pontos
    // cobrem o centro do disco e células face-adjacentes em todos os eixos.
    // A janela é um testemunho, não uma estimativa da área de contato.
    let mut lado=[0i8;64];let mut empates=0u32;
    let idx=|x:usize,y:usize,z:usize| x*16+y*4+z;
    let mut coords=[Voxel::novo(0,0,0);64];
    for x in 0..4{for y in 0..4{for z in 0..4{
        let i=idx(x,y,z);
        let p=ponto([base[0]+x as i128-1,base[1]+y as i128-1,base[2]+z as i128-1])?;
        coords[i]=p;
        let c=coord(p);let v=std::array::from_fn::<_,3,_>(|j|2*c[j]-q2[j]);
        // |v_j|<=5, |n_j|<=50e6. Produtos limitados bem abaixo de i128::MAX.
        let nv=dot(n,v);let vv=dot(v,v);
        if vv*nn-nv*nv>4*RT*RT*nn{continue;}
        let ax=nn-nv.abs();
        if ax<=0 || ax*ax<4*R*R*nn{continue;}
        lado[i]=if nv<0{-1}else if nv>0{1}else{
            empates+=1;
            match fronteira{Fronteira::Vazia=>0,Fronteira::Menor=>-1,Fronteira::Maior=>1}
        };
    }}}
    let mut r=Resultado{primeiro:None,faces:0,voxels_menor:0,voxels_maior:0,voxels_empate:empates};
    for l in lado{if l==-1{r.voxels_menor+=1;}else if l==1{r.voxels_maior+=1;}}
    for x in 0..4{for y in 0..4{for z in 0..4{
        let i=idx(x,y,z);
        for (ok,j) in [(x<3,idx(x+1,y,z)),(y<3,idx(x,y+1,z)),(z<3,idx(x,y,z+1))]{
            if !ok || lado[i]*lado[j]!=-1{continue;}
            r.faces+=1;
            if r.primeiro.is_none(){
                let (menor,maior)=if lado[i]<0{(coords[i],coords[j])}else{(coords[j],coords[i])};
                r.primeiro=Some(Testemunho{menor,maior});
            }
        }
    }}}
    Ok(r)
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_prolongamentos::certificar_interior,ustr_semeadura::semear};
    use std::fmt::Write;
    #[test]
    fn contato_e_empate_na_malha_ideal(){
        let a=Voxel::novo(0,0,0);
        let b=Voxel::novo(42_000_000,0,0);
        let v=testemunhar(a,b,Fronteira::Vazia).unwrap();
        let m=testemunhar(a,b,Fronteira::Menor).unwrap();
        let M=testemunhar(a,b,Fronteira::Maior).unwrap();
        assert_eq!(v.faces,0);assert!(v.voxels_empate>0);
        assert!(m.faces>0&&M.faces>0);assert_ne!(m.primeiro,M.primeiro);
        assert_eq!(m,testemunhar(b,a,Fronteira::Menor).unwrap());
        let c=Voxel::novo(42_000_001,0,0);
        assert!(testemunhar(a,c,Fronteira::Vazia).unwrap().faces>0);
        assert_eq!(testemunhar(a,Voxel::novo(50_000_000,0,0),Fronteira::Menor),Err(ErroContato::Centros));
    }
    #[test]
    fn testemunhos_semeadura_sem_dupla_ocupacao(){
        let mut trace=String::from("USTR_CONTATO_VOXEL_REF/1\n");
        let (mut n,mut vazia,mut menor,mut maior,mut distintos,mut empate)=(0,0,0,0,0,0);
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let todos:Vec<_>=pts.iter().map(|p|p.centro).collect();
            writeln!(trace,"seed\t{}",seed).unwrap();
            for s in pts.iter().filter(|s|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))){
                let a=s.centro;
                for p in certificar_interior(a,&todos).unwrap(){
                    let b=p.vizinho;let v=testemunhar(a,b,Fronteira::Vazia).unwrap();
                    let m=testemunhar(a,b,Fronteira::Menor).unwrap();
                    let M=testemunhar(a,b,Fronteira::Maior).unwrap();
                    assert_eq!(m,testemunhar(b,a,Fronteira::Menor).unwrap());
                    assert_eq!(M,testemunhar(b,a,Fronteira::Maior).unwrap());
                    assert_eq!(m.voxels_menor+m.voxels_maior,64);
                    assert_eq!(M.voxels_menor+M.voxels_maior,64);
                    assert_eq!(v.voxels_menor+v.voxels_maior+v.voxels_empate,64);
                    n+=1;if v.faces>0{vazia+=1;}if m.faces>0{menor+=1;}if M.faces>0{maior+=1;}
                    if m.primeiro!=M.primeiro{distintos+=1;}if v.voxels_empate>0{empate+=1;}
                    write!(trace,"P\t{}\t{}\t{}\t{}\t{}\t{}",a.x,a.y,a.z,b.x,b.y,b.z).unwrap();
                    for r in [v,m,M]{
                        write!(trace,"\t{}\t{}\t{}\t{}",r.faces,r.voxels_menor,r.voxels_maior,r.voxels_empate).unwrap();
                        if let Some(t)=r.primeiro{
                            assert_eq!(coord(t.menor).into_iter().zip(coord(t.maior)).map(|(a,b)|(a-b).abs()).sum::<i128>(),1);
                            write!(trace,"\t{}\t{}\t{}\t{}\t{}\t{}",t.menor.x,t.menor.y,t.menor.z,t.maior.x,t.maior.y,t.maior.z).unwrap();
                        }else{write!(trace,"\t-\t-\t-\t-\t-\t-").unwrap();}
                    }
                    trace.push('\n');
                }
            }
        }
        // Critério de contagem pré-declarado; não forçar validação de nenhuma política.
        assert_eq!(n,3780);
        writeln!(trace,"RES\t{}\t{}\t{}\t{}\t{}\t{}",n,vazia,menor,maior,distintos,empate).unwrap();
        if let Ok(path)=std::env::var("USTR_CONTATO_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S102 pares={} vazia={} menor={} maior={} primeiras_faces_distintas={} empates={}",n,vazia,menor,maior,distintos,empate);
    }
}
