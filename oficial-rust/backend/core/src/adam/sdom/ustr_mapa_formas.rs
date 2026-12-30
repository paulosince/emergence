//! S113: consulta de formas candidatas com prolongamentos livres.
//! A presença de dois ocupantes é CONFLITO, nunca autorização de matéria
//! sobreposta. Um contato candidato exige dois prolongamentos orientados,
//! recíprocos e dois voxels de ocupação exclusiva. Não implanta formas
//! candidatas no universo; não transforma conflito em contato automaticamente.
use crate::{Voxel,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use std::collections::{BTreeMap,BTreeSet};
use super::{parametros::USTR_CREATION_RADIUS_PM,
    ustr_morfologia::{FormaUstr,Extremidade,ErroForma},
    ustr_material_rede::{ConsultaMaterial,Atribuicao,ContatoCandidato,ResultadoContato,USTR_FRONTEIRA_INICIAL},
    ustr_ocupacao::OcupacaoCandidata,ustr_contato_voxel::{testemunhar,ErroContato,Testemunho}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMapaFormas{Identidade,Centro,Espaco,Indice(ErroIndice),Forma(ErroForma),Contato(ErroContato)}
pub struct MapaFormasCandidato{
    formas:BTreeMap<u64,FormaUstr>,indice:IndiceEspacial,
}
impl MapaFormasCandidato{
    /// Recebe formas explicitamente propostas pelo backend. Não autoriza
    /// colocação material: a consulta pode revelar conflitos.
    pub fn novo(us:Vec<(u64,FormaUstr)>,lado:i64,limite:u64)->Result<Self,ErroMapaFormas>{
        let mut indice=IndiceEspacial::novo(lado,limite).map_err(ErroMapaFormas::Indice)?;
        let mut formas=BTreeMap::new();let mut centros=BTreeSet::new();
        for (id,f) in us{
            if formas.contains_key(&id){return Err(ErroMapaFormas::Identidade);}
            let c=f.centro();if !centros.insert((c.x,c.y,c.z)){return Err(ErroMapaFormas::Centro);}
            indice.inserir_ou_atualizar(id,Caixa::ponto(c).expandir(USTR_CREATION_RADIUS_PM as u128).map_err(|_|ErroMapaFormas::Espaco)?).map_err(ErroMapaFormas::Indice)?;
            formas.insert(id,f);
        }
        Ok(Self{formas,indice})
    }
    /// Observação da forma efetivamente incluída no mapa candidato.
    pub fn forma(&self,id:u64)->Option<&FormaUstr>{self.formas.get(&id)}
    pub fn ids(&self)->impl Iterator<Item=u64>+'_ { self.formas.keys().copied() }
    fn avaliar(&self,p:Voxel,ids:impl IntoIterator<Item=u64>)->Result<ConsultaMaterial,ErroMapaFormas>{
        use OcupacaoCandidata::*;
        let mut out=ConsultaMaterial{certos:vec![],indeterminados:vec![]};
        for id in ids{
            let (soma,ps)=self.formas[&id].material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroMapaFormas::Forma)?;
            let mut c=Atribuicao{unidade:id,soma:soma==Dentro,prolongamentos:vec![]};
            let mut i=Atribuicao{unidade:id,soma:soma==Indeterminado,prolongamentos:vec![]};
            for (id,r) in ps{
                match r{Dentro=>c.prolongamentos.push(id),Indeterminado=>i.prolongamentos.push(id),Fora=>{}}
            }
            if c.soma||!c.prolongamentos.is_empty(){out.certos.push(c);}
            if i.soma||!i.prolongamentos.is_empty(){out.indeterminados.push(i);}
        }
        Ok(out)
    }
    pub fn consultar(&self,p:Voxel)->Result<ConsultaMaterial,ErroMapaFormas>{
        self.avaliar(p,self.indice.consultar(Caixa::ponto(p)).map_err(ErroMapaFormas::Indice)?)
    }
    pub fn consultar_exaustivo(&self,p:Voxel)->Result<ConsultaMaterial,ErroMapaFormas>{
        self.avaliar(p,self.formas.keys().copied())
    }
    pub fn contato_candidato(&self,a:u64,b:u64)->Result<ResultadoContato,ErroMapaFormas>{
        use ResultadoContato::*;
        let (Some(fa),Some(fb))=(self.formas.get(&a),self.formas.get(&b))else{return Ok(AusenciaDeUnidade);};
        let (ca,cb)=(fa.centro(),fb.centro());
        let Some(pa)=fa.prolongamentos().iter().find(|p|p.extremidade==Extremidade::ContatoCandidato{vizinho:cb})else{return Ok(SemParGeometrico);};
        let Some(pb)=fb.prolongamentos().iter().find(|p|p.extremidade==Extremidade::ContatoCandidato{vizinho:ca})else{return Ok(SemParGeometrico);};
        let Some(Testemunho{menor,maior})=testemunhar(ca,cb,USTR_FRONTEIRA_INICIAL).map_err(ErroMapaFormas::Contato)?.primeiro else{return Ok(SemTestemunhoLocal);};
        let (m,n,im,inn)=if (ca.x,ca.y,ca.z)<(cb.x,cb.y,cb.z){(a,b,pa.id,pb.id)}else{(b,a,pb.id,pa.id)};
        let (x,y)=(self.consultar(menor)?,self.consultar(maior)?);
        let (Some(x),Some(y))=(x.unico(),y.unico())else{return Ok(Inconclusivo);};
        if x.unidade!=m||y.unidade!=n||!x.prolongamentos.contains(&im)||!y.prolongamentos.contains(&inn){return Ok(Inconclusivo);}
        Ok(Candidato(ContatoCandidato{menor:m,maior:n,prolong_menor:im,prolong_maior:inn,voxel_menor:menor,voxel_maior:maior}))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_semeadura::semear,ustr_prolongamentos::certificar_interior,ustr_morfologia::Prolongamento,ustr_material_rede::RedeMaterialCandidata};
    #[test]
    fn mapa_geral_preserva_resultados_da_referencia_inicial(){
        let mut total=0;
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
            let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
            let antiga=RedeMaterialCandidata::nova_inicial(&refs,&us,25_000_000,1000).unwrap();
            let formas=us.iter().map(|&(id,c)|{
                let ps=certificar_interior(c,&refs).unwrap().into_iter().enumerate().map(|(i,p)|Prolongamento{id:i as u8,extremidade:Extremidade::ContatoCandidato{vizinho:p.vizinho}}).collect();
                (id,FormaUstr::nova(c,ps).unwrap())
            }).collect();
            let nova=MapaFormasCandidato::novo(formas,10_000_000,1000).unwrap();
            for (i,&(a,c)) in us.iter().enumerate() {
                assert_eq!(nova.consultar(c).unwrap(),antiga.consultar(c).unwrap());
                for &(b,_) in &us[i+1..]{
                    let r=nova.contato_candidato(a,b).unwrap();assert_eq!(r,antiga.contato_candidato(a,b).unwrap());
                    if let ResultadoContato::Candidato(w)=r{
                        total+=1;
                        for v in [w.voxel_menor,w.voxel_maior]{assert_eq!(nova.consultar(v).unwrap(),antiga.consultar(v).unwrap());assert_eq!(nova.consultar(v).unwrap(),nova.consultar_exaustivo(v).unwrap());}
                    }
                }
            }
        }
        assert_eq!(total,1165);
        println!("S113 contatos_comparados={}",total);
    }
    fn todas_livres(c:Voxel)->FormaUstr{
        let mut d=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{d.push([x,y,z]);}}}
        FormaUstr::nova(c,d.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:c.deslocar(v[0],v[1],v[2]).unwrap()}}).collect()).unwrap()
    }
    #[test]
    fn conflito_livre_nao_vira_ligacao_nem_voxel_dividido(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(42_000_000,0,0);let q=Voxel::novo(21_000_000,0,0);
        let fa=todas_livres(a);let fb=todas_livres(b);
        let livre=MapaFormasCandidato::novo(vec![(7,fa.clone()),(9,fb.clone())],25_000_000,1000).unwrap();
        let over=livre.consultar(q).unwrap();assert_eq!(over.certos.len(),2);assert!(over.unico().is_none());
        assert_eq!(livre.contato_candidato(7,9).unwrap(),ResultadoContato::SemParGeometrico);
        let fa2=fa.rearranjar_candidato(0,Extremidade::ContatoCandidato{vizinho:b}).unwrap();
        let fb2=fb.rearranjar_candidato(1,Extremidade::ContatoCandidato{vizinho:a}).unwrap();
        let candidato=MapaFormasCandidato::novo(vec![(7,fa2),(9,fb2)],25_000_000,1000).unwrap();
        assert_eq!(candidato.consultar(q).unwrap().unico().unwrap().unidade,7);
        assert_eq!(candidato.consultar(q.deslocar(1,0,0).unwrap()).unwrap().unico().unwrap().unidade,9);
        let ResultadoContato::Candidato(w)=candidato.contato_candidato(7,9).unwrap()else{panic!("faltou testemunho");};
        assert_eq!((w.prolong_menor,w.prolong_maior),(0,1));
        // O mapa candidato anterior continua íntegro: nenhuma transformação
        // em contato autoritativo foi causada pela consulta.
        assert_eq!(livre.consultar(q).unwrap().certos.len(),2);
        println!("S113 conflito de ponta livre identificado; candidato rearranjado exclusivo");
    }
}
