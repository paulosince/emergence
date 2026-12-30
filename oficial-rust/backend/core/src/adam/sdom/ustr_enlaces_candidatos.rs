//! S106: registro explícito de enlaces no modelo estático candidato.
//! A consulta de geometria/material não cria enlace. Uma operação distinta
//! deve verificar as duas unidades e um testemunho material exclusivo.
//! Sem transporte, plasticidade, alteração geométrica ou efeito no motor.
use std::collections::{BTreeMap,BTreeSet};
use crate::Instante;
use super::ustr_material_rede::{RedeMaterialCandidata,ResultadoContato,ContatoCandidato,ErroMaterial};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EnlaceCandidato{
    pub contato:ContatoCandidato,
    pub constituido:Instante,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Constituicao{
    Criado(EnlaceCandidato),JaExistia(EnlaceCandidato),Recusado(ResultadoContato),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroEnlace{ForaDeOrdem,Material(ErroMaterial)}
/// Empresta imutavelmente o modelo candidato: um registro não pode
/// sobreviver silenciosamente à mudança de geometria de origem. O futuro
/// motor dinâmico deve constituir/desconstituir em eventos causais próprios.
pub struct EnlacesCandidatos<'a>{
    modelo:&'a RedeMaterialCandidata,
    enlaces:BTreeMap<(u64,u64),EnlaceCandidato>,
    adj:BTreeMap<u64,BTreeSet<u64>>,
    ultimo:Option<Instante>,
}
impl<'a> EnlacesCandidatos<'a>{
    pub fn novo(modelo:&'a RedeMaterialCandidata)->Self{
        Self{modelo,enlaces:BTreeMap::new(),adj:BTreeMap::new(),ultimo:None}
    }
    pub fn constituir(&mut self,a:u64,b:u64,agora:Instante)->Result<Constituicao,ErroEnlace>{
        if self.ultimo.is_some_and(|t|agora<t){return Err(ErroEnlace::ForaDeOrdem);}
        // A ordem espacial do testemunho não se confunde com a chave do par.
        let chave=(a.min(b),a.max(b));
        if let Some(e)=self.enlaces.get(&chave).copied(){
            self.ultimo=Some(agora);
            return Ok(Constituicao::JaExistia(e));
        }
        match self.modelo.contato_candidato(a,b).map_err(ErroEnlace::Material)?{
            ResultadoContato::Candidato(w)=>{
                let e=EnlaceCandidato{contato:w,constituido:agora};
                self.enlaces.insert(chave,e);
                self.adj.entry(a).or_default().insert(b);
                self.adj.entry(b).or_default().insert(a);
                self.ultimo=Some(agora);
                Ok(Constituicao::Criado(e))
            },
            r=>{
                self.ultimo=Some(agora);
                Ok(Constituicao::Recusado(r))
            }
        }
    }
    pub fn vizinhos(&self,id:u64)->impl Iterator<Item=u64>+'_{
        self.adj.get(&id).into_iter().flat_map(|x|x.iter().copied())
    }
    pub fn quantidade(&self)->usize{self.enlaces.len()}
    pub fn enlace(&self,a:u64,b:u64)->Option<&EnlaceCandidato>{self.enlaces.get(&(a.min(b),a.max(b)))}
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_semeadura::semear,ustr_contato_voxel::Fronteira};
    use crate::Voxel;
    #[test]
    fn registro_explicitamente_constituido_e_sem_vizinho_inventado(){
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1701,250).unwrap();
        let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
        for f in [Fronteira::Vazia,Fronteira::Menor,Fronteira::Maior]{
            let m=RedeMaterialCandidata::nova(&refs,&us,25_000_000,1000,f).unwrap();
            let mut e=EnlacesCandidatos::novo(&m);
            let t=Instante::de_femtossegundos(0);
            let later=Instante::de_femtossegundos(1);
            assert_eq!(e.quantidade(),0);
            let mut esperado=BTreeMap::<u64,BTreeSet<u64>>::new();let(mut feitos,mut recusados)=(0,0);
            for(i,&(a,_))in us.iter().enumerate(){for &(b,_)in &us[i+1..]{
                let w=m.contato_candidato(a,b).unwrap();
                assert!(e.enlace(a,b).is_none()); // consulta nunca registra.
                match e.constituir(a,b,t).unwrap(){
                    Constituicao::Criado(x)=>{
                        assert_eq!(w,ResultadoContato::Candidato(x.contato));assert_eq!(x.constituido,t);
                        esperado.entry(a).or_default().insert(b);esperado.entry(b).or_default().insert(a);feitos+=1;
                        assert_eq!(e.constituir(b,a,t),Ok(Constituicao::JaExistia(x)));
                    },
                    Constituicao::Recusado(x)=>{assert_eq!(w,x);recusados+=1;assert!(e.enlace(a,b).is_none());},
                    Constituicao::JaExistia(_)=>panic!("par duplicado"),
                }
            }}
            assert_eq!(e.quantidade(),feitos);assert_eq!(feitos+recusados,54*53/2);
            for (a,_) in &us{
                assert_eq!(e.vizinhos(*a).collect::<BTreeSet<_>>(),esperado.remove(a).unwrap_or_default());
            }
            assert_eq!(e.constituir(us[0].0,999999,later),Ok(Constituicao::Recusado(ResultadoContato::AusenciaDeUnidade)));
            assert_eq!(e.constituir(us[0].0,us[1].0,t),Err(ErroEnlace::ForaDeOrdem));
            assert_eq!(e.quantidade(),feitos);
            println!("S106 politica={:?} enlaces={} recusados={}",f,feitos,recusados);
        }
    }
}
