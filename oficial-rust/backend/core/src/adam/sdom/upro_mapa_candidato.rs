//! S127: indexa e consulta a matéria candidata de Upros/ramificações.
//! O índice não é material nem rota. Retornar identidades (origem, ramo,
//! trecho) separadamente, inclusive sobreposição: não converte em ligação,
//! não calcula soma de magnitude, nem deduz mesmo/disjunto referente.
use crate::{Voxel,medidas::raiz_inteira_teto,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use std::collections::BTreeMap;
use super::upro_geometria::{RamoGeometricoCandidato,ErroUproGeom};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct RamoRef{pub origem:u64,pub ramo:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct TrechoRef{pub ramo:RamoRef,pub trecho:usize}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConsultaUpro{pub certos:Vec<TrechoRef>,pub indeterminados:Vec<TrechoRef>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMapaUpro{Duplicado,Limite,Indice(ErroIndice),Geometria(ErroUproGeom)}
pub struct MapaUproCandidato{
    ramos:BTreeMap<RamoRef,RamoGeometricoCandidato>,
    referencias:BTreeMap<u64,TrechoRef>,indice:IndiceEspacial,
}
impl MapaUproCandidato{
    /// Geometrias explicitamente propostas; não são automaticamente
    /// corpos ocupantes definitivos. Conflitos permanecem observáveis.
    pub fn novo(mut ramos:Vec<RamoGeometricoCandidato>,lado:i64,limite:u64)->Result<Self,ErroMapaUpro>{
        ramos.sort_by_key(|r|(r.origem(),r.ramo()));
        let mut indice=IndiceEspacial::novo(lado,limite).map_err(ErroMapaUpro::Indice)?;
        let mut formas=BTreeMap::new();let mut referencias=BTreeMap::new();let mut id=0u64;
        for r in ramos{
            let k=RamoRef{origem:r.origem(),ramo:r.ramo()};
            if formas.contains_key(&k){return Err(ErroMapaUpro::Duplicado);}
            let raio=raiz_inteira_teto(r.espessura().raio2_pm2());
            for(i,t)in r.trechos().iter().enumerate(){
                let (a,b)=(t.inicio(),t.fim());
                let caixa=Caixa::nova(Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)),Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z))).map_err(|_|ErroMapaUpro::Limite)?.expandir(raio).map_err(|_|ErroMapaUpro::Limite)?;
                indice.inserir_ou_atualizar(id,caixa).map_err(ErroMapaUpro::Indice)?;
                referencias.insert(id,TrechoRef{ramo:k,trecho:i});id=id.checked_add(1).ok_or(ErroMapaUpro::Limite)?;
            }
            formas.insert(k,r);
        }
        Ok(Self{ramos:formas,referencias,indice})
    }
    pub fn ramo(&self,k:RamoRef)->Option<&RamoGeometricoCandidato>{self.ramos.get(&k)}
    fn avaliar(&self,p:Voxel,ids:impl IntoIterator<Item=u64>)->Result<ConsultaUpro,ErroMapaUpro>{
        let mut r=ConsultaUpro{certos:vec![],indeterminados:vec![]};
        for id in ids{
            let k=self.referencias[&id];
            let t=self.ramos[&k.ramo].trechos()[k.trecho];
            match t.contem(p){
                Ok(true)=>r.certos.push(k),
                Ok(false)=>{},
                Err(ErroUproGeom::Capacidade)=>r.indeterminados.push(k),
                Err(e)=>return Err(ErroMapaUpro::Geometria(e)),
            }
        }
        Ok(r)
    }
    pub fn consultar(&self,p:Voxel)->Result<ConsultaUpro,ErroMapaUpro>{
        self.avaliar(p,self.indice.consultar(Caixa::ponto(p)).map_err(ErroMapaUpro::Indice)?)
    }
    pub fn consultar_exaustivo(&self,p:Voxel)->Result<ConsultaUpro,ErroMapaUpro>{
        self.avaliar(p,self.referencias.keys().copied())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::upro_geometria::Espessura;
    #[test]
    fn mapa_preserva_origem_ramo_e_trecho(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(3_000_000,0,0);let c=Voxel::novo(3_000_000,4_000_000,0);let e=Espessura::inicial();
        let r1=RamoGeometricoCandidato::nova(10,1,e,vec![a,b,c]).unwrap();
        let r2=RamoGeometricoCandidato::nova(10,2,e.bifurcar().unwrap().0,vec![a,Voxel::novo(0,3_000_000,0)]).unwrap();
        let r3=RamoGeometricoCandidato::nova(20,1,e,vec![Voxel::novo(3_000_000,0,-3_000_000),Voxel::novo(3_000_000,0,3_000_000)]).unwrap();
        let m=MapaUproCandidato::novo(vec![r1.clone(),r2.clone(),r3.clone()],1_000_000,1000).unwrap();
        let rev=MapaUproCandidato::novo(vec![r3,r2,r1],2_000_000,1000).unwrap();
        let v=m.consultar(b).unwrap();assert_eq!(v.certos.len(),3);
        assert_eq!(v.certos[0].ramo.origem,10);assert_eq!(v.certos[1].ramo.origem,10);assert_eq!(v.certos[2].ramo.origem,20);
        assert_eq!(m.consultar(a).unwrap().certos.len(),2); // dois ramos de mesma origem, não uma única forma.
        let mut n=0;
        for x in -2..=8{for y in -2..=8{for z in -6..=6{
            let p=Voxel::novo(x*500_000,y*500_000,z*500_000);
            let r=m.consultar(p).unwrap();assert_eq!(r,m.consultar_exaustivo(p).unwrap());assert_eq!(r,rev.consultar(p).unwrap());n+=1;
        }}}
        assert_eq!(n,1573);
        println!("S127 consultas={} identidades_distintas_preservadas",n);
    }
}
