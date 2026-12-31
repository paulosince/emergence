//! S132: processamento causal da cóclea V18 em Rust, com hardware
//! congelado a partir dos coeficientes da referência original.
//! Convolução direta candidata: não presumir equivalência numérica à
//! oaconvolve (FFT/overlap-add) histórica. Coeficientes são dados físicos
//! explicitamente registrados, não extraídos de respostas desejadas.
#[derive(Clone,Debug)]
pub struct FaixaHardware{pub centro_hz:f64,pub fir:Vec<f64>,pub kappa:f64}
#[derive(Clone,Debug)]
pub struct HardwareCoclea{pub faixas:Vec<FaixaHardware>,pub sos:Vec<[f64;6]>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCoclea{DadosInvalidos,Capacidade,Bloqueada}
pub struct CocleaContinua{
    hw:HardwareCoclea,hist:Vec<f64>,zi:Vec<Vec<[f64;2]>>,bloqueada:bool,
}
impl CocleaContinua{
    pub fn nova(hw:HardwareCoclea)->Result<Self,ErroCoclea>{
        if hw.faixas.len()!=64||hw.sos.is_empty()
            ||hw.faixas.iter().any(|f|!f.centro_hz.is_finite()||f.centro_hz<=0.0||!f.kappa.is_finite()||f.kappa<=0.0||f.fir.is_empty()||f.fir.iter().any(|x|!x.is_finite()))
            ||hw.sos.iter().any(|s|s[3]!=1.0||s.iter().any(|x|!x.is_finite())){
            return Err(ErroCoclea::DadosInvalidos);
        }
        let h=hw.faixas.iter().map(|f|f.fir.len()).max().unwrap();
        let zi=vec![vec![[0.0;2];hw.sos.len()];hw.faixas.len()];
        Ok(Self{hw,hist:vec![0.0;h],zi,bloqueada:false})
    }
    /// S193: estado completo relevante ao próximo bloco. Igualdade
    /// BIT A BIT, não tolerância, para demonstrar ciclo de repouso.
    pub(crate) fn estado_bits(&self)->Vec<u64>{
        self.hist.iter().map(|x|x.to_bits()).chain(self.zi.iter().flatten().flatten().map(|x|x.to_bits())).collect()
    }
    fn executar(&mut self,pressao:&[f64],atenuacao:&[Vec<f64>])->Result<Vec<Vec<f64>>,ErroCoclea>{
        self.executar_impl(pressao,atenuacao,true)
    }
    fn executar_impl(&mut self,pressao:&[f64],atenuacao:&[Vec<f64>],otimizar_zero:bool)->Result<Vec<Vec<f64>>,ErroCoclea>{
        let n=pressao.len();
        if atenuacao.len()!=64||atenuacao.iter().any(|a|a.len()!=n||a.iter().any(|x|!x.is_finite()))||pressao.iter().any(|x|!x.is_finite()){
            return Err(ErroCoclea::DadosInvalidos);}
        let h=self.hist.len();
        let mut xx=self.hist.clone();
        xx.try_reserve_exact(n).map_err(|_|ErroCoclea::Capacidade)?;xx.extend_from_slice(pressao);
        // Com entrada/histórico inteiramente zero e coeficientes finitos,
        // todos os produtos da FIR são zeros assinados e a soma parte
        // de +0. Em IEEE round-to-nearest, resultado é +0. Não pular
        // SOS, reflexo nem reserva por mera ausência de som.
        let fir_zero=otimizar_zero&&xx.iter().all(|x|*x==0.0);
        let mut out=Vec::with_capacity(64);
        for (b,f) in self.hw.faixas.iter().enumerate(){
            let mut d=Vec::with_capacity(n);
            for i in 0..n{
                // Ordem de soma explícita da FIR causal. V18 SciPy usa
                // sobreposição FFT; esta porta precisa de prova diferencial.
                let mut y=0.0;
                if !fir_zero{for (j,k) in f.fir.iter().enumerate(){y+=xx[h+i-j]*k;}}
                y*=10.0f64.powf(-atenuacao[b][i]/20.0);
                y=y.max(0.0);
                // scipy.signal.sosfilt: forma direta II transposta, a0=1.
                for (sec,z) in self.hw.sos.iter().zip(self.zi[b].iter_mut()){
                    let v=sec[0]*y+z[0];
                    let z0=sec[1]*y-sec[4]*v+z[1];
                    let z1=sec[2]*y-sec[5]*v;
                    *z=[z0,z1];y=v;
                }
                let y=y/f.kappa;
                if !y.is_finite(){return Err(ErroCoclea::DadosInvalidos);}
                d.push(y);
            }
            out.push(d);
        }
        self.hist.clear();self.hist.extend_from_slice(&xx[xx.len()-h..]);
        Ok(out)
    }
    /// Recebe pressão efetiva no microfone e atenuação bilateral calculada
    /// pelo hardware de reflexo. Não alterar relógio ou pré-codificar posição.
    pub fn processar(&mut self,pressao:&[f64],atenuacao:&[Vec<f64>])->Result<Vec<Vec<f64>>,ErroCoclea>{
        if self.bloqueada{return Err(ErroCoclea::Bloqueada);}
        match self.executar(pressao,atenuacao){Ok(r)=>Ok(r),Err(e)=>{self.bloqueada=true;Err(e)}}
    }
}

#[cfg(test)]
mod tests_s193{
    use super::*;use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,Leitor};
    #[test]
    fn s193_fir_zero_igual_soma_literal(){
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap().coclea;
        let mut a=CocleaContinua::nova(hw.clone()).unwrap();let mut b=CocleaContinua::nova(hw).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let x=l.f64s(n).unwrap();let mut cont=0;
        for p in [&x[..256],&vec![0.0;16384][..],&vec![-0.0;512][..],&x[256..512]]{
            let at=vec![vec![0.0;p.len()];64];
            let aa=a.executar_impl(p,&at,true).unwrap();let bb=b.executar_impl(p,&at,false).unwrap();
            assert_eq!(a.estado_bits(),b.estado_bits());
            for (a,b) in aa.iter().flatten().zip(bb.iter().flatten()){assert_eq!(a.to_bits(),b.to_bits());cont+=1;}
        }
        println!("S193 FIR zero comparações={} e estados idênticos",cont);
    }
}

impl CocleaContinua{
    pub(crate) fn hardware_checkpoint(&self)->Vec<u64>{
        let h=&self.hw;let mut v=vec![h.faixas.len() as u64,h.sos.len() as u64];
        for s in &h.sos{v.extend(s.iter().map(|x|x.to_bits()));}
        for f in &h.faixas{v.extend([f.centro_hz.to_bits(),f.kappa.to_bits(),f.fir.len() as u64]);v.extend(f.fir.iter().map(|x|x.to_bits()));}v
    }
    pub(crate) fn checkpoint(&self)->Option<Vec<u64>>{(!self.bloqueada).then(||self.estado_bits())}
    pub(crate) fn restaurar_checkpoint(&mut self,d:&[u64])->Option<()>{
        if self.bloqueada||d.len()!=self.hist.len()+self.zi.iter().map(|z|2*z.len()).sum::<usize>()||d.iter().any(|&x|!f64::from_bits(x).is_finite()){return None;}
        let mut it=d.iter().map(|&x|f64::from_bits(x));
        for h in &mut self.hist{*h=it.next()?;}for z in self.zi.iter_mut().flatten().flatten(){*z=it.next()?;}Some(())
    }
}
