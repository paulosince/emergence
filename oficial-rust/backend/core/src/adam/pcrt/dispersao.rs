//! S184: pacote candidato SPP/SPI. D=0,32µm²/ms e raio 2µm,
//! disponibilidade 5ms: proxies NB aprovados, não identidade química.
//! r²=6Dt é escala característica RMS, não frente molecular medida.
//! A região de influência não é meio de propagação.
use crate::{Voxel,Instante,Duracao,medidas::DistanciaEntreVoxels};
use crate::adam::sdom::{ustr_encaminhamento::{Ida,Sinal},parametros::VIDA_MARCA};
pub const RAIO_OPERACIONAL_PM:u128=2_000_000;
pub const DISPONIBILIDADE:Duracao=Duracao::de_femtossegundos(5_000_000_000_000);
pub const D_NUM_PM2_FS:u128=8; // 0,32µm²/ms = 8/25 pm²/fs
pub const D_DEN_PM2_FS:u128=25;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum SinalPlasticidade{Propagacao(Ida),Integracao{uint:u64,emissao:u64,responde_a:Ida}}
impl From<Sinal> for SinalPlasticidade{
    fn from(s:Sinal)->Self{match s{Sinal::Ida(x)=>Self::Propagacao(x),Sinal::Volta{uint,emissao,responde_a}=>Self::Integracao{uint,emissao,responde_a}}}
}
impl From<SinalPlasticidade> for Sinal{
    fn from(s:SinalPlasticidade)->Self{match s{SinalPlasticidade::Propagacao(x)=>Self::Ida(x),SinalPlasticidade::Integracao{uint,emissao,responde_a}=>Self::Volta{uint,emissao,responde_a}}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroDispersao{Face,MarcaExpirada,Causalidade,Capacidade,Magnitude,Trajeto}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceMaterial{pub corpo:Voxel,pub exterior:Voxel}
impl FaceMaterial{
    pub fn nova(corpo:Voxel,exterior:Voxel)->Result<Self,ErroDispersao>{
        let d=u128::from(corpo.x.abs_diff(exterior.x))+u128::from(corpo.y.abs_diff(exterior.y))+u128::from(corpo.z.abs_diff(exterior.z));
        if d!=1{return Err(ErroDispersao::Face);}Ok(Self{corpo,exterior})
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PacotePlasticidade{pub sinal:SinalPlasticidade,pub marca_fonte:Instante,pub liberado:Instante,pub magnitude:u64,pub face:FaceMaterial}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RecepcaoPossivel{pub pacote:PacotePlasticidade,pub receptor:FaceMaterial,pub quantum_caracteristico:Instante,pub distancia2_pm:u128}
pub fn atraso_caracteristico(d2:u128)->Result<Option<Duracao>,ErroDispersao>{
    if d2>RAIO_OPERACIONAL_PM*RAIO_OPERACIONAL_PM{return Ok(None);}
    let n=d2.checked_mul(D_DEN_PM2_FS).ok_or(ErroDispersao::Capacidade)?;
    let d=6*D_NUM_PM2_FS;let t=n/d+u128::from(n%d!=0);Ok(Some(Duracao::de_femtossegundos(t)))
}
impl PacotePlasticidade{
    /// Marca da fonte independente da liberação, sem alvo.
    pub fn novo(sinal:SinalPlasticidade,marca_fonte:Instante,liberado:Instante,magnitude:u64,face:FaceMaterial)->Result<Self,ErroDispersao>{
        FaceMaterial::nova(face.corpo,face.exterior)?;
        if magnitude==0{return Err(ErroDispersao::Magnitude);}
        if liberado<marca_fonte{return Err(ErroDispersao::Causalidade);}
        let fim=marca_fonte.somar(VIDA_MARCA).ok_or(ErroDispersao::Capacidade)?;
        if liberado>=fim{return Err(ErroDispersao::MarcaExpirada);}
        Ok(Self{sinal,marca_fonte,liberado,magnitude,face})
    }
    /// Proposta para receptor localizado pelo mecanismo físico.
    /// NÃO autoriza atravessar matéria, nem declara concentração ou
    /// recepção efetiva: faces e caminho extracelular ainda requerem prova.
    pub fn propor_recepcao(&self,receptor:FaceMaterial)->Result<Option<RecepcaoPossivel>,ErroDispersao>{
        FaceMaterial::nova(self.face.corpo,self.face.exterior)?;FaceMaterial::nova(receptor.corpo,receptor.exterior)?;
        let d=DistanciaEntreVoxels::medir(self.face.exterior,receptor.exterior).ok_or(ErroDispersao::Capacidade)?.quadrado_pm2();
        let Some(dt)=atraso_caracteristico(d)?else{return Ok(None);};
        if dt>=DISPONIBILIDADE{return Ok(None);}
        let t=self.liberado.somar(dt).ok_or(ErroDispersao::Capacidade)?;
        if t>=self.marca_fonte.somar(VIDA_MARCA).ok_or(ErroDispersao::Capacidade)?{return Ok(None);}
        Ok(Some(RecepcaoPossivel{pacote:*self,receptor,quantum_caracteristico:t,distancia2_pm:d}))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s184_difusao_caracteristica_e_marca_separadas(){
        let t=|fs|Instante::de_femtossegundos(fs);let f=FaceMaterial::nova(Voxel::novo(-1,0,0),Voxel::novo(0,0,0)).unwrap();
        let id=Ida{upro:1,ramo:2,emissao:3};
        let s=PacotePlasticidade::novo(SinalPlasticidade::Propagacao(id),t(0),t(10),3,f).unwrap();
        let r=|x|FaceMaterial::nova(Voxel::novo(x+1,0,0),Voxel::novo(x,0,0)).unwrap();
        let a=s.propor_recepcao(r(1_000_000)).unwrap().unwrap();
        let b=s.propor_recepcao(r(2_000_000)).unwrap().unwrap();
        assert_eq!(a.quantum_caracteristico,t(520_833_333_344));assert_eq!(b.quantum_caracteristico,t(2_083_333_333_344));
        assert!(s.propor_recepcao(r(2_000_001)).unwrap().is_none());assert_eq!(b.pacote.magnitude,3);
        let volta=SinalPlasticidade::Integracao{uint:9,emissao:2,responde_a:id};assert_eq!(SinalPlasticidade::from(Sinal::from(volta)),volta);
        let fim=t(VIDA_MARCA.femtossegundos());
        let tarde=PacotePlasticidade::novo(volta,t(0),t(fim.femtossegundos()-1),1,f).unwrap();
        assert!(tarde.propor_recepcao(r(1)).unwrap().is_none());
        println!("S184 raio=2µm D=8/25 pm²/fs disponibilidade=5ms, marca 24h independente; propostas não são recepções");
    }
}
