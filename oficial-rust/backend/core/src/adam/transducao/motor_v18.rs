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
    /// None: emissão bloqueada na referência completa, ou repasse virtual
    /// não simulado no modo SomenteUtrd (o modo está no lote).
    /// Some: magnitude binária32 da simulação de repasse V18.
    pub repasse_virtual_bits:Option<u32>,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ModoBorda{ReferenciaCompleta,SomenteUtrd}
#[derive(Debug,PartialEq,Eq)]
pub struct FaixaEventos{pub modo:ModoBorda,pub eventos:Vec<Evento>,pub contagem:[u64;4],pub(crate) cruzamentos:Vec<(i64,u64)>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroBorda{Invalido,Descontinuidade,Capacidade,Bloqueada}
#[derive(Clone,Copy,Debug)]
struct Estado{acc:f64,last:i64,q:f64,s:f64,tau:f64,iu:i64,gq:f64,gs:f64,gt:f64,ps:f64}
#[derive(Clone,Debug)]
struct Faixa{pontos:Vec<Ponto>,estado:Vec<Estado>,cont:[u64;4]}
pub struct BordaV18{par:Calibracao,pg:[f64;6],faixas:Vec<Faixa>,proximo_i:i64,bloqueada:bool,modo:ModoBorda,ultima_sem_ativacao:bool}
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
    pub fn nova(tab:Vec<Vec<Ponto>>,par:Calibracao)->Result<Self,ErroBorda>{Self::com_modo(tab,par,ModoBorda::ReferenciaCompleta)}
    pub fn nova_utrd(tab:Vec<Vec<Ponto>>,par:Calibracao)->Result<Self,ErroBorda>{Self::com_modo(tab,par,ModoBorda::SomenteUtrd)}
    fn com_modo(tab:Vec<Vec<Ponto>>,par:Calibracao,modo:ModoBorda)->Result<Self,ErroBorda>{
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
        Ok(Self{par,pg:lambdas(1.0,par.tc_g,par.td_g,par.m_g),faixas,proximo_i:0,bloqueada:false,modo,ultima_sem_ativacao:false})
    }
    pub fn capacidades(&self)->Vec<usize>{self.faixas.iter().map(|f|f.pontos.len()).collect()}
    fn executar(&mut self,d:&[Vec<f64>],t0:f64,i_absoluto:Option<i64>,cap:usize)->Result<Vec<FaixaEventos>,ErroBorda>{
        if d.len()!=self.faixas.len()||d.is_empty()||cap==0||!t0.is_finite()||t0<0.0{return Err(ErroBorda::Invalido);}
        let n=d[0].len();
        if d.iter().any(|x|x.len()!=n||x.iter().any(|v|!v.is_finite())){return Err(ErroBorda::Invalido);}
        if let Some(i)=i_absoluto{if i!=self.proximo_i{return Err(ErroBorda::Descontinuidade);}}
        else{let i0=(t0*FS).round_ties_even();if !i0.is_finite()||i0>=i64::MAX as f64||i0 as i64!=self.proximo_i{return Err(ErroBorda::Descontinuidade);}}
        let fim=self.proximo_i.checked_add(i64::try_from(n).map_err(|_|ErroBorda::Capacidade)?).ok_or(ErroBorda::Capacidade)?;
        self.ultima_sem_ativacao=true;
        let dt=1.0/FS;let par=self.par;let mut out=Vec::with_capacity(d.len());
        for (b,comando) in d.iter().enumerate(){
            let faixa=&mut self.faixas[b];
            let mut kmax=0usize;let mut eventos=Vec::new();let mut cruzamentos=Vec::new();
            for(i,&x)in comando.iter().enumerate(){
                while kmax<faixa.pontos.len()&&faixa.pontos[kmax].theta<x{kmax+=1;}
                while kmax>0&&faixa.pontos[kmax-1].theta>=x{kmax-=1;}
                if kmax==0{continue;}
                self.ultima_sem_ativacao=false;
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
                    if self.modo==ModoBorda::SomenteUtrd{
                        cruzamentos.push((ig,fr.to_bits()));
                        eventos.push(Evento{ponto:k as u32,instante_bits:t.to_bits(),repasse_virtual_bits:None});continue;
                    }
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
            out.push(FaixaEventos{modo:self.modo,eventos,contagem:faixa.cont,cruzamentos});
        }
        self.proximo_i=fim;
        Ok(out)
    }
    /// S193: condição mais forte que ausência de emissões: nenhuma
    /// amostra ultrapassou o limiar de NENHUM ponto, então q/s/tau,
    /// acumulação, reservas e contadores não foram consultados/alterados.
    pub(crate) fn ultima_sem_ativacao(&self)->bool{self.ultima_sem_ativacao&&!self.bloqueada}
    /// Só o driver pode chamar após demonstrar ciclo exato de entrada
    /// sem ativação. Não zerar reservas ou índices de última emissão.
    pub(crate) fn avancar_cursor_sem_ativacao(&mut self,n:u64)->Result<(),ErroBorda>{
        if !self.ultima_sem_ativacao(){return Err(ErroBorda::Invalido);}
        self.proximo_i=self.proximo_i.checked_add(i64::try_from(n).map_err(|_|ErroBorda::Capacidade)?).ok_or(ErroBorda::Capacidade)?;Ok(())
    }
    /// S205: cursor amostral inteiro no modo transdutivo; segundos
    /// absolutos são exclusivamente registro do observador V18.
    pub(crate) fn rodar_amostras(&mut self,d:&[Vec<f64>],i0:u64,cap:usize)->Result<Vec<FaixaEventos>,ErroBorda>{
        if self.bloqueada{return Err(ErroBorda::Bloqueada);}
        if self.modo!=ModoBorda::SomenteUtrd{return Err(ErroBorda::Invalido);}
        let i=i64::try_from(i0).map_err(|_|ErroBorda::Capacidade)?;
        match self.executar(d,(i0 as f64)/FS,Some(i),cap){Ok(v)=>Ok(v),Err(e)=>{self.bloqueada=true;Err(e)}}
    }
    /// O modelo original mantém estado entre trechos. Em erro explícito
    /// a instância fica bloqueada (não continuar como se a borda não falhou).
    pub fn rodar(&mut self,d:&[Vec<f64>],t0:f64,cap:usize)->Result<Vec<FaixaEventos>,ErroBorda>{
        if self.bloqueada{return Err(ErroBorda::Bloqueada);}
        match self.executar(d,t0,None,cap){Ok(v)=>Ok(v),Err(e)=>{self.bloqueada=true;Err(e)}}
    }
}

#[cfg(test)]
mod referencia{
    use super::*;
    struct Leitor{dados:Vec<u8>,i:usize}
    impl Leitor{
        fn bytes<const N:usize>(&mut self)->[u8;N]{let z=self.dados[self.i..self.i+N].try_into().unwrap();self.i+=N;z}
        fn u32(&mut self)->u32{u32::from_le_bytes(self.bytes())}
        fn u64(&mut self)->u64{u64::from_le_bytes(self.bytes())}
        fn f64(&mut self)->f64{f64::from_bits(self.u64())}
        fn u8(&mut self)->u8{self.bytes::<1>()[0]}
    }
    #[test]
    fn referencia_v18_emissoes_pre_e_pos(){
        let Ok(path)=std::env::var("V18_BORDA_REFERENCIA")else{return;};
        let mut l=Leitor{dados:std::fs::read(path).unwrap(),i:0};
        assert_eq!(&l.bytes::<8>(),b"V18BOR01");
        let par=Calibracao{u:l.f64(),emax:l.f64(),tc_u:l.f64(),td_u:l.f64(),m_u:l.f64(),tc_u3:l.f64(),tc_g:l.f64(),td_g:l.f64(),m_g:l.f64(),f_g:l.f64(),tau0_u:l.f64(),ttau_u:l.f64(),dtau_u:l.f64()};
        let bandas=l.u32() as usize;assert_eq!(bandas,64);
        let tab:Vec<Vec<Ponto>>=(0..bandas).map(|_|{
            let n=l.u32();(0..n).map(|_|Ponto{theta:l.f64(),area:l.u8(),refr:l.f64()}).collect()
        }).collect();
        assert_eq!(tab.iter().map(Vec::len).sum::<usize>(),21731);
        let sessoes=l.u32();let mut total=0u64;let mut post=0u64;
        let(mut cont_diff,mut len_diff,mut ponto_diff,mut tempo_diff,mut pass_diff,mut mag_diff)=(0u64,0u64,0u64,0u64,0u64,0u64);
        let mut max_fs=0.0f64;let mut max_mag=0.0f64;let mut exemplos=0;
        let mut trace=String::new();
        use std::fmt::Write;
        for ear in 0..sessoes{
            let mut borda=BordaV18::nova(tab.clone(),par).unwrap();
            let mut bruta=BordaV18::nova_utrd(tab.clone(),par).unwrap();
            let trechos=l.u32();
            for j in 0..trechos{
                let t0=l.f64();let n=l.u32();
                let d:Vec<Vec<f64>>=(0..bandas).map(|_|(0..n).map(|_|l.f64()).collect()).collect();
                let rust=borda.rodar(&d,t0,500000).unwrap();
                let raw=bruta.rodar(&d,t0,500000).unwrap();
                for (a,b) in rust.iter().zip(&raw){
                    assert_eq!(a.eventos.len(),b.eventos.len());
                    assert_eq!((a.contagem[0],a.contagem[3]),(b.contagem[0],b.contagem[3]));
                    assert_eq!((b.contagem[1],b.contagem[2]),(0,0));
                    assert_eq!(b.modo,ModoBorda::SomenteUtrd);
                    for(x,y)in a.eventos.iter().zip(&b.eventos){assert_eq!((x.ponto,x.instante_bits),(y.ponto,y.instante_bits));assert!(y.repasse_virtual_bits.is_none());}
                }
                for (b,faixa) in rust.into_iter().enumerate(){
                    let n=l.u32() as usize;let mut python=Vec::with_capacity(n);
                    for _ in 0..n{
                        let instante_bits=l.u64();let ponto=l.u32();let flag=l.u8();let mag=l.u32();
                        assert!(flag<=1);
                        python.push(Evento{ponto,instante_bits,repasse_virtual_bits:if flag!=0{Some(mag)}else{None}});
                    }
                    let contas=[l.u64(),l.u64(),l.u64(),l.u64()];
                    if contas!=faixa.contagem{cont_diff+=1;}
                    if n!=faixa.eventos.len(){len_diff+=1;println!("len ear={ear} trecho={j} faixa={b} py={n} rust={}",faixa.eventos.len());}
                    for (i,(a,p)) in faixa.eventos.iter().zip(&python).enumerate(){
                        total+=1;if p.repasse_virtual_bits.is_some(){post+=1;}
                        if a.ponto!=p.ponto{ponto_diff+=1;}
                        if a.instante_bits!=p.instante_bits{
                            tempo_diff+=1;
                            max_fs=max_fs.max((f64::from_bits(a.instante_bits)-f64::from_bits(p.instante_bits)).abs()*1e15);
                        }
                        if a.repasse_virtual_bits.is_some()!=p.repasse_virtual_bits.is_some(){pass_diff+=1;}
                        if let (Some(x),Some(y))=(a.repasse_virtual_bits,p.repasse_virtual_bits){
                            if x!=y{mag_diff+=1;max_mag=max_mag.max(f64::from((f32::from_bits(x)-f32::from_bits(y)).abs()));}
                        }
                        if a!=p&&exemplos<12{println!("diff ear={ear} trecho={j} faixa={b} evento={i} rust={a:?} py={p:?}");exemplos+=1;}
                    }
                    writeln!(trace,"{}\t{}\t{}\t{}\t{}\t{:?}",ear,j,b,n,faixa.eventos.len(),faixa.contagem).unwrap();
                    // Traço real do motor, não só agregados.
                    for a in faixa.eventos{writeln!(trace,"{}\t{}\t{}\t{}\t{}\t{:?}",ear,j,b,a.ponto,a.instante_bits,a.repasse_virtual_bits).unwrap();}
                }
            }
        }
        assert_eq!(l.i,l.dados.len());
        if let Ok(p)=std::env::var("V18_BORDA_TRACE"){std::fs::write(p,trace).unwrap();}
        println!("S131 comparados_pre={} comparados_pos={} cont_diff={} len_diff={} ponto_diff={} tempo_diff={} pass_diff={} mag_diff={} max_delta_fs={} max_delta_mag={}",total,post,cont_diff,len_diff,ponto_diff,tempo_diff,pass_diff,mag_diff,max_fs,max_mag);
        println!("S133 pré-porta preservada sem simulação Upro virtual");
        assert_eq!((cont_diff,len_diff,ponto_diff,tempo_diff,pass_diff,mag_diff),(0,0,0,0,0,0),"equivalência bitwise não demonstrada");
    }
}

impl BordaV18{
    pub(crate) fn hardware_checkpoint(&self)->Vec<u64>{
        let p=self.par;let mut b=vec![match self.modo{ModoBorda::ReferenciaCompleta=>0,ModoBorda::SomenteUtrd=>1},self.faixas.len() as u64];
        b.extend([p.u,p.emax,p.tc_u,p.td_u,p.m_u,p.tc_u3,p.tc_g,p.td_g,p.m_g,p.f_g,p.tau0_u,p.ttau_u,p.dtau_u].map(f64::to_bits));
        b.extend(self.pg.map(f64::to_bits));
        for f in &self.faixas{b.push(f.pontos.len() as u64);for p in &f.pontos{b.extend([p.theta.to_bits(),u64::from(p.area),p.refr.to_bits()]);}}b
    }
    pub(crate) fn checkpoint(&self)->Option<Vec<u64>>{
        if self.bloqueada{return None;}let mut b=vec![self.proximo_i as u64,u64::from(self.ultima_sem_ativacao),self.faixas.len() as u64];
        for f in &self.faixas{b.push(f.estado.len() as u64);b.extend(f.cont);for e in &f.estado{
            b.extend([e.acc.to_bits(),e.last as u64,e.q.to_bits(),e.s.to_bits(),e.tau.to_bits(),e.iu as u64,e.gq.to_bits(),e.gs.to_bits(),e.gt.to_bits(),e.ps.to_bits()]);
        }}Some(b)
    }
    pub(crate) fn restaurar_checkpoint(&mut self,d:&[u64],cursor:u64)->Option<()>{
        if self.bloqueada{return None;}let mut it=d.iter().copied();let i=i64::try_from(it.next()?).ok()?;
        if i!=i64::try_from(cursor).ok()?{return None;}
        let sem=match it.next()?{0=>false,1=>true,_=>return None};if it.next()?!=self.faixas.len() as u64{return None;}
        let mut fs=self.faixas.clone();
        for f in &mut fs{if it.next()?!=f.estado.len() as u64{return None;}
            for x in &mut f.cont{*x=it.next()?;}
            for e in &mut f.estado{
                let acc=f64::from_bits(it.next()?);let last=it.next()? as i64;let q=f64::from_bits(it.next()?);let s=f64::from_bits(it.next()?);let tau=f64::from_bits(it.next()?);let iu=it.next()? as i64;
                let gq=f64::from_bits(it.next()?);let gs=f64::from_bits(it.next()?);let gt=f64::from_bits(it.next()?);let ps=f64::from_bits(it.next()?);
                if [acc,q,s,tau,gq,gs,gt,ps].iter().any(|x|!x.is_finite())||last>=i||last< -10||iu<0||iu>i{return None;}
                *e=Estado{acc,last,q,s,tau,iu,gq,gs,gt,ps};
            }
        }
        if it.next().is_some(){return None;}self.faixas=fs;self.proximo_i=i;self.ultima_sem_ativacao=sem;Some(())
    }
}
