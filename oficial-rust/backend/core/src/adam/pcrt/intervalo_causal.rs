//! S241: intervalo é ignorância CERTIFICADA do observador, não
//! quantum de existência difusa. Não inserir timestamp escolhido no
//! relógio físico. Provar somente relações invariantes; se ordem,
//! presença, prazo ou efeito puderem mudar, refinar primeiro.
use crate::Instante;
use crate::adam::sdom::parametros::VIDA_MARCA;
use super::grupos_locais::{IdentidadeMarca,BordaJanelaFonte,JANELA_FONTE_FS};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IntervaloInstante{pub minimo:Instante,pub maximo:Instante}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroIntervalo{Ordem,Capacidade,Causalidade,Identidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OrdemProvada{Antes,Depois,MesmoQuantum,Indeterminada}
impl IntervaloInstante{
    pub fn novo(minimo:Instante,maximo:Instante)->Result<Self,ErroIntervalo>{
        if minimo>maximo{return Err(ErroIntervalo::Ordem);}Ok(Self{minimo,maximo})
    }
    pub fn ordem(self,b:Self)->OrdemProvada{
        if self.maximo<b.minimo{OrdemProvada::Antes}
        else if self.minimo>b.maximo{OrdemProvada::Depois}
        else if self.minimo==self.maximo&&b.minimo==b.maximo&&self.minimo==b.minimo{OrdemProvada::MesmoQuantum}
        else{OrdemProvada::Indeterminada}
    }
    pub fn somar(self,d:crate::Duracao)->Result<Self,ErroIntervalo>{Self::novo(self.minimo.somar(d).ok_or(ErroIntervalo::Capacidade)?,self.maximo.somar(d).ok_or(ErroIntervalo::Capacidade)?)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MarcaIntervalar{pub id:IdentidadeMarca,pub fonte:Instante,pub magnitude:u64,pub chegou:IntervaloInstante}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum GruposInvariantes{Provados(Vec<Vec<IdentidadeMarca>>),Refinar(Vec<IdentidadeMarca>)}
/// Prova um efeito ESPECÍFICO: conjunto de marcas presentes e vivas
/// e janelas maximais da fonte não dependem da incerteza na chegada.
/// Não prova atraso de circuito, interação material, aceite ou disparo.
/// Nenhuma MarcaLocal com instante inventado é produzida.
pub fn provar_grupos(marcas:&[MarcaIntervalar],agora:IntervaloInstante,borda:BordaJanelaFonte)->Result<GruposInvariantes,ErroIntervalo>{
    if agora.minimo>agora.maximo{return Err(ErroIntervalo::Ordem);}
    let mut ids=std::collections::BTreeSet::new();let(mut v,mut inc)=(vec![],vec![]);
    for &m in marcas{
        if !ids.insert(m.id){return Err(ErroIntervalo::Identidade);}
        if m.fonte>m.chegou.minimo||m.chegou.minimo>m.chegou.maximo||m.magnitude==0{return Err(ErroIntervalo::Causalidade);}
        let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroIntervalo::Capacidade)?;
        if m.chegou.minimo>agora.maximo||fim<=agora.minimo{continue;}
        if m.chegou.maximo<=agora.minimo&&fim>agora.maximo{v.push(m);}else{inc.push(m.id);}
    }
    if !inc.is_empty(){inc.sort_unstable();return Ok(GruposInvariantes::Refinar(inc));}
    Ok(GruposInvariantes::Provados(agrupar_ativos(v,borda)))
}
fn agrupar_ativos(mut v:Vec<MarcaIntervalar>,borda:BordaJanelaFonte)->Vec<Vec<IdentidadeMarca>>{
    v.sort_by_key(|m|(m.fonte,m.id));let mut out=vec![];let mut fim=0;
    for i in 0..v.len(){
        let antigo=fim;fim=fim.max(i+1);
        while fim<v.len(){
            let dt=v[fim].fonte.femtossegundos()-v[i].fonte.femtossegundos();
            if match borda{BordaJanelaFonte::Estrita=>dt<JANELA_FONTE_FS,BordaJanelaFonte::AteLimite=>dt<=JANELA_FONTE_FS}{fim+=1;}else{break;}
        }
        if i>0&&fim==antigo{continue;}out.push(v[i..fim].iter().map(|m|m.id).collect());
    }
    out
}

/// S248: prova APENAS da compatibilidade regional RIL, com presença
/// e predecessora de fonte invariantes no registro local. Permanecem
/// indeterminados os próprios instantes, atrasos, integração, aceites
/// e efeitos de crescimento. Não chamar isso de equivalência do Sdom.
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum CompatibilidadesInvariantes{
    Provadas(Vec<Vec<(IdentidadeMarca,IdentidadeMarca)>>),
    Refinar(Vec<IdentidadeMarca>)
}
pub fn provar_compatibilidades(marcas:&[MarcaIntervalar],agora:IntervaloInstante,borda:BordaJanelaFonte,
    local:super::super::sdom::ril_campo::CelulaRil,esc:&super::super::sdom::ril_campo::EscalasRil)->Result<CompatibilidadesInvariantes,ErroIntervalo>{
    use super::grupos_locais::OrigemPcrt;
    use super::super::sdom::ril_campo::RegiaoRelacional;
    let g=match provar_grupos(marcas,agora,borda)?{
        GruposInvariantes::Refinar(ids)=>return Ok(CompatibilidadesInvariantes::Refinar(ids)),
        GruposInvariantes::Provados(g)=>g,
    };
    Ok(CompatibilidadesInvariantes::Provadas(projetar_grupos_de_fontes(marcas,&g,local,esc)?))
}
/// S280: projeção das fontes de um grupo cuja presença foi provada
/// independentemente. Se o grupo é dependente, não inventar as
/// chegadas; a régua RIL usa origem, I na fonte e L entre fontes.
pub(crate) fn projetar_grupos_de_fontes(marcas:&[MarcaIntervalar],g:&[Vec<IdentidadeMarca>],
    local:super::super::sdom::ril_campo::CelulaRil,esc:&super::super::sdom::ril_campo::EscalasRil)
    ->Result<Vec<Vec<(IdentidadeMarca,IdentidadeMarca)>>,ErroIntervalo>{
    use super::grupos_locais::OrigemPcrt;
    use super::super::sdom::ril_campo::RegiaoRelacional;
    let m=marcas.iter().map(|m|(m.id,*m)).collect::<std::collections::BTreeMap<_,_>>();
    if m.len()!=marcas.len()||g.iter().flatten().any(|id|!m.contains_key(id)){return Err(ErroIntervalo::Identidade);}
    let ativos=g.iter().flatten().copied().collect::<std::collections::BTreeSet<_>>();
    let mut out=vec![];
    for grupo in g{
        let mut relacoes=vec![];
        for a in grupo{
            let OrigemPcrt::Utrd(oa)=a.origem else{continue;};
            let i=if let Some(emissao)=a.emissao.checked_sub(1){
                let anterior=IdentidadeMarca{emissao,..*a};
                if ativos.contains(&anterior){
                    let x=m[a].fonte.femtossegundos().checked_sub(m[&anterior].fonte.femtossegundos()).ok_or(ErroIntervalo::Causalidade)?;
                    Some(crate::Duracao::de_femtossegundos(x))
                }else{None}
            }else{None};
            for b in grupo{
                let OrigemPcrt::Utrd(ob)=b.origem else{continue;};
                let (x,y)=(m[a].fonte.femtossegundos(),m[b].fonte.femtossegundos());
                let lag=if y>=x{i128::try_from(y-x).ok()}else{i128::try_from(x-y).ok().map(|d|-d)};
                if esc.projetar_fontes(oa,ob,i,lag)==RegiaoRelacional::Ril(local){relacoes.push((*a,*b));}
            }
        }
        out.push(relacoes);
    }
    Ok(out)
}

/// S271: tempo dependente de uma MESMA incerteza física de base.
/// Um trilho acrescenta atraso EXATO. Não transformar eventos
/// correlacionados em intervalos independentes (perderia prova);
/// tampouco supor correlação entre duas captações distintas.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct BaseTemporal(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TempoDependente{pub base:BaseTemporal,pub atraso:crate::Duracao}
impl TempoDependente{
    pub fn somar(self,d:crate::Duracao)->Result<Self,ErroIntervalo>{
        let a=self.atraso.femtossegundos().checked_add(d.femtossegundos()).ok_or(ErroIntervalo::Capacidade)?;
        Ok(Self{base:self.base,atraso:crate::Duracao::de_femtossegundos(a)})
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EventoDependente<E>{pub id:u64,pub tempo:TempoDependente,pub efeito:E}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ProximoDependente<E>{Vazia,LoteProvado(Vec<EventoDependente<E>>),Refinar(Vec<BaseTemporal>)}
/// Agenda candidata que só oferece LOTES cuja precedência e
/// simultaneidade são invariantes. Não executa efeitos Sdom;
/// o consumidor deve provar também invariância da transformação
/// a realizar. Refinar uma base atualiza todos seus descendentes.
pub struct AgendaDependente<E>{
    bases:std::collections::BTreeMap<BaseTemporal,IntervaloInstante>,
    eventos:std::collections::BTreeMap<u64,EventoDependente<E>>,
    correlacoes:std::collections::BTreeMap<BaseTemporal,TempoDependente>,
}
impl<E:Copy+Eq> Default for AgendaDependente<E>{
    fn default()->Self{Self{bases:Default::default(),eventos:Default::default(),correlacoes:Default::default()}}
}
impl<E:Copy+Eq> AgendaDependente<E>{
    /// S385: conservar exatamente o sistema de relógios e suas
    /// correlações ao preparar uma substituição de eventos já
    /// certificada. Não expor mutação dos relógios nem remover
    /// eventos da agenda original.
    pub(crate) fn copia_relogios(&self)->Self{
        Self{bases:self.bases.clone(),correlacoes:self.correlacoes.clone(),eventos:std::collections::BTreeMap::new()}
    }
    pub(crate) fn eventos_pendentes(&self)->impl Iterator<Item=EventoDependente<E>>+'_{
        self.eventos.values().copied()
    }
    pub fn nova()->Self{Self::default()}
    pub fn base(&mut self,id:BaseTemporal,i:IntervaloInstante)->Result<(),ErroIntervalo>{
        if i.minimo>i.maximo||self.bases.contains_key(&id){return Err(ErroIntervalo::Identidade);}
        self.bases.insert(id,i);Ok(())
    }
    fn normalizar(&self,t:TempoDependente)->Result<TempoDependente,ErroIntervalo>{
        if !self.bases.contains_key(&t.base){return Err(ErroIntervalo::Identidade);}
        match self.correlacoes.get(&t.base){Some(a)=>a.somar(t.atraso),None=>Ok(t)}
    }
    fn subtrair(i:IntervaloInstante,d:crate::Duracao)->Result<IntervaloInstante,ErroIntervalo>{
        let x=d.femtossegundos();
        IntervaloInstante::novo(Instante::de_femtossegundos(i.minimo.femtossegundos().checked_sub(x).ok_or(ErroIntervalo::Causalidade)?),
            Instante::de_femtossegundos(i.maximo.femtossegundos().checked_sub(x).ok_or(ErroIntervalo::Causalidade)?))
    }
    /// Registrada somente pelo consumidor após demonstrar igualdade
    /// física de atraso. Não deduzir só de intervalos sobrepostos.
    /// Alias direto, sem ciclos; os IDs de todos os efeitos permanecem.
    pub(crate) fn correlacionar(&mut self,antiga:BaseTemporal,nova:BaseTemporal,d:crate::Duracao)->Result<bool,ErroIntervalo>{
        let z=crate::Duracao::de_femtossegundos(0);
        let a=self.normalizar(TempoDependente{base:antiga,atraso:d})?;
        let b=self.normalizar(TempoDependente{base:nova,atraso:z})?;
        if a.base==b.base{return if a==b{Ok(false)}else{Err(ErroIntervalo::Causalidade)};}
        // Não reparentar raiz com descendentes: não formar cadeias.
        if b.base!=nova||self.correlacoes.values().any(|t|t.base==nova){return Ok(false);}
        let ia=*self.bases.get(&a.base).ok_or(ErroIntervalo::Identidade)?;
        let ib=Self::subtrair(self.limites(b)?,a.atraso)?;
        let i=IntervaloInstante::novo(ia.minimo.max(ib.minimo),ia.maximo.min(ib.maximo))?;
        self.bases.insert(a.base,i);
        self.correlacoes.insert(nova,a);Ok(true)
    }
    pub fn refinar(&mut self,id:BaseTemporal,i:IntervaloInstante)->Result<(),ErroIntervalo>{
        let t=self.normalizar(TempoDependente{base:id,atraso:crate::Duracao::de_femtossegundos(0)})?;
        let antigo=self.limites(TempoDependente{base:id,atraso:crate::Duracao::de_femtossegundos(0)})?;
        if i.minimo>i.maximo||i.minimo<antigo.minimo||i.maximo>antigo.maximo{return Err(ErroIntervalo::Ordem);}
        self.bases.insert(t.base,Self::subtrair(i,t.atraso)?);Ok(())
    }
    pub fn limites(&self,t:TempoDependente)->Result<IntervaloInstante,ErroIntervalo>{
        let t=self.normalizar(t)?;
        self.bases.get(&t.base).ok_or(ErroIntervalo::Identidade)?.somar(t.atraso)
    }
    /// S477: delta assinado b−a, sem escolher instantes.
    /// Se os dois relógios compartilham base (incluindo alias),
    /// as diferenças de atraso são exatas mesmo em intervalo largo.
    pub(crate) fn diferenca_limites(&self,a:TempoDependente,b:TempoDependente)->Result<(i128,i128),ErroIntervalo>{
        let(la,lb)=(self.limites(a)?,self.limites(b)?);let(a,b)=(self.normalizar(a)?,self.normalizar(b)?);
        let sub=|x:u128,y:u128|->Result<i128,ErroIntervalo>{
            let d=i128::try_from(x.abs_diff(y)).map_err(|_|ErroIntervalo::Capacidade)?;Ok(if x<y{-d}else{d})
        };
        if a.base==b.base{let d=sub(b.atraso.femtossegundos(),a.atraso.femtossegundos())?;return Ok((d,d));}
        Ok((sub(lb.minimo.femtossegundos(),la.maximo.femtossegundos())?,sub(lb.maximo.femtossegundos(),la.minimo.femtossegundos())?))
    }
    pub fn ordem(&self,a:TempoDependente,b:TempoDependente)->Result<OrdemProvada,ErroIntervalo>{
        let (la,lb)=(self.limites(a)?,self.limites(b)?);
        let(a,b)=(self.normalizar(a)?,self.normalizar(b)?);
        if a.base==b.base{
            return Ok(match a.atraso.femtossegundos().cmp(&b.atraso.femtossegundos()){
                std::cmp::Ordering::Less=>OrdemProvada::Antes,std::cmp::Ordering::Greater=>OrdemProvada::Depois,
                std::cmp::Ordering::Equal=>OrdemProvada::MesmoQuantum,
            });
        }
        Ok(la.ordem(lb))
    }
    pub fn agendar(&mut self,e:EventoDependente<E>)->Result<(),ErroIntervalo>{
        self.limites(e.tempo)?;
        if self.eventos.contains_key(&e.id){return Err(ErroIntervalo::Identidade);}
        self.eventos.insert(e.id,e);Ok(())
    }
    /// Primeiro instante físico POSSÍVEL, mesmo quando ordenar os
    /// eventos mutuamente exigiria refino. Permite executar evento
    /// exato estritamente anterior sem resolver essa ambiguidade.
    pub fn limite_minimo(&self)->Result<Option<Instante>,ErroIntervalo>{
        let mut p=None;
        for e in self.eventos.values(){
            let t=self.limites(e.tempo)?.minimo;
            p=Some(p.map_or(t,|x:Instante|x.min(t)));
        }Ok(p)
    }
    pub fn proximo(&self)->Result<ProximoDependente<E>,ErroIntervalo>{
        let mut candidato=None::<(Instante,EventoDependente<E>)>;
        for &e in self.eventos.values(){
            let lo=self.limites(e.tempo)?.minimo;
            if candidato.is_none_or(|x|lo<x.0){candidato=Some((lo,e));}
        }
        let Some((_,e))=candidato else{return Ok(ProximoDependente::Vazia);};
        let mut lote=vec![];let mut bases=std::collections::BTreeSet::new();
        for &f in self.eventos.values(){
            match self.ordem(e.tempo,f.tempo)?{
                OrdemProvada::Antes=>{},
                OrdemProvada::MesmoQuantum=>lote.push(f),
                OrdemProvada::Depois=>return Err(ErroIntervalo::Causalidade),
                OrdemProvada::Indeterminada=>{bases.insert(e.tempo.base);bases.insert(f.tempo.base);},
            }
        }
        if !bases.is_empty(){return Ok(ProximoDependente::Refinar(bases.into_iter().collect()));}
        Ok(ProximoDependente::LoteProvado(lote))
    }
    /// S363: componente transitivo de intervalos sobrepostos a
    /// partir do menor limite inferior. Todo evento externo é
    /// estritamente posterior ao maior limite superior do prefixo.
    /// Isto NÃO prova simultaneidade nem independência dos efeitos.
    pub(crate) fn prefixo_sobreposto(&self)->Result<Vec<EventoDependente<E>>,ErroIntervalo>{
        let mut es=self.eventos.values().map(|&e|Ok((self.limites(e.tempo)?,e))).collect::<Result<Vec<_>,ErroIntervalo>>()?;
        es.sort_by_key(|(i,e)|(i.minimo,e.id));
        let Some((primeiro,_))=es.first()else{return Ok(vec![]);};
        let mut teto=primeiro.maximo;let mut out=vec![];
        for (i,e) in es{if i.minimo>teto{break;}teto=teto.max(i.maximo);out.push(e);}
        Ok(out)
    }
    /// Consumidor deve provar comutatividade sem gerar filhos antes
    /// da fronteira. Verificar novamente a composição fechada.
    pub(crate) fn remover_prefixo_independente(&mut self,lote:&[EventoDependente<E>])->Result<(),ErroIntervalo>{
        if self.prefixo_sobreposto()?!=lote{return Err(ErroIntervalo::Causalidade);}
        for e in lote{self.eventos.remove(&e.id);}
        Ok(())
    }
    /// S389: um consumidor que provou a independência do
    /// sublote em relação a TODOS os efeitos concorrentes pode
    /// retirar seus IDs sem ordenar o restante. Não escolher
    /// um quantum nem remover qualquer evento não selecionado.
    pub(crate) fn remover_sublote_certificado(&mut self,lote:&[EventoDependente<E>])->Result<(),ErroIntervalo>{
        let mut ids=std::collections::BTreeSet::new();
        if lote.is_empty()||lote.iter().any(|e|!ids.insert(e.id)||self.eventos.get(&e.id)!=Some(e)){return Err(ErroIntervalo::Causalidade);}
        for id in ids{self.eventos.remove(&id);}
        Ok(())
    }

    /// Consumo só do lote demonstrado; nunca ordenar empates por
    /// identidade de efeito como se fossem uma sequência causal.
    pub fn remover_lote_provado(&mut self,lote:&[EventoDependente<E>])->Result<(),ErroIntervalo>{
        if !matches!(self.proximo()?,ProximoDependente::LoteProvado(ref a) if a==lote){return Err(ErroIntervalo::Causalidade);}
        for e in lote{self.eventos.remove(&e.id);}
        Ok(())
    }
}


#[derive(Clone,Debug,PartialEq,Eq)]
pub enum GruposCorrelacionados{
    Provados(Vec<Vec<IdentidadeMarca>>),
    Refinar{bases:Vec<BaseTemporal>,marcas:Vec<IdentidadeMarca>},
}
/// S277: quando a marca e a observação dependem da MESMA base,
/// o instante de chegada pode estar dentro do intervalo de
/// observação sem pôr sua presença em dúvida. Usar ordem de
/// dependências, nunca tomar extremos como escolhas de tempo.
/// A vida deriva da fonte exata; fronteira incerta exige refino.
/// Nenhuma Uint é constituída nesta prova de grupo local.
pub fn provar_grupos_correlacionados<F,G>(marcas:&[(MarcaIntervalar,TempoDependente)],agora:TempoDependente,borda:BordaJanelaFonte,
    ordem:F,limites:G)->Result<GruposCorrelacionados,ErroIntervalo>
where F:Fn(TempoDependente,TempoDependente)->Result<OrdemProvada,ErroIntervalo>,G:Fn(TempoDependente)->Result<IntervaloInstante,ErroIntervalo>{
    let ag=limites(agora)?;
    let mut ids=std::collections::BTreeSet::new();let mut bases=std::collections::BTreeSet::new();let mut inc=vec![];let mut ativas=vec![];
    for &(mut m,t) in marcas{
        if !ids.insert(m.id){return Err(ErroIntervalo::Identidade);}
        if m.magnitude==0||m.fonte>m.chegou.minimo{return Err(ErroIntervalo::Causalidade);}
        let lt=limites(t)?;
        if lt.minimo<m.chegou.minimo||lt.maximo>m.chegou.maximo{return Err(ErroIntervalo::Causalidade);}
        m.chegou=lt;
        let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroIntervalo::Capacidade)?;
        if fim<=ag.minimo{continue;}
        let o=ordem(t,agora)?;
        if o==OrdemProvada::Depois{continue;}
        if fim>ag.maximo&&matches!(o,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){ativas.push(m);}
        else{bases.insert(t.base);bases.insert(agora.base);inc.push(m.id);}
    }
    if !inc.is_empty(){inc.sort_unstable();return Ok(GruposCorrelacionados::Refinar{bases:bases.into_iter().collect(),marcas:inc});}
    Ok(GruposCorrelacionados::Provados(agrupar_ativos(ativas,borda)))
}

/// S392: sobreaproximação da liberação possível no soma.
/// Uma marca cuja presença/expiração é incerta é incluída no
/// superconjunto; marcas provadamente posteriores/expiradas não.
/// Todo grupo real cabe numa janela maximal deste superconjunto.
/// Adicionar marcas não remove uma relação existente: fontes,
/// intervalo com a predecessora e lag não mudam, e a presença
/// da predecessora apenas habilita relações adicionais. Assim,
/// ausência de uma identidade neste conjunto permite uma
/// decisão NEGATIVA sem escolher a ordem das marcas incertas.
/// Presença aqui NUNCA autoriza liberação ou constituição.
pub(crate) fn crivo_liberacao_possivel<F,G>(marcas:&[(MarcaIntervalar,TempoDependente)],agora:TempoDependente,borda:BordaJanelaFonte,
    local:super::super::sdom::ril_campo::CelulaRil,esc:&super::super::sdom::ril_campo::EscalasRil,ordem:F,limites:G)
    ->Result<std::collections::BTreeSet<IdentidadeMarca>,ErroIntervalo>
where F:Fn(TempoDependente,TempoDependente)->Result<OrdemProvada,ErroIntervalo>,G:Fn(TempoDependente)->Result<IntervaloInstante,ErroIntervalo>{
    Ok(crivo_liberacao_limites(marcas,agora,borda,local,esc,ordem,limites)?.1)
}

/// S397: além do superconjunto, provar um subconjunto de marcas
/// DEFINITIVAMENTE ativas. Toda janela maximal deste subconjunto
/// cabe numa janela maximal de qualquer realização possível. A
/// predecessora é emissão-1, não muda com marcas adicionais; uma
/// relação compatível continua presente. Isso decide apenas o bit
/// de liberação, NÃO a composição exata do grupo constitutivo.
pub(crate) fn crivo_liberacao_limites<F,G>(marcas:&[(MarcaIntervalar,TempoDependente)],agora:TempoDependente,borda:BordaJanelaFonte,
    local:super::super::sdom::ril_campo::CelulaRil,esc:&super::super::sdom::ril_campo::EscalasRil,ordem:F,limites:G)
    ->Result<(std::collections::BTreeSet<IdentidadeMarca>,std::collections::BTreeSet<IdentidadeMarca>),ErroIntervalo>
where F:Fn(TempoDependente,TempoDependente)->Result<OrdemProvada,ErroIntervalo>,G:Fn(TempoDependente)->Result<IntervaloInstante,ErroIntervalo>{
    let ag=limites(agora)?;let mut ids=std::collections::BTreeSet::new();let mut possiveis=vec![];let mut certas=vec![];
    for &(mut m,t) in marcas{
        if !ids.insert(m.id){return Err(ErroIntervalo::Identidade);}
        if m.magnitude==0||m.fonte>m.chegou.minimo{return Err(ErroIntervalo::Causalidade);}
        let lt=limites(t)?;
        if lt.minimo<m.chegou.minimo||lt.maximo>m.chegou.maximo{return Err(ErroIntervalo::Causalidade);}
        m.chegou=lt;
        let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroIntervalo::Capacidade)?;
        let o=ordem(t,agora)?;
        if fim<=ag.minimo||o==OrdemProvada::Depois{continue;}
        if fim>ag.maximo&&matches!(o,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){certas.push(m);}
        possiveis.push(m);
    }
    let habilitadas=|v:Vec<MarcaIntervalar>|->Result<std::collections::BTreeSet<IdentidadeMarca>,ErroIntervalo>{
        let gs=agrupar_ativos(v.clone(),borda);
        let rs=projetar_grupos_de_fontes(&v,&gs,local,esc)?;
        let mut out=std::collections::BTreeSet::new();
        for (g,r) in gs.into_iter().zip(rs){if !r.is_empty(){out.extend(g);}}
        Ok(out)
    };
    let inferior=habilitadas(certas)?;let superior=habilitadas(possiveis)?;
    if !inferior.is_subset(&superior){return Err(ErroIntervalo::Causalidade);}
    Ok((inferior,superior))
}

/// S370: registro de uma elegibilidade RIL provada mesmo que
/// algum quantum de chegada ainda seja desconhecido. Não é
/// MarcaLocal exata, não é resposta SPI, não é uma Uint.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct GrupoRilDependente{
    pub ids:Vec<IdentidadeMarca>,
    pub relacoes:Vec<(IdentidadeMarca,IdentidadeMarca)>,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RegistroRilDependente{
    pub local:super::grupos_locais::Localidade,
    pub celula:super::super::sdom::ril_campo::CelulaRil,
    pub observado:TempoDependente,
    pub limites_observado:IntervaloInstante,
    pub marcas_ativas:Vec<(MarcaIntervalar,TempoDependente)>,
    pub grupos:Vec<GrupoRilDependente>,
}
/// A região vem do centro material da localidade. Preservar
/// TODO o conjunto de marcas ativas (inclusive predecessores
/// em outros grupos); as relações são apenas parte do grupo.
pub fn certificar_registro_ril_dependente<F,G>(
    local:super::grupos_locais::Localidade,marcas:&[(MarcaIntervalar,TempoDependente)],agora:TempoDependente,borda:BordaJanelaFonte,
    campo:&super::super::sdom::ril_campo::CampoRilCandidato,esc:&super::super::sdom::ril_campo::EscalasRil,
    ordem:F,limites:G
)->Result<Option<RegistroRilDependente>,ErroIntervalo>
where F:Fn(TempoDependente,TempoDependente)->Result<OrdemProvada,ErroIntervalo>,G:Fn(TempoDependente)->Result<IntervaloInstante,ErroIntervalo>{
    use super::grupos_locais::Localidade;
    let centro=match local{Localidade::SomaUstr{voxel,..}=>voxel,_=>return Err(ErroIntervalo::Identidade)};
    let Some(celula)=campo.localizar(centro).map_err(|_|ErroIntervalo::Causalidade)?else{return Ok(None);};
    let g=match provar_grupos_correlacionados(marcas,agora,borda,&ordem,&limites)?{
        GruposCorrelacionados::Provados(g)=>g,GruposCorrelacionados::Refinar{..}=>return Ok(None)
    };
    let bruto=marcas.iter().map(|x|x.0).collect::<Vec<_>>();
    let relacoes=projetar_grupos_de_fontes(&bruto,&g,celula,esc)?;
    if !relacoes.iter().any(|x|!x.is_empty()){return Ok(None);}
    let ids=g.iter().flatten().copied().collect::<std::collections::BTreeSet<_>>();
    let mut ativas=vec![];
    for &(mut m,t) in marcas{
        if ids.contains(&m.id){m.chegou=limites(t)?;ativas.push((m,t));}
    }
    ativas.sort_by_key(|x|x.0.id);
    let grupos=g.into_iter().zip(relacoes).map(|(ids,relacoes)|GrupoRilDependente{ids,relacoes}).collect();
    Ok(Some(RegistroRilDependente{local,celula,observado:agora,limites_observado:limites(agora)?,marcas_ativas:ativas,grupos}))
}

/// S353: desvelar marcas exatas somente quando o grupo correlacionado
/// já é invariante e TODAS as chegadas vigentes (inclusive a
/// observação) foram resolvidas. Não selecionar extremos nem
/// reconstruir marcas ausentes. O registro é de leitura, não
/// publicação de Uint/descarga. O grupo deve coincidir com o
/// registro de referência de chegada exata.
pub fn desvelar_registro_local<F,G>(local:super::grupos_locais::Localidade,marcas:&[(MarcaIntervalar,TempoDependente)],agora:TempoDependente,borda:BordaJanelaFonte,
    ordem:F,limites:G)->Result<Option<(super::grupos_locais::RegistroPcrtLocal,Instante,Vec<Vec<IdentidadeMarca>>)>,ErroIntervalo>
where F:Fn(TempoDependente,TempoDependente)->Result<OrdemProvada,ErroIntervalo>,G:Fn(TempoDependente)->Result<IntervaloInstante,ErroIntervalo>{
    use super::grupos_locais::{RegistroPcrtLocal,MarcaLocal};
    let g=match provar_grupos_correlacionados(marcas,agora,borda,&ordem,&limites)?{
        GruposCorrelacionados::Provados(g)=>g,GruposCorrelacionados::Refinar{..}=>return Ok(None)
    };
    let ag=limites(agora)?;if ag.minimo!=ag.maximo{return Ok(None);}
    let ativos=g.iter().flatten().copied().collect::<std::collections::BTreeSet<_>>();
    let mut lotes=std::collections::BTreeMap::<Instante,Vec<MarcaLocal>>::new();
    for &(m,t) in marcas{
        if !ativos.contains(&m.id){continue;}
        let i=limites(t)?;if i.minimo!=i.maximo{return Ok(None);}
        lotes.entry(i.minimo).or_default().push(MarcaLocal{id:m.id,fonte:m.fonte,magnitude:m.magnitude,chegou:i.minimo});
    }
    let mut r=RegistroPcrtLocal::novo(local);
    for (t,mut ms) in lotes{ms.sort_by_key(|m|m.id);r.receber_lote(local,t,&ms).map_err(|_|ErroIntervalo::Causalidade)?;}
    let ex=r.grupos(ag.minimo,borda).map_err(|_|ErroIntervalo::Causalidade)?.into_iter().map(|x|x.marcas.into_iter().map(|m|m.id).collect::<Vec<_>>()).collect::<Vec<_>>();
    if ex!=g{return Err(ErroIntervalo::Identidade);}
    Ok(Some((r,ag.minimo,g)))
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::grupos_locais::{OrigemPcrt,Localidade,RegistroPcrtLocal,MarcaLocal};
    use crate::Voxel;
    #[test]
    fn s392_crivo_superconjunto_nao_autoriza_nem_exige_ordem_irrelevante(){
        use crate::adam::{transducao::transdutor_candidato::{UtrdAuditiva,OrigemTransdutiva},sdom::{ril_configuracao::carregar_fixture,ril_campo::{EscalasRil,RegiaoRelacional,CelulaRil}}};
        let _c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let t=Instante::de_femtossegundos;let d=crate::Duracao::de_femtossegundos;
        let a=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:7,ponto:0};let b=OrigemTransdutiva{ponto:1,..a};
        let RegiaoRelacional::Ril(cel)=esc.projetar_fontes(a,b,Some(d(500_000_000_000)),Some(100_000_000_000))else{panic!("fonte fora");};
        let mut ag=AgendaDependente::<u8>::nova();
        let mut ms=vec![];
        for (i,(o,e,fonte,lo,hi)) in [(a,0,10_000_000_000_000,20_000_000_000_000,20_000_000_000_010),
            (a,1,10_500_000_000_000,21_000_000_000_000,21_000_000_000_100),
            (b,0,10_600_000_000_000,21_000_000_000_050,21_000_000_000_150)].into_iter().enumerate(){
            let base=BaseTemporal(i as u64);let chegou=IntervaloInstante::novo(t(lo),t(hi)).unwrap();ag.base(base,chegou).unwrap();
            ms.push((MarcaIntervalar{id:IdentidadeMarca{origem:OrigemPcrt::Utrd(o),ramo:0,emissao:e},fonte:t(fonte),magnitude:1,chegou},TempoDependente{base,atraso:d(0)}));
        }
        let agora=ms[2].1;
        assert!(matches!(provar_grupos_correlacionados(&ms,agora,BordaJanelaFonte::AteLimite,|a,b|ag.ordem(a,b),|t|ag.limites(t)).unwrap(),GruposCorrelacionados::Refinar{..}));
        let bom=crivo_liberacao_possivel(&ms,agora,BordaJanelaFonte::AteLimite,cel,&esc,|a,b|ag.ordem(a,b),|t|ag.limites(t)).unwrap();
        assert!(bom.contains(&ms[2].0.id));
        let ruim=CelulaRil{r:(cel.r+1)%64,..cel};
        assert!(crivo_liberacao_possivel(&ms,agora,BordaJanelaFonte::AteLimite,ruim,&esc,|a,b|ag.ordem(a,b),|t|ag.limites(t)).unwrap().is_empty());
        // Todas as realizações por subconjunto de presença
        // estão contidas no resultado POSSÍVEL da mesma célula.
        for mask in 0..8{
            let v=ms.iter().enumerate().filter_map(|(i,m)|(mask&(1<<i)!=0).then_some(m.0)).collect::<Vec<_>>();
            let gs=agrupar_ativos(v.clone(),BordaJanelaFonte::AteLimite);
            let rel=projetar_grupos_de_fontes(&v,&gs,cel,&esc).unwrap();
            for (g,r) in gs.iter().zip(rel){if !r.is_empty(){assert!(g.iter().all(|id|bom.contains(id)));}}
        }
        println!("S392 crivo de possibilidade: 8 subconjuntos, exclusão de região sem resolver relógios, nenhuma autorização positiva pelo crivo");
        let (inf,sup)=crivo_liberacao_limites(&ms,agora,BordaJanelaFonte::AteLimite,cel,&esc,|a,b|ag.ordem(a,b),|t|ag.limites(t)).unwrap();
        assert!(!inf.contains(&ms[2].0.id)&&sup.contains(&ms[2].0.id));
        // Uma quarta marca de presença incerta não pode retirar
        // as três cuja presença já está provada.
        let mut m=ms[2].0;m.id.emissao=1;m.fonte=t(10_700_000_000_000);
        let base=BaseTemporal(3);m.chegou=IntervaloInstante::novo(t(21_999_999_999_999),t(22_000_000_000_001)).unwrap();
        ag.base(base,m.chegou).unwrap();ms.push((m,TempoDependente{base,atraso:d(0)}));
        let base=BaseTemporal(4);ag.base(base,IntervaloInstante::novo(t(22_000_000_000_000),t(22_000_000_000_000)).unwrap()).unwrap();
        let agora=TempoDependente{base,atraso:d(0)};
        assert!(matches!(provar_grupos_correlacionados(&ms,agora,BordaJanelaFonte::AteLimite,|a,b|ag.ordem(a,b),|t|ag.limites(t)).unwrap(),GruposCorrelacionados::Refinar{..}));
        let (inf,sup)=crivo_liberacao_limites(&ms,agora,BordaJanelaFonte::AteLimite,cel,&esc,|a,b|ag.ordem(a,b),|t|ag.limites(t)).unwrap();
        assert!(inf.contains(&ms[2].0.id));assert!(inf.is_subset(&sup));
        for n in 3..=4{
            let v=ms[..n].iter().map(|m|m.0).collect::<Vec<_>>();
            let gs=agrupar_ativos(v.clone(),BordaJanelaFonte::AteLimite);
            let rs=projetar_grupos_de_fontes(&v,&gs,cel,&esc).unwrap();
            let real=gs.into_iter().zip(rs).filter(|(_,r)|!r.is_empty()).flat_map(|(g,_)|g).collect::<std::collections::BTreeSet<_>>();
            assert!(inf.is_subset(&real)&&real.is_subset(&sup));
        }
        println!("S397 liberação invariante positiva/negativa, presença opcional conservada; não constitui grupo");
    }
    #[test]
    fn s363_prefixo_fechado_preserva_eventos_e_dependencias(){
        let t=Instante::de_femtossegundos;let d=crate::Duracao::de_femtossegundos;
        for a0 in 10..=12{for b0 in 12..=16{for c0 in 15..=18{
            let mut a=AgendaDependente::<u8>::nova();
            let mut es=vec![];
            for (id,l,h,x) in [(0,10,12,a0),(1,12,16,b0),(2,15,18,c0),(3,19,20,19)]{
                assert!(l<=x&&x<=h);
                let base=BaseTemporal(id);a.base(base,IntervaloInstante::novo(t(l),t(h)).unwrap()).unwrap();
                let e=EventoDependente{id,tempo:TempoDependente{base,atraso:d(0)},efeito:id as u8};
                a.agendar(e).unwrap();es.push(e);
            }
            assert_eq!(a.prefixo_sobreposto().unwrap(),es[..3]);
            assert!(a.remover_prefixo_independente(&es[..2]).is_err());
            a.remover_prefixo_independente(&es[..3]).unwrap();
            assert_eq!(a.proximo().unwrap(),ProximoDependente::LoteProvado(vec![es[3]]));
        }}}
    }
    #[test]
    fn s357_alias_provado_preserva_ordem_identidade_e_refino(){
        let t=Instante::de_femtossegundos;let d=crate::Duracao::de_femtossegundos;
        let mut a=AgendaDependente::<u8>::nova();
        let x=BaseTemporal(0);let y=BaseTemporal(1);let z=BaseTemporal(2);
        for (b,l,h) in [(x,100,120),(y,105,124),(z,110,129)]{a.base(b,IntervaloInstante::novo(t(l),t(h)).unwrap()).unwrap();}
        let tempo=|b|TempoDependente{base:b,atraso:d(0)};
        for (id,b) in [(0,x),(1,y),(2,z)]{a.agendar(EventoDependente{id,tempo:tempo(b),efeito:id as u8}).unwrap();}
        assert!(matches!(a.proximo().unwrap(),ProximoDependente::Refinar(_)));
        assert!(a.correlacionar(x,y,d(5)).unwrap());
        assert!(a.correlacionar(y,z,d(5)).unwrap());
        assert_eq!(a.ordem(tempo(x),tempo(z)),Ok(OrdemProvada::Antes));
        assert_eq!(a.limites(tempo(x)).unwrap(),IntervaloInstante::novo(t(100),t(119)).unwrap());
        let l=match a.proximo().unwrap(){ProximoDependente::LoteProvado(l)=>l,_=>panic!("ordem não provada")};assert_eq!(l[0].id,0);a.remover_lote_provado(&l).unwrap();
        a.refinar(z,IntervaloInstante::novo(t(114),t(114)).unwrap()).unwrap();
        assert_eq!(a.limites(tempo(x)).unwrap(),IntervaloInstante::novo(t(104),t(104)).unwrap());
        assert_eq!(a.limites(tempo(y)).unwrap().minimo,t(109));
        assert!(a.correlacionar(x,z,d(11)).is_err());
        println!("S357 alias provado: todos IDs mantidos, refino no descendente estreitou as três bases");
    }
    /// S370 usa a própria geometria da carta para obter um centro
    /// de célula de relação de fontes. Enumera realizações exatas
    /// de dois relógios, verifica o mesmo grupo e relações.
    #[test]
    fn s370_registro_ril_dependente_contra_realizacoes_exatas(){
        use crate::adam::{transducao::transdutor_candidato::{UtrdAuditiva,OrigemTransdutiva},sdom::{ril_configuracao::carregar_fixture,ril_campo::{EscalasRil,RegiaoRelacional}}};
        let c=carregar_fixture();let campo=c.campo(UtrdAuditiva::Esquerda);
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let t=Instante::de_femtossegundos;let d=crate::Duracao::de_femtossegundos;
        let a=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:7,ponto:0};let b=OrigemTransdutiva{ponto:1,..a};
        let RegiaoRelacional::Ril(cel)=esc.projetar_fontes(a,b,Some(d(500_000_000_000)),Some(100_000_000_000))else{panic!("fonte fora");};
        let caixa=campo.caixa_celula(cel).unwrap().unwrap();let p=caixa.min();let q=caixa.max();
        let centro=Voxel::novo((p.x+q.x)/2,(p.y+q.y)/2,(p.z+q.z)/2);assert_eq!(campo.localizar(centro).unwrap(),Some(cel));
        let loc=Localidade::SomaUstr{id:7,voxel:centro};
        let mut ag=AgendaDependente::<u8>::nova();let x=BaseTemporal(0);let y=BaseTemporal(1);
        ag.base(x,IntervaloInstante::novo(t(2_000_000_000_000),t(2_000_000_000_003)).unwrap()).unwrap();
        ag.base(y,IntervaloInstante::novo(t(2_000_000_000_010),t(2_000_000_000_013)).unwrap()).unwrap();
        let tp=|b,z|TempoDependente{base:b,atraso:d(z)};
        let mk=|o,e,f,z| (MarcaIntervalar{id:IdentidadeMarca{origem:OrigemPcrt::Utrd(o),ramo:0,emissao:e},fonte:t(f),magnitude:1,chegou:ag.limites(z).unwrap()},z);
        let ms=vec![mk(a,0,0,tp(x,0)),mk(a,1,500_000_000_000,tp(x,1)),mk(b,0,600_000_000_000,tp(y,0))];
        let obs=tp(y,0);
        let r=certificar_registro_ril_dependente(loc,&ms,obs,BordaJanelaFonte::AteLimite,campo,&esc,|a,b|ag.ordem(a,b),|t|ag.limites(t)).unwrap().unwrap();
        assert_eq!(r.marcas_ativas.len(),3);assert_eq!(r.grupos.len(),1);assert_eq!(r.grupos[0].relacoes,vec![(ms[1].0.id,ms[2].0.id)]);
        for xx in 2_000_000_000_000..=2_000_000_000_003{for yy in 2_000_000_000_010..=2_000_000_000_013{
            let mut ex=AgendaDependente::<u8>::nova();ex.base(x,IntervaloInstante::novo(t(xx),t(xx)).unwrap()).unwrap();ex.base(y,IntervaloInstante::novo(t(yy),t(yy)).unwrap()).unwrap();
            let(g,agora,_)=desvelar_registro_local(loc,&ms,obs,BordaJanelaFonte::AteLimite,|a,b|ex.ordem(a,b),|t|ex.limites(t)).unwrap().unwrap();
            let gs=super::super::ril_marcas_locais::projetar_grupos_locais(&g,agora,BordaJanelaFonte::AteLimite,campo,&esc).unwrap();
            assert_eq!(gs[0].relacoes_compativeis.iter().map(|&(i,j)|(gs[0].medidas[i].id,gs[0].medidas[j].id)).collect::<Vec<_>>(),r.grupos[0].relacoes);
        }}
        println!("S370 16 realizações exatas preservam o grupo e as relações do registro dependente");
    }
    #[test]
    fn s353_desvelamento_exato_do_grupo_nao_escolhe_extremos(){
        let t=Instante::de_femtossegundos;let d=crate::Duracao::de_femtossegundos;
        let mut a=AgendaDependente::<u8>::nova();let b=BaseTemporal(1);let c=BaseTemporal(2);
        a.base(b,IntervaloInstante::novo(t(100),t(105)).unwrap()).unwrap();
        a.base(c,IntervaloInstante::novo(t(110),t(115)).unwrap()).unwrap();
        let x=TempoDependente{base:b,atraso:d(0)};let y=TempoDependente{base:c,atraso:d(0)};
        let marca=|n,z|MarcaIntervalar{id:IdentidadeMarca{origem:OrigemPcrt::Uint(n),ramo:0,emissao:0},fonte:t(u128::from(n)),magnitude:10+n,chegou:a.limites(z).unwrap()};
        let ms=[(marca(1,x),x),(marca(2,y),y)];let loc=Localidade::SomaUstr{id:5,voxel:Voxel::novo(0,0,0)};
        assert!(desvelar_registro_local(loc,&ms,y,BordaJanelaFonte::AteLimite,|x,y|a.ordem(x,y),|t|a.limites(t)).unwrap().is_none());
        a.refinar(c,IntervaloInstante::novo(t(113),t(113)).unwrap()).unwrap();
        assert!(desvelar_registro_local(loc,&ms,y,BordaJanelaFonte::AteLimite,|x,y|a.ordem(x,y),|t|a.limites(t)).unwrap().is_none());
        a.refinar(b,IntervaloInstante::novo(t(102),t(102)).unwrap()).unwrap();
        let (r,ag,g)=desvelar_registro_local(loc,&ms,y,BordaJanelaFonte::AteLimite,|x,y|a.ordem(x,y),|t|a.limites(t)).unwrap().unwrap();
        assert_eq!(ag,t(113));assert_eq!(g,vec![vec![ms[0].0.id,ms[1].0.id]]);
        let v=r.grupos(ag,BordaJanelaFonte::AteLimite).unwrap();assert_eq!(v[0].local,loc);
        assert_eq!(v[0].marcas.iter().map(|m|(m.id,m.fonte,m.magnitude,m.chegou)).collect::<Vec<_>>(),vec![(ms[0].0.id,t(1),11,t(102)),(ms[1].0.id,t(2),12,t(113))]);
        println!("S353 grupo dependente preservado; nenhum instante escolhido antes de ambas bases exatas");
    }
    #[test]
    fn s277_presenca_correlacionada_sem_hora_inventada(){
        let t=Instante::de_femtossegundos;let d=crate::Duracao::de_femtossegundos;
        let mut a=AgendaDependente::<u8>::nova();
        let b=BaseTemporal(1);let c=BaseTemporal(2);
        a.base(b,IntervaloInstante::novo(t(100),t(105)).unwrap()).unwrap();
        a.base(c,IntervaloInstante::novo(t(102),t(108)).unwrap()).unwrap();
        let tempo=|base,atraso|TempoDependente{base,atraso:d(atraso)};
        let marca=|n,x|MarcaIntervalar{id:IdentidadeMarca{origem:OrigemPcrt::Uint(n),ramo:0,emissao:0},fonte:t(u128::from(n)),magnitude:1,chegou:a.limites(x).unwrap()};
        let x=tempo(b,0);let y=tempo(b,1);let z=tempo(c,0);
        let xs=[(marca(1,x),x),(marca(2,y),y)];
        let r=provar_grupos_correlacionados(&xs,y,BordaJanelaFonte::AteLimite,|x,y|a.ordem(x,y),|x|a.limites(x)).unwrap();
        assert_eq!(r,GruposCorrelacionados::Provados(vec![vec![xs[0].0.id,xs[1].0.id]]));
        let ys=[xs[0],(marca(3,z),z)];
        assert!(matches!(provar_grupos_correlacionados(&ys,y,BordaJanelaFonte::AteLimite,|x,y|a.ordem(x,y),|x|a.limites(x)).unwrap(),GruposCorrelacionados::Refinar{..}));
        let loc=Localidade::SomaUstr{id:5,voxel:Voxel::novo(0,0,0)};
        for base in 100..=105{
            let mut r=RegistroPcrtLocal::novo(loc);let a=MarcaLocal{id:xs[0].0.id,fonte:xs[0].0.fonte,magnitude:1,chegou:t(base)};
            let b=MarcaLocal{id:xs[1].0.id,fonte:xs[1].0.fonte,magnitude:1,chegou:t(base+1)};
            r.receber_lote(loc,t(base),&[a]).unwrap();r.receber_lote(loc,t(base+1),&[b]).unwrap();
            let g=r.grupos(t(base+1),BordaJanelaFonte::AteLimite).unwrap();
            assert_eq!(g[0].marcas.iter().map(|m|m.id).collect::<Vec<_>>(),vec![a.id,b.id]);
        }
        println!("S277 presença por correlação provada nas 6 realizações; chegada de outra base indeterminada exige refino");
    }
    #[test]
    fn s271_agenda_conserva_correlacao_e_exige_refino(){
        let t=Instante::de_femtossegundos;
        let d=crate::Duracao::de_femtossegundos;
        let make=|id,base,atraso|EventoDependente{id,tempo:TempoDependente{base:BaseTemporal(base),atraso:d(atraso)},efeito:id};
        let mut a=AgendaDependente::nova();
        a.base(BaseTemporal(1),IntervaloInstante::novo(t(100),t(105)).unwrap()).unwrap();
        a.base(BaseTemporal(2),IntervaloInstante::novo(t(103),t(108)).unwrap()).unwrap();
        let es=[make(1,1,0),make(2,1,1),make(3,1,1),make(4,2,0),make(5,2,10)];
        for &e in &es{a.agendar(e).unwrap();}
        // Os intervalos dos dois primeiros se sobrepõem, mas
        // derivam do mesmo instante físico e o atraso é exato.
        assert_eq!(a.ordem(es[0].tempo,es[1].tempo),Ok(OrdemProvada::Antes));
        assert_eq!(a.ordem(es[1].tempo,es[2].tempo),Ok(OrdemProvada::MesmoQuantum));
        assert_eq!(a.proximo(),Ok(ProximoDependente::Refinar(vec![BaseTemporal(1),BaseTemporal(2)])));
        assert_eq!(a.remover_lote_provado(&[es[0]]),Err(ErroIntervalo::Causalidade));
        a.refinar(BaseTemporal(2),IntervaloInstante::novo(t(108),t(108)).unwrap()).unwrap();
        let mut lotes=vec![];
        while let ProximoDependente::LoteProvado(v)=a.proximo().unwrap(){lotes.push(v.iter().map(|e|e.id).collect::<Vec<_>>());a.remover_lote_provado(&v).unwrap();}
        assert_eq!(lotes,vec![vec![1],vec![2,3],vec![4],vec![5]]);
        for x in 100..=105{
            let mut ex=es.map(|e|((if e.tempo.base==BaseTemporal(1){x}else{108})+e.tempo.atraso.femtossegundos(),e.id));
            ex.sort_unstable();let mut g:Vec<(u128,Vec<u64>)>=vec![];
            for (t,id) in ex{if let Some(l)=g.last_mut(){if l.0==t{l.1.push(id);continue;}}g.push((t,vec![id]));}
            assert_eq!(lotes,g.into_iter().map(|x|x.1).collect::<Vec<_>>());
        }
        println!("S271 agenda simbólica: ordem correlacionada e simultaneidade provadas; 6 realizações exatas iguais, empate incerto obriga refino");
    }
    #[test]
    fn s248_ril_invariante_nao_presume_chegadas_equivalentes(){
        use crate::adam::{sdom::{ril_campo::{EscalasRil,RegiaoRelacional},ril_temporal::MedidaRil},transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let t=|us:u128|Instante::de_femtossegundos(us*1_000_000_000);
        let i=|a,b|IntervaloInstante::novo(t(a),t(b)).unwrap();
        let id=|ponto,emissao|IdentidadeMarca{origem:OrigemPcrt::Utrd(OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:32,ponto}),ramo:0,emissao};
        let vs=[MarcaIntervalar{id:id(1,0),fonte:t(0),magnitude:1,chegou:i(300,321)},
            MarcaIntervalar{id:id(1,1),fonte:t(500),magnitude:1,chegou:i(900,925)},
            MarcaIntervalar{id:id(2,0),fonte:t(600),magnitude:1,chegou:i(840,1020)}];
        let OrigemPcrt::Utrd(a)=vs[1].id.origem else{panic!()};
        let OrigemPcrt::Utrd(b)=vs[2].id.origem else{panic!()};
        let RegiaoRelacional::Ril(c)=esc.projetar_fontes(a,b,Some(crate::Duracao::de_femtossegundos(500_000_000_000)),Some(100_000_000_000))else{panic!()};
        let CompatibilidadesInvariantes::Provadas(g)=provar_compatibilidades(&vs,i(1100,1200),BordaJanelaFonte::AteLimite,c,&esc).unwrap()else{panic!()};
        assert!(g.iter().flatten().any(|&(a,b)|a==vs[1].id&&b==vs[2].id));
        // Conferência independente usando o método normal de projeção,
        // com todas escolhas de extremos possíveis dos instantes.
        for k in 0..8{
            let m=|j:usize|{let z=vs[j];let OrigemPcrt::Utrd(o)=z.id.origem else{panic!()};let chegada=if k&(1<<j)==0{z.chegou.minimo}else{z.chegou.maximo};
                MedidaRil{origem:o,emissao:z.id.emissao,fonte:z.fonte,chegada,atraso:crate::Duracao::de_femtossegundos(chegada.femtossegundos()-z.fonte.femtossegundos()),
                i_fonte:(j==1).then_some(crate::Duracao::de_femtossegundos(500_000_000_000)),i_chegada:None,
                l_fonte:crate::Duracao::de_femtossegundos(z.fonte.femtossegundos()),l_chegada:crate::Duracao::de_femtossegundos(chegada.femtossegundos())}
            };
            let mut reais=vec![];for j in 0..3{for l in 0..3{if esc.projetar(&m(j),&m(l))==RegiaoRelacional::Ril(c){reais.push((vs[j].id,vs[l].id));}}}
            assert_eq!(g,vec![reais]);
        }
        assert!(matches!(provar_compatibilidades(&vs,i(880,1000),BordaJanelaFonte::AteLimite,c,&esc).unwrap(),CompatibilidadesInvariantes::Refinar(_)));
        println!("S248 região RIL invariante em 8 realizações com ordens de chegada diferentes; presença incerta exige refino");
    }
    #[test]
    fn s241_arrival_bounds_nao_inventam_ordem_nem_marca(){
        let t=|ms:u128|Instante::de_femtossegundos(ms*1_000_000_000_000);
        let i=|a,b|IntervaloInstante::novo(t(a),t(b)).unwrap();
        assert_eq!(i(2,3).ordem(i(3,4)),OrdemProvada::Indeterminada);
        assert_eq!(i(2,3).ordem(i(4,5)),OrdemProvada::Antes);
        assert_eq!(i(3,3).ordem(i(3,3)),OrdemProvada::MesmoQuantum);
        let m=|id,fs,chegou|MarcaIntervalar{id:IdentidadeMarca{origem:OrigemPcrt::Uint(id),ramo:0,emissao:0},fonte:t(fs),magnitude:id,chegou};
        let ms=[m(1,0,i(200,205)),m(2,50,i(204,210)),m(3,110,i(230,238))];
        let GruposInvariantes::Provados(g)=provar_grupos(&ms,i(240,245),BordaJanelaFonte::Estrita).unwrap()else{panic!()};
        let loc=Localidade::Ustr{id:7,ponta:0,voxel:Voxel::novo(0,0,0)};
        // 8 escolhas de extremos das chegadas, 2 observações:
        // confrontar o efeito exato do registro local em cada caso.
        for k in 0..8{
            let mut a=ms.iter().enumerate().map(|(j,m)|MarcaLocal{id:m.id,fonte:m.fonte,magnitude:m.magnitude,chegou:if k&(1<<j)==0{m.chegou.minimo}else{m.chegou.maximo}}).collect::<Vec<_>>();
            a.sort_by_key(|m|m.chegou);let mut r=RegistroPcrtLocal::novo(loc);
            let mut p=0;while p<a.len(){let t=a[p].chegou;let q=p+a[p..].partition_point(|m|m.chegou==t);r.receber_lote(loc,t,&a[p..q]).unwrap();p=q;}
            for t in [t(240),t(245)]{assert_eq!(r.grupos(t,BordaJanelaFonte::Estrita).unwrap().into_iter().map(|g|g.marcas.into_iter().map(|m|m.id).collect::<Vec<_>>()).collect::<Vec<_>>(),g);}
        }
        assert!(matches!(provar_grupos(&ms,i(203,207),BordaJanelaFonte::Estrita).unwrap(),GruposInvariantes::Refinar(_)));
        println!("S241 efeito local de grupo comprovado em 16 realizacoes de limites; sobreposição exige refino, sem inserir tempo inventado");
    }
}

/// S461: checkpoint canônico dos relógios dependentes. Salvar as
/// bases ORIGINAIS e aliases, não apenas os limites de cada efeito:
/// intervalos que se sobrepõem podem ter precedência exata por correlação.
/// Cabe ao coordenador garantir um corte entre transformações.
impl<E:Copy+Eq> AgendaDependente<E>{
    pub(crate) fn checkpoint<F>(&self,bytes:usize,max:u64,mut cod:F)->Result<Vec<u8>,ErroIntervalo>
    where F:FnMut(&E)->Result<Vec<u8>,ErroIntervalo>{
        let mut b=Vec::new();
        let put=|v:&mut Vec<u8>,p:&[u8]|->Result<(),ErroIntervalo>{
            if v.len().checked_add(p.len()).is_none_or(|n|n>bytes){return Err(ErroIntervalo::Capacidade);}
            v.extend_from_slice(p);Ok(())
        };
        let n=|v:&mut Vec<u8>,n:usize|->Result<(),ErroIntervalo>{
            let n=u64::try_from(n).map_err(|_|ErroIntervalo::Capacidade)?;
            if n>max{return Err(ErroIntervalo::Capacidade);}
            put(v,&n.to_le_bytes())
        };
        put(&mut b,b"V21DEP01")?;n(&mut b,self.bases.len())?;
        for (id,i) in &self.bases{
            put(&mut b,&id.0.to_le_bytes())?;put(&mut b,&i.minimo.femtossegundos().to_le_bytes())?;put(&mut b,&i.maximo.femtossegundos().to_le_bytes())?;
        }
        n(&mut b,self.correlacoes.len())?;
        for (id,t) in &self.correlacoes{
            put(&mut b,&id.0.to_le_bytes())?;put(&mut b,&t.base.0.to_le_bytes())?;put(&mut b,&t.atraso.femtossegundos().to_le_bytes())?;
        }
        n(&mut b,self.eventos.len())?;
        for (id,e) in &self.eventos{
            self.limites(e.tempo)?;
            put(&mut b,&id.to_le_bytes())?;put(&mut b,&e.tempo.base.0.to_le_bytes())?;put(&mut b,&e.tempo.atraso.femtossegundos().to_le_bytes())?;
            let p=cod(&e.efeito)?;put(&mut b,&u64::try_from(p.len()).map_err(|_|ErroIntervalo::Capacidade)?.to_le_bytes())?;put(&mut b,&p)?;
        }
        Ok(b)
    }
    pub(crate) fn retomar<F>(d:&[u8],bytes:usize,max:u64,mut dec:F)->Result<Self,ErroIntervalo>
    where F:FnMut(&[u8])->Result<E,ErroIntervalo>{
        use ErroIntervalo::*;
        if d.len()>bytes{return Err(Capacidade);}
        let mut pos=0usize;
        let ler=|pos:&mut usize,n:usize|->Result<&[u8],ErroIntervalo>{
            let f=pos.checked_add(n).ok_or(Capacidade)?;let b=d.get(*pos..f).ok_or(Identidade)?;*pos=f;Ok(b)
        };
        let u=|p:&mut usize|->Result<u64,ErroIntervalo>{Ok(u64::from_le_bytes(ler(p,8)?.try_into().map_err(|_|Identidade)?))};
        let t=|p:&mut usize|->Result<u128,ErroIntervalo>{Ok(u128::from_le_bytes(ler(p,16)?.try_into().map_err(|_|Identidade)?))};
        let tempo=|p:&mut usize|->Result<TempoDependente,ErroIntervalo>{Ok(TempoDependente{base:BaseTemporal(u(p)?),atraso:crate::Duracao::de_femtossegundos(t(p)?)})};
        let n=|p:&mut usize|->Result<u64,ErroIntervalo>{let n=u(p)?;if n>max{Err(Capacidade)}else{Ok(n)}};
        if ler(&mut pos,8)?!=b"V21DEP01"{return Err(Identidade);}
        let mut a=Self::nova();let mut last=None;
        for _ in 0..n(&mut pos)?{
            let id=BaseTemporal(u(&mut pos)?);
            if last.is_some_and(|x|id<=x){return Err(Ordem);}last=Some(id);
            let i=IntervaloInstante::novo(Instante::de_femtossegundos(t(&mut pos)?),Instante::de_femtossegundos(t(&mut pos)?))?;
            a.base(id,i)?;
        }
        last=None;
        for _ in 0..n(&mut pos)?{
            let id=BaseTemporal(u(&mut pos)?);let b=tempo(&mut pos)?;
            if last.is_some_and(|x|id<=x)||id==b.base||!a.bases.contains_key(&id)||!a.bases.contains_key(&b.base){return Err(Identidade);}
            last=Some(id);a.correlacoes.insert(id,b);
        }
        for (&id,&b) in &a.correlacoes{
            if a.correlacoes.contains_key(&b.base){return Err(Causalidade);}
            let original=a.bases[&id];let real=a.bases[&b.base].somar(b.atraso)?;
            if real.minimo<original.minimo||real.maximo>original.maximo{return Err(Causalidade);}
        }
        let mut last=None;
        for _ in 0..n(&mut pos)?{
            let id=u(&mut pos)?;if last.is_some_and(|x|id<=x){return Err(Ordem);}last=Some(id);
            let tempo=tempo(&mut pos)?;let len=usize::try_from(u(&mut pos)?).map_err(|_|Capacidade)?;
            let efeito=dec(ler(&mut pos,len)?)?;
            a.agendar(EventoDependente{id,tempo,efeito})?;
        }
        if pos!=d.len(){return Err(Identidade);}Ok(a)
    }
}
#[cfg(test)]
mod checkpoint_dependente{
    use super::*;
    fn d(x:u128)->crate::Duracao{crate::Duracao::de_femtossegundos(x)}
    fn i(l:u128,h:u128)->IntervaloInstante{IntervaloInstante::novo(Instante::de_femtossegundos(l),Instante::de_femtossegundos(h)).unwrap()}
    fn t(b:u64,a:u128)->TempoDependente{TempoDependente{base:BaseTemporal(b),atraso:d(a)}}
    fn enc(x:&u64)->Result<Vec<u8>,ErroIntervalo>{Ok(x.to_le_bytes().to_vec())}
    fn dec(x:&[u8])->Result<u64,ErroIntervalo>{Ok(u64::from_le_bytes(x.try_into().map_err(|_|ErroIntervalo::Identidade)?))}
    fn continuar(mut a:AgendaDependente<u64>)->Vec<u8>{
        assert_eq!(a.ordem(t(0,7),t(1,0)).unwrap(),OrdemProvada::MesmoQuantum);
        assert!(matches!(a.proximo().unwrap(),ProximoDependente::Refinar(_)));
        a.refinar(BaseTemporal(2),i(150,150)).unwrap();
        a.refinar(BaseTemporal(1),i(107,107)).unwrap();
        let mut b=vec![];
        loop{match a.proximo().unwrap(){
            ProximoDependente::Vazia=>break,
            ProximoDependente::LoteProvado(es)=>{
                b.extend_from_slice(&(es.len() as u64).to_le_bytes());
                for e in &es{b.extend_from_slice(&e.id.to_le_bytes());let l=a.limites(e.tempo).unwrap();b.extend_from_slice(&l.minimo.femtossegundos().to_le_bytes());b.extend_from_slice(&l.maximo.femtossegundos().to_le_bytes());b.extend_from_slice(&e.efeito.to_le_bytes());}
                a.remover_lote_provado(&es).unwrap();
            },
            ProximoDependente::Refinar(_)=>panic!("refino faltante"),
        }}
        b.extend(a.checkpoint(1<<20,100,enc).unwrap());b
    }
    #[test]
    fn s461_checkpoint_dependente(){
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();
        let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);
        if modo=="retomar"{
            let p=pasta.unwrap();let a=AgendaDependente::retomar(&std::fs::read(p.join("agenda.bin")).unwrap(),1<<20,100,dec).unwrap();
            assert_eq!(continuar(a),std::fs::read(p.join("continuo.bin")).unwrap());
            println!("S461 agenda dependente retomada com correlações e traço idênticos");return;
        }
        let mut a=AgendaDependente::nova();
        for (k,l,h) in [(0,100,120),(1,107,127),(2,105,150)]{a.base(BaseTemporal(k),i(l,h)).unwrap();}
        assert!(a.correlacionar(BaseTemporal(0),BaseTemporal(1),d(7)).unwrap());
        for (id,b,atraso) in [(8,1,0),(9,0,7),(10,2,0),(11,0,20)]{a.agendar(EventoDependente{id,tempo:t(b,atraso),efeito:id+100}).unwrap();}
        let bin=a.checkpoint(1<<20,100,enc).unwrap();
        for j in 0..bin.len(){assert!(AgendaDependente::retomar(&bin[..j],1<<20,100,dec).is_err());}
        assert!(AgendaDependente::retomar(&bin,1<<20,1,dec).is_err());
        let c=continuar(a);let b=AgendaDependente::retomar(&bin,1<<20,100,dec).unwrap();
        assert_eq!(b.checkpoint(1<<20,100,enc).unwrap(),bin);assert_eq!(continuar(b),c);
        if modo=="produzir"{let p=pasta.unwrap();std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("agenda.bin"),bin).unwrap();std::fs::write(p.join("continuo.bin"),c).unwrap();}
        println!("S461 agenda dependente: alias, precedência, simultaneidade, refino e efeitos preservados; não checkpoint integral");
    }
}

pub(crate) mod checkpoint_intervalos{
    use super::*;
    use crate::adam::{sdom::ustr_encaminhamento::LeitorSinal,transducao::origens_fisicas::CatalogoRaizesCandidato};
    use super::super::grupos_locais::checkpoint_marcas::{put_id,get_id};
    pub(crate) fn put_t(b:&mut Vec<u8>,t:TempoDependente){b.extend(t.base.0.to_le_bytes());b.extend(t.atraso.femtossegundos().to_le_bytes());}
    pub(crate) fn get_t(l:&mut LeitorSinal<'_>)->Option<TempoDependente>{Some(TempoDependente{base:BaseTemporal(l.u64()?),atraso:crate::Duracao::de_femtossegundos(u128::from_le_bytes(l.ler(16)?.try_into().ok()?))})}
    pub(crate) fn put_l(b:&mut Vec<u8>,v:IntervaloInstante){b.extend(v.minimo.femtossegundos().to_le_bytes());b.extend(v.maximo.femtossegundos().to_le_bytes());}
    pub(crate) fn get_l(l:&mut LeitorSinal<'_>)->Option<IntervaloInstante>{IntervaloInstante::novo(l.instante()?,l.instante()?).ok()}
    pub(crate) fn put_m(b:&mut Vec<u8>,m:MarcaIntervalar){put_id(b,m.id);b.extend(m.fonte.femtossegundos().to_le_bytes());b.extend(m.magnitude.to_le_bytes());put_l(b,m.chegou);}
    pub(crate) fn get_m(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<MarcaIntervalar>{
        let m=MarcaIntervalar{id:get_id(l,c)?,fonte:l.instante()?,magnitude:l.u64()?,chegou:get_l(l)?};
        (m.magnitude>0&&m.fonte<=m.chegou.minimo).then_some(m)
    }
}
