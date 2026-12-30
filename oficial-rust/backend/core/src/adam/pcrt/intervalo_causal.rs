//! S241: intervalo é ignorância CERTIFICADA do observador, não
//! quantum de existência difusa. Não inserir timestamp escolhido no
//! relógio físico. Provar somente relações invariantes; se ordem,
//! presença, prazo ou efeito puderem mudar, refinar primeiro.
use crate::Instante;
use crate::adam::sdom::parametros::VIDA_MARCA;
use super::grupos_locais::{IdentidadeMarca,BordaJanelaFonte,JANELA_FONTE_FS};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IntervaloInstante{pub minimo:Instante,pub maximo:Instante}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroIntervalo{Ordem,Capacidade,Causalidade,Identidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OrdemProvada{Antes,Depois,MesmoQuantum,Indeterminada}
impl IntervaloInstante{
    pub fn novo(minimo:Instante,maximo:Instante)->Result<Self,ErroIntervalo>{
        if minimo>maximo{return Err(ErroIntervalo::Ordem);}Ok(Self{minimo,maximo})
    }
    pub fn ordem(self,b:Self)->OrdemProvada{
        if self.maximo<b.minimo{OrdemProvada::Antes}
        else if self.minimo>b.maximo{OrdemProvada::Depois}
        else if self.minimo==self.maximo&&b.minimo==b.maximo&&self.minimo==b.minimo{OrdemProvada::MesmoQuantum}
        else{OrdemProvada::Indeterminada}
    }
    pub fn somar(self,d:crate::Duracao)->Result<Self,ErroIntervalo>{Self::novo(self.minimo.somar(d).ok_or(ErroIntervalo::Capacidade)?,self.maximo.somar(d).ok_or(ErroIntervalo::Capacidade)?)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MarcaIntervalar{pub id:IdentidadeMarca,pub fonte:Instante,pub magnitude:u64,pub chegou:IntervaloInstante}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum GruposInvariantes{Provados(Vec<Vec<IdentidadeMarca>>),Refinar(Vec<IdentidadeMarca>)}
/// Prova um efeito ESPECÍFICO: conjunto de marcas presentes e vivas
/// e janelas maximais da fonte não dependem da incerteza na chegada.
/// Não prova atraso de circuito, interação material, aceite ou disparo.
/// Nenhuma MarcaLocal com instante inventado é produzida.
pub fn provar_grupos(marcas:&[MarcaIntervalar],agora:IntervaloInstante,borda:BordaJanelaFonte)->Result<GruposInvariantes,ErroIntervalo>{
    let mut ids=std::collections::BTreeSet::new();let(mut v,mut inc)=(vec![],vec![]);
    for &m in marcas{
        if !ids.insert(m.id){return Err(ErroIntervalo::Identidade);}
        if m.fonte>m.chegou.minimo||m.chegou.minimo>m.chegou.maximo||m.magnitude==0{return Err(ErroIntervalo::Causalidade);}
        let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroIntervalo::Capacidade)?;
        if m.chegou.minimo>agora.maximo||fim<=agora.minimo{continue;}
        if m.chegou.maximo<=agora.minimo&&fim>agora.maximo{v.push(m);}else{inc.push(m.id);}
    }
    if !inc.is_empty(){inc.sort_unstable();return Ok(GruposInvariantes::Refinar(inc));}
    v.sort_by_key(|m|(m.fonte,m.id));let mut out=vec![];let mut fim=0;
    for i in 0..v.len(){
        let antigo=fim;fim=fim.max(i+1);
        while fim<v.len(){
            let dt=v[fim].fonte.femtossegundos()-v[i].fonte.femtossegundos();
            if match borda{BordaJanelaFonte::Estrita=>dt<JANELA_FONTE_FS,BordaJanelaFonte::AteLimite=>dt<=JANELA_FONTE_FS}{fim+=1;}else{break;}
        }
        if i>0&&fim==antigo{continue;}out.push(v[i..fim].iter().map(|m|m.id).collect());
    }
    Ok(GruposInvariantes::Provados(out))
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::grupos_locais::{OrigemPcrt,Localidade,RegistroPcrtLocal,MarcaLocal};
    use crate::Voxel;
    #[test]
    fn s241_arrival_bounds_nao_inventam_ordem_nem_marca(){
        let t=|ms:u128|Instante::de_femtossegundos(ms*1_000_000_000_000);
        let i=|a,b|IntervaloInstante::novo(t(a),t(b)).unwrap();
        assert_eq!(i(2,3).ordem(i(3,4)),OrdemProvada::Indeterminada);
        assert_eq!(i(2,3).ordem(i(4,5)),OrdemProvada::Antes);
        assert_eq!(i(3,3).ordem(i(3,3)),OrdemProvada::MesmoQuantum);
        let m=|id,fs,chegou|MarcaIntervalar{id:IdentidadeMarca{origem:OrigemPcrt::Uint(id),ramo:0,emissao:0},fonte:t(fs),magnitude:id,chegou};
        let ms=[m(1,0,i(200,205)),m(2,50,i(204,210)),m(3,110,i(230,238))];
        let GruposInvariantes::Provados(g)=provar_grupos(&ms,i(240,245),BordaJanelaFonte::Estrita).unwrap()else{panic!()};
        let loc=Localidade::Ustr{id:7,ponta:0,voxel:Voxel::novo(0,0,0)};
        // 8 escolhas de extremos das chegadas, 2 observações:
        // confrontar o efeito exato do registro local em cada caso.
        for k in 0..8{
            let mut a=ms.iter().enumerate().map(|(j,m)|MarcaLocal{id:m.id,fonte:m.fonte,magnitude:m.magnitude,chegou:if k&(1<<j)==0{m.chegou.minimo}else{m.chegou.maximo}}).collect::<Vec<_>>();
            a.sort_by_key(|m|m.chegou);let mut r=RegistroPcrtLocal::novo(loc);
            let mut p=0;while p<a.len(){let t=a[p].chegou;let q=p+a[p..].partition_point(|m|m.chegou==t);r.receber_lote(loc,t,&a[p..q]).unwrap();p=q;}
            for t in [t(240),t(245)]{assert_eq!(r.grupos(t,BordaJanelaFonte::Estrita).unwrap().into_iter().map(|g|g.marcas.into_iter().map(|m|m.id).collect::<Vec<_>>()).collect::<Vec<_>>(),g);}
        }
        assert!(matches!(provar_grupos(&ms,i(203,207),BordaJanelaFonte::Estrita).unwrap(),GruposInvariantes::Refinar(_)));
        println!("S241 efeito local de grupo comprovado em 16 realizacoes de limites; sobreposição exige refino, sem inserir tempo inventado");
    }
}
