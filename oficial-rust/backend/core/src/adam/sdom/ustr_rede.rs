//! S-85: índice de territórios CANDIDATOS, nunca conexões físicas.
//! Sobreposição/tangência só permitem investigar contato de protuberâncias.
//! S-64 (registro de ligação) aguarda o predicado físico certificado.
use crate::Voxel;
use crate::espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa};
use super::parametros::USTR_TERRITORIO_DIAMETRO_PM;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroRede { Indice(ErroIndice), LimiteEspacial, IdentidadeDuplicada }
impl From<ErroIndice> for ErroRede { fn from(e:ErroIndice)->Self{Self::Indice(e)} }

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct ParCandidato { pub menor:u64,pub maior:u64 }
impl ParCandidato{
    fn entre(a:u64,b:u64)->Self{Self{menor:a.min(b),maior:a.max(b)}}
}
/// Filtro conservador exato, inclusivo. Contato físico na fronteira
/// não pode ser descartado por tangência entre territórios.
pub fn territorios_podem_tocar(a:Voxel,b:Voxel)->bool{
    let d=[i128::from(a.x)-i128::from(b.x),i128::from(a.y)-i128::from(b.y),i128::from(a.z)-i128::from(b.z)];
    let r=i128::from(USTR_TERRITORIO_DIAMETRO_PM);
    d.iter().all(|v|v.abs()<=r) && d.iter().map(|v|v*v).sum::<i128>()<=r*r
}

/// Pares de busca simétricos, NÃO vizinhos ligados. Nenhum método aqui
/// autoriza encaminhar sinal ou criar conexão.
pub struct IndiceTerritoriosUstr {
    indice:IndiceEspacial,
    centros:BTreeMap<u64,Voxel>,
    pares_candidatos:BTreeSet<ParCandidato>,
    adj:BTreeMap<u64,BTreeSet<u64>>,
}
impl IndiceTerritoriosUstr {
    pub fn nova(lado_pm:i64,limite:u64)->Result<Self,ErroRede>{
        Ok(Self{indice:IndiceEspacial::novo(lado_pm,limite)?,centros:BTreeMap::new(),pares_candidatos:BTreeSet::new(),adj:BTreeMap::new()})
    }
    /// Indexar território em nascimento. Nenhuma ligação é formada.
    /// Se faltar capacidade, falhar sem atualizar parcialmente o índice.
    pub fn registrar(&mut self,id:u64,centro:Voxel)->Result<Vec<ParCandidato>,ErroRede>{
        if self.centros.contains_key(&id){return Err(ErroRede::IdentidadeDuplicada);}
        let caixa=Caixa::ponto(centro).expandir((USTR_TERRITORIO_DIAMETRO_PM/2) as u128).map_err(|_|ErroRede::LimiteEspacial)?;
        let viz:Vec<_>=self.indice.consultar(caixa)?.into_iter().filter(|v|territorios_podem_tocar(centro,self.centros[v])).collect();
        self.indice.inserir_ou_atualizar(id,caixa)?;
        self.centros.insert(id,centro);
        self.adj.insert(id,BTreeSet::new());
        let mut novos=Vec::with_capacity(viz.len());
        for v in viz{
            let e=ParCandidato::entre(id,v);
            self.pares_candidatos.insert(e);
            self.adj.get_mut(&id).unwrap().insert(v);
            self.adj.get_mut(&v).unwrap().insert(id);
            novos.push(e);
        }
        Ok(novos)
    }
    pub fn pares_candidatos(&self)->impl Iterator<Item=&ParCandidato>{self.pares_candidatos.iter()}
    pub fn candidatos_de(&self,id:u64)->Option<&BTreeSet<u64>>{self.adj.get(&id)}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fronteiras(){
        let a=Voxel::novo(0,0,0);
        assert!(territorios_podem_tocar(a,Voxel::novo(49_999_999,0,0)));
        assert!(territorios_podem_tocar(a,Voxel::novo(50_000_000,0,0)));
        assert!(!territorios_podem_tocar(a,Voxel::novo(50_000_001,0,0)));
        assert!(territorios_podem_tocar(a,Voxel::novo(30_000_000,40_000_000,0)));
        assert!(territorios_podem_tocar(a,Voxel::novo(30_000_000,39_999_999,0)));
        assert!(!territorios_podem_tocar(a,Voxel::novo(40_000_000,40_000_000,0)));
        assert!(!territorios_podem_tocar(Voxel::novo(i64::MIN,0,0),Voxel::novo(i64::MAX,0,0)));
    }
    #[test]
    fn registro_local_igual_a_busca_exaustiva(){
        let mut pts=Vec::new();
        for i in 0i64..128 {
            pts.push(Voxel::novo((i*43_237_911)%200_000_000-100_000_000,(i*89_123_449)%200_000_000-100_000_000,(i*57_944_671)%200_000_000-100_000_000));
        }
        // Referência integral para o domínio pequeno da bancada.
        let mut esperado=BTreeSet::new();
        for i in 0..pts.len(){for j in i+1..pts.len(){
            let a=pts[i];let b=pts[j];
            let d=[a.x-b.x,a.y-b.y,a.z-b.z].iter().map(|x|i128::from(*x).pow(2)).sum::<i128>();
            if d<=2_500_000_000_000_000 {esperado.insert(ParCandidato::entre(i as u64,j as u64));}
        }}
        for lado in [10_000_000,25_000_000,50_000_000]{
            for reverso in [false,true]{
                let mut r=IndiceTerritoriosUstr::nova(lado,10_000).unwrap();
                let mut ordem:Vec<_>=(0..pts.len()).collect();if reverso{ordem.reverse();}
                for i in ordem{r.registrar(i as u64,pts[i]).unwrap();}
                assert_eq!(r.pares_candidatos().copied().collect::<BTreeSet<_>>(),esperado);
                for e in &esperado{
                    assert!(r.candidatos_de(e.menor).unwrap().contains(&e.maior));
                    assert!(r.candidatos_de(e.maior).unwrap().contains(&e.menor));
                }
                assert!(matches!(r.registrar(1,pts[2]),Err(ErroRede::IdentidadeDuplicada)));
            }
        }
        println!("USTR_TERRITORY_CANDIDATE_ORACLE unidades=128 pares=8128 pares_candidatos={} indices=3 ordens=2",esperado.len());
    }
    #[test]
    fn falha_de_capacidade_nao_cria_registro(){
        let mut r=IndiceTerritoriosUstr::nova(1,100).unwrap();
        assert!(r.registrar(1,Voxel::novo(0,0,0)).is_err());
        assert!(r.candidatos_de(1).is_none());assert_eq!(r.pares_candidatos().count(),0);
    }
}
