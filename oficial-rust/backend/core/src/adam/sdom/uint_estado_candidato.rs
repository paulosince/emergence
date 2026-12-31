//! S124: acopla identidade do corpo/owner candidato ao estado LOCAL da
//! integração, sem confundir PCRT e dinâmica de acesso. Sem gatilho
//! autônomo: a referência constitutiva e identidade do evento provêm de
//! proposta explícita; Upro/convergência causal e agenda geral ainda faltam.
//! Esta estrutura não cria relógio próprio.
use std::collections::BTreeMap;
use crate::{Instante,Voxel};
use super::{ustr_mapa_formas::MapaFormasCandidato,ustr_territorio_inicial::TerritorioInicialCandidato,
    ustr_ownership::{RegraOwnership,Ownership},uint_material_candidato::SomaUintCandidata,
    uint_constituicao_candidata::{ConstituirUintCandidata,ResultadoProposta,ErroProposta},
    uint_constituicao_regional::{ConstituirUintRegional,ResultadoConstituicaoRegional,ErroConstituicaoRegional},
    integracao::{Uint,Arrival,Fault,Effect,Magnitude}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PropostaConstitutiva {
    pub uint:u64,pub centro:Voxel,
    /// Identidade do evento/registro de convergência que fornece a referência.
    /// Não confundir com ID de unidade, classe de estímulo ou alvo.
    pub evento_constituicao:u64,
    pub magnitude_referencia:Magnitude,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RegistroConstitutivo{pub proposta:PropostaConstitutiva,pub desde:Instante}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ResultadoEstado{
    Candidato(RegistroConstitutivo),JaCandidato(RegistroConstitutivo),
    Recusado(ResultadoProposta),
    RegionalRecusado(ResultadoConstituicaoRegional),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroEstado{Regional(ErroConstituicaoRegional),Proposta(ErroProposta),Integracao(Fault),Identidade,Inconsistente,Ausente,AntesDaConstituicao,Bloqueado,Capacidade,PreparacaoObsoleta,LoteDuplicado}
/// S387: exclusão geométrica conservadora de soma cujo voxel
/// exterior poderia receber um sinal de uma caixa de possíveis
/// faces emissoras. Uma esfera de raio R tem centros do corpo
/// a ≤R do soma; exterior do receptor desloca 1pm. A caixa
/// já contém as faces exteriores da fonte. Não usa região RIL,
/// ownership, nem presume exposição/caminho/recepção.
pub(crate) fn soma_pode_receber_da_caixa(centro:Voxel,c:crate::espaco::influencia::Caixa,alcance_pm:u128)->Result<bool,ErroEstado>{
    let r=(super::parametros::UINT_DIAMETRO_PM as u128/2).checked_add(alcance_pm).and_then(|v|v.checked_add(1)).ok_or(ErroEstado::Capacidade)?;
    let a=c.min();let b=c.max();
    let ds=[centro.x.abs_diff(centro.x.clamp(a.x,b.x)),centro.y.abs_diff(centro.y.clamp(a.y,b.y)),centro.z.abs_diff(centro.z.clamp(a.z,b.z))];
    if ds.iter().any(|&v|u128::from(v)>r){return Ok(false);}
    let d2=ds.iter().try_fold(0u128,|n,&d|n.checked_add(u128::from(d).pow(2))).ok_or(ErroEstado::Capacidade)?;
    Ok(d2<=r.checked_mul(r).ok_or(ErroEstado::Capacidade)?)
}
struct Local{registro:RegistroConstitutivo,integracao:Uint}
enum Constituicao<'a>{Legado(ConstituirUintCandidata<'a>),Regional(ConstituirUintRegional)}
pub struct EstadoUintsCandidato<'a>{
    constituicao:Constituicao<'a>,integradores:BTreeMap<u64,Local>,bloqueado:bool,geracao:u64,
}
pub struct LoteUintsPreparado{geracao:u64,estados:BTreeMap<u64,Uint>,efeitos:Vec<(u64,Effect)>}
impl LoteUintsPreparado{pub fn efeitos(&self)->&[(u64,Effect)]{&self.efeitos}}
impl<'a> EstadoUintsCandidato<'a>{
    pub fn novo(mapa:&'a MapaFormasCandidato,t:&'a TerritorioInicialCandidato,regra:RegraOwnership,lado:i64,limite:u64)->Result<Self,ErroEstado>{
        Ok(Self{constituicao:Constituicao::Legado(ConstituirUintCandidata::nova(mapa,t,regra,lado,limite).map_err(ErroEstado::Proposta)?),integradores:BTreeMap::new(),bloqueado:false,geracao:0})
    }
    pub fn quantidade(&self)->usize{self.integradores.len()}
    pub fn novo_regional()->Self{
        Self{constituicao:Constituicao::Regional(ConstituirUintRegional::novo()),integradores:BTreeMap::new(),bloqueado:false,geracao:0}
    }
    pub fn soma(&self,id:u64)->Option<&SomaUintCandidata>{match &self.constituicao{Constituicao::Legado(c)=>c.soma(id),Constituicao::Regional(c)=>c.soma(id)}}
    pub fn owner(&self,id:u64)->Option<&Ownership>{match &self.constituicao{Constituicao::Legado(c)=>c.owner(id),Constituicao::Regional(c)=>c.owner(id)}}
    pub fn mediacao_regional(&self,id:u64)->Option<&super::uint_constituicao_regional::RegistroMediacao>{match &self.constituicao{Constituicao::Regional(c)=>c.mediacao(id),_=>None}}
    /// S387: consulta material local ao redor das possíveis
    /// faces emissoras. Resultado vazio é ausência de candidato
    /// corporal nesta caixa NO ESTADO ATUAL, não conhecimento
    /// global da Ustr e não ausência de receptor durante uma
    /// janela futura. Não filtrar caixas por fronteira RIL.
    /// Varredura simples referência; índice poderá substituí-la
    /// após teste de equivalência. Não inclui futuros filopódios.
    pub(super) fn somas_possiveis_na_caixa(&self,c:crate::espaco::influencia::Caixa,alcance_pm:u128,agora:Instante)->Result<Vec<SomaUintCandidata>,ErroEstado>{
        if self.bloqueado{return Err(ErroEstado::Bloqueado);}
        let mut xs=vec![];
        for (&id,u) in &self.integradores{
            let soma=self.soma(id).ok_or(ErroEstado::Inconsistente)?;
            if soma.id!=id||soma.centro!=u.registro.proposta.centro||u.registro.proposta.uint!=id{return Err(ErroEstado::Inconsistente);}
            if u.registro.desde>agora{return Err(ErroEstado::AntesDaConstituicao);}
            if soma_pode_receber_da_caixa(soma.centro,c,alcance_pm)?{xs.push(*soma);}
        }
        Ok(xs)
    }
    /// S220: mesmo integrador S124; a proposta física agora vem da
    /// busca causal e das provas regionais. A referência de magnitude
    /// é fornecida pelo episódio constitutivo, não inferida aqui da
    /// concentração dos SPPs ou de classificação futura.
    pub fn registrar_busca_regional(&mut self,uint:u64,evento_constituicao:u64,magnitude_referencia:Magnitude,agora:Instante,
        busca:&mut crate::adam::pcrt::busca_constitutiva::BuscaConstitutiva,malha:&super::malha_snapshot_indice::MalhaRegionalIndexada,
        upro:&super::upro_material_dinamico::MaterialUprosCandidato,lado:crate::adam::transducao::transdutor_candidato::UtrdAuditiva,
        campo:&super::ril_campo::CampoRilCandidato,semente:u64,limite:u64,max_caixas:u64)->Result<ResultadoEstado,ErroEstado>{
        if self.bloqueado{return Err(ErroEstado::Bloqueado);}
        if self.integradores.contains_key(&uint){return Err(ErroEstado::Identidade);}
        let g=self.geracao.checked_add(1).ok_or(ErroEstado::Capacidade)?;
        let integracao=Uint::nova_inicial_constitutiva(magnitude_referencia).map_err(ErroEstado::Integracao)?;
        let Constituicao::Regional(c)=&mut self.constituicao else{return Err(ErroEstado::Identidade);};
        let r=c.registrar_busca(uint,agora,busca,malha,upro,lado,campo,semente,limite,max_caixas).map_err(ErroEstado::Regional)?;
        match r{
            ResultadoConstituicaoRegional::Candidata{material,..}=>{
                let p=PropostaConstitutiva{uint,centro:material.centro,evento_constituicao,magnitude_referencia};
                let registro=RegistroConstitutivo{proposta:p,desde:agora};
                self.integradores.insert(uint,Local{registro,integracao});self.geracao=g;Ok(ResultadoEstado::Candidato(registro))
            },outro=>Ok(ResultadoEstado::RegionalRecusado(outro)),
        }
    }
    /// S354: seleção material candidata SEM construir integrador
    /// ou publicar owner. O episódio de procura precisa estar
    /// causalmente resolvido e o Motor decide quando a publicação
    /// e reavaliação dos avanços poderão ser atômicas.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn preparar_busca_regional_mista(&self,uint:u64,agora:Instante,busca:&crate::adam::pcrt::busca_constitutiva::BuscaConstitutiva,
        malha:&super::malha_snapshot_indice::MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
        lado:crate::adam::transducao::transdutor_candidato::UtrdAuditiva,campo:&super::ril_campo::CampoRilCandidato,semente:u64,limite:u64,max_caixas:u64)->Result<ResultadoConstituicaoRegional,ErroEstado>{
        if self.bloqueado{return Err(ErroEstado::Bloqueado);}
        if self.integradores.contains_key(&uint){return Err(ErroEstado::Identidade);}
        let Constituicao::Regional(c)=&self.constituicao else{return Err(ErroEstado::Identidade);};
        c.preparar_busca_mista(uint,agora,busca,malha,reg,lado,campo,semente,limite,max_caixas).map_err(ErroEstado::Regional)
    }
    /// Valida a existência de referência e prepara integrador inicial
    /// antes de qualquer publicação de corpo e owner. Uma proposta
    /// duplicada não recria o integrador nem apaga seu histórico.
    pub fn registrar_proposta(&mut self,p:PropostaConstitutiva,agora:Instante)->Result<ResultadoEstado,ErroEstado>{
        if self.bloqueado{return Err(ErroEstado::Bloqueado);}
        if let Some(u)=self.integradores.get(&p.uint){
            if u.registro.proposta!=p{return Err(ErroEstado::Identidade);}
            if agora<u.registro.desde{return Err(ErroEstado::AntesDaConstituicao);}
            if self.soma(p.uint).is_none()||self.owner(p.uint).is_none(){self.bloqueado=true;return Err(ErroEstado::Inconsistente);}
            return Ok(ResultadoEstado::JaCandidato(u.registro));
        }
        let proxima_geracao=self.geracao.checked_add(1).ok_or(ErroEstado::Capacidade)?;
        let integracao=Uint::nova_inicial_constitutiva(p.magnitude_referencia).map_err(ErroEstado::Integracao)?;
        let Constituicao::Legado(c)=&mut self.constituicao else{return Err(ErroEstado::Identidade);};
        let r=c.registrar_proposta(p.uint,p.centro,agora).map_err(ErroEstado::Proposta)?;
        match r{
            ResultadoProposta::Candidata{..}=>{
                let registro=RegistroConstitutivo{proposta:p,desde:agora};
                self.integradores.insert(p.uint,Local{registro,integracao});self.geracao=proxima_geracao;
                Ok(ResultadoEstado::Candidato(registro))
            },
            ResultadoProposta::JaCandidata{..}=>{self.bloqueado=true;Err(ErroEstado::Inconsistente)},
            outro=>Ok(ResultadoEstado::Recusado(outro)),
        }
    }
    pub fn proximo_prazo(&self)->Option<Instante>{
        self.integradores.values().filter_map(|u| u.integracao.next_wake().map(Instante::de_femtossegundos)).min()
    }
    pub fn prazos_no(&self,t:Instante)->Vec<u64>{
        self.integradores.iter().filter_map(|(&id,u)|(u.integracao.next_wake()==Some(t.femtossegundos())).then_some(id)).collect()
    }
    pub fn prazo_de(&self,id:u64)->Result<Option<Instante>,ErroEstado>{
        Ok(self.integradores.get(&id).ok_or(ErroEstado::Ausente)?.integracao.next_wake().map(Instante::de_femtossegundos))
    }
    /// S130: prepara somente os integradores envolvidos no lote global.
    /// Expiração, refratariedade e chegadas são avaliadas juntas por Uint.
    /// A ausência de prazo em uma Uint não autoriza saltar um prazo de outra.
    pub fn preparar_lotes(&self,t:Instante,lotes:&[(u64,Vec<Arrival>)])->Result<LoteUintsPreparado,ErroEstado>{
        if self.bloqueado{return Err(ErroEstado::Bloqueado);}
        self.geracao.checked_add(1).ok_or(ErroEstado::Capacidade)?;
        let mut estados=BTreeMap::new();let mut efeitos=Vec::new();
        for (id,entradas) in lotes{
            if estados.contains_key(id){return Err(ErroEstado::LoteDuplicado);}
            let u=self.integradores.get(id).ok_or(ErroEstado::Ausente)?;
            if t<u.registro.desde{return Err(ErroEstado::AntesDaConstituicao);}
            let mut local=u.integracao.clone();
            // Ordem canônica do registro, não sequência causal de incidências simultâneas.
            let mut canon=entradas.clone();canon.sort_by_key(|a|a.id);
            let e=local.step(t.femtossegundos(),&canon).map_err(ErroEstado::Integracao)?;
            estados.insert(*id,local);efeitos.push((*id,e));
        }
        Ok(LoteUintsPreparado{geracao:self.geracao,estados,efeitos})
    }
    pub fn confirmar_lotes(&mut self,p:LoteUintsPreparado)->Result<Vec<(u64,Effect)>,ErroEstado>{
        if p.geracao!=self.geracao{return Err(ErroEstado::PreparacaoObsoleta);}
        if p.estados.keys().any(|id|!self.integradores.contains_key(id)){return Err(ErroEstado::Inconsistente);}
        self.geracao=self.geracao.checked_add(1).ok_or(ErroEstado::Capacidade)?;
        for(id,u)in p.estados{self.integradores.get_mut(&id).expect("validado").integracao=u;}
        Ok(p.efeitos)
    }
    /// Wrapper instrumental, sem relógio próprio. O motor integrado
    /// prepara lotes de todos os mecanismos antes de confirmar.
    pub fn integrar_lote(&mut self,id:u64,t:Instante,entradas:&[Arrival])->Result<Effect,ErroEstado>{
        let p=self.preparar_lotes(t,&[(id,entradas.to_vec())])?;
        let mut e=self.confirmar_lotes(p)?;
        Ok(e.pop().expect("lote unitário").1)
    }
}
#[cfg(test)]
mod tests{
    #[test]
    fn s387_crivo_soma_na_caixa_exterior_sem_fronteira_ril(){
        use crate::espaco::influencia::Caixa;
        let r=(super::super::parametros::UINT_DIAMETRO_PM/2) as i64+2_000_000+1;
        let c=Caixa::nova(Voxel::novo(0,0,0),Voxel::novo(10,10,10)).unwrap();
        for (p,b) in [(Voxel::novo(-r,0,0),true),(Voxel::novo(-r-1,0,0),false),(Voxel::novo(10+r,10,10),true),(Voxel::novo(10+r+1,10,10),false),(Voxel::novo(-r,-1,0),false),(Voxel::novo(i64::MIN,0,0),false),(Voxel::novo(i64::MAX,0,0),false)]{
            assert_eq!(soma_pode_receber_da_caixa(p,c,2_000_000).unwrap(),b);
        }
        let us=EstadoUintsCandidato::novo_regional();
        assert!(us.somas_possiveis_na_caixa(c,2_000_000,Instante::ZERO).unwrap().is_empty());
        // Controle instrumental do material legado: há Uint
        // fora do alcance, e o resultado local continua vazio.
        // Não é uma criação na coorte real.
        let mapa=mapa();let ter=TerritorioInicialCandidato::novo(vec![UstrPresente{id:1,centro:Voxel::novo(0,0,0)}]).unwrap();
        let mut us=EstadoUintsCandidato::novo(&mapa,&ter,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let centro=Voxel::novo(12_000_000,9_000_000,0);let t=Instante::de_femtossegundos(123);
        let p=PropostaConstitutiva{uint:42,centro,evento_constituicao:7,magnitude_referencia:100};
        assert!(matches!(us.registrar_proposta(p,t).unwrap(),ResultadoEstado::Candidato(_)));
        assert_eq!(us.quantidade(),1);assert!(us.somas_possiveis_na_caixa(c,2_000_000,t).unwrap().is_empty());
        let q=Caixa::ponto(centro.deslocar(r,0,0).unwrap());
        assert_eq!(us.somas_possiveis_na_caixa(q,2_000_000,t).unwrap(),vec![SomaUintCandidata{id:42,centro}]);
        assert!(us.somas_possiveis_na_caixa(Caixa::ponto(centro.deslocar(r+1,0,0).unwrap()),2_000_000,t).unwrap().is_empty());
        assert!(matches!(us.somas_possiveis_na_caixa(q,2_000_000,Instante::ZERO),Err(ErroEstado::AntesDaConstituicao)));
        println!("S387 crivo corporal: igualdade conservada, 1pm além excluído, extremos sem overflow, ausência LOCAL com Uint distante");
    }

    use super::*;
    use super::super::{ustr_lacuna::UstrPresente,ustr_morfologia::{FormaUstr,Prolongamento,Extremidade},parametros::*};
    fn mapa()->MapaFormasCandidato{
        let c=Voxel::novo(0,0,0);
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        let f=FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:Voxel::novo(v[0],v[1],v[2])}}).collect()).unwrap();
        MapaFormasCandidato::novo(vec![(1,f)],25_000_000,1000).unwrap()
    }
    #[test]
    fn s220_estado_regional_sem_criar_por_proposta_instrumental(){
        let mut u=EstadoUintsCandidato::novo_regional();
        let p=PropostaConstitutiva{uint:42,centro:Voxel::novo(123,456,789),evento_constituicao:1,magnitude_referencia:100};
        assert_eq!(u.registrar_proposta(p,Instante::ZERO),Err(ErroEstado::Identidade));
        assert_eq!(u.quantidade(),0);assert!(u.owner(42).is_none()&&u.soma(42).is_none()&&u.mediacao_regional(42).is_none());
        assert!(matches!(u.integrar_lote(42,Instante::ZERO,&[]),Err(ErroEstado::Ausente)));
        println!("S220 motor regional inicia sem Uint e recusa proposta de endereço instrumental"); 
    }
    #[test]
    fn estado_local_nao_reinicia_na_reapresentacao_do_registro(){
        let m=mapa();let t=TerritorioInicialCandidato::novo(vec![UstrPresente{id:1,centro:Voxel::novo(0,0,0)}]).unwrap();
        let mut u=EstadoUintsCandidato::novo(&m,&t,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let p=PropostaConstitutiva{uint:42,centro:Voxel::novo(12_000_000,9_000_000,0),evento_constituicao:7,magnitude_referencia:100};
        let data=Instante::de_femtossegundos(123);
        assert_eq!(u.quantidade(),0);
        assert!(matches!(u.registrar_proposta(PropostaConstitutiva{magnitude_referencia:0,..p},data),Err(ErroEstado::Integracao(Fault::ReferenciaConstitutivaZero))));
        assert_eq!(u.quantidade(),0);assert!(u.owner(42).is_none());
        assert!(matches!(u.registrar_proposta(p,data).unwrap(),ResultadoEstado::Candidato(_)));
        let a=Arrival{id:1,origin:2,emission:3,branch:4,at:123,duration:UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(),magnitude:31};
        assert!(matches!(u.integrar_lote(42,Instante::ZERO,&[]),Err(ErroEstado::AntesDaConstituicao)));
        assert!(u.integrar_lote(42,data,&[a]).unwrap().fired);
        let fim=data.somar(UINT_REFRATARIEDADE_ABSOLUTA_INICIAL).unwrap();
        assert_eq!(u.proximo_prazo(),Some(fim));
        assert!(matches!(u.registrar_proposta(p,Instante::de_femtossegundos(124)).unwrap(),ResultadoEstado::JaCandidato(_)));
        assert_eq!(u.proximo_prazo(),Some(fim));
        let b=Arrival{id:2,at:124,magnitude:100,..a};
        assert!(!u.integrar_lote(42,Instante::de_femtossegundos(124),&[b]).unwrap().fired);
        assert_eq!(u.soma(42).unwrap().centro,p.centro);
        assert_eq!(u.owner(42).unwrap().ustr,1);
        assert!(matches!(u.registrar_proposta(PropostaConstitutiva{uint:43,evento_constituicao:8,..p},Instante::de_femtossegundos(124)).unwrap(),ResultadoEstado::Recusado(_)));
        assert!(u.soma(43).is_none()&&u.owner(43).is_none());
        assert!(matches!(u.integrar_lote(43,Instante::de_femtossegundos(124),&[]),Err(ErroEstado::Ausente)));
        println!("S124 estado local preservado, referencia causal explicita, sem Uint duplicada");
    }
}

impl EstadoUintsCandidato<'_>{
    pub(crate) fn checkpoint(&self,agora:Instante,max:usize)->Option<Vec<u8>>{
        let Constituicao::Regional(c)=&self.constituicao else{return None;};
        if c.quantidade()!=self.integradores.len(){return None;}
        let mut b=b"V21UES01".to_vec();b.extend(agora.femtossegundos().to_le_bytes());b.push(u8::from(self.bloqueado));b.extend(self.geracao.to_le_bytes());
        let mut bloco=|b:&mut Vec<u8>,v:Vec<u8>|->Option<()>{if b.len().checked_add(8)?.checked_add(v.len())?>max{return None;}b.extend((v.len()as u64).to_le_bytes());b.extend(v);Some(())};
        bloco(&mut b,c.checkpoint(max)?)?;b.extend((self.integradores.len()as u64).to_le_bytes());
        for (&id,u) in &self.integradores{let r=u.registro;let m=c.soma(id)?;let o=c.owner(id)?;
            if r.proposta.uint!=id||r.proposta.centro!=m.centro||r.desde!=o.desde||r.desde>agora{return None;}
            b.extend(id.to_le_bytes());b.extend(r.proposta.evento_constituicao.to_le_bytes());b.extend(r.proposta.magnitude_referencia.to_le_bytes());
            bloco(&mut b,u.integracao.checkpoint(max)?)?;
        }(b.len()<=max).then_some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],agora:Instante,max:usize,max_n:u64)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        fn bloco<'a>(l:&mut LeitorSinal<'a>,max:usize)->Option<&'a[u8]>{let n=usize::try_from(l.u64()?).ok()?;if n>max{return None;}l.ler(n)}
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21UES01"||l.instante()?!=agora{return None;}
        let bloqueado=match l.u8()?{0=>false,1=>true,_=>return None};let geracao=l.u64()?;
        let c=ConstituirUintRegional::restaurar_checkpoint(bloco(&mut l,max)?,agora,max,max_n)?;
        let n=l.u64()?;if n>max_n||n!=c.quantidade()as u64{return None;}let mut integradores=BTreeMap::new();let mut ant=None;
        for _ in 0..n{let id=l.u64()?;if ant.is_some_and(|x|id<=x){return None;}ant=Some(id);
            let m=c.soma(id)?;let o=c.owner(id)?;let evento_constituicao=l.u64()?;let magnitude_referencia=l.u64()?;
            let integracao=Uint::retomar(bloco(&mut l,max)?,max,max_n)?;
            if integracao.referencia_checkpoint()!=Some(magnitude_referencia)||integracao.ultimo_checkpoint().is_some_and(|t|t<o.desde.femtossegundos()||t>agora.femtossegundos()){return None;}
            let registro=RegistroConstitutivo{proposta:PropostaConstitutiva{uint:id,centro:m.centro,evento_constituicao,magnitude_referencia},desde:o.desde};
            integradores.insert(id,Local{registro,integracao});
        }let out=Self{constituicao:Constituicao::Regional(c),integradores,bloqueado,geracao};
        if !l.fim()||out.checkpoint(agora,max)?.as_slice()!=d{return None;}Some(out)
    }
}
#[cfg(test)]
#[test]
fn s488_checkpoint_uint_regional(){
        if std::env::var_os("V21_CHECKPOINT_MODO").is_none(){return;}
    use super::parametros::{UINT_DURACAO_CONTRIBUICAO_INICIAL,UINT_REFRATARIEDADE_ABSOLUTA_INICIAL};
    let t=Instante::de_femtossegundos;let max=1<<20;
    let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();
    let produzir=std::env::var("V21_CHECKPOINT_MODO").unwrap()=="produzir";
    let entrada=|id,at,magnitude|Arrival{id,origin:2,emission:id,branch:0,at,duration:UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(),magnitude};
    let mut u=if produzir{
        let mut u=EstadoUintsCandidato::novo_regional();let vazio=u.checkpoint(t(1),max).unwrap();assert_eq!(EstadoUintsCandidato::restaurar_checkpoint(&vazio,t(1),max,100).unwrap().quantidade(),0);
        // Controle instrumental isolado do motor real, jamais via PCRT.
        let p=PropostaConstitutiva{uint:42,centro:Voxel::novo(10,20,30),evento_constituicao:33,magnitude_referencia:100};
        let Constituicao::Regional(c)=&mut u.constituicao else{panic!()};c.inserir_controle_checkpoint(42,p.centro,t(1));
        u.integradores.insert(42,Local{registro:RegistroConstitutivo{proposta:p,desde:t(1)},integracao:Uint::nova_inicial_constitutiva(100).unwrap()});u.geracao=1;
        assert!(u.integrar_lote(42,t(10),&[entrada(1,10,31)]).unwrap().fired);
        assert!(!u.integrar_lote(42,t(20),&[entrada(2,20,30)]).unwrap().fired);
        let b=u.checkpoint(t(20),max).unwrap();std::fs::write(dir.join("agenda.bin"),&b).unwrap();assert!(EstadoUintsCandidato::restaurar_checkpoint(&b[..b.len()-1],t(20),max,100).is_none());u
    }else{let b=std::fs::read(dir.join("agenda.bin")).unwrap();EstadoUintsCandidato::restaurar_checkpoint(&b,t(20),max,100).unwrap()};
    assert_eq!(u.owner(42).unwrap().ustr,7);assert_eq!(u.mediacao_regional(42).unwrap().mediadora,8);let mut dados=String::new();
    let e=u.integrar_lote(42,t(30),&[entrada(3,30,1)]).unwrap();assert!(!e.fired);dados.push_str(&format!("{e:?}"));
    let fim=t(10+UINT_REFRATARIEDADE_ABSOLUTA_INICIAL.femtossegundos());let e=u.integrar_lote(42,fim,&[]).unwrap();assert!(e.fired);dados.push_str(&format!("{e:?}"));
    let mut b=dados.into_bytes();b.extend(u.checkpoint(fim,max).unwrap());
    if produzir{std::fs::write(dir.join("continuo.bin"),b).unwrap();println!("S488 referência Uint regional: matéria, ownership e integração");}
    else{assert_eq!(b,std::fs::read(dir.join("continuo.bin")).unwrap());println!("S488 retomada Uint regional: owner, mediação, prazo e disparo idênticos");}
}
