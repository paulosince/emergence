//! S118: registro candidato de ownership de Uints existentes.
//! Área de influência e capacidade não são matéria, rota nem gatilho
//! automático de nascimento. Não cria Uint, não certifica espaço físico.
//! Critério de pertença é explícito enquanto comparação S116 está aberta.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Instante,Voxel};
use super::{parametros::USTR_MAX_UINTS,ustr_territorio_inicial::{TerritorioInicialCandidato,ConsultaTerritorio}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RegraOwnership{Centro,SomaIntegral}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Ownership{pub uint:u64,pub centro:Voxel,pub ustr:u64,pub desde:Instante}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum AtribuicaoOwnership{
    Atribuido(Ownership),JaAtribuido(Ownership),SemTerritorio,
    Fronteira(Vec<u64>),SomaCruzaFronteira,CapacidadeEsgotada{ustr:u64},
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum PropostaOwnership{Nova(Ownership),Existente(Ownership),Recusada(AtribuicaoOwnership)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroOwnership{ForaDeOrdem,IdentidadeOuPosicaoIncompativel,UintAusente}
pub struct RegistroOwnershipCandidato<'a>{
    territorio:&'a TerritorioInicialCandidato,regra:RegraOwnership,
    owners:BTreeMap<u64,Ownership>,uints:BTreeMap<u64,BTreeSet<u64>>,ultimo:Option<Instante>,
}
impl<'a> RegistroOwnershipCandidato<'a>{
    pub fn novo(territorio:&'a TerritorioInicialCandidato,regra:RegraOwnership)->Self{
        Self{territorio,regra,owners:BTreeMap::new(),uints:BTreeMap::new(),ultimo:None}
    }
    pub fn owner(&self,uint:u64)->Option<&Ownership>{self.owners.get(&uint)}
    pub fn quantidade(&self,ustr:u64)->usize{self.uints.get(&ustr).map_or(0,|u|u.len())}
    /// Entrada é uma identidade/posição de Uint EXPLICITAMENTE constituída
    /// pelo chamador da futura operação causal de nascimento; neste modelo
    /// auditável são fixtures de registro. A consulta territorial sozinha
    /// não gera essa identidade nem comprova que seu soma caiba fisicamente.
    pub fn preparar(&self,uint:u64,centro:Voxel,agora:Instante)->Result<PropostaOwnership,ErroOwnership>{
        use AtribuicaoOwnership::*;
        if self.ultimo.is_some_and(|x|agora<x){return Err(ErroOwnership::ForaDeOrdem);}
        if let Some(w)=self.owners.get(&uint).copied(){
            if w.centro!=centro{return Err(ErroOwnership::IdentidadeOuPosicaoIncompativel);}
            return Ok(PropostaOwnership::Existente(w));
        }
        let p=match self.territorio.consultar(centro){
            ConsultaTerritorio::Lacuna=>PropostaOwnership::Recusada(SemTerritorio),
            ConsultaTerritorio::Fronteira{ustrs}=>PropostaOwnership::Recusada(Fronteira(ustrs)),
            ConsultaTerritorio::CobertoUnico{ustr,soma_uint_integral}=>{
                if self.regra==RegraOwnership::SomaIntegral&&!soma_uint_integral{PropostaOwnership::Recusada(SomaCruzaFronteira)}
                else if self.quantidade(ustr)>=USTR_MAX_UINTS as usize{PropostaOwnership::Recusada(CapacidadeEsgotada{ustr})}
                else{PropostaOwnership::Nova(Ownership{uint,centro,ustr,desde:agora})}
            },
        };
        Ok(p)
    }
    pub fn atribuir(&mut self,uint:u64,centro:Voxel,agora:Instante)->Result<AtribuicaoOwnership,ErroOwnership>{
        use AtribuicaoOwnership::*;
        let r=match self.preparar(uint,centro,agora)?{
            PropostaOwnership::Nova(w)=>{
                self.owners.insert(uint,w);self.uints.entry(w.ustr).or_default().insert(uint);Atribuido(w)
            },
            PropostaOwnership::Existente(w)=>JaAtribuido(w),
            PropostaOwnership::Recusada(r)=>r,
        };
        self.ultimo=Some(agora);Ok(r)
    }
    /// Só chamada explícita por um evento externo de remoção da Uint.
    /// Não calcula punição, poda ou transfere para outra Ustr.
    pub fn liberar(&mut self,uint:u64,agora:Instante)->Result<Ownership,ErroOwnership>{
        if self.ultimo.is_some_and(|x|agora<x){return Err(ErroOwnership::ForaDeOrdem);}
        let w=self.owners.remove(&uint).ok_or(ErroOwnership::UintAusente)?;
        let ids=self.uints.get_mut(&w.ustr).expect("invariante do registro");
        ids.remove(&uint);
        if ids.is_empty(){self.uints.remove(&w.ustr);}
        self.ultimo=Some(agora);Ok(w)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_lacuna::UstrPresente;
    fn t()->TerritorioInicialCandidato{
        TerritorioInicialCandidato::novo(vec![UstrPresente{id:1,centro:Voxel::novo(0,0,0)},UstrPresente{id:2,centro:Voxel::novo(42_000_000,0,0)}]).unwrap()
    }
    #[test]
    fn criterio_influencia_e_espaco_sao_independentes(){
        let t=t();let p=Voxel::novo(15_000_000,0,0);
        let mut a=RegistroOwnershipCandidato::novo(&t,RegraOwnership::Centro);
        let mut b=RegistroOwnershipCandidato::novo(&t,RegraOwnership::SomaIntegral);
        assert!(matches!(a.atribuir(10,p,Instante::ZERO),Ok(AtribuicaoOwnership::Atribuido(_))));
        assert_eq!(b.atribuir(10,p,Instante::ZERO),Ok(AtribuicaoOwnership::SomaCruzaFronteira));
        assert_eq!(b.atribuir(11,Voxel::novo(21_000_000,0,0),Instante::ZERO),Ok(AtribuicaoOwnership::Fronteira(vec![1,2])));
        assert_eq!(b.atribuir(12,Voxel::novo(100_000_000,0,0),Instante::ZERO),Ok(AtribuicaoOwnership::SemTerritorio));
        assert_eq!(b.quantidade(1),0);assert_eq!(b.quantidade(2),0);
    }
    #[test]
    fn limite_de_capacidade_nao_constitui_materia_nem_ustr(){
        let t=t();let mut a=RegistroOwnershipCandidato::novo(&t,RegraOwnership::Centro);
        // Fixtures de contabilidade, não somas Uint ocupando estes pontos.
        for id in 0..8{
            let p=Voxel::novo(10_000_000,id as i64,0);
            let AtribuicaoOwnership::Atribuido(w)=a.atribuir(id,p,Instante::ZERO).unwrap()else{panic!("não atribuído");};
            assert_eq!(a.atribuir(id,p,Instante::ZERO),Ok(AtribuicaoOwnership::JaAtribuido(w)));
        }
        assert_eq!(a.quantidade(1),8);
        assert_eq!(a.atribuir(8,Voxel::novo(10_000_000,8,0),Instante::ZERO),Ok(AtribuicaoOwnership::CapacidadeEsgotada{ustr:1}));
        assert_eq!(a.owner(8),None);
        let later=Instante::de_femtossegundos(1);
        assert_eq!(a.liberar(3,later).unwrap().ustr,1);
        assert_eq!(a.quantidade(1),7);
        assert_eq!(a.atribuir(8,Voxel::novo(10_000_000,8,0),Instante::ZERO),Err(ErroOwnership::ForaDeOrdem));
        assert!(matches!(a.atribuir(8,Voxel::novo(10_000_000,8,0),later),Ok(AtribuicaoOwnership::Atribuido(_))));
        assert_eq!(a.quantidade(1),8);
        assert_eq!(a.atribuir(8,Voxel::novo(10_000_001,8,0),later),Err(ErroOwnership::IdentidadeOuPosicaoIncompativel));
        println!("S118 capacidade=8 sem_nascimento_automatico");
    }
}
