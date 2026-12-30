//! S132: formato de calibração/hardware da V18 com valores binários
//! congelados e verificáveis. Carregar dados não é executar transdução
//! Python. O processamento de pressão, filtros e emissão fica em Rust.
use super::{coclea_v18::{FaixaHardware,HardwareCoclea},reflexo_v18::{FaixaReflexo,HardwareReflexo},
    motor_v18::{Calibracao,Ponto}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroHardware{Formato,Incompleto,Quantidade}
pub(crate) struct Leitor<'a>{dados:&'a[u8],i:usize}
impl<'a> Leitor<'a>{
    pub(crate) fn novo(dados:&'a[u8])->Self{Self{dados,i:0}}
    pub(crate) fn bytes<const N:usize>(&mut self)->Result<[u8;N],ErroHardware>{
        let fim=self.i.checked_add(N).ok_or(ErroHardware::Incompleto)?;
        let b=self.dados.get(self.i..fim).ok_or(ErroHardware::Incompleto)?;
        self.i=fim;Ok(b.try_into().map_err(|_|ErroHardware::Incompleto)?)
    }
    pub(crate) fn u32(&mut self)->Result<u32,ErroHardware>{Ok(u32::from_le_bytes(self.bytes()?))}
    pub(crate) fn u64(&mut self)->Result<u64,ErroHardware>{Ok(u64::from_le_bytes(self.bytes()?))}
    pub(crate) fn f64(&mut self)->Result<f64,ErroHardware>{Ok(f64::from_bits(self.u64()?))}
    pub(crate) fn u8(&mut self)->Result<u8,ErroHardware>{Ok(self.bytes::<1>()?[0])}
    pub(crate) fn fim(&self)->bool{self.i==self.dados.len()}
    pub(crate) fn f64s(&mut self,n:usize)->Result<Vec<f64>,ErroHardware>{
        if n>self.dados.len().saturating_sub(self.i)/8{return Err(ErroHardware::Incompleto);}
        (0..n).map(|_|self.f64()).collect()
    }
}
#[derive(Clone,Debug)]
pub struct HardwareAuditivoV18{pub coclea:HardwareCoclea,pub reflexo:HardwareReflexo}
impl HardwareAuditivoV18{
    pub(crate) fn ler_prefixo(l:&mut Leitor<'_>)->Result<Self,ErroHardware>{
        if &l.bytes::<8>()?!=b"V18FIL01"{return Err(ErroHardware::Formato);}
        let bandas=l.u32()? as usize;let ns=l.u32()? as usize;
        if bandas!=64||ns==0||ns>64{return Err(ErroHardware::Quantidade);}
        let mut sos=Vec::with_capacity(ns);
        for _ in 0..ns{sos.push([l.f64()?,l.f64()?,l.f64()?,l.f64()?,l.f64()?,l.f64()?]);}
        let mut faixas=Vec::with_capacity(bandas);
        for _ in 0..bandas{
            let centro_hz=l.f64()?;let kappa=l.f64()?;let n=l.u32()? as usize;
            let fir=l.f64s(n)?;if n==0{return Err(ErroHardware::Quantidade);}
            faixas.push(FaixaHardware{centro_hz,kappa,fir});
        }
        let janela=l.u32()? as usize;let p_ref=l.f64()?;let alpha_subida=l.f64()?;let alpha_descida=l.f64()?;let limiar=l.f64()?;
        let mut rf=Vec::with_capacity(bandas);
        for _ in 0..bandas{rf.push(FaixaReflexo{max_db:l.f64()?,atraso_db:l.f64()?,inclinacao:l.f64()?});}
        Ok(Self{coclea:HardwareCoclea{faixas,sos},reflexo:HardwareReflexo{janela,p_ref,alpha_subida,alpha_descida,limiar,faixas:rf}})
    }
    pub fn ler(dados:&[u8])->Result<Self,ErroHardware>{
        let mut l=Leitor::novo(dados);let r=Self::ler_prefixo(&mut l)?;
        if !l.fim(){return Err(ErroHardware::Formato);}Ok(r)
    }
}
#[derive(Clone,Debug)]
pub struct HardwareBordaV18{pub pontos:Vec<Vec<Ponto>>,pub calibracao:Calibracao}
impl HardwareBordaV18{
    pub(crate) fn ler_prefixo(l:&mut Leitor<'_>,fixture:bool)->Result<Self,ErroHardware>{
        let tag=if fixture{b"V18BOR01"}else{b"V18HWB01"};
        if &l.bytes::<8>()?!=tag{return Err(ErroHardware::Formato);}
        let calibracao=Calibracao{u:l.f64()?,emax:l.f64()?,tc_u:l.f64()?,td_u:l.f64()?,m_u:l.f64()?,tc_u3:l.f64()?,tc_g:l.f64()?,td_g:l.f64()?,m_g:l.f64()?,f_g:l.f64()?,tau0_u:l.f64()?,ttau_u:l.f64()?,dtau_u:l.f64()?};
        let bandas=l.u32()?;
        if bandas!=64{return Err(ErroHardware::Quantidade);}
        let mut pontos=Vec::new();
        for _ in 0..bandas{
            let n=l.u32()?;
            if n==0||n>445{return Err(ErroHardware::Quantidade);}
            let mut p=Vec::new();
            for _ in 0..n{p.push(Ponto{theta:l.f64()?,area:l.u8()?,refr:l.f64()?});}
            pontos.push(p);
        }
        if pontos.iter().map(Vec::len).sum::<usize>()!=21731{return Err(ErroHardware::Quantidade);}
        Ok(Self{pontos,calibracao})
    }
    pub fn ler(dados:&[u8])->Result<Self,ErroHardware>{
        let mut l=Leitor::novo(dados);let r=Self::ler_prefixo(&mut l,false)?;
        if !l.fim(){return Err(ErroHardware::Formato);}Ok(r)
    }
}
