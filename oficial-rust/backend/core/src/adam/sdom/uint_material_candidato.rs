//! S121: registro candidato de somas Uint, separado de PCRT/ownership.
//! Verifica volume contra Ustrs candidatas e outras Uints do mapa;
//! NÃO prova espaço livre global (Upros e bordas ainda ausentes).
//! Não cria Uints de antemão; apenas uma chamada explícita pode registrar
//! uma forma candidata. Conflito ou indeterminação nunca vira aceite.
use std::collections::BTreeMap;
use crate::{Voxel,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use super::{parametros::UINT_DIAMETRO_PM,ustr_mapa_formas::MapaFormasCandidato,
    ustr_volume_uint::{consultar_volume_uint,VolumeCandidato,ErroVolume}};
const R:i128=(UINT_DIAMETRO_PM/2) as i128;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SomaUintCandidata{pub id:u64,pub centro:Voxel}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum RegistroSoma{
    Registrada(SomaUintCandidata),JaRegistrada(SomaUintCandidata),
    InterferenciaUstr(VolumeCandidato),ColisaoUint{uint:u64,voxel:Voxel},
    IndeterminadoUint{uint:u64},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSoma{Identidade,Espaco,Indice(ErroIndice),Volume(ErroVolume),Ausente}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn ocupa(a:Voxel,p:Voxel)->bool{let d=delta(a,p);d.iter().all(|x|x.abs()<=R)&&dot(d,d)<=R*R}
pub(crate) enum Par{Livre,Colisao(Voxel),Indeterminado}
/// Separação analítica estrita implica ausência de voxel compartilhado.
/// Na fronteira ou interseção, exigir testemunho de índice inteiro;
/// sem prova retornar indeterminado. Não tratar tangência contínua como
/// automaticamente igual ao contato discreto.
pub(crate) fn comparar(a:Voxel,b:Voxel)->Par{
    let d=delta(a,b);if d.iter().any(|x|x.abs()>2*R)||dot(d,d)>4*R*R{return Par::Livre;}
    let av=[i128::from(a.x),i128::from(a.y),i128::from(a.z)];
    let m=std::array::from_fn::<_,3,_>(|i|av[i]+d[i].div_euclid(2));
    for x in -1..=1{for y in -1..=1{for z in -1..=1{
        let (Ok(x),Ok(y),Ok(z))=(i64::try_from(m[0]+x),i64::try_from(m[1]+y),i64::try_from(m[2]+z))else{continue;};
        let p=Voxel::novo(x,y,z);if ocupa(a,p)&&ocupa(b,p){return Par::Colisao(p);}
    }}}
    Par::Indeterminado
}
pub struct MapaSomasCandidato<'a>{
    ustrs:&'a MapaFormasCandidato,somas:BTreeMap<u64,SomaUintCandidata>,indice:IndiceEspacial,
}
impl<'a> MapaSomasCandidato<'a>{
    pub fn novo(ustrs:&'a MapaFormasCandidato,lado:i64,limite:u64)->Result<Self,ErroSoma>{
        Ok(Self{ustrs,somas:BTreeMap::new(),indice:IndiceEspacial::novo(lado,limite).map_err(ErroSoma::Indice)?})
    }
    fn caixa(c:Voxel)->Result<Caixa,ErroSoma>{Caixa::ponto(c).expandir(R as u128).map_err(|_|ErroSoma::Espaco)}
    /// Registro auditável, não nascimento PCRT. Sem Upro/limites do
    /// Sdom não deve ser chamado pelo motor para autorizar criação real.
    /// Consulta de material e alterações do índice antecedem publicação.
    pub fn registrar_candidato(&mut self,id:u64,centro:Voxel)->Result<RegistroSoma,ErroSoma>{
        if let Some(&s)=self.somas.get(&id){if s.centro!=centro{return Err(ErroSoma::Identidade);}return Ok(RegistroSoma::JaRegistrada(s));}
        let volume=consultar_volume_uint(self.ustrs,centro).map_err(ErroSoma::Volume)?;
        if volume!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{return Ok(RegistroSoma::InterferenciaUstr(volume));}
        let caixa=Self::caixa(centro)?;let mut inc=None;
        for id in self.indice.consultar(caixa).map_err(ErroSoma::Indice)?{
            match comparar(centro,self.somas[&id].centro){
                Par::Colisao(voxel)=>return Ok(RegistroSoma::ColisaoUint{uint:id,voxel}),
                Par::Indeterminado=>{inc.get_or_insert(id);},
                Par::Livre=>{},
            }
        }
        if let Some(uint)=inc{return Ok(RegistroSoma::IndeterminadoUint{uint});}
        self.indice.inserir_ou_atualizar(id,caixa).map_err(ErroSoma::Indice)?;
        let s=SomaUintCandidata{id,centro};self.somas.insert(id,s);Ok(RegistroSoma::Registrada(s))
    }
    pub fn consultar(&self,p:Voxel)->Result<Vec<u64>,ErroSoma>{
        Ok(self.indice.consultar(Caixa::ponto(p)).map_err(ErroSoma::Indice)?.into_iter().filter(|id|ocupa(self.somas[id].centro,p)).collect())
    }
    /// Remoção explicitamente determinada por outro mecanismo; não poda.
    pub fn retirar_candidato(&mut self,id:u64)->Result<SomaUintCandidata,ErroSoma>{
        if !self.somas.contains_key(&id){return Err(ErroSoma::Ausente);}
        self.indice.remover(id).map_err(ErroSoma::Indice)?;
        Ok(self.somas.remove(&id).expect("invariante"))
    }
    pub fn soma(&self,id:u64)->Option<&SomaUintCandidata>{self.somas.get(&id)}
    pub fn quantidade(&self)->usize{self.somas.len()}
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_morfologia::{FormaUstr,Prolongamento,Extremidade};
    fn mapa()->MapaFormasCandidato{
        let c=Voxel::novo(0,0,0);
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        let f=FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:Voxel::novo(v[0],v[1],v[2])}}).collect()).unwrap();
        MapaFormasCandidato::novo(vec![(1,f)],25_000_000,1000).unwrap()
    }
    #[test]
    fn mapa_somas_nao_sobrepoe_voxels_inteiros(){
        let m=mapa();let mut us=MapaSomasCandidato::novo(&m,10_000_000,1000).unwrap();
        let a=Voxel::novo(100_000_000,0,0);
        assert_eq!(us.quantidade(),0);
        assert!(matches!(us.registrar_candidato(9,Voxel::novo(20_000_000,0,0)).unwrap(),RegistroSoma::InterferenciaUstr(VolumeCandidato::ColisaoCertificada{..})));
        assert_eq!(us.quantidade(),0);
        assert!(matches!(us.registrar_candidato(10,a).unwrap(),RegistroSoma::Registrada(_)));
        assert!(matches!(us.registrar_candidato(11,Voxel::novo(115_000_000,0,0)).unwrap(),RegistroSoma::ColisaoUint{uint:10,..}));
        assert_eq!(us.quantidade(),1);
        assert!(matches!(us.registrar_candidato(11,Voxel::novo(115_000_001,0,0)).unwrap(),RegistroSoma::Registrada(_)));
        assert_eq!(us.consultar(Voxel::novo(107_500_000,0,0)).unwrap(),vec![10]);
        assert_eq!(us.consultar(Voxel::novo(107_500_001,0,0)).unwrap(),vec![11]);
        assert_eq!(us.registrar_candidato(11,a),Err(ErroSoma::Identidade));
        assert_eq!(us.retirar_candidato(10).unwrap().centro,a);
        assert!(us.consultar(a).unwrap().is_empty());
        println!("S121 corpos_candidatos_sem_sobreposicao; registracao_explicita");
    }
}
