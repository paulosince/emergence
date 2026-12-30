//! S128: consulta unificada de ocupação candidata do Sdom.
//! Preserva categorias e identidades. Índices e áreas de influência
//! não são matéria. Um voxel fora do volume físico não é espaço livre.
//! Consultas de ponto NÃO certificam volume integral de crescimento.
use crate::{Voxel,espaco::influencia::Caixa};
use super::{ustr_mapa_formas::{MapaFormasCandidato,ErroMapaFormas},
    ustr_material_rede::ConsultaMaterial,
    uint_material_candidato::{MapaSomasCandidato,ErroSoma},
    upro_mapa_candidato::{MapaUproCandidato,ConsultaUpro,ErroMapaUpro}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroOcupacaoSdom{Ustr(ErroMapaFormas),Uint(ErroSoma),Upro(ErroMapaUpro)}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Reivindicacoes{
    pub ustr:ConsultaMaterial,pub uints:Vec<u64>,pub upros:ConsultaUpro,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ConsultaSdom{
    ForaDoVolume,
    Dentro(Reivindicacoes),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EstadoVoxel{Fora, LivreNosMapas, Ocupado, Indeterminado, OcupadoComIndeterminacao}
impl ConsultaSdom{
    pub fn estado(&self)->EstadoVoxel{
        use EstadoVoxel::*;
        match self{
            ConsultaSdom::ForaDoVolume=>Fora,
            ConsultaSdom::Dentro(r)=>{
                let ocupado=!r.ustr.certos.is_empty()||!r.uints.is_empty()||!r.upros.certos.is_empty();
                let inc=!r.ustr.indeterminados.is_empty()||!r.upros.indeterminados.is_empty();
                match(ocupado,inc){(false,false)=>LivreNosMapas,(true,false)=>Ocupado,(false,true)=>Indeterminado,(true,true)=>OcupadoComIndeterminacao}
            }
        }
    }
}
pub struct OcupacaoCandidata<'a,'b>{
    dominio:Caixa,ustrs:&'a MapaFormasCandidato,uints:&'a MapaSomasCandidato<'b>,upros:&'a MapaUproCandidato,
}
impl<'a,'b> OcupacaoCandidata<'a,'b>{
    pub fn nova(dominio:Caixa,ustrs:&'a MapaFormasCandidato,uints:&'a MapaSomasCandidato<'b>,upros:&'a MapaUproCandidato)->Self{Self{dominio,ustrs,uints,upros}}
    pub fn consultar(&self,p:Voxel)->Result<ConsultaSdom,ErroOcupacaoSdom>{
        if self.dominio.distancia_minima_pm(Caixa::ponto(p))!=0{return Ok(ConsultaSdom::ForaDoVolume);}
        Ok(ConsultaSdom::Dentro(Reivindicacoes{
            ustr:self.ustrs.consultar(p).map_err(ErroOcupacaoSdom::Ustr)?,
            uints:self.uints.consultar(p).map_err(ErroOcupacaoSdom::Uint)?,
            upros:self.upros.consultar(p).map_err(ErroOcupacaoSdom::Upro)?,
        }))
    }
    /// Superfície externa candidata de uma célula material, sem inferir
    /// destino. Uma célula adjacente fora do Sdom ou reivindicada por
    /// QUALQUER categoria não é reportada como livre. Não determina
    /// emissão, fluxo ou concentração.
    pub fn adjacentes_livres(&self,p:Voxel)->Result<Vec<Voxel>,ErroOcupacaoSdom>{
        let mut r=Vec::new();
        for (x,y,z) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
            if let Some(q)=p.deslocar(x,y,z){
                if self.consultar(q)?.estado()==EstadoVoxel::LivreNosMapas{r.push(q);}
            }
        }
        Ok(r)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{upro_geometria::{RamoGeometricoCandidato,Espessura},
        ustr_morfologia::{FormaUstr,Prolongamento,Extremidade},uint_material_candidato::RegistroSoma};
    fn forma(c:Voxel)->FormaUstr{
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:c.deslocar(v[0],v[1],v[2]).unwrap()}}).collect()).unwrap()
    }
    #[test]
    fn uma_consulta_todas_as_categorias_sem_fundir_ids(){
        let c=Voxel::novo(0,0,0);let ustrs=MapaFormasCandidato::novo(vec![(7,forma(c))],25_000_000,1000).unwrap();
        let mut uints=MapaSomasCandidato::novo(&ustrs,25_000_000,1000).unwrap();
        let a=Voxel::novo(100_000_000,0,0);
        assert!(matches!(uints.registrar_candidato(7,a).unwrap(),RegistroSoma::Registrada(_)));
        let u=RamoGeometricoCandidato::nova(7,7,Espessura::inicial(),vec![Voxel::novo(90_000_000,0,0),Voxel::novo(110_000_000,0,0)]).unwrap();
        let upros=MapaUproCandidato::novo(vec![u],10_000_000,1000).unwrap();
        let d=Caixa::nova(Voxel::novo(-50_000_000,-50_000_000,-50_000_000),Voxel::novo(120_000_000,50_000_000,50_000_000)).unwrap();
        let o=OcupacaoCandidata::nova(d,&ustrs,&uints,&upros);
        assert_eq!(o.consultar(c).unwrap().estado(),EstadoVoxel::Ocupado);
        let ConsultaSdom::Dentro(r)=o.consultar(a).unwrap()else{panic!("volume");};
        assert_eq!(r.uints,vec![7]);assert_eq!(r.upros.certos.len(),1);assert_eq!(r.upros.certos[0].ramo.origem,7);
        // Mesmo número em categorias diferentes não elimina a colisão.
        assert!(r.ustr.certos.is_empty());
        assert_eq!(o.consultar(Voxel::novo(50_000_000,0,0)).unwrap().estado(),EstadoVoxel::LivreNosMapas);
        assert_eq!(o.consultar(Voxel::novo(120_000_001,0,0)).unwrap().estado(),EstadoVoxel::Fora);
        assert!(!o.adjacentes_livres(Voxel::novo(120_000_000,0,0)).unwrap().contains(&Voxel::novo(120_000_001,0,0)));
        println!("S128 materia de tres categorias e fronteira explicita");
    }
}
