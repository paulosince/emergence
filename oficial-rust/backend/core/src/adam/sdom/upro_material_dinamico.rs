//! S200: consulta de matéria Upro efetivamente apresentada ao
//! instante de crescimento. Não indexar trajetos potenciais como
//! ocupados. A caixa do índice NÃO constitui matéria/colisão.
//! Propostas simultâneas conflitantes não ganham por ordem do ID.
use std::collections::BTreeMap;
use crate::{Voxel,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use super::upro_geometria::{TrechoUpro,ErroUproGeom};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMapaUpro{Indice(ErroIndice),Geometria(ErroUproGeom),Capacidade,Identidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SegmentoMaterial{pub id:u64,pub upro:u64,pub ramo:u64,pub trecho:TrechoUpro}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Intersecao{Separados,Colisao(Voxel),Indeterminada}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuardaUpro{LivreQuantoUpros,Colisao{segmento:u64,voxel:Voxel},Indeterminada{segmento:u64}}
fn caixa(t:TrechoUpro)->Result<Caixa,ErroMapaUpro>{
    t.caixa_material().map_err(ErroMapaUpro::Geometria)
}
/// Interseção dos cilindros em centros de voxel inteiro. Prova
/// negativa só por separação de caixas de todos os centros. A
/// seleção de caixas não altera o formato de nenhum ramo.
pub fn intersecao(a:TrechoUpro,b:TrechoUpro,max_caixas:u64)->Result<(Intersecao,u64),ErroMapaUpro>{
    let (a0,b0)=(caixa(a)?,caixa(b)?);
    let min=|p:Voxel|[p.x,p.y,p.z];let al=min(a0.min());let ah=min(a0.max());let bl=min(b0.min());let bh=min(b0.max());
    let l=std::array::from_fn::<_,3,_>(|i|al[i].max(bl[i]));let h=std::array::from_fn::<_,3,_>(|i|ah[i].min(bh[i]));
    if (0..3).any(|i|l[i]>h[i]){return Ok((Intersecao::Separados,0));}
    let v=|a:[i64;3]|Voxel::novo(a[0],a[1],a[2]);let mut pilha=vec![(l,h)];let mut n=0;
    while let Some((l,h))=pilha.pop(){
        if n>=max_caixas{return Ok((Intersecao::Indeterminada,n));}n+=1;
        if a.caixa_fora(v(l),v(h))||b.caixa_fora(v(l),v(h)){continue;}
        let d=std::array::from_fn::<_,3,_>(|i|h[i].abs_diff(l[i]));
        let m=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(l[i])+i128::from(d[i]/2)).unwrap());
        let p=v(m);if a.contem(p).map_err(ErroMapaUpro::Geometria)?&&b.contem(p).map_err(ErroMapaUpro::Geometria)?{return Ok((Intersecao::Colisao(p),n));}
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|d[i]).unwrap();
        let mut he=h;he[k]=m[k];let mut ld=l;ld[k]=m[k]+1;pilha.push((ld,h));pilha.push((l,he));
    }Ok((Intersecao::Separados,n))
}
pub struct MaterialUprosCandidato{indice:IndiceEspacial,segmentos:BTreeMap<u64,SegmentoMaterial>}
impl MaterialUprosCandidato{
    pub fn novo(lado:i64,limite:u64)->Result<Self,ErroMapaUpro>{Ok(Self{indice:IndiceEspacial::novo(lado,limite).map_err(ErroMapaUpro::Indice)?,segmentos:BTreeMap::new()})}
    /// Apenas uma consulta de materiais efetivos. Os segmentos do
    /// mesmo proprietário Upro são união, nunca dois donos do voxel.
    pub fn candidatos(&self,caixa:Caixa)->Result<Vec<SegmentoMaterial>,ErroMapaUpro>{
        self.indice.consultar(caixa).map_err(ErroMapaUpro::Indice)?.into_iter().map(|id|self.segmentos.get(&id).copied().ok_or(ErroMapaUpro::Identidade)).collect()
    }
    pub fn guardar(&self,p:SegmentoMaterial,max_caixas:u64)->Result<GuardaUpro,ErroMapaUpro>{
        let mut pendente=None;
        for q in self.candidatos(caixa(p.trecho)?)?{
            if p.upro==q.upro{continue;}
            match intersecao(p.trecho,q.trecho,max_caixas)?.0{
                Intersecao::Separados=>{},
                Intersecao::Colisao(voxel)=>return Ok(GuardaUpro::Colisao{segmento:q.id,voxel}),
                Intersecao::Indeterminada=>{if pendente.is_none(){pendente=Some(q.id);}},
            }
        }
        Ok(match pendente{Some(segmento)=>GuardaUpro::Indeterminada{segmento},None=>GuardaUpro::LivreQuantoUpros})
    }
    /// Inserção só após guarda e confirmação da física externa
    /// (Ustr/Uint/Cpro e relógio de crescimento). Sem automatizar
    /// ordem causal de propostas simultâneas.
    pub fn inserir_confirmado(&mut self,p:SegmentoMaterial,max_caixas:u64)->Result<GuardaUpro,ErroMapaUpro>{
        if self.segmentos.contains_key(&p.id){return Err(ErroMapaUpro::Identidade);}
        let g=self.guardar(p,max_caixas)?;
        if g!=GuardaUpro::LivreQuantoUpros{return Ok(g);}
        self.indice.inserir_ou_atualizar(p.id,caixa(p.trecho)?).map_err(ErroMapaUpro::Indice)?;
        self.segmentos.insert(p.id,p);Ok(g)
    }
    /// Não resolve disputa. Devolve todos os pares com testemunho
    /// ou indecidíveis; o motor deve preparar um lote conjuntamente.
    pub fn conflitos_lote(ps:&[SegmentoMaterial],max_caixas:u64)->Result<Vec<(u64,u64,Intersecao)>,ErroMapaUpro>{
        let mut ret=vec![];
        for i in 0..ps.len(){for j in i+1..ps.len(){
            if ps[i].id==ps[j].id{return Err(ErroMapaUpro::Identidade);}
            if ps[i].upro==ps[j].upro{continue;}
            let x=intersecao(ps[i].trecho,ps[j].trecho,max_caixas)?.0;
            if x!=Intersecao::Separados{let (a,b)=(ps[i].id.min(ps[j].id),ps[i].id.max(ps[j].id));ret.push((a,b,x));}
        }}
        ret.sort_unstable_by_key(|v|(v.0,v.1));Ok(ret)
    }
    /// Remoção explícita, inclusive rollback de lote; não é poda automática.
    pub fn retirar(&mut self,id:u64)->Result<SegmentoMaterial,ErroMapaUpro>{
        let p=*self.segmentos.get(&id).ok_or(ErroMapaUpro::Identidade)?;
        self.indice.remover(id).map_err(ErroMapaUpro::Indice)?;self.segmentos.remove(&id);Ok(p)
    }
    pub fn quantidade(&self)->usize{self.segmentos.len()}
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::upro_geometria::Espessura;
    fn s(id:u64,upro:u64,a:Voxel,b:Voxel)->SegmentoMaterial{SegmentoMaterial{id,upro,ramo:0,trecho:TrechoUpro::novo(a,b,Espessura::inicial()).unwrap()}}
    #[test]
    fn s200_materia_efetiva_sem_ordem_causal_por_id(){
        let p=Voxel::novo(0,0,0);let a=s(1,1,p,Voxel::novo(2_000_000,0,0));
        let b=s(2,2,Voxel::novo(1_000_000,-1_000_000,0),Voxel::novo(1_000_000,1_000_000,0));
        let c=s(3,3,Voxel::novo(0,800_001,0),Voxel::novo(2_000_000,800_001,0));
        let d=s(4,1,Voxel::novo(2_000_000,0,0),Voxel::novo(3_000_000,0,0));
        assert_eq!(intersecao(a.trecho,c.trecho,10000).unwrap().0,Intersecao::Separados);
        let x=intersecao(a.trecho,b.trecho,10000).unwrap().0;let Intersecao::Colisao(v)=x else{panic!()};
        assert!(a.trecho.contem(v).unwrap()&&b.trecho.contem(v).unwrap());
        assert_eq!(intersecao(a.trecho,b.trecho,0).unwrap().0,Intersecao::Indeterminada);
        let mut m=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        assert_eq!(m.inserir_confirmado(a,10000).unwrap(),GuardaUpro::LivreQuantoUpros);
        assert_eq!(m.inserir_confirmado(b,10000).unwrap(),GuardaUpro::Colisao{segmento:1,voxel:v});assert_eq!(m.quantidade(),1);
        assert_eq!(m.inserir_confirmado(c,10000).unwrap(),GuardaUpro::LivreQuantoUpros);
        // Mesmo próprio ramo: união na junção, não disputa entre donos.
        assert_eq!(m.guardar(d,10000).unwrap(),GuardaUpro::LivreQuantoUpros);
        let l=MaterialUprosCandidato::conflitos_lote(&[a,b,c],10000).unwrap();
        let mut rev=MaterialUprosCandidato::conflitos_lote(&[c,b,a],10000).unwrap();
        assert_eq!(l.iter().map(|x|(x.0,x.1)).collect::<Vec<_>>(),rev.iter().map(|x|(x.0,x.1)).collect::<Vec<_>>());
        for (i,j,inter) in rev.drain(..){if let Intersecao::Colisao(v)=inter{
            let ps=[a,b,c];assert!(ps.iter().find(|p|p.id==i).unwrap().trecho.contem(v).unwrap());assert!(ps.iter().find(|p|p.id==j).unwrap().trecho.contem(v).unwrap());
        }}
        println!("S200 colisão Upro/Upro física, estado publicado intacto em erro, disputa simultânea sem ganhador atribuído");
    }
}
