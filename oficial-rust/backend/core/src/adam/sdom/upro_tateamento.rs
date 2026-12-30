//! S299: política de tateamento aprovada por Paulo 30/12 19h17.
//! Somente escolhe a PRÓXIMA proposta angular. O fornecedor físico
//! precisa certificar a curva, corpo inteiro, tempo e matéria.
//! Sem ângulo fixado no modelo por conveniência, sem destino global,
//! sem salto de trajetória, sem novo sorteio a cada grau.
use super::upro_direcao_local::Permissao;
use super::upro_geometria::Espessura;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroTateamento{Escala,Capacidade,Estado}
/// Tangente unitária no plano (preferência, lateral), por parâmetro
/// racional t = tan(theta/2) = grau/den. 0<=t<=1 implica 0..90°.
/// Nenhum seno/cosseno flutuante e nenhuma direção reversa.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TangenteRacional{pub longitudinal:u128,pub lateral:u128,pub den:u128}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EscalaAngular{den:u64}
impl EscalaAngular{
    pub fn nova(den:u64)->Result<Self,ErroTateamento>{if den==0{return Err(ErroTateamento::Escala);}Ok(Self{den})}
    pub fn max(self)->u64{self.den}
    /// Candidato DERIVADO da seção, não parâmetro NB nem raio
    /// adotado da trajetória. Para um pm de arco, se R>r, escolher
    /// D=2*(floor(r)+1) garante 2/D <= 1/R_min (racional).
    /// d(2 atan(t))/dt <=2; passo de tangente não excede 1/R_min.
    /// A guarda ainda tem de provar o raio real da curva proposta.
    pub fn da_secao(e:Espessura)->Result<Self,ErroTateamento>{
        let r2=e.raio2_pm2();let teto=crate::medidas::raiz_inteira_teto(r2);
        let rmin=if teto.checked_mul(teto)==Some(r2){teto.checked_add(1).ok_or(ErroTateamento::Capacidade)?}else{teto};
        let d=rmin.checked_mul(2).and_then(|x|u64::try_from(x).ok()).ok_or(ErroTateamento::Capacidade)?;
        Self::nova(d)
    }
    pub fn tangente(self,k:u64)->Result<TangenteRacional,ErroTateamento>{
        if k>self.den{return Err(ErroTateamento::Escala);}
        let d=u128::from(self.den);let k=u128::from(k);
        let d2=d*d;let k2=k*k;
        Ok(TangenteRacional{longitudinal:d2-k2,lateral:d.checked_mul(k).and_then(|x|x.checked_mul(2)).ok_or(ErroTateamento::Capacidade)?,den:d2.checked_add(k2).ok_or(ErroTateamento::Capacidade)?})
    }
}
/// lado é a identidade persistida do plano/azimute definido pela
/// geometria. O motor injeta um único resultado da escolha
/// reprodutível (não sorteamos nada nesta rotina).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Sonda{pub lado:Option<u64>,pub grau:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultadoSonda{Proposta(Sonda),Refinar(Sonda),SemPasso}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Tateador{escala:EscalaAngular,lado:Option<u64>,grau:u64,pendente:Option<Sonda>}
impl Tateador{
    pub fn novo(escala:EscalaAngular)->Self{Self{escala,lado:None,grau:0,pendente:None}}
    pub fn estado(self)->Sonda{Sonda{lado:self.lado,grau:self.grau}}
    /// Uma única consulta por candidato, do menor desvio alcançável
    /// até o primeiro livre; nunca interpreta indeterminado como
    /// colisão. Ao sair de um avanço, tenta reduzir o ângulo primeiro.
    /// Uma sonda Livre ainda não constitui material; confirmar só
    /// APÓS avançar fisicamente o quantum.
    pub fn propor<F>(&mut self,escolher_lado:impl FnOnce()->u64,consultar:F)->Result<ResultadoSonda,ErroTateamento>
    where F:FnMut(Sonda)->Permissao{
        self.propor_ate(self.escala.max(),escolher_lado,consultar)
    }
    /// Limite físico de curvatura do PRÓXIMO quantum, fornecido por
    /// prova independente. Não testar graus acima dele, que não
    /// alcançam uma curva de raio corporal admissível em um pm.
    pub fn propor_ate<F>(&mut self,maximo:u64,escolher_lado:impl FnOnce()->u64,mut consultar:F)->Result<ResultadoSonda,ErroTateamento>
    where F:FnMut(Sonda)->Permissao{
        if self.pendente.is_some()||maximo>self.escala.max()||maximo<self.grau{return Err(ErroTateamento::Estado);}
        let inicio=self.grau.saturating_sub(1);
        let mut candidato=inicio;
        let mut escolher_lado=Some(escolher_lado);
        loop{
            if candidato>maximo{return Ok(ResultadoSonda::SemPasso);}
            if candidato>0&&self.lado.is_none(){self.lado=Some(escolher_lado.take().ok_or(ErroTateamento::Estado)?());}
            let s=Sonda{lado:if candidato==0{None}else{self.lado},grau:candidato};
            match consultar(s){
                Permissao::Livre=>{self.pendente=Some(s);return Ok(ResultadoSonda::Proposta(s));}
                Permissao::Indeterminada=>return Ok(ResultadoSonda::Refinar(s)),
                Permissao::Impedida=>{}
            }
            if candidato==maximo{return Ok(ResultadoSonda::SemPasso);}
            candidato+=1;
        }
    }
    /// Não alterar ângulo confirmado pelo mero cálculo de hipótese.
    pub fn confirmar_avanco(&mut self,s:Sonda)->Result<(),ErroTateamento>{
        if self.pendente!=Some(s){return Err(ErroTateamento::Estado);}
        self.grau=s.grau;self.lado=s.lado;self.pendente=None;Ok(())
    }
    pub fn rejeitar_proposta(&mut self,s:Sonda)->Result<(),ErroTateamento>{
        if self.pendente!=Some(s){return Err(ErroTateamento::Estado);}
        self.pendente=None;Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s299_tateamento_monotono_e_sem_novo_sorteio(){
        let mut t=Tateador::novo(EscalaAngular::nova(10).unwrap());
        let mut registros=vec![];let mut sorteios=0;
        let r=t.propor(||{sorteios+=1;11},|s|{registros.push(s);if s.grau>=3{Permissao::Livre}else{Permissao::Impedida}}).unwrap();
        let ResultadoSonda::Proposta(s)=r else{panic!()};
        assert_eq!(registros.iter().map(|s|s.grau).collect::<Vec<_>>(),[0,1,2,3]);assert_eq!(s.lado,Some(11));
        assert_eq!(t.estado().grau,0);t.confirmar_avanco(s).unwrap();
        registros.clear();let r=t.propor(||{sorteios+=1;99},|s|{registros.push(s);if s.grau>=4{Permissao::Livre}else{Permissao::Impedida}}).unwrap();
        let ResultadoSonda::Proposta(s)=r else{panic!()};assert_eq!(registros.iter().map(|s|s.grau).collect::<Vec<_>>(),[2,3,4]);assert_eq!(s.lado,Some(11));t.confirmar_avanco(s).unwrap();
        let r=t.propor(||{sorteios+=1;99},|s|{assert_eq!(s.grau,3);Permissao::Indeterminada}).unwrap();assert!(matches!(r,ResultadoSonda::Refinar(_)));assert_eq!(t.estado().grau,4);
        for k in (0..4).rev(){
            let r=t.propor(||{sorteios+=1;99},|s|{assert_eq!(s.grau,k);Permissao::Livre}).unwrap();
            let ResultadoSonda::Proposta(s)=r else{panic!()};assert_eq!(s.lado,if k==0{None}else{Some(11)});t.confirmar_avanco(s).unwrap();
        }
        assert_eq!(sorteios,1);assert_eq!(t.estado(),Sonda{lado:None,grau:0});
        let mut sondas=vec![];let r=t.propor(||22,|s|{sondas.push(s.grau);Permissao::Impedida}).unwrap();assert_eq!(r,ResultadoSonda::SemPasso);assert_eq!(sondas,(0..=10).collect::<Vec<_>>());assert_eq!(t.estado().grau,0);
        assert_eq!(t.estado().lado,Some(22));
        let r=t.propor(||panic!("não ressorteia"),|s|if s.grau==5{Permissao::Livre}else{Permissao::Impedida}).unwrap();
        let ResultadoSonda::Proposta(s)=r else{panic!()};assert_eq!(s.lado,Some(22));t.rejeitar_proposta(s).unwrap();assert_eq!(t.estado().grau,0);
        println!("S299 1 escolha por desvio, incremento em mesmo lado, retorno a cada quantum, refino e 90° sem avançar");
    }
    #[test]
    fn s299_tangentes_racionais_ate_noventa(){
        let e=EscalaAngular::da_secao(Espessura::inicial()).unwrap();assert_eq!(e.max(),800002);
        let mut ant:Option<TangenteRacional>=None;let mut n=0;
        for k in 0..=e.max(){
            let t=e.tangente(k).unwrap();
            assert_eq!(t.longitudinal*t.longitudinal+t.lateral*t.lateral,t.den*t.den);
            if let Some(a)=ant{assert!(a.longitudinal*t.den>=t.longitudinal*a.den);}
            ant=Some(t);n+=1;
        }
        let t=e.tangente(e.max()).unwrap();assert_eq!(t.longitudinal,0);assert_eq!(t.lateral,t.den);
        assert!(e.tangente(e.max()+1).is_err());
        println!("S299 {} tangentes unitárias racionais, sem retrocesso, escala candidata derivada da seção",n);
    }
}
