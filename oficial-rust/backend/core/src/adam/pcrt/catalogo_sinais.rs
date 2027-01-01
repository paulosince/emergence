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
    /// Ordem canônica do catálogo persistido, apenas para codec.
    pub(crate) fn chaves_checkpoint(&self)->Vec<Sinal>{self.dados.keys().copied().collect()}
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

/// S464: catálogo imutável de metadados de SPP/SPI. O estado
/// é restaurado pelos próprios contratos de registro, sem
/// simular nova emissão, sem reenviar sinal e sem renovar a marca.
impl CatalogoSinais{
    pub(crate) fn checkpoint(&self,limite:usize)->Option<Vec<u8>>{
        use crate::adam::{sdom::ustr_encaminhamento::codificar_sinal,transducao::transdutor_candidato::UtrdAuditiva};
        let mut b=b"V21SIG01".to_vec();b.extend((self.dados.len() as u64).to_le_bytes());
        for (&s,d) in &self.dados{
            let mut x=vec![];codificar_sinal(&mut x,s);x.extend(d.regiao.0.to_le_bytes());
            x.extend(d.fonte.femtossegundos().to_le_bytes());x.extend(d.magnitude.to_le_bytes());
            match d.id.origem{
                OrigemPcrt::Utrd(o)=>{x.push(0);x.push(match o.utrd{UtrdAuditiva::Esquerda=>0,UtrdAuditiva::Direita=>1});x.push(o.faixa);x.extend(o.ponto.to_le_bytes());},
                OrigemPcrt::Uint(u)=>{x.push(1);x.extend(u.to_le_bytes());}
            }
            x.extend(d.id.ramo.to_le_bytes());x.extend(d.id.emissao.to_le_bytes());
            if b.len().checked_add(x.len())?>limite{return None;}b.extend(x);
        }
        (b.len()<=limite).then_some(b)
    }
    pub(crate) fn retomar(d:&[u8],limite:usize,max:u64)->Option<Self>{
        use crate::adam::{sdom::ustr_encaminhamento::LeitorSinal,transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
        if d.len()>limite{return None;}
        let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21SIG01"{return None;}
        let n=l.u64()?;if n>max{return None;}
        let mut c=Self::novo();let mut ant=None;
        for _ in 0..n{
            let s=l.sinal()?;if ant.is_some_and(|v|s<=v){return None;}ant=Some(s);
            let regiao=RegiaoFuncional(l.u64()?);let fonte=l.instante()?;let magnitude=l.u64()?;
            let origem=match l.u8()?{
                0=>{let utrd=match l.u8()?{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return None};let faixa=l.u8()?;if faixa>=64{return None;}
                    let ponto=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);OrigemPcrt::Utrd(OrigemTransdutiva{utrd,faixa,ponto})},
                1=>OrigemPcrt::Uint(l.u64()?),_=>return None
            };
            let id=IdentidadeMarca{origem,ramo:l.u64()?,emissao:l.u64()?};
            let a=match s{
                Sinal::Ida(i)=>{
                    let OrigemPcrt::Utrd(o)=origem else{return None;};
                    if i.ramo!=id.ramo||i.emissao!=id.emissao{return None;}
                    c.registrar_incidencia(i.upro,i.ramo,IncidenciaCpro{origem:o,ordinal:i.emissao,fonte,magnitude},regiao).ok()?
                },
                Sinal::Volta{uint,emissao,responde_a}=>{
                    if origem!=OrigemPcrt::Uint(uint)||id.ramo!=0||id.emissao!=emissao{return None;}
                    c.registrar_spi_observado(uint,emissao,responde_a,fonte,magnitude,regiao).ok()?
                }
            };
            if a!=s||c.dados(s)!=Some(DadosSinal{regiao,id,fonte,magnitude}){return None;}
        }
        l.fim().then_some(c)
    }
}
#[cfg(test)]
mod checkpoint_catalogo{
    use super::*;
    use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
    const L:usize=1<<20;
    fn t(n:u128)->Instante{Instante::de_femtossegundos(n)}
    fn i(n:u64)->IncidenciaCpro{IncidenciaCpro{origem:OrigemTransdutiva{utrd:UtrdAuditiva::Direita,faixa:63,ponto:239},ordinal:n,fonte:t((1u128<<70)+u128::from(n)),magnitude:n+1}}
    fn preparar()->CatalogoSinais{
        let mut c=CatalogoSinais::novo();
        for n in 1..10{let Sinal::Ida(ida)=c.registrar_incidencia(17,2,i(n),RegiaoFuncional(4)).unwrap()else{panic!()};
            c.registrar_spi_observado(9,n,ida,t((1u128<<70)+50),30+n,RegiaoFuncional(4)).unwrap();}
        c
    }
    fn continuar(mut c:CatalogoSinais)->Vec<u8>{
        let Sinal::Ida(ida)=c.registrar_incidencia(17,2,i(3),RegiaoFuncional(4)).unwrap()else{panic!()};
        assert_eq!(c.dados(Sinal::Ida(ida)).unwrap().fonte,i(3).fonte);
        assert!(c.registrar_spi_observado(9,3,ida,t(10),1,RegiaoFuncional(4)).is_err());
        let a=c.registrar_spi_observado(10,19,ida,t((1u128<<70)+100),7,RegiaoFuncional(4)).unwrap();
        let x=c.marca_local(a,RegiaoFuncional(4),t((1u128<<70)+101)).unwrap();
        assert_eq!((x.id.origem,x.magnitude,x.fonte),(OrigemPcrt::Uint(10),7,t((1u128<<70)+100)));
        assert!(c.marca_local(a,RegiaoFuncional(3),t((1u128<<70)+101)).is_err());
        let s=c.registrar_incidencia(17,2,i(10),RegiaoFuncional(4)).unwrap();
        assert_eq!(c.dados(s).unwrap().fonte,i(10).fonte);c.checkpoint(L).unwrap()
    }
    #[test]
    fn s464_checkpoint_catalogo(){
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);
        if modo=="retomar"{let p=pasta.unwrap();let x=std::fs::read(p.join("agenda.bin")).unwrap();
            assert_eq!(continuar(CatalogoSinais::retomar(&x,L,100).unwrap()),std::fs::read(p.join("continuo.bin")).unwrap());
            println!("S464 catálogo retomado sem alterar fonte, região ou magnitude");return;}
        let c=preparar();let x=c.checkpoint(L).unwrap();
        for n in 0..x.len(){assert!(CatalogoSinais::retomar(&x[..n],L,100).is_none());}
        let r=CatalogoSinais::retomar(&x,L,100).unwrap();assert_eq!(r.checkpoint(L).unwrap(),x);
        assert_eq!(r.dados,c.dados);assert_eq!(r.origens,c.origens);
        let esperado=continuar(c);assert_eq!(continuar(r),esperado);
        if modo=="produzir"{let p=pasta.unwrap();std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("agenda.bin"),x).unwrap();std::fs::write(p.join("continuo.bin"),esperado).unwrap();}
        println!("S464 catálogo de SPP/SPI: todos metadados preservados sem reemissão");
    }
}
