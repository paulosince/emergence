//! S222: regras quantitativas já aprovadas S19–S35, S43–S49.
//! Aceite temporal é separado da geometria do toque; confiança e
//! estabilidade são fatores distintos. Não inventa atualização de
//! confiança, janela de atribuição de dessincronia nem decaimento
//! fracionário ainda não auditados. Só reforça participação efetiva.
use std::collections::VecDeque;
use crate::Instante;
pub const ESCALA:u32=1_000_000;
pub const CONFIANCA_INICIAL:u32=100_000;
pub const ESTABILIDADE_MIN:u32=100_000;
pub const ESTABILIDADE_MAX:u32=500_000;
pub const JANELA_FS:u128=100_000_000_000_000;
pub const TAU_ACEITE_FS:u128=33_000_000_000_000;
const HORA:u128=3_600_000_000_000_000_000;
const REFR_MIN:u128=HORA;const REFR_MAX:u128=4*HORA;
const SAT_WINDOW:u128=4*HORA;const SAT:usize=3;
const C_ESTAVEL:u64=100_000_000_000;const C_CONSOLIDADA:u64=640_000_000_000;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPlasticidade{Capacidade,Indeterminado,Causalidade,Escala}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AceiteTemporal{ForaDaJanela,Aceito{confianca:u32,estabilidade:u32}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Classe{Efemera,Estavel,Consolidada}

/// V21 sem neuromodulação por decisão de 31/12: magnitude
/// transmitida na escala já adotada de confiança. Nenhum
/// factor de modulação, estabilidade ou ganho é introduzido.
/// A confiança vem de ligação real; a referência prospectiva
/// usa CONFIANCA_INICIAL, não uma entrega/ligação fictícia.
pub fn magnitude_sem_modulacao(confianca:u32)->Result<u64,ErroPlasticidade>{
    if confianca>ESCALA{return Err(ErroPlasticidade::Escala);}
    Ok(u64::from(confianca))
}

pub fn consolidacao(c:u32,s:u32)->Result<u64,ErroPlasticidade>{
    if c>ESCALA||s>ESCALA{return Err(ErroPlasticidade::Escala);}Ok(u64::from(c)*u64::from(s))
}
pub fn classe(c:u32,s:u32)->Result<Classe,ErroPlasticidade>{
    let p=consolidacao(c,s)?;Ok(if p<C_ESTAVEL{Classe::Efemera}else if p<C_CONSOLIDADA{Classe::Estavel}else{Classe::Consolidada})
}
fn ceil(n:u128,d:u128)->u128{n/d+u128::from(n%d!=0)}
fn mul(a:(u128,u128),b:(u128,u128),s:u128,div:u128)->Option<(u128,u128)>{
    let d=s.checked_mul(div)?;Some((a.0.checked_mul(b.0)?/d,ceil(a.1.checked_mul(b.1)?,d)))
}
/// e^(-n/d), intervalo inteiro escalado. Dividir argumento por
/// 4 => <=0,758 na janela, série alternada com resto limitado;
/// elevar ao quadrado duas vezes. Arredondamento sempre para fora.
fn exp_neg(n:u128,d:u128,b:u32)->Option<(u128,u128)>{
    let s=1u128.checked_shl(b)?;let den=d.checked_mul(4)?;
    let x=(n.checked_mul(s)?/den,ceil(n.checked_mul(s)?,den));
    if x.1>s{return None;}
    let mut t=(s,s);let(mut lo,mut hi)=(i128::try_from(s).ok()?,i128::try_from(s).ok()?);
    for k in 1..=32{
        t=mul(t,x,s,k)?;
        if k%2==0{lo=lo.checked_add(i128::try_from(t.0).ok()?)?;hi=hi.checked_add(i128::try_from(t.1).ok()?)?;}
        else{lo=lo.checked_sub(i128::try_from(t.1).ok()?)?;hi=hi.checked_sub(i128::try_from(t.0).ok()?)?;}
    }
    let resto=mul(t,x,s,33)?.1;lo=lo.checked_sub(i128::try_from(resto).ok()?)?;
    let e=(u128::try_from(lo.max(0)).ok()?,u128::try_from(hi).ok()?.min(s));let e=mul(e,e,s,1)?;mul(e,e,s,1)
}
/// Piso conservador na escala decimal candidata: não atribuir
/// estabilidade maior que a expressão aprovada. Se algum quantum
/// de estabilidade não puder ser provado, retornar Indeterminado.
pub fn aceitar_temporal(a:Instante,b:Instante)->Result<AceiteTemporal,ErroPlasticidade>{
    let d=a.femtossegundos().abs_diff(b.femtossegundos());
    if d>JANELA_FS{return Ok(AceiteTemporal::ForaDaJanela);}
    let s=if d==0{ESTABILIDADE_MAX}else if d==JANELA_FS{ESTABILIDADE_MIN}else{
        let mut resultado=None;
        for bits in [24,32,40,48,56,60]{
            let Some(e)=exp_neg(d,TAU_ACEITE_FS,bits)else{continue;};
            let Some(w)=exp_neg(JANELA_FS,TAU_ACEITE_FS,bits)else{continue;};let escala=1u128<<bits;
            let num=(e.0.saturating_sub(w.1),e.1.saturating_sub(w.0));
            let den=(escala.checked_sub(w.1).ok_or(ErroPlasticidade::Capacidade)?,escala.checked_sub(w.0).ok_or(ErroPlasticidade::Capacidade)?);
            if den.0==0{continue;}
            let ganho=u128::from(ESTABILIDADE_MAX-ESTABILIDADE_MIN);
            let(lo,hi)=(u128::from(ESTABILIDADE_MIN)+num.0*ganho/den.1,u128::from(ESTABILIDADE_MIN)+num.1*ganho/den.0);
            if lo==hi{resultado=Some(u32::try_from(lo).map_err(|_|ErroPlasticidade::Capacidade)?);break;}
        }resultado.ok_or(ErroPlasticidade::Indeterminado)?
    };
    Ok(AceiteTemporal::Aceito{confianca:CONFIANCA_INICIAL,estabilidade:s})
}
/// Teto de tempo para o período refratário do reforço (não da Uint).
/// Classe usa produto inteiro completo; não dividir antes do limiar.
pub fn refratario_reforco(c:u32,s:u32)->Result<u128,ErroPlasticidade>{
    let p=consolidacao(c,s)?;
    Ok(if p<C_ESTAVEL{REFR_MIN}else if p>=C_CONSOLIDADA{REFR_MAX}
        else{REFR_MIN+ceil((REFR_MAX-REFR_MIN)*u128::from(p-C_ESTAVEL),u128::from(C_CONSOLIDADA-C_ESTAVEL))})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultadoRef{SemParticipacao,Refratario,Saturado,Reforcou{antes:u32,depois:u32}}
pub struct ReforcosEstabilidade{estabilidade:u32,ultimo:Option<Instante>,historico:VecDeque<Instante>,aceite:Instante,observado:Instante}
impl ReforcosEstabilidade{
    pub fn novo_aceito(s:u32,t:Instante)->Result<Self,ErroPlasticidade>{
        if !(ESTABILIDADE_MIN..=ESTABILIDADE_MAX).contains(&s){return Err(ErroPlasticidade::Escala);}
        Ok(Self{estabilidade:s,ultimo:None,historico:VecDeque::new(),aceite:t,observado:t})
    }
    pub fn estabilidade(&self)->u32{self.estabilidade}
    /// Uma chamada por DESCARGA/ligação, não por quantidade de
    /// incidências da ligação que contribuíram. Confiança vem da
    /// relação efetiva; decaimento próprio deve ser aplicado antes,
    /// quando sua regra certificada existir.
    pub fn descarga(&mut self,t:Instante,confianca:u32,participacao:bool)->Result<ResultadoRef,ErroPlasticidade>{
        if t<self.aceite||t<self.observado{return Err(ErroPlasticidade::Causalidade);}
        let periodo=refratario_reforco(confianca,self.estabilidade)?;
        self.observado=t;
        if !participacao{return Ok(ResultadoRef::SemParticipacao);}
        if self.ultimo.is_some_and(|a|t.femtossegundos()-a.femtossegundos()<periodo){return Ok(ResultadoRef::Refratario);}
        // Janela candidata [t−4h,t): evento exatamente 4h atrás expira.
        while self.historico.front().is_some_and(|a|t.femtossegundos()-a.femtossegundos()>=SAT_WINDOW){self.historico.pop_front();}
        if self.historico.len()>=SAT{return Ok(ResultadoRef::Saturado);}
        let antes=self.estabilidade;let ganho=(ESCALA-antes)*3/10;
        self.estabilidade+=ganho;self.ultimo=Some(t);self.historico.push_back(t);
        Ok(ResultadoRef::Reforcou{antes,depois:self.estabilidade})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s222_aceite_referencia_e_classes_sem_float(){
        let z=Instante::ZERO;let t=Instante::de_femtossegundos;
        let mut anterior=ESTABILIDADE_MAX;
        for i in 0..=1000{let d=JANELA_FS*i/1000;let a=aceitar_temporal(z,t(d)).unwrap();
            let AceiteTemporal::Aceito{confianca,estabilidade}=a else{panic!()};assert_eq!(confianca,CONFIANCA_INICIAL);assert!(estabilidade<=anterior);
            assert_eq!(classe(confianca,estabilidade).unwrap(),Classe::Efemera);anterior=estabilidade;
            #[cfg(feature="certificacao-numerica")]{
                use crate::adam::transducao::numerica_certificada::Intervalo as I;use rug::Rational;
                if d>0&&d<JANELA_FS{
                    let i=|x:i64|I::de_i64(x,192).unwrap();
                    let e=i(d as i64).neg().div(&i(TAU_ACEITE_FS as i64)).unwrap().exp().unwrap();
                    let w=i(JANELA_FS as i64).neg().div(&i(TAU_ACEITE_FS as i64)).unwrap().exp().unwrap();
                    let y=i(ESTABILIDADE_MIN as i64).soma(&i((ESTABILIDADE_MAX-ESTABILIDADE_MIN) as i64).mul(&e.sub(&w).div(&i(1).sub(&w)).unwrap()));
                    let (l,h)=y.extremos_racionais();assert!(l>=Rational::from(estabilidade)&&h<Rational::from(estabilidade+1));
                }
            }
        }
        assert_eq!(anterior,ESTABILIDADE_MIN);assert_eq!(aceitar_temporal(z,t(JANELA_FS+1)).unwrap(),AceiteTemporal::ForaDaJanela);
        assert_eq!(classe(100000,ESCALA).unwrap(),Classe::Estavel);assert_eq!(classe(800000,800000).unwrap(),Classe::Consolidada);
        assert_eq!(consolidacao(0,ESCALA).unwrap(),0);assert_eq!(consolidacao(ESCALA,0).unwrap(),0);
        println!("S222 1001 aceites da janela comprovados em escala inteira, classe pelo produto sem arredondar");
    }
    #[test]
    fn s222_reforco_so_por_participacao_e_saturacao(){
        let t=Instante::de_femtossegundos;let mut e=ReforcosEstabilidade::novo_aceito(100000,t(0)).unwrap();
        assert_eq!(e.descarga(t(1),100000,false).unwrap(),ResultadoRef::SemParticipacao);assert_eq!(e.estabilidade(),100000);
        assert_eq!(e.descarga(t(2),100000,true).unwrap(),ResultadoRef::Reforcou{antes:100000,depois:370000});
        assert_eq!(e.descarga(t(3),100000,true).unwrap(),ResultadoRef::Refratario);
        assert!(matches!(e.descarga(t(HORA+2),100000,true).unwrap(),ResultadoRef::Reforcou{..}));
        assert!(matches!(e.descarga(t(2*HORA+2),100000,true).unwrap(),ResultadoRef::Reforcou{..}));
        assert_eq!(e.descarga(t(3*HORA+2),100000,true).unwrap(),ResultadoRef::Saturado);
        assert!(matches!(e.descarga(t(4*HORA+2),100000,true).unwrap(),ResultadoRef::Reforcou{..}));
        println!("S222 reforço por descarga participante, refratário e teto 3/4h; confiança não fabricada");
    }
}
