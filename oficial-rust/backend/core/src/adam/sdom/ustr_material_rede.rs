//! S104: consulta de material e testemunho de contato na rede de referência.
//! Usa unidades explicitamente incluídas no modelo candidato; sítios de
//! referência/halo nunca passam a ser unidades por aparecerem na semeadura.
//! A consulta usa o índice T26 somente para busca e preserva identidade
//! e indeterminação. Não constitui ligação S64, crescimento ou transporte.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Voxel,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use super::{parametros::USTR_CREATION_RADIUS_PM,
    ustr_prolongamentos::{certificar_interior,ErroProlongamento,ProlongamentoCandidato},
    ustr_ocupacao::{classificar_soma,classificar_frusto,OcupacaoCandidata,ErroOcupacao},
    ustr_contato_voxel::{testemunhar,Fronteira,ErroContato,Testemunho}};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMaterial{
    IdentidadeDuplicada, CentroDuplicado, LimiteEspacial,
    Geometria(ErroProlongamento), Indice(ErroIndice),
    Ocupacao(ErroOcupacao), Contato(ErroContato),
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Atribuicao{
    pub unidade:u64,pub soma:bool,pub prolongamentos:Vec<u8>,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConsultaMaterial{
    pub certos:Vec<Atribuicao>,
    pub indeterminados:Vec<Atribuicao>,
}
impl ConsultaMaterial{
    pub fn unico(&self)->Option<&Atribuicao>{
        if self.certos.len()==1&&self.indeterminados.is_empty(){self.certos.first()}else{None}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ContatoCandidato{
    pub menor:u64,pub maior:u64,pub prolong_menor:u8,pub prolong_maior:u8,
    pub voxel_menor:Voxel,pub voxel_maior:Voxel,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultadoContato{
    AusenciaDeUnidade, SemParGeometrico, SemTestemunhoLocal,
    Inconclusivo, Candidato(ContatoCandidato),
}
struct Unidade{centro:Voxel,pontas:Vec<ProlongamentoCandidato>}

pub struct RedeMaterialCandidata{
    unidades:BTreeMap<u64,Unidade>,indice:IndiceEspacial,fronteira:Fronteira,
}
impl RedeMaterialCandidata{
    /// Apenas os ids/corpos fornecidos em unidades entram no mapa de material.
    /// Todos os demais centros de referência servem à geometria inicial, não
    /// implicam que uma Ustr correspondente exista ou esteja conectada.
    /// Esta construção é atômica por retorno: não expõe um mapa parcial.
    pub fn nova(referencia:&[Voxel],unidades:&[(u64,Voxel)],lado:i64,limite:u64,fronteira:Fronteira)->Result<Self,ErroMaterial>{
        let mut idx=IndiceEspacial::novo(lado,limite).map_err(ErroMaterial::Indice)?;
        let mut mapa=BTreeMap::new();let mut vistos=BTreeSet::new();
        for &(id,centro) in unidades{
            if mapa.contains_key(&id){return Err(ErroMaterial::IdentidadeDuplicada);}
            if !vistos.insert((centro.x,centro.y,centro.z)){return Err(ErroMaterial::CentroDuplicado);}
            let pontas=certificar_interior(centro,referencia).map_err(ErroMaterial::Geometria)?;
            let caixa=Caixa::ponto(centro).expandir(USTR_CREATION_RADIUS_PM as u128).map_err(|_|ErroMaterial::LimiteEspacial)?;
            idx.inserir_ou_atualizar(id,caixa).map_err(ErroMaterial::Indice)?;
            mapa.insert(id,Unidade{centro,pontas});
        }
        Ok(Self{unidades:mapa,indice:idx,fronteira})
    }
    fn avaliar(&self,p:Voxel,ids:impl IntoIterator<Item=u64>)->Result<ConsultaMaterial,ErroMaterial>{
        use OcupacaoCandidata::*;
        let mut r=ConsultaMaterial{certos:Vec::new(),indeterminados:Vec::new()};
        for id in ids{
            let u=&self.unidades[&id];
            let mut c=Atribuicao{unidade:id,soma:classificar_soma(u.centro,p)==Dentro,prolongamentos:Vec::new()};
            let mut inc=Atribuicao{unidade:id,soma:false,prolongamentos:Vec::new()};
            for (i,t) in u.pontas.iter().enumerate(){
                match classificar_frusto(u.centro,t.vizinho,p,self.fronteira).map_err(ErroMaterial::Ocupacao)?{
                    Dentro=>c.prolongamentos.push(i as u8),
                    Indeterminado=>inc.prolongamentos.push(i as u8),
                    Fora=>{},
                }
            }
            if c.soma||!c.prolongamentos.is_empty(){r.certos.push(c);}
            if !inc.prolongamentos.is_empty(){r.indeterminados.push(inc);}
        }
        Ok(r)
    }
    pub fn consultar(&self,p:Voxel)->Result<ConsultaMaterial,ErroMaterial>{
        self.avaliar(p,self.indice.consultar(Caixa::ponto(p)).map_err(ErroMaterial::Indice)?)
    }
    /// Exaustivo de referência, não uma alternativa de otimização.
    pub fn consultar_exaustivo(&self,p:Voxel)->Result<ConsultaMaterial,ErroMaterial>{
        self.avaliar(p,self.unidades.keys().copied())
    }
    /// Para um testemunho, ambas as Ustrs precisam existir neste mapa,
    /// possuir pontas recíprocas e seus respectivos voxels devem ter
    /// ocupação exclusiva e identidade de prolongamento confirmadas.
    /// Não autoriza registrar enlace nem iniciar transporte.
    pub fn contato_candidato(&self,a:u64,b:u64)->Result<ResultadoContato,ErroMaterial>{
        use ResultadoContato::*;
        let (Some(ua),Some(ub))=(self.unidades.get(&a),self.unidades.get(&b)) else{return Ok(AusenciaDeUnidade);};
        let Some(ia)=ua.pontas.iter().position(|t|t.vizinho==ub.centro)else{return Ok(SemParGeometrico);};
        let Some(ib)=ub.pontas.iter().position(|t|t.vizinho==ua.centro)else{return Ok(SemParGeometrico);};
        let Some(Testemunho{menor,maior})=testemunhar(ua.centro,ub.centro,self.fronteira).map_err(ErroMaterial::Contato)?.primeiro
        else{return Ok(SemTestemunhoLocal);};
        let ordem=(ua.centro.x,ua.centro.y,ua.centro.z)<(ub.centro.x,ub.centro.y,ub.centro.z);
        let (m,M,im,iM)=if ordem{(a,b,ia,ib)}else{(b,a,ib,ia)};
        let rm=self.consultar(menor)?;let rM=self.consultar(maior)?;
        let (Some(x),Some(y))=(rm.unico(),rM.unico())else{return Ok(Inconclusivo);};
        if x.unidade!=m||y.unidade!=M||!x.prolongamentos.contains(&(im as u8))||!y.prolongamentos.contains(&(iM as u8)){
            return Ok(Inconclusivo);
        }
        Ok(Candidato(ContatoCandidato{menor:m,maior:M,prolong_menor:im as u8,prolong_maior:iM as u8,voxel_menor:menor,voxel_maior:maior}))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use super::super::ustr_semeadura::semear;
    use std::fmt::Write;
    #[test]
    fn material_e_contatos_na_rede_candidata(){
        let mut trace=String::from("USTR_REDE_MATERIAL_REF/1\n");
        let(mut consultas,mut contatos,mut sem_par,mut inconclusivos)=(0,0,0,0);
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let refcs:Vec<_>=pts.iter().map(|p|p.centro).collect();
            let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
            assert_eq!(us.len(),54);
            for f in [Fronteira::Vazia,Fronteira::Menor,Fronteira::Maior]{
                let rede=RedeMaterialCandidata::nova(&refcs,&us,10_000_000,1000,f).unwrap();
                let mut rev=us.clone();rev.reverse();
                let outra=RedeMaterialCandidata::nova(&refcs,&rev,25_000_000,1000,f).unwrap();
                writeln!(trace,"seed\t{}\t{:?}",seed,f).unwrap();
                for &(id,c) in &us{
                    let q=rede.consultar(c).unwrap();assert_eq!(q,rede.consultar_exaustivo(c).unwrap());assert_eq!(q,outra.consultar(c).unwrap());consultas+=1;
                    assert_eq!(q.unico().unwrap().unidade,id);assert!(q.unico().unwrap().soma);
                    assert_eq!(rede.contato_candidato(id,999999).unwrap(),ResultadoContato::AusenciaDeUnidade);
                }
                for (i,&(a,_)) in us.iter().enumerate(){for &(b,_) in &us[i+1..]{
                    let r=rede.contato_candidato(a,b).unwrap();
                    assert_eq!(r,outra.contato_candidato(b,a).unwrap());
                    match r{
                        ResultadoContato::Candidato(w)=>{
                            for p in [w.voxel_menor,w.voxel_maior]{
                                assert_eq!(rede.consultar(p).unwrap(),rede.consultar_exaustivo(p).unwrap());
                                assert_eq!(rede.consultar(p).unwrap(),outra.consultar(p).unwrap());consultas+=1;
                            }
                            let x=w.voxel_menor;let y=w.voxel_maior;
                            writeln!(trace,"P\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",w.menor,w.maior,w.prolong_menor,w.prolong_maior,x.x,x.y,x.z,y.x,y.y,y.z).unwrap();contatos+=1;
                        }
                        ResultadoContato::SemParGeometrico=>sem_par+=1,
                        _=>inconclusivos+=1,
                    }
                }}
            }
        }
        writeln!(trace,"RES\t{}\t{}\t{}\t{}",consultas,contatos,sem_par,inconclusivos).unwrap();
        if let Ok(path)=std::env::var("USTR_REDE_MATERIAL_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S104 consultas={} contatos={} sem_par={} inconclusivos={}",consultas,contatos,sem_par,inconclusivos);
        assert_eq!(contatos+sem_par+inconclusivos,15*54*53/2);
    }
    #[test]
    fn cadastro_material_nao_inventa_unidade(){
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1,250).unwrap();
        let refcs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let c=pts.iter().find(|p|p.sitio.x==0&&p.sitio.y==0&&p.sitio.z==0&&!p.sitio.corpo).unwrap().centro;
        let vazio=RedeMaterialCandidata::nova(&refcs,&[],25_000_000,1000,Fronteira::Menor).unwrap();
        assert!(vazio.consultar(c).unwrap().certos.is_empty());
        let um=RedeMaterialCandidata::nova(&refcs,&[(7,c)],25_000_000,1000,Fronteira::Menor).unwrap();
        assert_eq!(um.consultar(c).unwrap().unico().unwrap().unidade,7);
        assert_eq!(um.contato_candidato(7,8).unwrap(),ResultadoContato::AusenciaDeUnidade);
        assert!(matches!(RedeMaterialCandidata::nova(&refcs,&[(7,c),(8,c)],25_000_000,1000,Fronteira::Menor),Err(ErroMaterial::CentroDuplicado)));
        assert!(matches!(RedeMaterialCandidata::nova(&refcs,&[(7,c)],1,1,Fronteira::Menor),Err(ErroMaterial::Indice(_))));
    }
}
