//! S201: relógio de um avanço local previamente guardado.
//! A direção é DADO, não é proposta de guiamento. Cada passo
//! primitivo de centro inteiro tem norma 1, sqrt(2) ou sqrt(3) pm.
//! O bloco refina apenas a observação; não soma durações arredondadas.
use crate::{Instante,Duracao,Voxel,espaco::influencia::VelocidadeLimite};
use super::{upro_tempo::{LimitesComprimento,ErroTempoUpro},upro_crescimento_tempo::{FS_PM_BASAL,FS_PM_MAIS_RAPIDO}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAvanco{Direcao,Capacidade,AntesInicio,Tempo(ErroTempoUpro)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultadoEncontro{Ponta{instante:Instante,voxel:Voxel,passo:u64},ReavaliarNaFronteira{instante:Instante}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DirecaoLocal([i8;3]);
impl DirecaoLocal{
    pub fn nova(d:[i8;3])->Result<Self,ErroAvanco>{if d==[0;3]||d.iter().any(|v|!(-1..=1).contains(v)){return Err(ErroAvanco::Direcao);}Ok(Self(d))}
    pub fn componentes(self)->[i8;3]{self.0}
    pub fn norma2(self)->u128{self.0.iter().map(|&v|u128::from(v.unsigned_abs()).pow(2)).sum()}
    pub fn ponto(self,a:Voxel,k:u64)->Result<Voxel,ErroAvanco>{
        let x=self.0.map(|v|i64::try_from(i128::from(v)*i128::from(k)));
        a.deslocar(x[0].map_err(|_|ErroAvanco::Capacidade)?,x[1].map_err(|_|ErroAvanco::Capacidade)?,x[2].map_err(|_|ErroAvanco::Capacidade)?).ok_or(ErroAvanco::Capacidade)
    }
    fn quadrado(self,k:u64)->Result<u128,ErroAvanco>{u128::from(k).checked_pow(2).and_then(|x|x.checked_mul(self.norma2())).ok_or(ErroAvanco::Capacidade)}
}
/// Comprimentos prefixo independentes: um começa na raiz para
/// condução; outro no início da época de velocidade de crescimento.
/// O trecho ativo só inclui a quantidade de passos já guardada.
#[derive(Clone,Debug)]
pub struct AvancoLocalGuardado{
    origem:Voxel,direcao:DirecaoLocal,passos:u64,epoca:Instante,
    crescimento:LimitesComprimento,conducao:LimitesComprimento,v:VelocidadeLimite,
}
impl AvancoLocalGuardado{
    pub(crate) fn novo(origem:Voxel,direcao:DirecaoLocal,passos:u64,epoca:Instante,crescimento:LimitesComprimento,conducao:LimitesComprimento,fs_pm:u128)->Result<Self,ErroAvanco>{
        if passos==0||!(FS_PM_MAIS_RAPIDO..=FS_PM_BASAL).contains(&fs_pm){return Err(ErroAvanco::Direcao);}
        let v=VelocidadeLimite::nova(1,u64::try_from(fs_pm).map_err(|_|ErroAvanco::Capacidade)?).map_err(|_|ErroAvanco::Capacidade)?;
        let a=Self{origem,direcao,passos,epoca,crescimento,conducao,v};a.nascimento(passos)?;a.direcao.ponto(origem,passos)?;Ok(a)
    }
    pub fn inicio(&self)->Result<Instante,ErroAvanco>{self.nascimento(0)}
    pub fn fim(&self)->Result<Instante,ErroAvanco>{self.nascimento(self.passos)}
    pub fn origem(&self)->Voxel{self.origem}
    pub fn passos(&self)->u64{self.passos}
    pub fn direcao(&self)->DirecaoLocal{self.direcao}
    pub fn posicao(&self,k:u64)->Result<Voxel,ErroAvanco>{
        if k>self.passos{return Err(ErroAvanco::Direcao);}
        self.direcao.ponto(self.origem,k)
    }
    pub fn nascimento(&self,k:u64)->Result<Instante,ErroAvanco>{
        if k>self.passos{return Err(ErroAvanco::Direcao);}
        let d=self.crescimento.atraso_com(&[self.direcao.quadrado(k)?],self.v).map_err(ErroAvanco::Tempo)?.duracao;
        self.epoca.somar(d).ok_or(ErroAvanco::Capacidade)
    }
    pub fn chegada(&self,fonte:Instante,k:u64)->Result<Instante,ErroAvanco>{
        if k>self.passos{return Err(ErroAvanco::Direcao);}
        let d=self.conducao.atraso_com(&[self.direcao.quadrado(k)?],VelocidadeLimite::CONDUCAO_UPRO).map_err(ErroAvanco::Tempo)?.duracao;
        fonte.somar(d).ok_or(ErroAvanco::Capacidade)
    }
    pub fn ponta_em(&self,t:Instante)->Result<u64,ErroAvanco>{
        if t<self.nascimento(0)?{return Err(ErroAvanco::AntesInicio);}
        let (mut l,mut h)=(0,self.passos);
        while l<h{let m=l+(h-l)/2+(h-l)%2;if self.nascimento(m)?<=t{l=m;}else{h=m-1;}}Ok(l)
    }
    /// Não inventar que a ponta fica parada depois do horizonte
    /// guardado: fronteira de crescimento exige nova preparação.
    pub fn encontro(&self,fonte:Instante)->Result<ResultadoEncontro,ErroAvanco>{
        let fim=self.nascimento(self.passos)?;
        if self.chegada(fonte,0)?<self.nascimento(0)?{return Err(ErroAvanco::AntesInicio);}
        let(mut l,mut h)=(0,self.passos);
        while l<h{
            let m=l+(h-l)/2;
            if self.chegada(fonte,m)?<self.nascimento(m+1)?{h=m;}else{l=m+1;}
        }
        let t=self.chegada(fonte,l)?;
        if l==self.passos||t>=fim{return Ok(ResultadoEncontro::ReavaliarNaFronteira{instante:fim});}
        if self.ponta_em(t)?!=l{return Err(ErroAvanco::AntesInicio);}
        Ok(ResultadoEncontro::Ponta{instante:t,voxel:self.direcao.ponto(self.origem,l)?,passo:l})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s201_relogio_angular_sem_arredondar_bloco_e_fronteira(){
        let o=Voxel::novo(0,0,0);let mut n=0;
        for d in [[1,0,0],[1,1,0],[1,-1,1]]{
            let dir=DirecaoLocal::nova(d).unwrap();
            let cp=LimitesComprimento::novo(&[37_000u128.pow(2)]);let cr=LimitesComprimento::novo(&[]);
            let epoca=Instante::de_femtossegundos(1_000_000_000);
            let a=AvancoLocalGuardado::novo(o,dir,100,epoca,cr.clone(),cp.clone(),FS_PM_BASAL).unwrap();
            let b=AvancoLocalGuardado::novo(dir.ponto(o,37).unwrap(),dir,63,epoca,cr.com_prefixo(&[dir.quadrado(37).unwrap()]),cp.com_prefixo(&[dir.quadrado(37).unwrap()]),FS_PM_BASAL).unwrap();
            for k in 0..=63{assert_eq!(a.nascimento(37+k).unwrap(),b.nascimento(k).unwrap());assert_eq!(a.chegada(Instante::ZERO,37+k).unwrap(),b.chegada(Instante::ZERO,k).unwrap());}
            let atraso=a.chegada(Instante::ZERO,0).unwrap().femtossegundos();
            for k in 0..=100{
                let fonte=Instante::de_femtossegundos(a.nascimento(k).unwrap().femtossegundos()-atraso);
                let esperado=(0..100).find(|&k|a.chegada(fonte,k).unwrap()<a.nascimento(k+1).unwrap());
                let e=a.encontro(fonte).unwrap();
                match esperado{
                    Some(k)=>assert_eq!(e,ResultadoEncontro::Ponta{instante:a.chegada(fonte,k).unwrap(),voxel:dir.ponto(o,k).unwrap(),passo:k}),
                    None=>assert_eq!(e,ResultadoEncontro::ReavaliarNaFronteira{instante:a.nascimento(100).unwrap()}),
                }n+=1;
            }
        }
        println!("S201 encontros={} geometria axial/diagonal e partição não alteram tempo; fronteira exige novo trecho",n);
    }
}

/// S478: relógio de avanço guarda os limites de comprimento,
/// não a soma de atrasos já arredondados. Crescimento e condução
/// continuam dois caches distintos, com precisão explicitada.
impl AvancoLocalGuardado{
    pub(crate) fn checkpoint(&self)->Option<Vec<u8>>{
        let mut b=b"V21AVN01".to_vec();
        for x in [self.origem.x,self.origem.y,self.origem.z]{b.extend(x.to_le_bytes());}
        for x in self.direcao.componentes(){b.push(x as u8);}
        b.extend(self.passos.to_le_bytes());b.extend(self.epoca.femtossegundos().to_le_bytes());
        let(n,d)=self.v.razao_pm_fs();if n!=1{return None;}b.extend(d.to_le_bytes());
        for l in [&self.crescimento,&self.conducao]{
            b.push(u8::try_from(l.intervalos().len()).ok()?);
            for &(bits,a,z) in l.intervalos(){b.extend(bits.to_le_bytes());b.extend(a.to_le_bytes());b.extend(z.to_le_bytes());}
        }Some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8])->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21AVN01"{return None;}
        let origem=Voxel::novo(l.i64()?,l.i64()?,l.i64()?);let direcao=DirecaoLocal::nova([l.u8()? as i8,l.u8()? as i8,l.u8()? as i8]).ok()?;
        let passos=l.u64()?;let epoca=l.instante()?;let fs_pm=u128::from(l.u64()?);
        let mut compr=||->Option<LimitesComprimento>{
            let n=l.u8()?;if n==0||n>7{return None;}let mut e=vec![];
            for _ in 0..n{let b=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);let a=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let z=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);e.push((b,a,z));}
            LimitesComprimento::de_intervalos(e).ok()
        };
        let crescimento=compr()?;let conducao=compr()?;if !l.fim(){return None;}
        Self::novo(origem,direcao,passos,epoca,crescimento,conducao,fs_pm).ok()
    }
}
#[cfg(test)]
mod checkpoint_avanco{
    use super::*;
    fn preparar()->AvancoLocalGuardado{
        let a=Voxel::novo(-91,23,7);let dir=DirecaoLocal::nova([1,-1,1]).unwrap();
        AvancoLocalGuardado::novo(a,dir,200,Instante::de_femtossegundos(1u128<<70),
            LimitesComprimento::novo(&[2,3,37]),LimitesComprimento::novo(&[37_000u128.pow(2),2,3,37]),FS_PM_MAIS_RAPIDO).unwrap()
    }
    fn continuar(a:AvancoLocalGuardado)->Vec<u8>{
        let mut b=vec![];let ini=a.inicio().unwrap();let fim=a.fim().unwrap();
        for k in 0..=a.passos(){let t=a.nascimento(k).unwrap();assert_eq!(a.ponta_em(t).unwrap(),k);
            if k>0{assert_eq!(a.ponta_em(Instante::de_femtossegundos(t.femtossegundos()-1)).unwrap(),k-1);}
            let v=a.posicao(k).unwrap();for x in [v.x,v.y,v.z]{b.extend(x.to_le_bytes());}
            b.extend(t.femtossegundos().to_le_bytes());b.extend(a.chegada(ini,k).unwrap().femtossegundos().to_le_bytes());
        }b.extend(fim.femtossegundos().to_le_bytes());b.extend(a.checkpoint().unwrap());b
    }
    #[test]
    fn s478_checkpoint_avanco(){
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);
        if modo=="retomar"{let p=pasta.unwrap();let d=std::fs::read(p.join("agenda.bin")).unwrap();assert_eq!(continuar(AvancoLocalGuardado::restaurar_checkpoint(&d).unwrap()),std::fs::read(p.join("continuo.bin")).unwrap());println!("S478 avanço retomado: dois relógios e 201 posições idênticos");return;}
        let a=preparar();let d=a.checkpoint().unwrap();for i in 0..d.len(){assert!(AvancoLocalGuardado::restaurar_checkpoint(&d[..i]).is_none());}
        let r=AvancoLocalGuardado::restaurar_checkpoint(&d).unwrap();assert_eq!(r.checkpoint().unwrap(),d);
        let c=continuar(a);assert_eq!(continuar(r),c);
        if modo=="produzir"{let p=pasta.unwrap();std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("agenda.bin"),d).unwrap();std::fs::write(p.join("continuo.bin"),c).unwrap();}
        println!("S478 relógios distintos, direção e limites de comprimento preservados");
    }
}
