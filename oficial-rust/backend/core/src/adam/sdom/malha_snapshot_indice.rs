//! S196: índice somente do snapshot material persistido. Nenhuma
//! semeadura ou proxy de região é consultado para ocupação. Os dois
//! hemisférios auditivos constam do mesmo índice físico; a região
//! limita revezamento, não colisão.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva};
use super::malha_inicial_ril::{MalhaInicialCandidata,ErroMalha};
use super::{malha_snapshot_ril::{SnapshotMalhaCandidata,ErroSnapshot},ustr_material_rede::{Atribuicao,ConsultaMaterial,USTR_FRONTEIRA_INICIAL},
    ustr_morfologia::{FormaUstr,ErroForma},ustr_ocupacao::OcupacaoCandidata,
    parametros::{USTR_CREATION_RADIUS_PM,USTR_INITIAL_BCC_STEP_PM}};
const LADO:i64=USTR_CREATION_RADIUS_PM;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroIndiceMaterial{Capacidade,Snapshot(ErroSnapshot),Forma(ErroForma)}
fn chave(p:Voxel)->[i64;3]{[p.x.div_euclid(LADO),p.y.div_euclid(LADO),p.z.div_euclid(LADO)]}
fn dentro(p:Voxel,c:Voxel,r:i64)->bool{
    let d=[p.x.abs_diff(c.x),p.y.abs_diff(c.y),p.z.abs_diff(c.z)];
    d.iter().all(|&v|v<=r as u64)&&d.iter().map(|&v|u128::from(v).pow(2)).sum::<u128>()<=u128::from(r as u64).pow(2)
}
pub struct MalhaRegionalIndexada{snapshot:SnapshotMalhaCandidata,celulas:Vec<([i64;3],u64)>}
impl MalhaRegionalIndexada{
    pub fn nova(snapshot:SnapshotMalhaCandidata)->Self{
        let mut celulas=snapshot.centros().map(|(id,p)|(chave(p),id)).collect::<Vec<_>>();
        celulas.sort_unstable();Self{snapshot,celulas}
    }
    pub fn snapshot(&self)->&SnapshotMalhaCandidata{&self.snapshot}
    /// A esfera de consulta tem raio material R = Rmax Ustr + raio
    /// físico da consulta. Não há regra territorial ou seleção por lado.
    pub fn centros_para_esfera(&self,p:Voxel,raio:i64)->Result<Vec<(u64,Voxel)>,ErroIndiceMaterial>{
        let r=USTR_CREATION_RADIUS_PM.checked_add(raio).ok_or(ErroIndiceMaterial::Capacidade)?;
        if raio<0||r>USTR_INITIAL_BCC_STEP_PM{return Err(ErroIndiceMaterial::Capacidade);}
        let li=|x:i64,s:i64|i64::try_from((i128::from(x)+i128::from(s)*i128::from(r)).div_euclid(i128::from(LADO))).map_err(|_|ErroIndiceMaterial::Capacidade);
        let (a,b)=([li(p.x,-1)?,li(p.y,-1)?,li(p.z,-1)?],[li(p.x,1)?,li(p.y,1)?,li(p.z,1)?]);
        let mut ret=vec![];
        for x in a[0]..=b[0]{for y in a[1]..=b[1]{for z in a[2]..=b[2]{
            let k=[x,y,z];let i=self.celulas.partition_point(|v|v.0<k);
            for &(l,id) in &self.celulas[i..]{
                if l!=k{break;}
                let c=self.snapshot.centro(id).ok_or(ErroIndiceMaterial::Capacidade)?;
                if dentro(p,c,r){ret.push((id,c));}
            }
        }}}
        ret.sort_unstable_by_key(|v|v.0);Ok(ret)
    }
    /// Busca conservadora de centros cujas formas podem ocupar uma
    /// caixa física fornecida. Intervalos longos são para observar
    /// aproximação axial, não o tamanho de um voxel/território.
    pub fn formas_para_caixa(&self,l:Voxel,h:Voxel,max_celulas:u64)->Result<Vec<(u64,FormaUstr)>,ErroIndiceMaterial>{
        if l.x>h.x||l.y>h.y||l.z>h.z{return Err(ErroIndiceMaterial::Capacidade);}
        let r=USTR_CREATION_RADIUS_PM;
        let a=l.deslocar(-r,-r,-r).ok_or(ErroIndiceMaterial::Capacidade)?;
        let b=h.deslocar(r,r,r).ok_or(ErroIndiceMaterial::Capacidade)?;
        let (a0,b0)=(chave(a),chave(b));
        let mut total=1u128;for k in 0..3{total=total.checked_mul(u128::from(a0[k].abs_diff(b0[k]))+1).ok_or(ErroIndiceMaterial::Capacidade)?;}
        if total>u128::from(max_celulas){return Err(ErroIndiceMaterial::Capacidade);}
        let mut ret=vec![];
        for x in a0[0]..=b0[0]{for y in a0[1]..=b0[1]{for z in a0[2]..=b0[2]{
            let k=[x,y,z];let i=self.celulas.partition_point(|v|v.0<k);
            for &(l,id) in &self.celulas[i..]{
                if l!=k{break;}
                let c=self.snapshot.centro(id).ok_or(ErroIndiceMaterial::Capacidade)?;
                if (a.x..=b.x).contains(&c.x)&&(a.y..=b.y).contains(&c.y)&&(a.z..=b.z).contains(&c.z){
                    ret.push((id,self.snapshot.forma(id).map_err(ErroIndiceMaterial::Snapshot)?));
                }
            }
        }}}
        ret.sort_unstable_by_key(|v|v.0);Ok(ret)
    }
    pub fn formas_para_esfera(&self,p:Voxel,r:i64)->Result<Vec<(u64,FormaUstr)>,ErroIndiceMaterial>{
        self.centros_para_esfera(p,r)?.into_iter().map(|(id,_)|Ok((id,self.snapshot.forma(id).map_err(ErroIndiceMaterial::Snapshot)?))).collect()
    }
    pub fn material_local(&self,p:Voxel)->Result<ConsultaMaterial,ErroIndiceMaterial>{
        use OcupacaoCandidata::*;
        let mut ret=ConsultaMaterial{certos:vec![],indeterminados:vec![]};
        for (id,f) in self.formas_para_esfera(p,0)?{
            let(soma,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroIndiceMaterial::Forma)?;
            let mut a=Atribuicao{unidade:id,soma:soma==Dentro,prolongamentos:vec![]};
            let mut b=Atribuicao{unidade:id,soma:soma==Indeterminado,prolongamentos:vec![]};
            for (id,r) in ps{match r{Dentro=>a.prolongamentos.push(id),Indeterminado=>b.prolongamentos.push(id),Fora=>{}}}
            if a.soma||!a.prolongamentos.is_empty(){ret.certos.push(a);}
            if b.soma||!b.prolongamentos.is_empty(){ret.indeterminados.push(b);}
        }Ok(ret)
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroFonteMaterial{Referencia(ErroMalha),Persistida(ErroIndiceMaterial),Forma(ErroForma)}
/// O lado é dado de origem usado pela antiga referência de semeadura.
/// A malha persistida consulta todo o espaço material, sem muro regional.
pub trait FonteMaterialUstr{
    fn formas_relevantes(&self,lado:UtrdAuditiva,p:Voxel,r:i64)->Result<Vec<(u64,FormaUstr)>,ErroFonteMaterial>;
    fn material_em(&self,lado:UtrdAuditiva,p:Voxel)->Result<ConsultaMaterial,ErroFonteMaterial>{
        use OcupacaoCandidata::*;
        let mut ret=ConsultaMaterial{certos:vec![],indeterminados:vec![]};
        for (id,f) in self.formas_relevantes(lado,p,0)?{
            let(soma,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroFonteMaterial::Forma)?;
            let mut a=Atribuicao{unidade:id,soma:soma==Dentro,prolongamentos:vec![]};
            let mut b=Atribuicao{unidade:id,soma:soma==Indeterminado,prolongamentos:vec![]};
            for (id,r) in ps{match r{Dentro=>a.prolongamentos.push(id),Indeterminado=>b.prolongamentos.push(id),Fora=>{}}}
            if a.soma||!a.prolongamentos.is_empty(){ret.certos.push(a);}
            if b.soma||!b.prolongamentos.is_empty(){ret.indeterminados.push(b);}
        }
        ret.certos.sort_by_key(|a|a.unidade);ret.indeterminados.sort_by_key(|a|a.unidade);Ok(ret)
    }
}
impl FonteMaterialUstr for MalhaInicialCandidata{
    fn formas_relevantes(&self,lado:UtrdAuditiva,p:Voxel,r:i64)->Result<Vec<(u64,FormaUstr)>,ErroFonteMaterial>{
        self.centros_locais_para_esfera(lado,p,r).map_err(ErroFonteMaterial::Referencia)?.into_iter()
            .map(|c|Ok((c.id,self.forma(c.id).map_err(ErroFonteMaterial::Referencia)?))).collect()
    }
}
impl FonteMaterialUstr for MalhaRegionalIndexada{
    fn formas_relevantes(&self,_lado:UtrdAuditiva,p:Voxel,r:i64)->Result<Vec<(u64,FormaUstr)>,ErroFonteMaterial>{
        self.formas_para_esfera(p,r).map_err(ErroFonteMaterial::Persistida)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s196_consulta_material_snapshot_contra_varredura(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let mut consultas=0;let mut contatos=0;
        for (id,c) in ix.snapshot.centros().step_by(4096){
            for (p,r) in [(c,0),(c.deslocar(4_000_000,1,0).unwrap(),2_000_000),(c.deslocar(-17_000_000,7_000_000,19_000_000).unwrap(),1_400_002)]{
                let esperado=ix.snapshot.centros().filter(|&(_,v)|dentro(p,v,USTR_CREATION_RADIUS_PM+r)).collect::<Vec<_>>();
                assert_eq!(ix.centros_para_esfera(p,r).unwrap(),esperado);consultas+=1;
            }
            assert_eq!(ix.material_local(c).unwrap().unico().unwrap().unidade,id);
            for p in 0..14{if let Some(t)=ix.snapshot.ligacao(id,p).unwrap(){
                let(a,b)=(ix.material_local(t.va).unwrap(),ix.material_local(t.vb).unwrap());
                let(a,b)=(a.unico().unwrap(),b.unico().unwrap());
                assert_eq!((a.unidade,b.unidade),(id,t.b));assert!(a.prolongamentos.contains(&p)&&b.prolongamentos.contains(&t.pb));
                contatos+=1;
            }}
        }
        println!("S196 centros={} consultas_exaustivas={} pares_de_contato_consultados={} sem rerrolagem",ix.snapshot.quantidade(),consultas,contatos);
    }
}
