//! T26: índice espacial uniforme de AABBs inteiras, sem efeito constitutivo.
//! A grade do índice é estrutura de busca, não quantum do universo.
//! Capacidade insuficiente é erro explícito; nunca se devolve subconjunto silencioso.
use super::influencia::Caixa;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroIndice { ParametroInvalido, CapacidadeExcedida, IdentidadeAusente }

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Celula(i64,i64,i64);

pub struct IndiceEspacial {
    lado_pm: i64,
    limite_celulas_por_operacao: u64,
    celulas: BTreeMap<Celula,BTreeSet<u64>>,
    caixas: BTreeMap<u64,Caixa>,
}

impl IndiceEspacial {
    /// lado_pm e limite são parâmetros de engenharia, sem efeito na física.
    pub fn novo(lado_pm:i64, limite_celulas_por_operacao:u64)->Result<Self,ErroIndice> {
        if lado_pm<=0 || limite_celulas_por_operacao==0 {return Err(ErroIndice::ParametroInvalido);}
        Ok(Self{lado_pm,limite_celulas_por_operacao,celulas:BTreeMap::new(),caixas:BTreeMap::new()})
    }
    fn intervalos(&self,caixa:Caixa)->Result<[(i64,i64);3],ErroIndice>{
        let a=caixa.min();let b=caixa.max();
        let v=[(a.x,b.x),(a.y,b.y),(a.z,b.z)].map(|(m,n)|(m.div_euclid(self.lado_pm),n.div_euclid(self.lado_pm)));
        let mut total=1u128;
        for &(m,n) in &v {
            let comprimento=(i128::from(n)-i128::from(m)+1) as u128;
            total=total.checked_mul(comprimento).ok_or(ErroIndice::CapacidadeExcedida)?;
            if total>u128::from(self.limite_celulas_por_operacao){return Err(ErroIndice::CapacidadeExcedida);}
        }
        Ok(v)
    }
    fn visitar(v:[(i64,i64);3],mut f:impl FnMut(Celula)){
        for x in v[0].0..=v[0].1 {for y in v[1].0..=v[1].1 {for z in v[2].0..=v[2].1 {
            f(Celula(x,y,z));
        }}}
    }
    pub fn inserir_ou_atualizar(&mut self,id:u64,caixa:Caixa)->Result<(),ErroIndice>{
        // Toda validação falível de capacidade antecede a alteração.
        let novo=self.intervalos(caixa)?;
        let velho=self.caixas.get(&id).copied().map(|c| self.intervalos(c)).transpose()?;
        if let Some(v)=velho {
            Self::visitar(v,|chave|{
                if let Some(bucket)=self.celulas.get_mut(&chave) {
                    bucket.remove(&id);
                    if bucket.is_empty(){ self.celulas.remove(&chave); }
                }
            });
        }
        Self::visitar(novo,|chave|{self.celulas.entry(chave).or_default().insert(id);});
        self.caixas.insert(id,caixa);
        Ok(())
    }
    pub fn remover(&mut self,id:u64)->Result<(),ErroIndice>{
        let caixa=*self.caixas.get(&id).ok_or(ErroIndice::IdentidadeAusente)?;
        let v=self.intervalos(caixa)?;
        Self::visitar(v,|chave|{
            if let Some(bucket)=self.celulas.get_mut(&chave){
                bucket.remove(&id);
                if bucket.is_empty(){ self.celulas.remove(&chave); }
            }
        });
        self.caixas.remove(&id);
        Ok(())
    }
    /// Consulta inclusiva: faces/arestas/vértices contam como candidatos.
    /// Identidades únicas e ordenadas; filtra apenas interseção AABB, não contato físico.
    pub fn consultar(&self,caixa:Caixa)->Result<Vec<u64>,ErroIndice>{
        let v=self.intervalos(caixa)?;
        let mut ids=BTreeSet::new();
        Self::visitar(v,|chave|{
            if let Some(bucket)=self.celulas.get(&chave){ids.extend(bucket.iter().copied());}
        });
        Ok(ids.into_iter().filter(|id|self.caixas[id].distancia_minima_pm(caixa)==0).collect())
    }
    pub fn quantidade(&self)->usize{self.caixas.len()}
    pub(crate) fn parametros_checkpoint(&self)->(i64,u64){(self.lado_pm,self.limite_celulas_por_operacao)}
}
