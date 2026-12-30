//! S131: porta literal das operações de toy-experiments/v18/borda/motor.py.
//! Ainda é hardware de referência com aritmética binária64/32 herdada.
//! Não se declara equivalência numérica até verificar todos os eventos.
//! Pré-porta Utrd e repasse virtual pós-reserva Upro são registrados
//! separadamente (V18 não constitui Upros físicas).
const FS:f64=48000.0;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Calibracao{
    pub u:f64,pub emax:f64,pub tc_u:f64,pub td_u:f64,pub m_u:f64,pub tc_u3:f64,
    pub tc_g:f64,pub td_g:f64,pub m_g:f64,pub f_g:f64,pub tau0_u:f64,pub ttau_u:f64,pub dtau_u:f64,
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Ponto{pub theta:f64,pub area:u8,pub refr:f64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Evento{
    pub ponto:u32,pub instante_bits:u64,
    /// None: emissão Utrd bloqueada pela refratariedade virtual de Upro.
    /// Some: magnitude binária32 da simulação de repasse V18.
    pub repasse_virtual_bits:Option<u32>,
}
#[derive(Debug,PartialEq,Eq)]
pub struct FaixaEventos{pub eventos:Vec<Evento>,pub contagem:[u64;4]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroBorda{Invalido,Descontinuidade,Capacidade,Bloqueada}
#[derive(Clone,Copy,Debug)]
struct Estado{acc:f64,last:i64,q:f64,s:f64,tau:f64,iu:i64,gq:f64,gs:f64,gt:f64,ps:f64}
#[derive(Clone,Debug)]
struct Faixa{pontos:Vec<Ponto>,estado:Vec<Estado>,cont:[u64;4]}
pub struct BordaV18{par:Calibracao,pg:[f64;6],faixas:Vec<Faixa>,proximo_i:i64,bloqueada:bool}
fn lambdas(q:f64,tc:f64,td:f64,m:f64)->[f64;6]{
    let a11=-1.0/tc;let a12=q/tc;let a21=1.0/(tc*m);let a22=-1.0/td-q/(tc*m);
    let tr=a11+a22;let det=a11*a22-a12*a21;
    let r=(tr*tr/4.0-det).sqrt();
    [a11,a12,a21,a22,tr/2.0+r,tr/2.0-r]
}
fn avancar(q:f64,s:f64,dt:f64,cap:f64,p:[f64;6])->(f64,f64){
    if dt<=0.0{return(q,s);}
    let [a11,a12,a21,a22,l1,l2]=p;
    let e1=(l1*dt).exp();let e2=(l2*dt).exp();
    let c0=(l1*e2-l2*e1)/(l1-l2);
    let c1=(e1-e2)/(l1-l2);
    let y0=q-cap;let y1=s-1.0;
    let z0=c0*y0+c1*(a11*y0+a12*y1);
    let z1=c0*y1+c1*(a21*y0+a22*y1);
    (cap+z0,1.0+z1)
}
fn passo_res(q:f64,s:f64,tau:f64,h:f64,par:&Calibracao,tau0:f64)->(f64,f64,f64){
    let p=lambdas(4.0,tau,par.td_u,par.m_u);
    let(q2,s2)=avancar(q,s,h,4.0,p);
    let t2=tau0+(tau-tau0)*(-h/par.ttau_u).exp()+par.dtau_u*(q2-q).max(0.0);
    (q2,s2,t2)
}
fn repouso(q:f64,s:f64,tau:f64,tau0:f64)->bool{(q-4.0).abs()<1e-9&&(s-1.0).abs()<1e-9&&(tau-tau0).abs()<1e-9}
fn avancar_res(mut q:f64,mut s:f64,mut tau:f64,gap:f64,p:&Calibracao,tau0:f64)->Result<(f64,f64,f64),ErroBorda>{
    if repouso(q,s,tau,tau0){return Ok((q,s,tau));}
    let n=(gap/0.5e-3).ceil();
    if !n.is_finite()||n<1.0||n>usize::MAX as f64{return Err(ErroBorda::Capacidade);}
    let h=gap/n;
    for _ in 0..n as usize{
        (q,s,tau)=passo_res(q,s,tau,h,p,tau0);
        if repouso(q,s,tau,tau0){break;}
    }
    Ok((q,s,tau))
}
fn inc_cont(c:&mut u64)->Result<(),ErroBorda>{*c=c.checked_add(1).ok_or(ErroBorda::Capacidade)?;Ok(())}
impl BordaV18{
    pub fn nova(tab:Vec<Vec<Ponto>>,par:Calibracao)->Result<Self,ErroBorda>{
        if tab.is_empty()||[par.u,par.tc_u,par.td_u,par.m_u,par.tc_u3,par.tc_g,par.td_g,par.m_g,par.tau0_u,par.ttau_u].iter().any(|x|!x.is_finite()||*x<=0.0)
            ||!par.emax.is_finite()||!par.f_g.is_finite()||par.f_g<0.0||par.f_g>1.0||!par.dtau_u.is_finite(){return Err(ErroBorda::Invalido);}
        let mut faixas=Vec::with_capacity(tab.len());
        for pontos in tab{
            if pontos.is_empty()||pontos.len()>u32::MAX as usize||pontos.windows(2).any(|p|p[0].theta>p[1].theta)
                ||pontos.iter().any(|p|!p.theta.is_finite()||p.theta<=0.0||!p.refr.is_finite()||p.refr<=0.0||p.area<1||p.area>3){return Err(ErroBorda::Invalido);}
            let estado=pontos.iter().map(|p|Estado{acc:0.0,last:-10,q:4.0,s:1.0,tau:if p.area==3{par.tc_u3}else{par.tau0_u},
                iu:0,gq:1.0,gs:1.0,gt:0.0,ps:-1.0}).collect();
            faixas.push(Faixa{pontos,estado,cont:[0;4]});
        }
        Ok(Self{par,pg:lambdas(1.0,par.tc_g,par.td_g,par.m_g),faixas,proximo_i:0,bloqueada:false})
    }
    pub fn capacidades(&self)->Vec<usize>{self.faixas.iter().map(|f|f.pontos.len()).collect()}
    fn executar(&mut self,d:&[Vec<f64>],t0:f64,cap:usize)->Result<Vec<FaixaEventos>,ErroBorda>{
        if d.len()!=self.faixas.len()||d.is_empty()||cap==0||!t0.is_finite()||t0<0.0{return Err(ErroBorda::Invalido);}
        let n=d[0].len();
        if d.iter().any(|x|x.len()!=n||x.iter().any(|v|!v.is_finite())){return Err(ErroBorda::Invalido);}
        let i0=(t0*FS).round_ties_even();
        if !i0.is_finite()||i0>=i64::MAX as f64||i0 as i64!=self.proximo_i{return Err(ErroBorda::Descontinuidade);}
        let fim=self.proximo_i.checked_add(i64::try_from(n).map_err(|_|ErroBorda::Capacidade)?).ok_or(ErroBorda::Capacidade)?;
        let dt=1.0/FS;let par=self.par;let mut out=Vec::with_capacity(d.len());
        for (b,comando) in d.iter().enumerate(){
            let faixa=&mut self.faixas[b];
            let mut kmax=0usize;let mut eventos=Vec::new();
            for(i,&x)in comando.iter().enumerate(){
                while kmax<faixa.pontos.len()&&faixa.pontos[kmax].theta<x{kmax+=1;}
                while kmax>0&&faixa.pontos[kmax-1].theta>=x{kmax-=1;}
                if kmax==0{continue;}
                let ti=t0+(i as f64)*dt;
                let ig=self.proximo_i+i as i64;
                for k in 0..kmax{
                    let p=faixa.pontos[k];let e=&mut faixa.estado[k];
                    if e.last!=ig-1{e.acc=0.0;}
                    e.last=ig;
                    let tau0=if p.area==3{par.tc_u3}else{par.tau0_u};
                    let gap=ig-e.iu;
                    let(mut q,mut s,mut tau)=(e.q,e.s,e.tau);
                    if gap==1{
                        let fl=(4.0*s-q)/tau;
                        q+=fl*dt;s+=((1.0-s)/par.td_u-fl/par.m_u)*dt;
                        tau+=((tau0-tau)/par.ttau_u+par.dtau_u*fl.max(0.0))*dt;
                    }else if gap>1{(q,s,tau)=avancar_res(q,s,tau,(gap as f64)*dt,&par,tau0)?;}
                    e.iu=ig;e.tau=tau;
                    let excesso=x/p.theta-1.0;
                    let sat=if par.emax<=0.0{excesso}else{par.emax*excesso/(par.emax+excesso)};
                    let inc=sat*dt*(q/4.0);
                    let a=e.acc+inc;
                    if a<par.u{e.acc=a;e.q=q;e.s=s;continue;}
                    let fr=(par.u-e.acc)/inc;
                    let t=ti-dt+fr*dt;
                    e.acc=0.0;
                    if q<1.0{e.q=q;e.s=s;inc_cont(&mut faixa.cont[3])?;continue;}
                    e.q=q-1.0;e.s=s;inc_cont(&mut faixa.cont[0])?;
                    if eventos.len()>=cap{return Err(ErroBorda::Capacidade);}
                    // Copia somente dados que a borda já determinou, sem
                    // alterar o cálculo ou os estados da V18.
                    if !t.is_finite(){return Err(ErroBorda::Invalido);}
                    if t-e.ps<p.refr{
                        inc_cont(&mut faixa.cont[2])?;
                        eventos.push(Evento{ponto:k as u32,instante_bits:t.to_bits(),repasse_virtual_bits:None});
                        continue;
                    }
                    let(gq,gs)=avancar(e.gq,e.gs,t-e.gt,1.0,self.pg);
                    e.gq=gq-par.f_g*gq;e.gs=gs;e.gt=t;e.ps=t;
                    inc_cont(&mut faixa.cont[1])?;
                    let m=gq as f32;
                    if !m.is_finite(){return Err(ErroBorda::Invalido);}
                    eventos.push(Evento{ponto:k as u32,instante_bits:t.to_bits(),repasse_virtual_bits:Some(m.to_bits())});
                }
            }
            out.push(FaixaEventos{eventos,contagem:faixa.cont});
        }
        self.proximo_i=fim;
        Ok(out)
    }
    /// O modelo original mantém estado entre trechos. Em erro explícito
    /// a instância fica bloqueada (não continuar como se a borda não falhou).
    pub fn rodar(&mut self,d:&[Vec<f64>],t0:f64,cap:usize)->Result<Vec<FaixaEventos>,ErroBorda>{
        if self.bloqueada{return Err(ErroBorda::Bloqueada);}
        match self.executar(d,t0,cap){Ok(v)=>Ok(v),Err(e)=>{self.bloqueada=true;Err(e)}}
    }
}
