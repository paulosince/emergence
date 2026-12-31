//! S183: janela hebbiana das FONTES em um receptor físico local.
//! S03 e decisão de 18/12: não parear isoladamente, não encadear
//! A→B→C para superar a janela, e não exigir mesma origem ou ordem
//! de chegada. A marca de S14 preserva o instante da própria fonte;
//! vida útil e procura são processos separados. Este contrato NÃO
//! produz sinal, não declara ausência de parceiro nem seleciona Uint.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Instante,Voxel,adam::{transducao::transdutor_candidato::OrigemTransdutiva,sdom::parametros::VIDA_MARCA}};
pub const JANELA_FONTE_FS:u128=100_000_000_000_000;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum OrigemPcrt{Utrd(OrigemTransdutiva),Uint(u64)}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct IdentidadeMarca{pub origem:OrigemPcrt,pub ramo:u64,pub emissao:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MarcaLocal{pub id:IdentidadeMarca,pub fonte:Instante,pub magnitude:u64,pub chegou:Instante}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Localidade{Ustr{id:u64,ponta:u8,voxel:Voxel},SomaUstr{id:u64,voxel:Voxel},Uint{id:u64,voxel:Voxel}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultadoMarca{Nova,Repetida,Expirada}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroGrupoLocal{Causalidade,Localidade,Identidade,Capacidade}
/// A configuração deve declarar a convenção na igualdade da janela.
/// Não usar a duração de integração da Uint para este critério.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BordaJanelaFonte{Estrita,AteLimite}
impl BordaJanelaFonte{
    fn inclui(self,d:u128)->bool{match self{Self::Estrita=>d<JANELA_FONTE_FS,Self::AteLimite=>d<=JANELA_FONTE_FS}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct GrupoLocalElegivel{pub local:Localidade,pub observado:Instante,pub marcas:Vec<MarcaLocal>,pub origens:BTreeSet<OrigemPcrt>}
pub struct RegistroPcrtLocal{
    local:Localidade,ultimo:Option<Instante>,marcas:BTreeMap<IdentidadeMarca,MarcaLocal>,
}
impl RegistroPcrtLocal{
    pub fn novo(local:Localidade)->Self{Self{local,ultimo:None,marcas:BTreeMap::new()}}
    pub fn receber_lote(&mut self,local:Localidade,agora:Instante,novas:&[MarcaLocal])->Result<Vec<ResultadoMarca>,ErroGrupoLocal>{
        if local!=self.local{return Err(ErroGrupoLocal::Localidade);}
        if self.ultimo.is_some_and(|t|t>agora){return Err(ErroGrupoLocal::Causalidade);}
        let mut delta=BTreeMap::<IdentidadeMarca,MarcaLocal>::new();let mut out=vec![];
        for &m in novas{
            if m.chegou!=agora||m.fonte>agora||m.magnitude==0{return Err(ErroGrupoLocal::Causalidade);}
            let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroGrupoLocal::Capacidade)?;
            if let Some(old)=self.marcas.get(&m.id).or_else(||delta.get(&m.id)){
                if old.fonte!=m.fonte||old.magnitude!=m.magnitude{return Err(ErroGrupoLocal::Identidade);}
                out.push(ResultadoMarca::Repetida);
            }else if agora>=fim{out.push(ResultadoMarca::Expirada);}
            else{delta.insert(m.id,m);out.push(ResultadoMarca::Nova);}
        }
        self.marcas.extend(delta);self.ultimo=Some(agora);Ok(out)
    }
    /// Consulta somente a marca de identidade exata já presente
    /// neste receptor físico e ainda vigente. Não consultar histórico
    /// global para inventar intervalo anterior faltante.
    pub fn marca_vigente(&self,id:IdentidadeMarca,agora:Instante)->Result<Option<MarcaLocal>,ErroGrupoLocal>{
        if self.ultimo.is_some_and(|t|t>agora){return Err(ErroGrupoLocal::Causalidade);}
        let Some(&m)=self.marcas.get(&id)else{return Ok(None);};
        let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroGrupoLocal::Capacidade)?;
        Ok((m.chegou<=agora&&agora<fim).then_some(m))
    }
    /// Janelas maximais por fonte, APENAS nas marcas já recebidas nesta
    /// localidade e ainda válidas. Grupos podem se sobrepor; toda marca
    /// permanece com identidade, magnitude, fonte e chegada próprias.
    /// Uma janela não é ordem de criação nem prova de repetição/aceite.
    pub fn grupos(&self,agora:Instante,borda:BordaJanelaFonte)->Result<Vec<GrupoLocalElegivel>,ErroGrupoLocal>{
        if self.ultimo.is_some_and(|t|t>agora){return Err(ErroGrupoLocal::Causalidade);}
        let mut v=vec![];
        for &m in self.marcas.values(){
            let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroGrupoLocal::Capacidade)?;
            if m.chegou<=agora&&agora<fim{v.push(m);}
        }
        v.sort_unstable_by_key(|m|(m.fonte,m.id));let mut res=vec![];let mut fim=0;
        for i in 0..v.len(){
            let antigo=fim;fim=fim.max(i+1);
            while fim<v.len()&&borda.inclui(v[fim].fonte.femtossegundos()-v[i].fonte.femtossegundos()){fim+=1;}
            // Se o extremo direito não avançou, a janela é subconjunto
            // da anterior. Empates de fonte não induzem ordem causal.
            if i>0&&fim==antigo{continue;}
            let marcas=v[i..fim].to_vec();
            let origens=marcas.iter().map(|m|m.id.origem).collect();
            res.push(GrupoLocalElegivel{local:self.local,observado:agora,marcas,origens});
        }Ok(res)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn t(ms:u128)->Instante{Instante::de_femtossegundos(ms*1_000_000_000_000)}
    fn m(o:u64,ms:u128,agora:Instante)->MarcaLocal{
        MarcaLocal{id:IdentidadeMarca{origem:OrigemPcrt::Uint(o),ramo:0,emissao:0},fonte:t(ms),magnitude:o+1,chegou:agora}
    }
    #[test]
    fn s183_grupos_maximais_sem_encadear_ou_parear(){
        let loc=Localidade::Ustr{id:1,ponta:2,voxel:Voxel::novo(0,0,0)};let a=t(1000);let mut r=RegistroPcrtLocal::novo(loc);
        let v=[m(1,0,a),m(2,60,a),m(3,120,a),m(4,40,a)];
        r.receber_lote(loc,a,&v).unwrap();
        let g=r.grupos(a,BordaJanelaFonte::Estrita).unwrap();
        assert_eq!(g.iter().map(|g|g.marcas.len()).collect::<Vec<_>>(),vec![3,3]);
        assert_eq!(g[0].origens,BTreeSet::from([OrigemPcrt::Uint(1),OrigemPcrt::Uint(2),OrigemPcrt::Uint(4)]));
        assert_eq!(g[1].origens,BTreeSet::from([OrigemPcrt::Uint(2),OrigemPcrt::Uint(3),OrigemPcrt::Uint(4)]));
        // O mesmo episódio não soma vida útil nem muda primeira fonte.
        let x=m(1,0,t(1001));assert_eq!(r.receber_lote(loc,t(1001),&[x]).unwrap(),vec![ResultadoMarca::Repetida]);
        assert_eq!(r.grupos(t(1001),BordaJanelaFonte::Estrita).unwrap()[0].marcas[0].chegou,a);
        let mut borde=RegistroPcrtLocal::novo(loc);borde.receber_lote(loc,a,&[m(1,0,a),m(2,100,a)]).unwrap();
        assert_eq!(borde.grupos(a,BordaJanelaFonte::Estrita).unwrap().len(),2);
        assert_eq!(borde.grupos(a,BordaJanelaFonte::AteLimite).unwrap().len(),1);
        let fim=t(120).somar(VIDA_MARCA).unwrap();assert!(r.grupos(fim,BordaJanelaFonte::Estrita).unwrap().is_empty());
        println!("S183 grupos ABC/BCD locais e sobrepostos sem pares nem encadeamento; igualdade de janela explicitamente configurável");
    }
    #[test]
    fn s183_milhares_de_origens_um_grupo_local_sem_colapso(){
        let l=Localidade::Uint{id:2,voxel:Voxel::novo(1,2,3)};let t0=t(1000);
        let mut r=RegistroPcrtLocal::novo(l);let mut v=(0..4096u64).map(|i|m(i,u128::from(i%99),t0)).collect::<Vec<_>>();
        v.reverse();r.receber_lote(l,t0,&v).unwrap();let g=r.grupos(t0,BordaJanelaFonte::Estrita).unwrap();
        assert_eq!(g.len(),1);assert_eq!(g[0].marcas.len(),4096);assert_eq!(g[0].origens.len(),4096);
    }
}

pub(crate) mod checkpoint_marcas{
    use super::*;
    use crate::adam::{sdom::ustr_encaminhamento::LeitorSinal,transducao::{origens_fisicas::CatalogoRaizesCandidato,transdutor_candidato::UtrdAuditiva}};
    pub(crate) fn put_id(b:&mut Vec<u8>,i:IdentidadeMarca){
        match i.origem{OrigemPcrt::Uint(u)=>{b.push(0);b.extend(u.to_le_bytes());},OrigemPcrt::Utrd(o)=>{b.push(1);b.push(match o.utrd{UtrdAuditiva::Esquerda=>0,UtrdAuditiva::Direita=>1});b.push(o.faixa);b.extend(o.ponto.to_le_bytes());}}
        b.extend(i.ramo.to_le_bytes());b.extend(i.emissao.to_le_bytes());
    }
    pub(crate) fn get_id(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<IdentidadeMarca>{
        let origem=match l.u8()?{0=>OrigemPcrt::Uint(l.u64()?),1=>{let utrd=match l.u8()?{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return None};let faixa=l.u8()?;let ponto=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);let o=OrigemTransdutiva{utrd,faixa,ponto};c.consultar(o).ok()?;OrigemPcrt::Utrd(o)},_=>return None};
        Some(IdentidadeMarca{origem,ramo:l.u64()?,emissao:l.u64()?})
    }
    pub(crate) fn put_marca(b:&mut Vec<u8>,m:MarcaLocal){put_id(b,m.id);b.extend(m.fonte.femtossegundos().to_le_bytes());b.extend(m.magnitude.to_le_bytes());b.extend(m.chegou.femtossegundos().to_le_bytes());}
    pub(crate) fn get_marca(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<MarcaLocal>{
        let m=MarcaLocal{id:get_id(l,c)?,fonte:l.instante()?,magnitude:l.u64()?,chegou:l.instante()?};(m.magnitude>0&&m.fonte<=m.chegou).then_some(m)
    }
    pub(crate) fn put_local(b:&mut Vec<u8>,x:Localidade){let(id,v)=match x{
        Localidade::Ustr{id,ponta,voxel}=>{b.push(0);b.push(ponta);(id,voxel)},
        Localidade::SomaUstr{id,voxel}=>{b.push(1);(id,voxel)},
        Localidade::Uint{id,voxel}=>{b.push(2);(id,voxel)}};
        b.extend(id.to_le_bytes());for x in [v.x,v.y,v.z]{b.extend(x.to_le_bytes());}}
    pub(crate) fn get_local(l:&mut LeitorSinal<'_>)->Option<Localidade>{
        let tag=l.u8()?;let ponta=if tag==0{Some(l.u8()?)}else{None};
        let id=l.u64()?;let voxel=Voxel::novo(l.i64()?,l.i64()?,l.i64()?);
        match tag{0=>Some(Localidade::Ustr{id,ponta:ponta?,voxel}),1=>Some(Localidade::SomaUstr{id,voxel}),2=>Some(Localidade::Uint{id,voxel}),_=>None}
    }
    impl RegistroPcrtLocal{
        pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
            let mut b=b"V21GRP01".to_vec();put_local(&mut b,self.local);
            match self.ultimo{None=>b.push(0),Some(t)=>{b.push(1);b.extend(t.femtossegundos().to_le_bytes());}}
            b.extend((self.marcas.len()as u64).to_le_bytes());for &m in self.marcas.values(){put_marca(&mut b,m);if b.len()>max{return None;}}(b.len()<=max).then_some(b)
        }
        pub(crate) fn restaurar_checkpoint(d:&[u8],c:&CatalogoRaizesCandidato,max:usize,max_n:u64)->Option<Self>{
            if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21GRP01"{return None;}let local=get_local(&mut l)?;
            let ultimo=match l.u8()?{0=>None,1=>Some(l.instante()?),_=>return None};let n=l.u64()?;if n>max_n{return None;}let mut marcas=BTreeMap::new();let mut ant=None;
            for _ in 0..n{let m=get_marca(&mut l,c)?;if ultimo.is_none_or(|x|m.chegou>x)||m.chegou>=m.fonte.somar(VIDA_MARCA)?||ant.is_some_and(|x|m.id<=x){return None;}ant=Some(m.id);marcas.insert(m.id,m);}
            l.fim().then_some(Self{local,ultimo,marcas})
        }
    }
}
