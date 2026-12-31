//! S132: porta candidata do reflexo bilateral V18 (cena.nivel_reflexo
//! e coclea.atenuacao_reflexo). Estado contínuo e propriedades de
//! hardware registradas. Entrada é pressão acústica ANTES do microfone,
//! não uma incidência nem autoridade sobre representação.
use std::collections::VecDeque;
#[derive(Clone,Copy,Debug)]
pub struct FaixaReflexo{pub max_db:f64,pub atraso_db:f64,pub inclinacao:f64}
#[derive(Clone,Debug)]
pub struct HardwareReflexo{
    pub janela:usize,pub p_ref:f64,pub alpha_subida:f64,pub alpha_descida:f64,pub limiar:f64,
    pub faixas:Vec<FaixaReflexo>,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroReflexo{Invalido,Capacidade,Bloqueado}
struct Ouvido{total:f64,historico:VecDeque<f64>}
pub struct ReflexoV18{hw:HardwareReflexo,ouvidos:Vec<Ouvido>,y:Option<f64>,bloqueado:bool}
impl ReflexoV18{
    pub fn novo(hw:HardwareReflexo,ouvidos:usize)->Result<Self,ErroReflexo>{
        if hw.janela==0||ouvidos==0||hw.faixas.len()!=64||!hw.p_ref.is_finite()||hw.p_ref<=0.0
            ||[hw.alpha_subida,hw.alpha_descida].iter().any(|x|!x.is_finite()||*x<0.0||*x>1.0)
            ||!hw.limiar.is_finite()||hw.faixas.iter().any(|f|!f.max_db.is_finite()||!f.atraso_db.is_finite()||!f.inclinacao.is_finite()){
            return Err(ErroReflexo::Invalido);
        }
        let mut os=Vec::new();
        for _ in 0..ouvidos{
            let mut q=VecDeque::new();q.try_reserve_exact(hw.janela.checked_add(1).ok_or(ErroReflexo::Capacidade)?).map_err(|_|ErroReflexo::Capacidade)?;q.push_back(0.0);
            os.push(Ouvido{total:0.0,historico:q});
        }
        Ok(Self{hw,ouvidos:os,y:None,bloqueado:false})
    }
    /// S193: prefixos acumulados, fila e estado do reflexo íntegros.
    pub(crate) fn estado_bits(&self)->Vec<u64>{
        let mut ret=vec![u64::from(self.y.is_some()),self.y.unwrap_or(0.0).to_bits()];
        for o in &self.ouvidos{ret.push(o.total.to_bits());ret.push(o.historico.len() as u64);ret.extend(o.historico.iter().map(|x|x.to_bits()));}ret
    }
    fn executar(&mut self,pressao:&[Vec<f64>])->Result<(Vec<f64>,Vec<Vec<f64>>),ErroReflexo>{
        if pressao.len()!=self.ouvidos.len()||pressao.is_empty(){return Err(ErroReflexo::Invalido);}
        let n=pressao[0].len();
        if pressao.iter().any(|o|o.len()!=n||o.iter().any(|x|!x.is_finite())){return Err(ErroReflexo::Invalido);}
        let mut nivel=Vec::with_capacity(n);
        for i in 0..n{
            let mut best=0.0f64;
            for (o,x) in self.ouvidos.iter_mut().zip(pressao){
                let v=x[i];
                o.total+=v*v;
                if o.historico.len()>self.hw.janela{o.historico.pop_front();}
                let anterior=*o.historico.front().unwrap();
                let rms=((o.total-anterior).max(0.0)/self.hw.janela as f64).sqrt();
                o.historico.push_back(o.total);
                best=best.max(rms);
            }
            let l=20.0*(best/self.hw.p_ref+1e-12).log10();
            let y=self.y.unwrap_or(l);
            let a=if l>y{self.hw.alpha_subida}else{self.hw.alpha_descida};
            let y=a*y+(1.0-a)*l;
            if !y.is_finite(){return Err(ErroReflexo::Invalido);}
            self.y=Some(y);nivel.push(y);
        }
        let aten=self.hw.faixas.iter().map(|f|nivel.iter().map(|&l|
            (f.inclinacao*(l-self.hw.limiar-f.atraso_db).max(0.0)).min(f.max_db)
        ).collect()).collect();
        Ok((nivel,aten))
    }
    pub fn processar(&mut self,pressao:&[Vec<f64>])->Result<(Vec<f64>,Vec<Vec<f64>>),ErroReflexo>{
        if self.bloqueado{return Err(ErroReflexo::Bloqueado);}
        match self.executar(pressao){Ok(r)=>Ok(r),Err(e)=>{self.bloqueado=true;Err(e)}}
    }
}

impl ReflexoV18{
    pub(crate) fn hardware_checkpoint(&self)->Vec<u64>{
        let h=&self.hw;let mut v=vec![h.janela as u64,self.ouvidos.len() as u64,h.p_ref.to_bits(),h.alpha_subida.to_bits(),h.alpha_descida.to_bits(),h.limiar.to_bits(),h.faixas.len() as u64];
        for f in &h.faixas{v.extend([f.max_db.to_bits(),f.atraso_db.to_bits(),f.inclinacao.to_bits()]);}v
    }
    pub(crate) fn checkpoint(&self)->Option<Vec<u64>>{(!self.bloqueado).then(||self.estado_bits())}
    pub(crate) fn restaurar_checkpoint(&mut self,d:&[u64])->Option<()>{
        if self.bloqueado{return None;}let mut it=d.iter().copied();
        let y=match it.next()?{0=>{if it.next()?!=0{return None;}None},1=>Some(f64::from_bits(it.next()?)),_=>return None};
        if y.is_some_and(|x|!x.is_finite()){return None;}
        let mut novos=Vec::new();
        for _ in &self.ouvidos{
            let total=f64::from_bits(it.next()?);let n=usize::try_from(it.next()?).ok()?;
            if !total.is_finite()||total<0.0||n==0||n>self.hw.janela.checked_add(1)?{return None;}
            let mut historico=VecDeque::new();for _ in 0..n{let x=f64::from_bits(it.next()?);if !x.is_finite()||x<0.0||historico.back().is_some_and(|&p|p>x){return None;}historico.push_back(x);}
            if historico.back()?.to_bits()!=total.to_bits(){return None;}novos.push(Ouvido{total,historico});
        }if it.next().is_some(){return None;}self.ouvidos=novos;self.y=y;Some(())
    }
}
