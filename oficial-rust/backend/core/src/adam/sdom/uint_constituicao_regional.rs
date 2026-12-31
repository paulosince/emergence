//! S220: constituição regional condicionada à busca causal S214
//! e à prova de volume/posição S218. Sem teto numérico de Uints,
//! sem Uint pré-criada e sem sorteio de região fora da observação.
//! A mediadora é sorteada somente entre elegíveis com volume provado;
//! posição mais próxima e empates certificados são resolvidos depois.
use std::collections::BTreeMap;
use crate::{Instante,adam::transducao::transdutor_candidato::UtrdAuditiva};
use crate::adam::pcrt::busca_constitutiva::{BuscaConstitutiva,ResultadoBusca,ErroBusca};
use super::{uint_posicao_local::{pesquisar_ril,CentroLivre,ErroPesquisaVolume},malha_snapshot_indice::MalhaRegionalIndexada,
    upro_material_dinamico::MaterialUprosCandidato,ril_campo::CampoRilCandidato,
    uint_material_candidato::SomaUintCandidata,ustr_ownership::Ownership};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroConstituicaoRegional{Busca(ErroBusca),Pesquisa(ErroPesquisaVolume),Identidade,Inconsistente}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ResultadoConstituicaoRegional{
    BuscaNaoPronta(ResultadoBusca),VolumePendente,SemVolume,
    Candidata{material:SomaUintCandidata,ownership:Ownership,mediadora:u64,semente:u64,sorteio_mediadora:Option<u64>,sorteio_centro:Option<u64>},
}
fn mix(mut x:u64)->u64{x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);x^(x>>31)}
pub(super) fn sorteio(n:usize,semente:u64)->(usize,Option<u64>){
    if n==1{return (0,None);}
    let n=n as u64;let lim=n.wrapping_neg()%n;let mut i=0u64;
    loop{let x=mix(semente.wrapping_add(i.wrapping_mul(0x9e3779b97f4a7c15)));
        if x>=lim{return ((x%n) as usize,Some(x));}i=i.wrapping_add(1);}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RegistroMediacao{pub mediadora:u64,pub semente:u64,pub sorteio_mediadora:Option<u64>,pub sorteio_centro:Option<u64>}
#[derive(Default)]
pub struct ConstituirUintRegional{materia:BTreeMap<u64,SomaUintCandidata>,owners:BTreeMap<u64,Ownership>,mediacoes:BTreeMap<u64,RegistroMediacao>}
impl ConstituirUintRegional{
    pub fn novo()->Self{Self::default()}
    pub fn soma(&self,id:u64)->Option<&SomaUintCandidata>{self.materia.get(&id)}
    pub fn owner(&self,id:u64)->Option<&Ownership>{self.owners.get(&id)}
    pub fn mediacao(&self,id:u64)->Option<&RegistroMediacao>{self.mediacoes.get(&id)}
    pub fn quantidade(&self)->usize{self.materia.len()}
    /// S354: escolha pura, partilhada pela referência antiga e
    /// pela consulta mista. EmCurso/Resposta/Expirada nunca
    /// consultam volume; nenhuma candidata é publicada aqui.
    fn preparar_busca<F>(&self,id:u64,agora:Instante,busca:&BuscaConstitutiva,semente:u64,mut pesquisar:F)->Result<ResultadoConstituicaoRegional,ErroConstituicaoRegional>
    where F:FnMut(u64,super::ril_campo::CelulaRil,&[SomaUintCandidata])->Result<super::uint_posicao_local::ResultadoPesquisaVolume,ErroPesquisaVolume>{
        if self.materia.contains_key(&id)||self.owners.contains_key(&id)||self.mediacoes.contains_key(&id){return Err(ErroConstituicaoRegional::Identidade);}
        let r=busca.resultado(agora).map_err(ErroConstituicaoRegional::Busca)?;
        let ResultadoBusca::ProntaParaVolume{ustrs}=r else{return Ok(ResultadoConstituicaoRegional::BuscaNaoPronta(r));};
        let somas=self.materia.values().copied().collect::<Vec<_>>();
        let mut validas=Vec::<(u64,Vec<CentroLivre>)>::new();
        for u in ustrs{
            let cs=busca.celulas_elegiveis(u).ok_or(ErroConstituicaoRegional::Inconsistente)?;
            let mut melhores=Vec::<CentroLivre>::new();let mut menor=None;
            for cel in cs{
                let p=pesquisar(u,*cel,&somas).map_err(ErroConstituicaoRegional::Pesquisa)?;
                // Não escolher entre só parte das mediadoras se alguma
                // elegibilidade ou distância mínima ainda é indecidida.
                if !p.exato{return Ok(ResultadoConstituicaoRegional::VolumePendente);}
                for q in p.mais_proximos{
                    if menor.is_none_or(|v|q.distancia2_pm<v){menor=Some(q.distancia2_pm);melhores.clear();}
                    if menor==Some(q.distancia2_pm){melhores.push(q);}
                }
            }
            melhores.sort_unstable_by_key(|q|(q.centro.x,q.centro.y,q.centro.z,q.owner));melhores.dedup();
            if !melhores.is_empty(){validas.push((u,melhores));}
        }
        if validas.is_empty(){return Ok(ResultadoConstituicaoRegional::SemVolume);}
        let(qual,sorteio_mediadora)=sorteio(validas.len(),semente);
        let (mediadora,centros)=&validas[qual];let (k,sorteio_centro)=sorteio(centros.len(),mix(semente^0x677275706f));
        let q=centros[k];let m=SomaUintCandidata{id,centro:q.centro};
        let w=Ownership{uint:id,centro:q.centro,ustr:q.owner,desde:agora};
        Ok(ResultadoConstituicaoRegional::Candidata{material:m,ownership:w,mediadora:*mediadora,semente,sorteio_mediadora,sorteio_centro})
    }
    /// Preparação mista no quantum vigente. Não fecha demanda nem
    /// instala matéria/owner. Publicação requer revalidar o plano
    /// causal e os crescimentos ativos contra o novo corpo.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn preparar_busca_mista(&self,id:u64,agora:Instante,busca:&BuscaConstitutiva,malha:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
        lado:UtrdAuditiva,campo:&CampoRilCandidato,semente:u64,limite:u64,max_caixas:u64)->Result<ResultadoConstituicaoRegional,ErroConstituicaoRegional>{
        self.preparar_busca(id,agora,busca,semente,|u,cel,somas|super::uint_posicao_local::pesquisar_ril_misto(malha,reg,somas,lado,u,campo,cel,agora,limite,max_caixas))
    }
    pub fn registrar_busca(&mut self,id:u64,agora:Instante,busca:&mut BuscaConstitutiva,malha:&MalhaRegionalIndexada,upros:&MaterialUprosCandidato,
        lado:UtrdAuditiva,campo:&CampoRilCandidato,semente:u64,limite:u64,max_caixas:u64)->Result<ResultadoConstituicaoRegional,ErroConstituicaoRegional>{
        let p=self.preparar_busca(id,agora,busca,semente,|u,cel,somas|pesquisar_ril(malha,upros,somas,lado,u,campo,cel,limite,max_caixas))?;
        let ResultadoConstituicaoRegional::Candidata{material,ownership,mediadora,semente,sorteio_mediadora,sorteio_centro}=p else{return Ok(p);};
        // Caminho legado mantém o mesmo contrato de publicação.
        if !matches!(busca.fechar(agora).map_err(ErroConstituicaoRegional::Busca)?,ResultadoBusca::ProntaParaVolume{..}){return Err(ErroConstituicaoRegional::Inconsistente);}
        self.materia.insert(id,material);self.owners.insert(id,ownership);
        self.mediacoes.insert(id,RegistroMediacao{mediadora,semente,sorteio_mediadora,sorteio_centro});
        Ok(ResultadoConstituicaoRegional::Candidata{material,ownership,mediadora,semente,sorteio_mediadora,sorteio_centro})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s354_busca_pendente_nao_consulta_volume_nem_publica(){
        use crate::{Voxel,adam::pcrt::grupos_locais::{GrupoLocalElegivel,Localidade,MarcaLocal,IdentidadeMarca,OrigemPcrt}};
        let t=Instante::de_femtossegundos;
        let m=MarcaLocal{id:IdentidadeMarca{origem:OrigemPcrt::Uint(7),ramo:0,emissao:0},fonte:t(1),magnitude:1,chegou:t(10)};
        let g=GrupoLocalElegivel{local:Localidade::SomaUstr{id:3,voxel:Voxel::novo(0,0,0)},observado:t(10),marcas:vec![m],origens:std::collections::BTreeSet::from([m.id.origem])};
        let mut b=BuscaConstitutiva::nova(&g,t(100),42).unwrap();
        let estado=ConstituirUintRegional::novo();
        let r=estado.preparar_busca(1,t(10),&b,7,|_,_,_|panic!("busca pendente não consulta volume")).unwrap();
        assert_eq!(r,ResultadoConstituicaoRegional::BuscaNaoPronta(ResultadoBusca::EmCurso{pendencias:1}));
        b.resolver_evento(42,t(11),&[]).unwrap();
        let r=estado.preparar_busca(1,t(11),&b,7,|_,_,_|panic!("sem região observada não consulta volume")).unwrap();
        assert_eq!(r,ResultadoConstituicaoRegional::BuscaNaoPronta(ResultadoBusca::SemRegiaoObservada));
        assert_eq!(estado.quantidade(),0);assert!(estado.owner(1).is_none()&&estado.mediacao(1).is_none());
        println!("S354 sem busca resolvida e região física não há consulta de volume, soma ou owner");
    }
    #[test]
    fn s220_sorteio_entre_elegiveis_reprodutivel_sem_veto_densidade(){
        let mut n=[0;5];for s in 0..10000{let a=sorteio(5,s);assert_eq!(a,sorteio(5,s));n[a.0]+=1;}
        assert!(n.into_iter().all(|x|(1800..2200).contains(&x)));
        assert_eq!(sorteio(1,9),(0,None));assert_eq!(ConstituirUintRegional::novo().quantidade(),0);
        println!("S220 sorteio de mediadora em empate reproduzível, nenhum corpo inicial; volume e busca exigidos antes de publicar");
    }
}

impl ConstituirUintRegional{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        if self.materia.len()!=self.owners.len()||self.materia.len()!=self.mediacoes.len(){return None;}
        let mut b=b"V21UCR01".to_vec();b.extend((self.materia.len()as u64).to_le_bytes());
        for (&id,m) in &self.materia{
            let o=self.owners.get(&id)?;let r=self.mediacoes.get(&id)?;
            if m.id!=id||o.uint!=id||o.centro!=m.centro{return None;}
            b.extend(id.to_le_bytes());for a in [m.centro.x,m.centro.y,m.centro.z]{b.extend(a.to_le_bytes());}
            b.extend(o.ustr.to_le_bytes());b.extend(o.desde.femtossegundos().to_le_bytes());b.extend(r.mediadora.to_le_bytes());b.extend(r.semente.to_le_bytes());
            for v in [r.sorteio_mediadora,r.sorteio_centro]{match v{None=>b.push(0),Some(x)=>{b.push(1);b.extend(x.to_le_bytes());}}}
            if b.len()>max{return None;}
        }(b.len()<=max).then_some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],agora:Instante,max:usize,max_n:u64)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;use crate::Voxel;
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21UCR01"{return None;}
        let n=l.u64()?;if n>max_n{return None;}let mut u=Self::novo();let mut ant=None;
        let opt=|l:&mut LeitorSinal<'_>|match l.u8()?{0=>Some(None),1=>Some(Some(l.u64()?)),_=>None};
        for _ in 0..n{let id=l.u64()?;if ant.is_some_and(|x|id<=x){return None;}ant=Some(id);
            let centro=Voxel::novo(l.i64()?,l.i64()?,l.i64()?);let ustr=l.u64()?;let desde=l.instante()?;if desde>agora{return None;}
            let r=RegistroMediacao{mediadora:l.u64()?,semente:l.u64()?,sorteio_mediadora:opt(&mut l)?,sorteio_centro:opt(&mut l)?};
            u.materia.insert(id,SomaUintCandidata{id,centro});u.owners.insert(id,Ownership{uint:id,centro,ustr,desde});u.mediacoes.insert(id,r);
        }l.fim().then_some(u)
    }
    #[cfg(test)]
    pub(super) fn inserir_controle_checkpoint(&mut self,id:u64,centro:crate::Voxel,t:Instante){
        assert!(self.materia.insert(id,SomaUintCandidata{id,centro}).is_none());
        self.owners.insert(id,Ownership{uint:id,centro,ustr:7,desde:t});
        self.mediacoes.insert(id,RegistroMediacao{mediadora:8,semente:123,sorteio_mediadora:None,sorteio_centro:Some(99)});
    }
}
