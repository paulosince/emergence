//! Adaptação do componente local de auditoria para tempo u128 em femtossegundos.
//! Magnitudes e consumo continuam instrumentais; equivalência integrada não demonstrada.
//! Nenhum parâmetro neurobiológico, resolução definitiva ou mecanismo distante.
//! O proprietário entrega um lote completo para cada instante simulado.
use std::collections::{BTreeMap, HashSet};

/// Instante e duração em femtossegundos no universo oficial.
pub type Tick = u128;
pub type Magnitude = u64;
pub type Id = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrival {
    pub id: Id,
    pub origin: Id,
    pub emission: Id,
    pub branch: Id,
    pub at: Tick,
    pub duration: Tick,
    pub magnitude: Magnitude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub threshold: Magnitude,
    pub refractory: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    ZeroRefractory,
    ZeroDuration,
    ReferenciaConstitutivaZero,
    DuracaoInicialIncompativel,
    WrongTimestamp,
    LateOrRepeatedBatch,
    SkippedDeadline(Tick),
    DuplicateIncidence(Id),
    Overflow,
    Invariant,
}

#[derive(Debug,PartialEq,Eq)]
pub struct Effect {
    pub at: Tick,
    pub expired: Vec<Arrival>,
    pub consumed: BTreeMap<Tick, Vec<Arrival>>,
    pub released: bool,
    pub fired: bool,
    pub integrated: Magnitude,
    pub remaining: Magnitude,
    pub next_wake: Option<Tick>,
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum LimiarLocal { Instrumental(Magnitude), ConstitutivoInicial { referencia:Magnitude } }


/// Prova de auditoria pós-execução (não faz parte da dinâmica).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReferenciaAuditada {
    Instrumental(Magnitude),
    ConstitutivaInicial { referencia:Magnitude },
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MotivoDecisao {
    SemContribuicaoViva,
    AbaixoLimiar,
    IgualLimiar,
    RefratariaComLimiarSuperado,
    Disparou,
}
#[derive(Debug,PartialEq,Eq)]
pub struct ProvaIntegracao {
    pub instante:Tick,
    pub referencia:ReferenciaAuditada,
    /// Operandos inteiros da comparação estrita; nunca limiar arredondado.
    pub lhs:u128,
    pub rhs:u128,
    pub refratariedade_anterior:Option<Tick>,
    pub refratariedade_na_decisao:Option<Tick>,
    /// Contribuições efetivamente vivas, com identidade intacta.
    pub vivas:Vec<Arrival>,
    pub motivo:MotivoDecisao,
}

#[derive(Debug,Clone)]
pub struct Uint {
    refractory:Tick,
    limiar:LimiarLocal,
    last: Option<Tick>,
    refractory_until: Option<Tick>,
    expiry: BTreeMap<Tick, Vec<Arrival>>,
    live_ids: HashSet<Id>,
    sum: Magnitude,
}

impl Uint {
    /// initial_refractory_until é estado inicial explícito de ensaio/restauração,
    /// não inferência de nascimento nem autorização de restauração de indivíduo.
    pub fn new(cfg: Config, initial_refractory_until: Option<Tick>) -> Result<Self, Fault> {
        Self::com_limiar(cfg.refractory,initial_refractory_until,LimiarLocal::Instrumental(cfg.threshold))
    }
    fn com_limiar(refractory:Tick,initial_refractory_until:Option<Tick>,limiar:LimiarLocal)->Result<Self,Fault>{
        if refractory==0{return Err(Fault::ZeroRefractory);}
        Ok(Self {
            refractory, limiar, last: None, refractory_until: initial_refractory_until,
            expiry: BTreeMap::new(), live_ids: HashSet::new(), sum: 0,
        })
    }


    /// S77/S79/S80: calibração inicial em Uint constituída. A referência
    /// de magnitude precisa chegar do processo de convergência efetivo;
    /// este método NÃO constitui a representação, não escolhe referência
    /// por classe de estímulo nem cria a Uint autonomamente.
    /// S78: uma única origem pode produzir disparo (não nascimento).
    pub fn nova_inicial_constitutiva(referencia:Magnitude)->Result<Self,Fault>{
        use super::parametros::*;
        if referencia==0{return Err(Fault::ReferenciaConstitutivaZero);}
        Self::com_limiar(UINT_REFRATARIEDADE_ABSOLUTA_INICIAL.femtossegundos(),None,LimiarLocal::ConstitutivoInicial{referencia})
    }
    fn supera_limiar(&self,m:Magnitude)->bool{
        use super::parametros::{UINT_LIMIAR_INICIAL_NUM,UINT_LIMIAR_INICIAL_DEN};
        match self.limiar{
            LimiarLocal::Instrumental(t)=>m>t,
            LimiarLocal::ConstitutivoInicial{referencia}=>{
                u128::from(UINT_LIMIAR_INICIAL_DEN)*u128::from(m)>u128::from(UINT_LIMIAR_INICIAL_NUM)*u128::from(referencia)
            }
        }
    }


    /// Reexecuta o mesmo passo sobre uma cópia do estado e produz
    /// testemunho independente da soma e comparação. Não executado
    /// pela agenda normal; não autoriza emissão, nem modifica a Uint.
    /// Arrival conserva identidade e magnitude recebida, não infere
    /// confiança, modulação ou Upro constituinte sem registro externo.
    pub fn auditar_passo(&self,t:Tick,arrivals:&[Arrival])->Result<(Effect,ProvaIntegracao),Fault>{
        use super::parametros::{UINT_LIMIAR_INICIAL_NUM,UINT_LIMIAR_INICIAL_DEN};
        let mut copia=self.clone();
        let efeito=copia.step(t,arrivals)?;
        let mut vivas=self.expiry.iter().filter(|(fim,_)|**fim>t)
            .flat_map(|(_,v)|v.iter().copied()).chain(arrivals.iter().copied()).collect::<Vec<_>>();
        vivas.sort_unstable_by_key(|a|(a.at,a.id));
        let soma=vivas.iter().try_fold(0u64,|s,a|s.checked_add(a.magnitude).ok_or(Fault::Overflow))?;
        if soma!=efeito.integrated{return Err(Fault::Invariant);}
        let (referencia,lhs,rhs)=match self.limiar {
            LimiarLocal::Instrumental(m)=>(ReferenciaAuditada::Instrumental(m),u128::from(soma),u128::from(m)),
            LimiarLocal::ConstitutivoInicial{referencia}=>(ReferenciaAuditada::ConstitutivaInicial{referencia},
                u128::from(UINT_LIMIAR_INICIAL_DEN)*u128::from(soma),
                u128::from(UINT_LIMIAR_INICIAL_NUM)*u128::from(referencia)),
        };
        let ref_decisao=self.refractory_until.filter(|&fim|fim!=t);
        if efeito.fired!=(lhs>rhs&&ref_decisao.is_none()){return Err(Fault::Invariant);}
        let motivo=if efeito.fired{MotivoDecisao::Disparou}
            else if lhs>rhs{MotivoDecisao::RefratariaComLimiarSuperado}
            else if vivas.is_empty(){MotivoDecisao::SemContribuicaoViva}
            else if lhs==rhs{MotivoDecisao::IgualLimiar}
            else{MotivoDecisao::AbaixoLimiar};
        Ok((efeito,ProvaIntegracao{instante:t,referencia,lhs,rhs,refratariedade_anterior:self.refractory_until,
            refratariedade_na_decisao:ref_decisao,vivas,motivo}))
    }

    pub fn remaining(&self) -> Magnitude { self.sum }
    pub fn refractory_until(&self) -> Option<Tick> { self.refractory_until }
    pub fn next_wake(&self) -> Option<Tick> {
        match (self.expiry.first_key_value().map(|(&t, _)| t), self.refractory_until) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        }
    }

    /// A própria unidade recebe efeitos que a alcançaram neste instante;
    /// não lê estado remoto e não aguarda as consequências do disparo.
    /// A validação antecede a transformação local (sem rollback de percurso).
    pub fn step(&mut self, t: Tick, arrivals: &[Arrival]) -> Result<Effect, Fault> {
        if self.last.is_some_and(|last| t <= last) {
            return Err(Fault::LateOrRepeatedBatch);
        }
        if let Some(next) = self.next_wake() {
            if next < t {
                return Err(Fault::SkippedDeadline(next));
            }
        }
        let expired_sum = self.expiry.get(&t).map_or(Ok(0), |v|
            v.iter().try_fold(0u64, |s, a| s.checked_add(a.magnitude).ok_or(Fault::Invariant))
        )?;
        let mut integrated = self.sum.checked_sub(expired_sum).ok_or(Fault::Invariant)?;
        let mut batch = HashSet::with_capacity(arrivals.len());
        for a in arrivals {
            if a.at != t { return Err(Fault::WrongTimestamp); }
            if a.duration == 0 { return Err(Fault::ZeroDuration); }
            if matches!(self.limiar,LimiarLocal::ConstitutivoInicial{..}) && a.duration!=super::parametros::UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(){return Err(Fault::DuracaoInicialIncompativel);}
            if self.live_ids.contains(&a.id) || !batch.insert(a.id) {
                return Err(Fault::DuplicateIncidence(a.id));
            }
            t.checked_add(a.duration).ok_or(Fault::Overflow)?;
            integrated = integrated.checked_add(a.magnitude).ok_or(Fault::Overflow)?;
        }
        let released = self.refractory_until == Some(t);
        let current_ref = if released { None } else { self.refractory_until };
        let fired = current_ref.is_none() && self.supera_limiar(integrated);
        let future_ref = if fired {
            Some(t.checked_add(self.refractory).ok_or(Fault::Overflow)?)
        } else { current_ref };

        // Aritmética e entradas já verificadas; nenhuma varredura das vivas.
        // Expirar só o balde devido, acrescentar só o lote recebido.
        let expired = self.expiry.remove(&t).unwrap_or_default();
        for a in &expired {
            debug_assert!(self.live_ids.contains(&a.id));
            self.live_ids.remove(&a.id);
        }
        for a in arrivals {
            self.live_ids.insert(a.id);
            self.expiry.entry(t + a.duration).or_default().push(*a);
        }

        // Consumo integral instrumental: transfere a posse da agenda anterior,
        // sem reconstruir ou copiar as contribuições, e invalida expirações
        // daquela agenda. Um wake-up antigo sem evento efetivo é inofensivo.
        let consumed = if fired {
            self.live_ids.clear();
            std::mem::take(&mut self.expiry)
        } else { BTreeMap::new() };
        self.sum = if fired { 0 } else { integrated };
        self.refractory_until = future_ref;
        self.last = Some(t);
        Ok(Effect {
            at: t, expired, consumed, released, fired, integrated,
            remaining: self.sum, next_wake: self.next_wake(),
        })
    }
}


#[cfg(test)]
mod calibracao_constitutiva{
    use super::*;
    use super::super::parametros::*;
    fn entrada(id:u64,origem:u64,at:u128,m:u64)->Arrival{
        Arrival{id,origin:origem,emission:id,branch:1,at,duration:UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(),magnitude:m}
    }
    #[test]
    fn s79_comparacao_exata_s78_origem_unica(){
        use std::fmt::Write;
        let mut tr=String::from("UINT_LIMIAR_CONSTITUTIVO/1\n");let mut n=0;
        for r in (1u64..=1000).chain([u64::MAX-1,u64::MAX]){
            let t=(u128::from(r)*3/10) as u64;
            for m in [t,t.saturating_add(1)]{
                let mut u=Uint::nova_inicial_constitutiva(r).unwrap();
                let e=u.step(0,&[entrada(1,42,0,m)]).unwrap();
                let esperado=u128::from(m)*10>u128::from(r)*3;
                assert_eq!(e.fired,esperado);
                writeln!(tr,"{}\t{}\t{}",r,m,u8::from(e.fired)).unwrap();n+=1;
            }
        }
        assert!(matches!(Uint::nova_inicial_constitutiva(0),Err(Fault::ReferenciaConstitutivaZero)));
        if let Ok(p)=std::env::var("UINT_LIMIAR_TRACE"){std::fs::write(p,tr).unwrap();}
        println!("S123 limiar_casos={}",n);
    }
    #[test]
    fn s77_s80_refratariedade_e_contribuicao_separadas(){
        let mut u=Uint::nova_inicial_constitutiva(100).unwrap();
        assert!(!u.step(0,&[entrada(1,1,0,30)]).unwrap().fired);
        assert!(u.step(1,&[entrada(2,1,1,1)]).unwrap().fired); // mesma origem pode disparar.
        let fim=1+UINT_REFRATARIEDADE_ABSOLUTA_INICIAL.femtossegundos();
        assert!(!u.step(2,&[entrada(3,1,2,100)]).unwrap().fired);
        assert!(u.step(fim,&[]).unwrap().fired);
        let mut outra=Uint::nova_inicial_constitutiva(100).unwrap();
        let mut a=entrada(1,1,0,31);a.duration-=1;
        assert!(matches!(outra.step(0,&[a]),Err(Fault::DuracaoInicialIncompativel)));
        assert_eq!(outra.remaining(),0);
        assert!(outra.step(0,&[entrada(1,1,0,31)]).unwrap().fired);
    }
    /// S418: contrafactuais da calibração já existente, não
    /// escolha de referência. Testar o limiar observável no
    /// substrato discreto sem alterar a dinâmica de uma Uint real.
    #[test]
    fn s418_resolucao_da_sensibilidade_inicial(){
        for (r,menor) in [(1,1),(2,1),(3,1),(10,4),(16,5),(200,61),(8000,2401)]{
            let mut u=Uint::nova_inicial_constitutiva(r).unwrap();
            assert!(!u.step(0,&[entrada(1,1,0,menor-1)]).unwrap().fired);
            let mut v=Uint::nova_inicial_constitutiva(r).unwrap();
            assert!(v.step(0,&[entrada(1,1,0,menor)]).unwrap().fired);
            println!("S418 referência={r}, menor magnitude inteira que dispara={menor}");
        }
        // As três referências possíveis de primeira relação (pico
        // local 1; fonte 2; relação com predecessora 3) têm a
        // mesma superfície de decisão para magnitude inteira, na
        // calibração S79 atual. Não implica equivalência constitutiva.
        for m in 0..=1000u64{
            let fs=[1,2,3].map(|r|{let mut u=Uint::nova_inicial_constitutiva(r).unwrap();u.step(0,&[entrada(1,42,0,m)]).unwrap().fired});
            assert_eq!(fs,[m>0;3]);
        }
    }
    #[test]
    fn s418_duracao_episodio_nao_e_capacidade_simultanea(){
        let w=UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos();
        // Dois insumos sintéticos: 200/8000 eventos unitários
        // distribuídos em ondas de dez, iguais quanto ao pico.
        // As referências são parâmetros de controles, não obtidas
        // retrospectivamente pela Uint nem pelo observador oficial.
        for total in [200u64,8000]{
            for (r,esperado) in [(total,0),(10,total/10)]{
                let mut u=Uint::nova_inicial_constitutiva(r).unwrap();let mut fires=0;
                for k in 0..total/10{
                    let t=u128::from(k)*2*w;
                    while let Some(p)=u.next_wake(){if p>=t{break;}let e=u.step(p,&[]).unwrap();assert!(!e.fired);}
                    let lote=(0..10).map(|i|entrada(1+k*10+i,1,t,1)).collect::<Vec<_>>();
                    let e=u.step(t,&lote).unwrap();assert_eq!(e.integrated,10);
                    if e.fired{fires+=1;assert_eq!(e.consumed.values().map(Vec::len).sum::<usize>(),10);}
                }
                assert_eq!(fires,esperado);
                println!("S418 total={total}, referência instrumental={r}, pico 10, ondas={}, disparos={fires}; não define regra",total/10);
            }
        }
    }


    #[test]
    fn s424_auditoria_nao_muda_dinamica_e_desvela_motivo(){
        use MotivoDecisao::*;
        let mut u=Uint::nova_inicial_constitutiva(100).unwrap();
        let fim=1+UINT_REFRATARIEDADE_ABSOLUTA_INICIAL.femtossegundos();
        let lotes=[(0,vec![entrada(1,10,0,30)],IgualLimiar,30,1),
            (1,vec![entrada(2,11,1,1)],Disparou,31,2),
            (2,vec![entrada(3,10,2,100)],RefratariaComLimiarSuperado,100,1),
            (fim,vec![],Disparou,100,1)];
        for (t,lote,motivo,soma,n) in lotes{
            let anterior=(u.remaining(),u.refractory_until(),u.next_wake(),u.last,u.expiry.clone(),u.live_ids.clone());
            let (e,p)=u.auditar_passo(t,&lote).unwrap();
            assert_eq!((u.remaining(),u.refractory_until(),u.next_wake(),u.last,u.expiry.clone(),u.live_ids.clone()),anterior);
            assert_eq!(p.motivo,motivo);
            assert_eq!(p.referencia,ReferenciaAuditada::ConstitutivaInicial{referencia:100});
            assert_eq!((p.lhs,p.rhs),(10*soma as u128,300));
            assert_eq!(p.vivas.len(),n);
            assert_eq!(e.integrated,soma);
            assert_eq!(u.step(t,&lote).unwrap(),e);
            if t==1{
                assert_eq!(p.vivas.iter().map(|a|a.id).collect::<Vec<_>>(),vec![1,2]);
                assert_eq!(e.consumed.values().flatten().map(|a|a.id).collect::<Vec<_>>(),vec![1,2]);
            }
            println!("S424 t={t} motivo={motivo:?} soma={soma} vivas={n} lhs={} rhs={}",p.lhs,p.rhs);
        }
        let mut v=Uint::nova_inicial_constitutiva(100).unwrap();
        let lote=[entrada(4,12,0,29)];
        let (e,p)=v.auditar_passo(0,&lote).unwrap();
        assert_eq!(p.motivo,AbaixoLimiar);assert_eq!(v.step(0,&lote).unwrap(),e);
        let t=UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos();
        let (e,p)=v.auditar_passo(t,&[]).unwrap();
        assert_eq!(p.motivo,SemContribuicaoViva);assert!(p.vivas.is_empty());
        assert_eq!(e.expired,lote.to_vec());assert_eq!(v.step(t,&[]).unwrap(),e);
        let mut x=Uint::new(Config{threshold:0,refractory:1},None).unwrap();
        let (e,p)=x.auditar_passo(0,&[]).unwrap();
        assert_eq!(p.motivo,SemContribuicaoViva);assert_eq!((p.lhs,p.rhs),(0,0));assert_eq!(x.step(0,&[]).unwrap(),e);
        println!("S424 expiração, vazio e abaixo preservados; nenhuma mudança de estado por auditoria");
    }

}
