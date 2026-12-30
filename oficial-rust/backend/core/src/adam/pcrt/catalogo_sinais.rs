//! S198: metadados constitutivos imutáveis do sinal regional.
//! Regenerar não transforma a fonte nem a magnitude da incidência.
//! Magnitude abaixo é metadado da fonte, NÃO concentração química.
//! Este catálogo não admite uma chegada, não cria alvo e não decide
//! que o sinal de integração ocorreu. A região é identidade funcional
//! atribuída pelo Sdom, distinta da geometria e da propriedade material.
use std::collections::BTreeMap;
use crate::Instante;
use crate::adam::sdom::{ustr_encaminhamento::{Ida,Sinal},cpro_estado_candidato::IncidenciaCpro,ustr_dispersao::RequisicaoDispersao};
use super::{grupos_locais::{OrigemPcrt,IdentidadeMarca,MarcaLocal},dispersao::{FaceMaterial,PacotePlasticidade,SinalPlasticidade,ErroDispersao}};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct RegiaoFuncional(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DadosSinal{pub regiao:RegiaoFuncional,pub id:IdentidadeMarca,pub fonte:Instante,pub magnitude:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSinal{Identidade,Magnitude,Ausente,Causalidade,OutraRegiao,Dispersao(ErroDispersao)}
#[derive(Default)]
pub struct CatalogoSinais{dados:BTreeMap<Sinal,DadosSinal>,origens:BTreeMap<u64,OrigemPcrt>}
impl CatalogoSinais{
    pub fn novo()->Self{Self::default()}
    pub fn dados(&self,s:Sinal)->Option<DadosSinal>{self.dados.get(&s).copied()}
    /// Registrar metadado da incidência real, desde que a identidade
    /// de Upro vinculada a essa origem já seja inequívoca. Não emitir
    /// SPP até uma chegada efetiva em superfície de terminal.
    pub fn registrar_incidencia(&mut self,upro:u64,ramo:u64,i:IncidenciaCpro,regiao:RegiaoFuncional)->Result<Sinal,ErroSinal>{
        let id=Ida{upro,ramo,emissao:i.ordinal};let s=Sinal::Ida(id);
        let origem=OrigemPcrt::Utrd(i.origem);
        if self.origens.get(&upro).is_some_and(|&x|x!=origem){return Err(ErroSinal::Identidade);}
        let d=DadosSinal{regiao,id:IdentidadeMarca{origem,ramo,emissao:i.ordinal},fonte:i.fonte,magnitude:i.magnitude};
        self.registrar(s,d)?;self.origens.insert(upro,origem);Ok(s)
    }
    /// SPI só pode ter fonte Uint e uma identidade própria. O chamador
    /// deve fornecer a descarga efetiva, não inferi-la do SPP.
    pub fn registrar_spi_observado(&mut self,uint:u64,emissao:u64,responde_a:Ida,fonte:Instante,magnitude:u64,regiao:RegiaoFuncional)->Result<Sinal,ErroSinal>{
        let ida=self.dados(Sinal::Ida(responde_a)).ok_or(ErroSinal::Ausente)?;
        if ida.regiao!=regiao{return Err(ErroSinal::OutraRegiao);}
        if fonte<ida.fonte{return Err(ErroSinal::Causalidade);}
        let s=Sinal::Volta{uint,emissao,responde_a};
        self.registrar(s,DadosSinal{regiao,id:IdentidadeMarca{origem:OrigemPcrt::Uint(uint),ramo:0,emissao},fonte,magnitude})?;Ok(s)
    }
    fn registrar(&mut self,s:Sinal,d:DadosSinal)->Result<(),ErroSinal>{
        if d.magnitude==0{return Err(ErroSinal::Magnitude);}
        if let Some(&old)=self.dados.get(&s){
            if old!=d{return Err(ErroSinal::Identidade);}return Ok(());
        }
        self.dados.insert(s,d);Ok(())
    }
    pub fn marca_local(&self,s:Sinal,regiao:RegiaoFuncional,chegou:Instante)->Result<MarcaLocal,ErroSinal>{
        let d=self.dados(s).ok_or(ErroSinal::Ausente)?;
        if d.regiao!=regiao{return Err(ErroSinal::OutraRegiao);}
        if chegou<d.fonte{return Err(ErroSinal::Causalidade);}
        Ok(MarcaLocal{id:d.id,fonte:d.fonte,magnitude:d.magnitude,chegou})
    }
    /// Conversão de pedido material em proposta de pacote para face
    /// fornecida por um verificador de material. Não escolhe receptor
    /// nem declara ausência de matéria no exterior. Regra da região
    /// verificada a cada revezamento; tempo de marca jamais reiniciado.
    pub fn pacote_de_revezamento(&self,p:RequisicaoDispersao,regiao:RegiaoFuncional,face:FaceMaterial)->Result<PacotePlasticidade,ErroSinal>{
        let d=self.dados(p.sinal).ok_or(ErroSinal::Ausente)?;
        if d.regiao!=regiao{return Err(ErroSinal::OutraRegiao);}
        PacotePlasticidade::novo(SinalPlasticidade::from(p.sinal),d.fonte,p.instante,d.magnitude,face).map_err(ErroSinal::Dispersao)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{Voxel,adam::{transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva},sdom::{ustr_trilhos::PontaRef,ustr_morfologia::Extremidade,parametros::VIDA_MARCA}}};
    #[test]
    fn s198_metadados_regiao_revezamento_e_spi_separados(){
        let mut c=CatalogoSinais::novo();let r=RegiaoFuncional(1);let outra=RegiaoFuncional(2);
        let origem=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:3,ponto:1};
        let i=IncidenciaCpro{origem,ordinal:17,fonte:Instante::de_femtossegundos(123),magnitude:765};
        let s=c.registrar_incidencia(42,0,i,r).unwrap();assert_eq!(c.registrar_incidencia(42,0,i,r),Ok(s));
        let t=Instante::de_femtossegundos(987);let p=Voxel::novo(7,8,9);
        let req=RequisicaoDispersao{fonte:PontaRef{ustr:7,prolongamento:0},sinal:s,instante:t,centro_soma:Voxel::novo(0,0,0),geometria_terminal:Extremidade::Livre{ponta:p},voxel_referencia:p};
        let f=FaceMaterial::nova(p,p.deslocar(1,0,0).unwrap()).unwrap();
        let pacote=c.pacote_de_revezamento(req,r,f).unwrap();
        assert_eq!((pacote.marca_fonte,pacote.magnitude,pacote.liberado),(i.fonte,i.magnitude,t));
        assert_eq!(c.pacote_de_revezamento(req,outra,f),Err(ErroSinal::OutraRegiao));
        assert_eq!(c.marca_local(s,outra,t),Err(ErroSinal::OutraRegiao));
        let m=c.marca_local(s,r,t).unwrap();assert_eq!((m.fonte,m.chegou,m.magnitude),(i.fonte,t,i.magnitude));
        let Sinal::Ida(ida)=s else{panic!()};
        let v=c.registrar_spi_observado(55,1,ida,t,321,r).unwrap();assert_ne!(v,s);
        let mv=c.marca_local(v,r,t).unwrap();assert_eq!((mv.id.origem,mv.fonte,mv.magnitude),(OrigemPcrt::Uint(55),t,321));
        let tarde=RequisicaoDispersao{instante:i.fonte.somar(VIDA_MARCA).unwrap(),..req};
        assert_eq!(c.pacote_de_revezamento(tarde,r,f),Err(ErroSinal::Dispersao(ErroDispersao::MarcaExpirada)));
        println!("S198 retenção de origem, instante e magnitude; região inválida recusada; SPI não é o mesmo SPP (sem materializar recepção)");
    }
}
