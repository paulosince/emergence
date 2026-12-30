//! S116: referência candidata de território inicial (Voronoi limitado
//! a 25 µm) exclusivamente para consulta de ownership, não transporte.
//! Não presume que a futura deformação seja uma nova Voronoi global.
//! Centro em território e soma Uint inteira em território são medidas
//! distintas; não escolhe uma delas como regra de ownership.
use crate::Voxel;
use super::{parametros::{UINT_DIAMETRO_PM,USTR_CREATION_RADIUS_PM},ustr_lacuna::UstrPresente};
use std::collections::BTreeSet;
const ALC:i128=USTR_CREATION_RADIUS_PM as i128;
const RUINT:i128=(UINT_DIAMETRO_PM/2) as i128;
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ConsultaTerritorio{
    Lacuna,
    CobertoUnico{ustr:u64,soma_uint_integral:bool},
    Fronteira{ustrs:Vec<u64>},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroTerritorio{IdDuplicado,CentroDuplicado}
fn delta(a:Voxel,b:Voxel)->[i128;3]{
    [i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]
}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn dentro(v:[i128;3],r:i128)->Option<i128>{
    if v.iter().any(|x|x.abs()>r){return None;}let d=dot(v,v);if d<=r*r{Some(d)}else{None}
}
pub struct TerritorioInicialCandidato{presentes:Vec<UstrPresente>}
impl TerritorioInicialCandidato{
    pub fn novo(mut presentes:Vec<UstrPresente>)->Result<Self,ErroTerritorio>{
        presentes.sort_by_key(|u|u.id);let mut cs=BTreeSet::new();
        if presentes.windows(2).any(|v|v[0].id==v[1].id){return Err(ErroTerritorio::IdDuplicado);}
        if presentes.iter().any(|u|!cs.insert((u.centro.x,u.centro.y,u.centro.z))){return Err(ErroTerritorio::CentroDuplicado);}
        Ok(Self{presentes})
    }
    pub fn presentes(&self)->&[UstrPresente]{&self.presentes}
    /// Bissetrizes dos centros EFETIVOS presentes. Não contar halo
    /// como território. O ponto da fronteira não recebe um owner
    /// automaticamente; a convenção S108 é para MATÉRIA.
    pub fn consultar(&self,p:Voxel)->ConsultaTerritorio{
        let mut menor=None;let mut ids=Vec::new();
        for u in &self.presentes{
            let Some(d)=dentro(delta(u.centro,p),ALC)else{continue;};
            if menor.is_none_or(|m|d<m){menor=Some(d);ids.clear();ids.push(*u);}
            else if menor==Some(d){ids.push(*u);}
        }
        if ids.is_empty(){return ConsultaTerritorio::Lacuna;}
        if ids.len()>1{return ConsultaTerritorio::Fronteira{ustrs:ids.into_iter().map(|u|u.id).collect()};}
        let a=ids[0];let w=delta(a.centro,p);
        // Esfera Uint de raio 7,5 µm inteira no território convexo?
        // Raio máximo: ||w|| + RUINT <= ALC. Bissetrizes: para cada
        // v=b-a, margem=||v||²−2 v·w >= 2 RUINT||v||.
        // Compara quadrados exatos. Centros além de 2*ALC não disputam
        // esfera contida no alcance radial. Não substitui espaço material.
        let mut soma=menor.unwrap()<=(ALC-RUINT)*(ALC-RUINT);
        if soma{
            for b in &self.presentes{
                if a.id==b.id{continue;}
                let v=delta(a.centro,b.centro);
                let Some(vv)=dentro(v,2*ALC)else{continue;};
                let margem=vv-2*dot(v,w);
                if margem<0||margem*margem<4*RUINT*RUINT*vv{soma=false;break;}
            }
        }
        ConsultaTerritorio::CobertoUnico{ustr:a.id,soma_uint_integral:soma}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_semeadura::semear;
    #[test]
    fn centro_proprietario_nao_significa_soma_inteira(){
        let a=UstrPresente{id:1,centro:Voxel::novo(0,0,0)};
        let b=UstrPresente{id:2,centro:Voxel::novo(42_000_000,0,0)};
        let t=TerritorioInicialCandidato::novo(vec![a,b]).unwrap();
        assert_eq!(t.consultar(Voxel::novo(10_000_000,0,0)),ConsultaTerritorio::CobertoUnico{ustr:1,soma_uint_integral:true});
        assert_eq!(t.consultar(Voxel::novo(15_000_000,0,0)),ConsultaTerritorio::CobertoUnico{ustr:1,soma_uint_integral:false});
        assert_eq!(t.consultar(Voxel::novo(21_000_000,0,0)),ConsultaTerritorio::Fronteira{ustrs:vec![1,2]});
        assert_eq!(t.consultar(Voxel::novo(100_000_000,0,0)),ConsultaTerritorio::Lacuna);
        let t2=TerritorioInicialCandidato::novo(vec![b,a]).unwrap();
        assert_eq!(t.consultar(Voxel::novo(21_000_000,0,0)),t2.consultar(Voxel::novo(21_000_000,0,0)));
    }
    #[test]
    fn testemunhos_de_ownership_nao_criam_uints(){
        let q=Voxel::novo(21_000_000,21_000_000,21_000_000);
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let centro=pts.iter().position(|s|s.nominal==q).unwrap() as u64;
            let mut us:Vec<_>=pts.iter().enumerate().map(|(i,p)|UstrPresente{id:i as u64,centro:p.centro}).collect();
            let t=TerritorioInicialCandidato::novo(us.clone()).unwrap();
            assert_eq!(t.consultar(q),ConsultaTerritorio::CobertoUnico{ustr:centro,soma_uint_integral:true});
            us.retain(|u|u.id!=centro);
            let t=TerritorioInicialCandidato::novo(us).unwrap();
            assert_eq!(t.consultar(q),ConsultaTerritorio::Lacuna);
        }
    }
    #[test]
    fn pontos_de_consulta_para_oraculo(){
        use std::fmt::Write;
        let mut trace=String::from("USTR_TERRITORIO_INICIAL_REF/1\n");let mut total=0;
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let us:Vec<_>=pts.iter().enumerate().map(|(i,p)|UstrPresente{id:i as u64,centro:p.centro}).collect();
            let t=TerritorioInicialCandidato::novo(us.clone()).unwrap();
            writeln!(trace,"seed\t{}",seed).unwrap();
            for u in &us{writeln!(trace,"C\t{}\t{}\t{}\t{}",u.id,u.centro.x,u.centro.y,u.centro.z).unwrap();}
            for s in pts.iter().filter(|s|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))){
                let c=s.centro;
                for (x,y,z) in [(0,0,0),(5_000_000,0,0),(-5_000_000,0,0),(0,10_000_000,0),(0,-10_000_000,0),(0,0,15_000_000),(0,0,-15_000_000),
                    (15_000_000,15_000_000,0),(-15_000_000,-15_000_000,0),(20_000_000,0,0),(-20_000_000,0,0)]{
                    let p=c.deslocar(x,y,z).unwrap();
                    write!(trace,"P\t{}\t{}\t{}",p.x,p.y,p.z).unwrap();
                    match t.consultar(p){
                        ConsultaTerritorio::Lacuna=>trace.push_str("\tL"),
                        ConsultaTerritorio::CobertoUnico{ustr,soma_uint_integral}=>write!(trace,"\tI\t{}\t{}",ustr,u8::from(soma_uint_integral)).unwrap(),
                        ConsultaTerritorio::Fronteira{ustrs}=>{trace.push_str("\tF");for u in ustrs{write!(trace,"\t{}",u).unwrap();}},
                    }
                    trace.push('\n');total+=1;
                }
            }
        }
        assert_eq!(total,2970);
        if let Ok(path)=std::env::var("USTR_TERRITORIO_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S116 consultas_de_territorio={}",total);
    }
}
