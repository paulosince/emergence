//! S122: operação candidata de registro de soma e ownership em conjunto.
//! NÃO é gatilho PCRT nem cria Uints de antemão; demanda real/convergência,
//! Upros, fronteiras físicas e dinâmica ainda ausentes. A entrada explícita
//! é uma proposta do chamador da futura constituição. Nenhum aceite por
//! ownership isolado, e nenhum corpo material aceito sem owner.
use crate::{Voxel,Instante};
use super::{ustr_mapa_formas::MapaFormasCandidato,ustr_territorio_inicial::TerritorioInicialCandidato,
    ustr_ownership::{RegistroOwnershipCandidato,RegraOwnership,Ownership,PropostaOwnership,AtribuicaoOwnership,ErroOwnership},
    uint_material_candidato::{MapaSomasCandidato,RegistroSoma,SomaUintCandidata,ErroSoma}};
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ResultadoProposta{
    Candidata{material:SomaUintCandidata,ownership:Ownership},
    JaCandidata{material:SomaUintCandidata,ownership:Ownership},
    OwnershipRecusado(AtribuicaoOwnership),
    MaterialRecusado(RegistroSoma),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroProposta{TerritorioMaterialIncompativel,Ownership(ErroOwnership),Material(ErroSoma),Inconsistente,Bloqueado}
pub struct ConstituirUintCandidata<'a>{
    owners:RegistroOwnershipCandidato<'a>,materia:MapaSomasCandidato<'a>,bloqueado:bool,
}
impl<'a> ConstituirUintCandidata<'a>{
    pub fn nova(ustrs:&'a MapaFormasCandidato,t:&'a TerritorioInicialCandidato,regra:RegraOwnership,lado:i64,limite:u64)->Result<Self,ErroProposta>{
        // Não usar centros de referência ausentes como owners.
        if ustrs.ids().count()!=t.presentes().len()||t.presentes().iter().any(|u|!ustrs.forma(u.id).is_some_and(|f|f.centro()==u.centro)){
            return Err(ErroProposta::TerritorioMaterialIncompativel);
        }
        Ok(Self{owners:RegistroOwnershipCandidato::novo(t,regra),materia:MapaSomasCandidato::novo(ustrs,lado,limite).map_err(ErroProposta::Material)?,bloqueado:false})
    }
    pub fn quantidade(&self)->usize{self.materia.quantidade()}
    pub fn owner(&self,uint:u64)->Option<&Ownership>{self.owners.owner(uint)}
    pub fn soma(&self,uint:u64)->Option<&SomaUintCandidata>{self.materia.soma(uint)}
    /// Preparar o ownership SEM consumir vaga. Em seguida verificar e
    /// registrar a forma material candidata. Só então finalizar registro
    /// de ownership no mesmo estado. Falha inesperada no último passo
    /// desfaz registro material e bloqueia a bancada; nunca devolve sucesso
    /// parcial. Não há mutação concorrente dos dois registros.
    pub fn registrar_proposta(&mut self,id:u64,centro:Voxel,agora:Instante)->Result<ResultadoProposta,ErroProposta>{
        if self.bloqueado{return Err(ErroProposta::Bloqueado);}
        use ResultadoProposta::*;
        let w=match self.owners.preparar(id,centro,agora).map_err(ErroProposta::Ownership)?{
            PropostaOwnership::Recusada(r)=>return Ok(OwnershipRecusado(r)),
            PropostaOwnership::Existente(w)=>{
                let Some(&m)=self.materia.soma(id)else{self.bloqueado=true;return Err(ErroProposta::Inconsistente);};
                if m.centro!=w.centro{self.bloqueado=true;return Err(ErroProposta::Inconsistente);}
                return Ok(JaCandidata{material:m,ownership:w});
            },
            PropostaOwnership::Nova(w)=>w,
        };
        if self.materia.soma(id).is_some(){self.bloqueado=true;return Err(ErroProposta::Inconsistente);}
        let m=match self.materia.registrar_candidato(id,centro).map_err(ErroProposta::Material)?{
            RegistroSoma::Registrada(m)=>m,
            RegistroSoma::JaRegistrada(_)=>{self.bloqueado=true;return Err(ErroProposta::Inconsistente);},
            r=>return Ok(MaterialRecusado(r)),
        };
        match self.owners.atribuir(id,centro,agora){
            Ok(AtribuicaoOwnership::Atribuido(o)) if o==w=>Ok(Candidata{material:m,ownership:o}),
            _=>{
                self.bloqueado=true;
                self.materia.retirar_candidato(id).map_err(ErroProposta::Material)?;
                Err(ErroProposta::Inconsistente)
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_lacuna::UstrPresente,ustr_morfologia::{FormaUstr,Prolongamento,Extremidade}};
    fn mapa()->MapaFormasCandidato{
        let c=Voxel::novo(0,0,0);
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        let f=FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:Voxel::novo(v[0],v[1],v[2])}}).collect()).unwrap();
        MapaFormasCandidato::novo(vec![(1,f)],25_000_000,1000).unwrap()
    }
    #[test]
    fn ownership_e_volume_sao_necessarios_sem_registro_parcial(){
        let m=mapa();let t=TerritorioInicialCandidato::novo(vec![UstrPresente{id:1,centro:Voxel::novo(0,0,0)}]).unwrap();
        for regra in [RegraOwnership::Centro,RegraOwnership::SomaIntegral]{
            let mut r=ConstituirUintCandidata::nova(&m,&t,regra,25_000_000,1000).unwrap();
            assert_eq!(r.quantidade(),0);
            // Mesmo centro com owner certo NÃO permite sobrepor a Ustr.
            assert!(matches!(r.registrar_proposta(1,Voxel::novo(0,0,0),Instante::ZERO).unwrap(),ResultadoProposta::MaterialRecusado(_)));
            assert!(r.owner(1).is_none()&&r.soma(1).is_none());
            let p=Voxel::novo(12_000_000,9_000_000,0);
            let resultado=r.registrar_proposta(2,p,Instante::ZERO).unwrap();
            assert!(matches!(resultado,ResultadoProposta::Candidata{..}),"{:?}",resultado);
            assert_eq!(r.owner(2).unwrap().ustr,1);assert_eq!(r.soma(2).unwrap().centro,p);
            assert!(matches!(r.registrar_proposta(2,p,Instante::ZERO).unwrap(),ResultadoProposta::JaCandidata{..}));
            assert!(matches!(r.registrar_proposta(3,p,Instante::ZERO).unwrap(),ResultadoProposta::MaterialRecusado(_)));
            assert!(r.owner(3).is_none()&&r.soma(3).is_none());
            assert_eq!(r.quantidade(),1);
        }
        println!("S122 ownership e volume verificados; falhas sem registro parcial");
    }
}
