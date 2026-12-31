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
/// S295: consulta do primeiro CENTRO já percorrido no próprio
/// trajeto. Não altera a união material dos cilindros na junção.
/// Não habilitar como regra de crescimento sem aprovação explícita.
/// As duas linhas são trajetos de direções primitivas 26-vizinhas.
/// O centro inicial da proposta é a junção existente; excluir k=0.
pub fn primeiro_centro_comum(a:Voxel,b:Voxel,c:Voxel,d:Voxel)->Result<Option<u64>,ErroMapaUpro>{
    let delta=|a:Voxel,b:Voxel|[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)];
    let normal=|v:[i128;3]|->Result<([i128;3],i128),ErroMapaUpro>{
        let k=v.into_iter().map(i128::abs).max().unwrap();
        if k==0||v.iter().any(|x|*x!=0&&x.abs()!=k){return Err(ErroMapaUpro::Capacidade);}
        Ok((v.map(|x|x/k),k))
    };
    let (s,n)=normal(delta(a,b))?;let(t,m)=normal(delta(c,d))?;let off=delta(a,c);
    for i in 0..3{for j in i+1..3{
        let den=s[i]*t[j]-s[j]*t[i];if den==0{continue;}
        let x=off[i]*t[j]-off[j]*t[i];let y=s[j]*off[i]-s[i]*off[j];
        if x%den!=0||y%den!=0{return Ok(None);}
        let k=x/den;let l=y/den;
        if k<1||k>n||l<0||l>m||(0..3).any(|i|s[i]*k!=off[i]+t[i]*l){return Ok(None);}
        return Ok(Some(u64::try_from(k).map_err(|_|ErroMapaUpro::Capacidade)?));
    }}
    let i=(0..3).find(|&i|s[i]!=0).unwrap();
    let k=off[i]*s[i];
    if (0..3).any(|j|off[j]!=s[j]*k){return Ok(None);}
    let l=k+s[i]*t[i]*m;let lo=k.min(l).max(1);let hi=k.max(l).min(n);
    if lo<=hi{Ok(Some(u64::try_from(lo).map_err(|_|ErroMapaUpro::Capacidade)?))}else{Ok(None)}
}
/// S297: primeiro centro de uma proposta que penetra o VOLUME
/// do cilindro material anterior, e não só a linha do eixo.
/// A busca radial usa uma função quadrática convexa discreta, e
/// a faixa axial inteira é cortada antes. Sem discretizar a corda
/// em uma lista de pontos; overflow jamais significa livre.
pub fn primeiro_centro_no_corpo(a:Voxel,b:Voxel,t:TrechoUpro)->Result<Option<u64>,ErroMapaUpro>{
    let delta=|a:Voxel,b:Voxel|[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)];
    let normal=|v:[i128;3]|->Result<([i128;3],i128),ErroMapaUpro>{
        let k=v.into_iter().map(i128::abs).max().unwrap();
        if k==0||v.iter().any(|x|*x!=0&&x.abs()!=k){return Err(ErroMapaUpro::Capacidade);}
        Ok((v.map(|x|x/k),k))
    };
    let (s,n)=normal(delta(a,b))?;let (e,m)=normal(delta(t.inicio(),t.fim()))?;
    let w=delta(t.inicio(),a);let nn=e.into_iter().map(|x|x*x).sum::<i128>();
    let h=e.into_iter().zip(w).map(|(a,b)|a*b).sum::<i128>();
    let v=e.into_iter().zip(s).map(|(a,b)|a*b).sum::<i128>();
    let end=m*nn;let(mut l,mut r)=(1,n);
    let ceil=|a:i128,b:i128|-(-a).div_euclid(b);
    if v==0{if h<0||h>end{return Ok(None);}}
    else if v>0{l=l.max(ceil(-h,v));r=r.min((end-h).div_euclid(v));}
    else{l=l.max(ceil(h-end,-v));r=r.min(h.div_euclid(-v));}
    if l>r{return Ok(None);}
    let norm2=|k:i128|->Result<u128,ErroMapaUpro>{
        let p=std::array::from_fn::<_,3,_>(|i|w[i]+s[i]*k);
        let mut out=0u128;
        for(i,j)in [(1,2),(2,0),(0,1)]{
            let z=(e[i]*p[j]-e[j]*p[i]).unsigned_abs();
            out=out.checked_add(z.checked_mul(z).ok_or(ErroMapaUpro::Capacidade)?).ok_or(ErroMapaUpro::Capacidade)?;
        }Ok(out)
    };
    let limite=t.espessura().raio2_pm2().checked_mul(nn as u128).ok_or(ErroMapaUpro::Capacidade)?;
    let(mut lo,mut hi)=(l,r);
    while lo<hi{let k=lo+(hi-lo)/2;if norm2(k)?<=norm2(k+1)?{hi=k;}else{lo=k+1;}}
    if norm2(lo)?>limite{return Ok(None);}
    let mut hi=lo;let mut lo=l;
    while lo<hi{let k=lo+(hi-lo)/2;if norm2(k)?<=limite{hi=k;}else{lo=k+1;}}
    let k=u64::try_from(lo).map_err(|_|ErroMapaUpro::Capacidade)?;
    let p=a.deslocar(i64::try_from(s[0]*lo).map_err(|_|ErroMapaUpro::Capacidade)?,i64::try_from(s[1]*lo).map_err(|_|ErroMapaUpro::Capacidade)?,i64::try_from(s[2]*lo).map_err(|_|ErroMapaUpro::Capacidade)?).ok_or(ErroMapaUpro::Capacidade)?;
    if !t.contem(p).map_err(ErroMapaUpro::Geometria)?{return Err(ErroMapaUpro::Capacidade);}
    Ok(Some(k))
}
pub struct MaterialUprosCandidato{indice:IndiceEspacial,segmentos:BTreeMap<u64,SegmentoMaterial>}
impl MaterialUprosCandidato{
    pub fn novo(lado:i64,limite:u64)->Result<Self,ErroMapaUpro>{Ok(Self{indice:IndiceEspacial::novo(lado,limite).map_err(ErroMapaUpro::Indice)?,segmentos:BTreeMap::new()})}
    /// Apenas uma consulta de materiais efetivos. Os segmentos do
    /// mesmo proprietário Upro são união, nunca dois donos do voxel.
    pub fn candidatos(&self,caixa:Caixa)->Result<Vec<SegmentoMaterial>,ErroMapaUpro>{
        self.indice.consultar(caixa).map_err(ErroMapaUpro::Indice)?.into_iter().map(|id|self.segmentos.get(&id).copied().ok_or(ErroMapaUpro::Identidade)).collect()
    }
    /// Diagnóstico S296: consulta somente a trajetória efetivamente
    /// confirmada do proprietário. Não é guarda de colisão material,
    /// nem considera prefixo prospectivo como ocupado.
    pub fn primeiro_centro_proprio(&self,p:SegmentoMaterial)->Result<Option<(u64,u64)>,ErroMapaUpro>{
        let mut primeiro=None;
        for q in self.candidatos(caixa(p.trecho)?)?{
            if p.upro!=q.upro{continue;}
            if let Some(k)=primeiro_centro_comum(p.trecho.inicio(),p.trecho.fim(),q.trecho.inicio(),q.trecho.fim())?{
                let v=(k,q.id);if primeiro.is_none_or(|x|v<x){primeiro=Some(v);}
            }
        }
        Ok(primeiro)
    }
    /// Consulta diagnóstica contra volume próprio já confirmado.
    /// O centro inicial k=0 é a junção permitida; k>=1 é avanço.
    pub fn primeiro_centro_no_proprio_corpo(&self,p:SegmentoMaterial)->Result<Option<(u64,u64)>,ErroMapaUpro>{
        let mut primeiro=None;
        for q in self.candidatos(caixa(p.trecho)?)?{if p.upro!=q.upro{continue;}
            if let Some(k)=primeiro_centro_no_corpo(p.trecho.inicio(),p.trecho.fim(),q.trecho)?{
                let v=(k,q.id);if primeiro.is_none_or(|x|v<x){primeiro=Some(v);}
            }
        }Ok(primeiro)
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
    pub(crate) fn segmento_checkpoint(&self,id:u64)->Option<SegmentoMaterial>{self.segmentos.get(&id).copied()}
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::upro_geometria::Espessura;
    fn s(id:u64,upro:u64,a:Voxel,b:Voxel)->SegmentoMaterial{SegmentoMaterial{id,upro,ramo:0,trecho:TrechoUpro::novo(a,b,Espessura::inicial()).unwrap()}}
    #[test]
    fn s295_centros_proprios_sem_confundir_materia(){
        let mut ds=vec![];
        for x in -1..=1{for y in -1..=1{for z in -1..=1{if [x,y,z]!=[0;3]{ds.push([x,y,z]);}}}}
        let p=Voxel::novo(0,0,0);let mut n=0;
        let passo=|a:Voxel,v:[i64;3],k:i64|a.deslocar(v[0]*k,v[1]*k,v[2]*k).unwrap();
        for &s in &ds{for &t in &ds{for x in -2..=2{for y in -2..=2{for z in -2..=2{
            let c=Voxel::novo(x,y,z);let b=passo(p,s,3);let d=passo(c,t,3);
            let antes=(0..=3).map(|k|passo(c,t,k)).collect::<Vec<_>>();
            let ref1=(1..=3).find(|&k|antes.contains(&passo(p,s,k))).map(|k|k as u64);
            assert_eq!(primeiro_centro_comum(p,b,c,d).unwrap(),ref1);n+=1;
        }}}}}
        let a=Voxel::novo(-5576541872,6483309390,-68577565);let b=Voxel::novo(-5576541872,6483309391,-68577564);
        assert_eq!(primeiro_centro_comum(b,a,a,b).unwrap(),Some(1));
        assert_eq!(primeiro_centro_comum(a,b,b,a).unwrap(),Some(1));
        let aa=Voxel::novo(-6034761147,6479171294,25553485);let bb=Voxel::novo(-6034761146,6479171295,25553485);
        assert_eq!(primeiro_centro_comum(bb,aa,aa,bb).unwrap(),Some(1));
        assert_eq!(primeiro_centro_comum(aa,bb,bb,aa).unwrap(),Some(1));
        let novo=a.deslocar(1,0,0).unwrap();
        assert_eq!(primeiro_centro_comum(a,novo,b,a).unwrap(),None);
        println!("S295 {} cruzamentos de centros íntegros contra enumeração, ida/volta real detectada, junção nova não bloqueada",n);
    }
    #[test]
    fn s296_indice_centros_proprios_preserva_juncoes(){
        let v=Voxel::novo;let a=s(1,1,v(0,0,0),v(10,0,0));
        let b=s(2,1,v(10,0,0),v(10,10,0));
        let outro=s(3,2,v(0,2_000_000,0),v(10,2_000_000,0));
        let mut m=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        for x in [a,b,outro]{assert_eq!(m.inserir_confirmado(x,10000).unwrap(),GuardaUpro::LivreQuantoUpros);}
        let volta=s(4,1,v(10,10,0),v(10,0,0));
        assert_eq!(m.primeiro_centro_proprio(volta).unwrap(),Some((1,2)));
        assert_eq!(m.guardar(volta,10000).unwrap(),GuardaUpro::LivreQuantoUpros);
        let sai=s(5,1,v(10,10,0),v(10,11,0));
        assert_eq!(m.primeiro_centro_proprio(sai).unwrap(),None);
        let cruza=s(6,1,v(5,5,0),v(5,-5,0));
        assert_eq!(m.primeiro_centro_proprio(cruza).unwrap(),Some((5,1)));
        assert_eq!(m.primeiro_centro_proprio(s(7,1,v(0,2_000_000,0),v(10,2_000_000,0))).unwrap(),None);
        assert_eq!(m.quantidade(),3);
        println!("S296 centro próprio detectado pelo índice material; junção inicial livre; outro proprietário excluído da consulta de centros");
    }
    #[test]
    fn s297_corpo_nao_e_linha_de_centros(){
        let v=Voxel::novo;
        let velho=s(1,1,v(0,0,0),v(1_000_000,0,0));
        let entra=s(2,1,v(500_000,400_005,0),v(500_000,399_995,0));
        assert_eq!(primeiro_centro_comum(entra.trecho.inicio(),entra.trecho.fim(),velho.trecho.inicio(),velho.trecho.fim()).unwrap(),None);
        assert_eq!(primeiro_centro_no_corpo(entra.trecho.inicio(),entra.trecho.fim(),velho.trecho).unwrap(),Some(5));
        let (a,b)=(v(-5576541872,6483309390,-68577565),v(-5576541872,6483309391,-68577564));
        let anterior=s(3,1495,v(-5576541872,6483351528,-68535427),a);
        assert_eq!(primeiro_centro_no_corpo(a,b,anterior.trecho).unwrap(),Some(1));
        let p=Voxel::novo(0,0,0);let mut ds=vec![];
        for x in -1..=1{for y in -1..=1{for z in -1..=1{if [x,y,z]!=[0;3]{ds.push([x,y,z]);}}}}
        let passo=|a:Voxel,w:[i64;3],k:i64|a.deslocar(w[0]*k,w[1]*k,w[2]*k).unwrap();
        let mut n=0;
        for &d in &ds{for &e in &ds{
            let t=s(1,1,p,passo(p,e,5)).trecho;
            for x in [-400_002,-400_000,-1,0,1,400_000,400_002]{for y in [-400_002,-1,0,1,400_002]{for z in [-1,0,1]{
                let a=v(x,y,z);let b=passo(a,d,9);let r=(1..=9).find(|&k|t.contem(passo(a,d,k)).unwrap()).map(|k|k as u64);
                assert_eq!(primeiro_centro_no_corpo(a,b,t).unwrap(),r);n+=1;
            }}}
        }}
        let mut m=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        m.inserir_confirmado(velho,10000).unwrap();assert_eq!(m.primeiro_centro_no_proprio_corpo(entra).unwrap(),Some((5,1)));
        println!("S297 {} raios de avanço contra volume da corda por enumeração, ingresso fora da linha e retorno real detectados",n);
    }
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

/// S476: salvar a matéria confirmada como segmentos com ID,
/// proprietário e espessura quadrada exata. O índice de busca
/// é reconstruído deterministicamente e as colisões entre
/// Upros diferentes revistas; não carregar caixas como matéria.
pub(crate) fn codificar_segmento(p:SegmentoMaterial)->Vec<u8>{
    let mut b=vec![];for x in [p.id,p.upro,p.ramo]{b.extend(x.to_le_bytes());}
    for p in [p.trecho.inicio(),p.trecho.fim()]{for x in [p.x,p.y,p.z]{b.extend(x.to_le_bytes());}}
    b.extend(p.trecho.espessura().raio2_pm2().to_le_bytes());b
}
pub(crate) fn decodificar_segmento(d:&[u8])->Option<SegmentoMaterial>{
    use super::{ustr_encaminhamento::LeitorSinal,upro_geometria::Espessura};
    let mut l=LeitorSinal::novo(d);let id=l.u64()?;let upro=l.u64()?;let ramo=l.u64()?;
    let mut v=||Some(Voxel::novo(l.i64()?,l.i64()?,l.i64()?));
    let a=v()?;let b=v()?;let r=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);
    if !l.fim(){return None;}let trecho=TrechoUpro::novo(a,b,Espessura::de_checkpoint(r)?).ok()?;
    Some(SegmentoMaterial{id,upro,ramo,trecho})
}
impl MaterialUprosCandidato{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        if self.indice.quantidade()!=self.segmentos.len(){return None;}
        let(lado,limite)=self.indice.parametros_checkpoint();
        let mut b=b"V21MAT01".to_vec();b.extend(lado.to_le_bytes());b.extend(limite.to_le_bytes());b.extend((self.segmentos.len()as u64).to_le_bytes());
        if b.len().checked_add(self.segmentos.len().checked_mul(88)?)?>max{return None;}
        for &p in self.segmentos.values(){b.extend(codificar_segmento(p));}Some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],max:usize,max_segs:u64,max_caixas:u64,esperado:(i64,u64))->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21MAT01"{return None;}
        let lado=l.i64()?;let limite=l.u64()?;if (lado,limite)!=esperado{return None;}let n=l.u64()?;if n>max_segs{return None;}
        let mut m=Self::novo(lado,limite).ok()?;let mut ant=None;
        for _ in 0..n{let p=decodificar_segmento(l.ler(88)?)?;if ant.is_some_and(|x|p.id<=x){return None;}ant=Some(p.id);
            if m.inserir_confirmado(p,max_caixas).ok()?!=GuardaUpro::LivreQuantoUpros{return None;}
        }l.fim().then_some(m)
    }
}
#[cfg(test)]
mod checkpoint_material{
    use super::*;
    use super::super::upro_geometria::Espessura;
    const L:usize=1<<20;
    const CFG:(i64,u64)=(25_000_000,10000);
    fn s(id:u64,upro:u64,y:i64)->SegmentoMaterial{SegmentoMaterial{id,upro,ramo:id%3,trecho:TrechoUpro::novo(Voxel::novo(-1_000_000,y,0),Voxel::novo(1_000_000,y,0),Espessura::inicial().bifurcar().unwrap().0).unwrap()}}
    fn preparar()->MaterialUprosCandidato{
        let mut m=MaterialUprosCandidato::novo(CFG.0,CFG.1).unwrap();
        for p in [s(9,7,2_000_000),s(4,8,0),s(5,8,0)]{assert_eq!(m.inserir_confirmado(p,100000).unwrap(),GuardaUpro::LivreQuantoUpros);}
        m
    }
    fn continuar(mut m:MaterialUprosCandidato)->Vec<u8>{
        let c=caixa(s(4,8,0).trecho).unwrap();assert_eq!(m.candidatos(c).unwrap().iter().map(|p|p.id).collect::<Vec<_>>(),vec![4,5]);
        assert!(matches!(m.guardar(s(6,9,0),100000).unwrap(),GuardaUpro::Colisao{segmento:4,..}));
        assert_eq!(m.retirar(4).unwrap(),s(4,8,0));
        assert!(matches!(m.guardar(s(6,9,0),100000).unwrap(),GuardaUpro::Colisao{segmento:5,..}));
        assert_eq!(m.inserir_confirmado(s(2,9,4_000_000),100000).unwrap(),GuardaUpro::LivreQuantoUpros);
        m.checkpoint(L).unwrap()
    }
    #[test]
    fn s476_checkpoint_material(){
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);
        let dec=|x:&[u8]|MaterialUprosCandidato::restaurar_checkpoint(x,L,100,100000,CFG);
        if modo=="retomar"{let p=pasta.unwrap();let d=std::fs::read(p.join("agenda.bin")).unwrap();assert_eq!(continuar(dec(&d).unwrap()),std::fs::read(p.join("continuo.bin")).unwrap());println!("S476 matéria confirmada retomada, propriedade e colisões idênticas");return;}
        let m=preparar();let d=m.checkpoint(L).unwrap();
        for n in 0..d.len(){assert!(dec(&d[..n]).is_none());}
        let r=dec(&d).unwrap();assert_eq!(r.checkpoint(L).unwrap(),d);let x=continuar(m);assert_eq!(continuar(r),x);
        if modo=="produzir"{let p=pasta.unwrap();std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("agenda.bin"),d).unwrap();std::fs::write(p.join("continuo.bin"),x).unwrap();}
        println!("S476 mapa material: segmentos, donos, espessuras, colisões e remoções preservados");
    }
}
