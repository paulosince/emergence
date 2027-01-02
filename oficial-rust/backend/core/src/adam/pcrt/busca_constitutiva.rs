//! S214: busca constitutiva, distinta de recepção e disparo.
//! Ausência de resposta não se deduz de tempo transcorrido, trace
//! parcial ou silêncio de um observador. Uma demanda registrada
//! conserva a PRIMEIRA marca, prazo separado e pendências causais.
//! Fechar só após resolver eventos da busca efetivamente iniciada.
//! O resultado é uma lista de possíveis mediadoras observadas em
//! região compatível; ainda requer volume, sorteio e transação material.
use std::collections::{BTreeMap,BTreeSet};
use crate::Instante;
use crate::adam::sdom::{parametros::VIDA_MARCA,ril_campo::CelulaRil};
use super::{grupos_locais::{GrupoLocalElegivel,IdentidadeMarca,MarcaLocal,Localidade},ril_marcas_locais::GrupoMarcaRil};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroBusca{Causalidade,Prazo,Grupo,Identidade,Pendencia,Capacidade,Fechada}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum ResultadoBusca{EmCurso{pendencias:usize},RespostaConfirmada{uint:u64},ProntaParaVolume{ustrs:Vec<u64>},SemRegiaoObservada,Expirada}
pub struct BuscaConstitutiva{
    marcas:BTreeMap<IdentidadeMarca,MarcaLocal>,primeira:Instante,prazo:Instante,
    pendentes:BTreeSet<u64>,vistos:BTreeSet<u64>,resolvidos:u64,elegiveis:BTreeMap<u64,BTreeSet<CelulaRil>>,
    resposta:Option<u64>,agora:Instante,fechada:bool,
}
impl BuscaConstitutiva{
    /// Recebe demandante material real e prazo já calculado pelos
    /// relógios de procura dos ramos. Não fixa um novo prazo aqui.
    pub fn nova(g:&GrupoLocalElegivel,prazo:Instante,primeiro_evento:u64)->Result<Self,ErroBusca>{
        if g.marcas.is_empty(){return Err(ErroBusca::Grupo);}
        let primeira=g.marcas.iter().map(|m|m.fonte).min().unwrap();
        if g.observado>=prazo{return Err(ErroBusca::Prazo);}
        let mut marcas=BTreeMap::new();
        for &m in &g.marcas{
            if m.fonte>m.chegou||m.chegou>g.observado||m.magnitude==0{return Err(ErroBusca::Causalidade);}
            if prazo>=m.fonte.somar(VIDA_MARCA).ok_or(ErroBusca::Capacidade)?{return Err(ErroBusca::Prazo);}
            if marcas.insert(m.id,m).is_some(){return Err(ErroBusca::Identidade);}
        }
        Ok(Self{marcas,primeira,prazo,pendentes:BTreeSet::from([primeiro_evento]),vistos:BTreeSet::from([primeiro_evento]),
            resolvidos:0,elegiveis:BTreeMap::new(),resposta:None,agora:g.observado,fechada:false})
    }
    fn tempo(&self,t:Instante)->Result<(),ErroBusca>{
        if self.fechada{return Err(ErroBusca::Fechada);}if t<self.agora{return Err(ErroBusca::Causalidade);}Ok(())
    }
    pub fn primeira(&self)->Instante{self.primeira}
    pub fn prazo(&self)->Instante{self.prazo}
    pub fn pendencias(&self)->usize{self.pendentes.len()}
    pub fn celulas_elegiveis(&self,ustr:u64)->Option<&BTreeSet<CelulaRil>>{self.elegiveis.get(&ustr)}
    /// S49/S15: a repetição de um episódio já identificado não
    /// reabre nem alonga a vida da marca ou o relógio de procura.
    /// Reconhecer a repetição pertence à regra PCRT causal; NÃO
    /// inferir equivalência de um conjunto por nomes/contagens.
    pub fn repeticao_identificada(&self,t:Instante)->Result<(),ErroBusca>{self.tempo(t)}
    /// Resolver um evento observado e registrar seus efeitos futuros
    /// no mesmo lote. Indeterminação física mantém o token pendente.
    pub fn resolver_evento(&mut self,id:u64,t:Instante,filhos:&[u64])->Result<(),ErroBusca>{
        self.tempo(t)?;if !self.pendentes.contains(&id){return Err(ErroBusca::Pendencia);}
        let mut n=BTreeSet::new();
        for &e in filhos{if self.vistos.contains(&e)||!n.insert(e){return Err(ErroBusca::Identidade);}}
        let r=self.resolvidos.checked_add(1).ok_or(ErroBusca::Capacidade)?;
        self.pendentes.remove(&id);self.pendentes.extend(n.iter().copied());self.vistos.extend(n);self.resolvidos=r;self.agora=t;Ok(())
    }
    /// Região é relação de marcas no local FISICAMENTE observado.
    /// Só a mesma primeira demanda, não uma equivalência presumida
    /// pela mera coincidência do conjunto de origens.
    pub fn observar_mediadora(&mut self,g:&GrupoMarcaRil)->Result<(),ErroBusca>{
        let t=g.grupo.observado;self.tempo(t)?;
        let Some(celula)=g.local else{return Ok(());};if g.relacoes_compativeis.is_empty(){return Ok(());}
        if g.relacoes_compativeis.iter().any(|&(a,b)|a>=g.medidas.len()||b>=g.medidas.len()||a==b){return Err(ErroBusca::Grupo);}
        if g.grupo.marcas.len()!=self.marcas.len(){return Err(ErroBusca::Grupo);}
        for m in &g.grupo.marcas{
            let a=self.marcas.get(&m.id).ok_or(ErroBusca::Grupo)?;
            if a.fonte!=m.fonte||a.magnitude!=m.magnitude{return Err(ErroBusca::Grupo);}
        }
        // Estações dos trilhos são os centros dos somas. O
        // mesmo registro de SPP físico pode ser observado na
        // superfície ou no soma, sem converter marca em descarga.
        let id=match g.grupo.local{Localidade::Ustr{id,..}|Localidade::SomaUstr{id,..}=>id,_=>return Err(ErroBusca::Grupo)};
        self.elegiveis.entry(id).or_default().insert(celula);self.agora=t;Ok(())
    }
    /// Aceite validado pelo mecanismo de resposta da Uint (SPI,
    /// identidade e descarga). Registro de teste NÃO é uma descarga.
    pub fn registrar_resposta_validada(&mut self,uint:u64,t:Instante)->Result<(),ErroBusca>{
        self.tempo(t)?;if t>=self.prazo{return Err(ErroBusca::Prazo);}
        if self.resposta.is_none(){self.resposta=Some(uint);}
        self.agora=t;Ok(())
    }
    pub fn resultado(&self,t:Instante)->Result<ResultadoBusca,ErroBusca>{
        self.tempo(t)?;
        if let Some(uint)=self.resposta{return Ok(ResultadoBusca::RespostaConfirmada{uint});}
        if t>=self.prazo{return Ok(ResultadoBusca::Expirada);}
        if !self.pendentes.is_empty()||self.resolvidos==0{return Ok(ResultadoBusca::EmCurso{pendencias:self.pendentes.len()});}
        Ok(if self.elegiveis.is_empty(){ResultadoBusca::SemRegiaoObservada}else{ResultadoBusca::ProntaParaVolume{ustrs:self.elegiveis.keys().copied().collect()}})
    }
    /// Fechar resultado da busca depois de observar quiescência ou
    /// resposta. A ordem de nascimento permanece responsabilidade da
    /// operação física de escolha do volume e registro atômico.
    pub fn fechar(&mut self,t:Instante)->Result<ResultadoBusca,ErroBusca>{
        let r=self.resultado(t)?;
        if matches!(r,ResultadoBusca::EmCurso{..}){return Err(ErroBusca::Pendencia);}
        self.fechada=true;self.agora=t;Ok(r)
    }
}
/// S372: insumos do relógio de procura S14/S49, separados do
/// instante de observação (a chegada do último SPP à Ustr).
/// Não transformar o limite de vigência da marca em prazo
/// de procura: a política inicial e o ajuste físico continuam
/// exigidos. Todas as emissões permanecem no grupo.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PrimeiraMarcaRamo{
    pub origem:super::grupos_locais::OrigemPcrt,pub ramo:u64,
    pub fontes_simultaneas:Vec<IdentidadeMarca>,
    pub inicio:Instante,pub fim_marca:Instante,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct InsumosProcuraDependente{
    pub local:Localidade,pub celula:CelulaRil,
    pub observado:super::intervalo_causal::TempoDependente,
    pub limites:super::intervalo_causal::IntervaloInstante,
    pub marcas:Vec<(super::intervalo_causal::MarcaIntervalar,super::intervalo_causal::TempoDependente)>,
    pub relacoes:Vec<(IdentidadeMarca,IdentidadeMarca)>,
    pub primeiras:Vec<PrimeiraMarcaRamo>,
    pub teto_estrito_prazo:Instante,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ViabilidadePrazo{AntesOuNoInicio,OrdemIndeterminada,UltrapassaMarca,AdmissivelCronologicamente}
impl InsumosProcuraDependente{
    /// Só extrai de uma elegibilidade local comprovada. O grupo
    /// pode conter mais marcas que suas relações RIL compatíveis.
    /// As primeiras fontes empatadas são todas preservadas, sem
    /// desempatar por ID. Não instala a busca no relógio comum.
    pub(crate) fn de_registro(r:&super::intervalo_causal::RegistroRilDependente,indice:usize)->Result<Self,ErroBusca>{
        use super::grupos_locais::OrigemPcrt;
        let g=r.grupos.get(indice).ok_or(ErroBusca::Grupo)?;
        if g.relacoes.is_empty()||g.ids.is_empty(){return Err(ErroBusca::Grupo);}
        let ids=g.ids.iter().copied().collect::<BTreeSet<_>>();
        if ids.len()!=g.ids.len()||g.relacoes.iter().any(|(a,b)|a==b||!ids.contains(a)||!ids.contains(b)){return Err(ErroBusca::Grupo);}
        let mut marcas=vec![];let mut primeiras=BTreeMap::<(OrigemPcrt,u64),PrimeiraMarcaRamo>::new();
        let mut teto=Instante::de_femtossegundos(u128::MAX);let mut vistas=BTreeSet::new();
        for &(m,t) in &r.marcas_ativas{
            if !ids.contains(&m.id){continue;}
            if !vistas.insert(m.id)||m.magnitude==0||m.fonte>m.chegou.minimo{return Err(ErroBusca::Causalidade);}
            let fim=m.fonte.somar(VIDA_MARCA).ok_or(ErroBusca::Capacidade)?;
            // A prova do registro já determina a inclusão. Sua
            // cota global precisa garantir que a marca ainda vive.
            if r.limites_observado.maximo>=fim{return Err(ErroBusca::Prazo);}
            teto=teto.min(fim);marcas.push((m,t));
            let k=(m.id.origem,m.id.ramo);
            let x=primeiras.entry(k).or_insert_with(||PrimeiraMarcaRamo{origem:k.0,ramo:k.1,fontes_simultaneas:vec![],inicio:m.fonte,fim_marca:fim});
            if m.fonte<x.inicio{x.inicio=m.fonte;x.fim_marca=fim;x.fontes_simultaneas.clear();}
            if m.fonte==x.inicio{x.fontes_simultaneas.push(m.id);}
        }
        if vistas!=ids{return Err(ErroBusca::Grupo);}
        let mut primeiras=primeiras.into_values().collect::<Vec<_>>();
        for p in &mut primeiras{p.fontes_simultaneas.sort_unstable();}
        Ok(Self{local:r.local,celula:r.celula,observado:r.observado,limites:r.limites_observado,marcas,relacoes:g.relacoes.clone(),primeiras,teto_estrito_prazo:teto})
    }
    /// S696: A→B não equivale a B→A (Paulo, 01/01 21h21).
    /// Somente separar orientações opostas certificadas; preservar o
    /// grupo temporal inteiro, relógios, marcas, magnitude e prazo em
    /// cada insumo. As relações de cada demanda são disjuntas.
    /// Misturas com outras direções exigem nova prova, não colapso.
    pub(crate) fn separar_direcoes_inversas(&self)->Result<Vec<Self>,ErroBusca>{
        let pares=self.relacoes.iter().map(|(a,b)|((a.origem,a.ramo),(b.origem,b.ramo))).collect::<BTreeSet<_>>();
        if pares.is_empty(){return Err(ErroBusca::Grupo);}
        let inversa=pares.iter().any(|&(a,b)|a!=b&&pares.contains(&(b,a)));
        if !inversa{return Ok(vec![self.clone()]);}
        if pares.len()!=2{return Err(ErroBusca::Grupo);}
        let mut out=Vec::new();
        for p in pares{
            let mut d=self.clone();
            d.relacoes.retain(|(a,b)|((a.origem,a.ramo),(b.origem,b.ramo))==p);
            if d.relacoes.is_empty(){return Err(ErroBusca::Grupo);}
            out.push(d);
        }
        if out.iter().map(|x|x.relacoes.len()).sum::<usize>()!=self.relacoes.len(){return Err(ErroBusca::Grupo);}
        Ok(out)
    }
    /// Teste NEGATIVO de uma proposta de prazo exato externa.
    /// Admissível cronologicamente NÃO é prazo derivado da física
    /// e NÃO permite fechar procura ou criar volume. Não há
    /// deadline padrão, nem renovação baseada em repetição.
    pub fn testar_prazo_proposto(&self,prazo:Instante)->ViabilidadePrazo{
        if prazo>=self.teto_estrito_prazo{return ViabilidadePrazo::UltrapassaMarca;}
        if prazo<=self.limites.minimo{return ViabilidadePrazo::AntesOuNoInicio;}
        if prazo<=self.limites.maximo{return ViabilidadePrazo::OrdemIndeterminada;}
        ViabilidadePrazo::AdmissivelCronologicamente
    }
}
/// S406: inventário dimensional das magnitudes observadas na
/// convergência. O grupo temporal, as marcas que participam de
/// relações da célula RIL e suas predecessoras não são a mesma
/// coisa. Nenhuma soma abaixo é automaticamente o limiar ou a
/// referência constitutiva S79: isso exige a regra do fenômeno.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct MagnitudesConvergenciaObservadas{
    pub grupo:Vec<IdentidadeMarca>,pub magnitude_grupo:u128,
    pub relacoes:Vec<IdentidadeMarca>,pub magnitude_relacoes:u128,
    pub relacoes_e_predecessoras:Vec<IdentidadeMarca>,
    pub predecessoras_fora_do_grupo:Vec<IdentidadeMarca>,
    pub magnitude_relacoes_e_predecessoras:Option<u128>,
}
impl InsumosProcuraDependente{
    pub(crate) fn inventario_magnitudes(&self)->Result<MagnitudesConvergenciaObservadas,ErroBusca>{
        let mut ms=BTreeMap::new();
        for (m,_) in &self.marcas{
            if m.magnitude==0||ms.insert(m.id,m.magnitude).is_some(){return Err(ErroBusca::Identidade);}
        }
        let grupo=ms.keys().copied().collect::<Vec<_>>();
        let soma=|ids:&BTreeSet<IdentidadeMarca>|->Result<u128,ErroBusca>{
            ids.iter().try_fold(0u128,|n,k|n.checked_add(u128::from(*ms.get(k).ok_or(ErroBusca::Identidade)?)).ok_or(ErroBusca::Capacidade))
        };
        if self.relacoes.is_empty(){return Err(ErroBusca::Grupo);}
        let mut relacoes=BTreeSet::new();let mut predecessoras=BTreeSet::new();
        for &(a,b) in &self.relacoes{
            if a==b||!ms.contains_key(&a)||!ms.contains_key(&b){return Err(ErroBusca::Grupo);}
            relacoes.extend([a,b]);
            // A régua I de RIL usa a predecessora de a
            // (emissão-1), não a de b automaticamente.
            if let Some(emissao)=a.emissao.checked_sub(1){predecessoras.insert(IdentidadeMarca{emissao,..a});}
        }
        let magnitude_grupo=soma(&ms.keys().copied().collect())?;
        let magnitude_relacoes=soma(&relacoes)?;
        let mut uniao=relacoes.clone();uniao.extend(predecessoras.iter().copied());
        let externas=predecessoras.iter().filter(|id|!ms.contains_key(id)).copied().collect::<Vec<_>>();
        let magnitude_relacoes_e_predecessoras=if externas.is_empty(){Some(soma(&uniao)?)}else{None};
        Ok(MagnitudesConvergenciaObservadas{grupo,magnitude_grupo,relacoes:relacoes.into_iter().collect(),magnitude_relacoes,
            relacoes_e_predecessoras:uniao.into_iter().collect(),predecessoras_fora_do_grupo:externas,magnitude_relacoes_e_predecessoras})
    }
}


/// S422: inventário de Upros constituintes. Uma unidade
/// propagadora conta UMA vez, mesmo com várias incidências ou
/// ramos na relação. A identidade é resolvida pelo vínculo
/// material da partida, não inferida do identificador da Utrd.
/// Magnitude aqui é apenas o insumo OBSERVADO do catálogo;
/// não autoriza equacioná-la à contribuição após modulação.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct UproConstituinte{
    pub upro:u64,pub participantes:Vec<IdentidadeMarca>,
    pub magnitude_observada:Option<u64>
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct InventarioUprosConstituintes{
    pub upros:Vec<UproConstituinte>,pub soma_observada:Option<u128>
}
impl InsumosProcuraDependente{
    pub(crate) fn inventario_upros_constituintes<F>(&self,mut resolver:F)->Result<InventarioUprosConstituintes,ErroBusca>
    where F:FnMut(super::intervalo_causal::MarcaIntervalar,super::intervalo_causal::TempoDependente)->Result<u64,ErroBusca>{
        let v=self.inventario_magnitudes()?;
        let ids=v.relacoes.iter().copied().collect::<BTreeSet<_>>();
        let mut por=BTreeMap::<u64,UproConstituinte>::new();
        let mut vistos=BTreeSet::new();
        for &(m,t) in &self.marcas{
            if !ids.contains(&m.id){continue;}
            if !vistos.insert(m.id){return Err(ErroBusca::Identidade);}
            let u=resolver(m,t)?;
            let x=por.entry(u).or_insert(UproConstituinte{upro:u,participantes:vec![],magnitude_observada:Some(m.magnitude)});
            if x.magnitude_observada!=Some(m.magnitude){x.magnitude_observada=None;}
            x.participantes.push(m.id);
        }
        if vistos!=ids||por.is_empty(){return Err(ErroBusca::Identidade);}
        let mut upros=por.into_values().collect::<Vec<_>>();
        for x in &mut upros{x.participantes.sort_unstable();}
        let mut soma=Some(0u128);
        for x in &upros{
            soma=match(soma,x.magnitude_observada){
                (Some(a),Some(b))=>Some(a.checked_add(u128::from(b)).ok_or(ErroBusca::Capacidade)?),
                _=>None
            };
        }
        Ok(InventarioUprosConstituintes{upros,soma_observada:soma})
    }
}


//// S430: referência de constituição sem neuromodulação.
/// Cada Upro distinta participante conta uma contribuição
/// inicial na escala efetiva (1/ESCALA), NÃO a soma bruta
/// das emissões. A regra não afirma que alguma aderência
/// já existe, não gera Arrival e não publica corpo.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct ReferenciaInicialSemModulacao{
    pub identidades:Vec<u64>,
    pub magnitude_efetiva:u64,
    pub escala:u32,
}
impl InventarioUprosConstituintes{
    pub(crate) fn referencia_inicial_sem_modulacao(&self)->Result<ReferenciaInicialSemModulacao,ErroBusca>{
        use super::estabilidade::{CONFIANCA_INICIAL,ESCALA,magnitude_sem_modulacao};
        if self.upros.is_empty(){return Err(ErroBusca::Identidade);}
        let mut identidades=vec![];
        let mut marcas=BTreeSet::new();let mut vistos=BTreeSet::new();
        for x in &self.upros{
            // SPP observado é a incidência unitária da borda.
            // Não reutilizar amplitudes legadas de outra escala.
            if x.participantes.is_empty()||x.magnitude_observada!=Some(1)||!vistos.insert(x.upro){return Err(ErroBusca::Identidade);}
            for &id in &x.participantes{if !marcas.insert(id){return Err(ErroBusca::Identidade);}}
            identidades.push(x.upro);
        }
        let n=u64::try_from(identidades.len()).map_err(|_|ErroBusca::Capacidade)?;
        if self.soma_observada!=Some(u128::from(n)){return Err(ErroBusca::Identidade);}
        let m=magnitude_sem_modulacao(CONFIANCA_INICIAL).map_err(|_|ErroBusca::Capacidade)?;
        let magnitude_efetiva=m.checked_mul(n).ok_or(ErroBusca::Capacidade)?;
        identidades.sort_unstable();
        Ok(ReferenciaInicialSemModulacao{identidades,magnitude_efetiva,escala:ESCALA})
    }
}

/// S416: observação das magnitudes máximas que coexistem
/// numa janela física, não regra automática de referência.
/// Distinguir relógio de FONTE e chegada ao soma da Ustr.
/// O futuro relógio da Uint não é inferido de nenhum deles.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct PicosMagnitudesParticipantes{
    pub fontes:u128,pub chegada_min:u128,pub chegada_max:u128,pub origens:usize
}
fn pico_exato(mut eventos:Vec<(Instante,u64)>,janela:crate::Duracao)->Result<u128,ErroBusca>{
    if janela.femtossegundos()==0{return Err(ErroBusca::Prazo);}
    eventos.sort_by_key(|&(t,_)|t);
    let(mut i,mut soma,mut pico)=(0usize,0u128,0u128);
    for j in 0..eventos.len(){
        let(t,m)=eventos[j];if m==0{return Err(ErroBusca::Identidade);}
        while i<j&&t.femtossegundos()-eventos[i].0.femtossegundos()>=janela.femtossegundos(){
            soma=soma.checked_sub(u128::from(eventos[i].1)).ok_or(ErroBusca::Causalidade)?;i+=1;
        }
        soma=soma.checked_add(u128::from(m)).ok_or(ErroBusca::Capacidade)?;
        pico=pico.max(soma);
    }
    Ok(pico)
}
impl InsumosProcuraDependente{
    pub(crate) fn picos_participantes<F>(&self,janela:crate::Duracao,mut ordem:F)->Result<PicosMagnitudesParticipantes,ErroBusca>
    where F:FnMut(super::intervalo_causal::TempoDependente,super::intervalo_causal::TempoDependente)->Result<super::intervalo_causal::OrdemProvada,super::intervalo_causal::ErroIntervalo>{
        use super::intervalo_causal::OrdemProvada;
        if janela.femtossegundos()==0{return Err(ErroBusca::Prazo);}
        let inventario=self.inventario_magnitudes()?;
        let ids=inventario.relacoes.iter().copied().collect::<BTreeSet<_>>();
        let ms=self.marcas.iter().filter(|(m,_)|ids.contains(&m.id)).collect::<Vec<_>>();
        if ms.len()!=ids.len(){return Err(ErroBusca::Identidade);}
        let fontes=pico_exato(ms.iter().map(|(m,_)|(m.fonte,m.magnitude)).collect(),janela)?;
        let(mut pico_min,mut pico_max)=(0u128,0u128);
        for &&(_,t) in &ms{
            let(mut inferior,mut superior)=(0u128,0u128);
            for &&(m,a) in &ms{
                let chegada=ordem(a,t).map_err(|_|ErroBusca::Causalidade)?;
                let fim=ordem(a.somar(janela).map_err(|_|ErroBusca::Capacidade)?,t).map_err(|_|ErroBusca::Causalidade)?;
                if chegada==OrdemProvada::Depois||matches!(fim,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){continue;}
                superior=superior.checked_add(u128::from(m.magnitude)).ok_or(ErroBusca::Capacidade)?;
                if matches!(chegada,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)&&fim==OrdemProvada::Depois{
                    inferior=inferior.checked_add(u128::from(m.magnitude)).ok_or(ErroBusca::Capacidade)?;
                }
            }
            pico_min=pico_min.max(inferior);pico_max=pico_max.max(superior);
        }
        if pico_min>pico_max{return Err(ErroBusca::Causalidade);}
        let origens=ms.iter().map(|(m,_)|m.id.origem).collect::<BTreeSet<_>>().len();
        Ok(PicosMagnitudesParticipantes{fontes,chegada_min:pico_min,chegada_max:pico_max,origens})
    }
}

/// S377: decisão LOCAL de liberar o SPP no lote da
/// convergência. A autorização é da Ustr e NÃO é um campo
/// extra do SPP. As demais estações continuam trilhos; o
/// sinal que já deixou o soma não recebe autorização retroativa.
impl InsumosProcuraDependente{
    pub(crate) fn partidas_liberadas<F>(&self,mut ordem:F)->Result<Vec<IdentidadeMarca>,ErroBusca>
        where F:FnMut(super::intervalo_causal::TempoDependente,super::intervalo_causal::TempoDependente)->Result<super::intervalo_causal::OrdemProvada,super::intervalo_causal::ErroIntervalo>{
        use super::intervalo_causal::OrdemProvada;
        if !matches!(self.local,Localidade::SomaUstr{..})||self.relacoes.is_empty(){return Err(ErroBusca::Grupo);}
        let mut ids=vec![];
        for (m,t) in &self.marcas{
            match ordem(*t,self.observado).map_err(|_|ErroBusca::Causalidade)?{
                OrdemProvada::Antes=>{},
                OrdemProvada::MesmoQuantum=>ids.push(m.id),
                OrdemProvada::Depois=>return Err(ErroBusca::Causalidade),
                OrdemProvada::Indeterminada=>return Err(ErroBusca::Pendencia),
            }
        }
        if ids.is_empty(){return Err(ErroBusca::Grupo);}
        Ok(ids)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{Voxel,adam::sdom::ril_campo::CelulaRil};
    use super::super::{grupos_locais::OrigemPcrt,ril_marcas_locais::GrupoMarcaRil};
    fn grupo(t:u128,id:u64)->GrupoLocalElegivel{
        let m=MarcaLocal{id:IdentidadeMarca{origem:OrigemPcrt::Uint(77),ramo:0,emissao:1},fonte:Instante::de_femtossegundos(1),magnitude:9,chegou:Instante::de_femtossegundos(t)};
        GrupoLocalElegivel{local:Localidade::Ustr{id,ponta:1,voxel:Voxel::novo(0,0,0)},observado:m.chegou,marcas:vec![m],origens:BTreeSet::from([m.id.origem])}
    }
    #[test]
    fn s372_primeiras_fontes_e_limite_estrito_sem_inventar_prazo(){
        use super::super::intervalo_causal::{BaseTemporal,TempoDependente,RegistroRilDependente,GrupoRilDependente,MarcaIntervalar,IntervaloInstante};
        use crate::Duracao;
        let t=Instante::de_femtossegundos;let d=Duracao::de_femtossegundos;
        let tempo=TempoDependente{base:BaseTemporal(0),atraso:d(0)};
        let li=IntervaloInstante{minimo:t(100),maximo:t(104)};
        let id=|o,e|IdentidadeMarca{origem:OrigemPcrt::Uint(o),ramo:0,emissao:e};
        let a=id(1,1);let b=id(1,2);let c=id(1,3);let z=id(2,1);
        let m=|id,fonte|(MarcaIntervalar{id,fonte:t(fonte),magnitude:1,chegou:li},tempo);
        let r=RegistroRilDependente{local:Localidade::SomaUstr{id:5,voxel:Voxel::novo(0,0,0)},celula:CelulaRil{r:1,i:2,l:3},observado:tempo,limites_observado:li,
            marcas_ativas:vec![m(b,1),m(c,2),m(a,1),m(z,3)],grupos:vec![GrupoRilDependente{ids:vec![a,b,c,z],relacoes:vec![(c,z)]}]};
        let i=InsumosProcuraDependente::de_registro(&r,0).unwrap();
        let v=i.inventario_magnitudes().unwrap();
        assert_eq!((v.magnitude_grupo,v.magnitude_relacoes,v.magnitude_relacoes_e_predecessoras),(4,2,Some(3)));
        assert_eq!(v.relacoes_e_predecessoras.len(),3);assert!(v.predecessoras_fora_do_grupo.is_empty());
        println!("S406 magnitudes observadas 4/2/3 distinguíveis; nenhuma escolhida como referência");
        assert_eq!(i.marcas.len(),4);assert_eq!(i.primeiras.len(),2);
        assert_eq!(i.primeiras[0].fontes_simultaneas,vec![a,b]);
        assert_eq!(i.primeiras[0].inicio,t(1));assert_eq!(i.primeiras[1].inicio,t(3));
        assert_eq!(i.teto_estrito_prazo,t(1).somar(VIDA_MARCA).unwrap());
        assert_eq!(i.testar_prazo_proposto(t(100)),ViabilidadePrazo::AntesOuNoInicio);
        assert_eq!(i.testar_prazo_proposto(t(101)),ViabilidadePrazo::OrdemIndeterminada);
        assert_eq!(i.testar_prazo_proposto(t(104)),ViabilidadePrazo::OrdemIndeterminada);
        assert_eq!(i.testar_prazo_proposto(t(105)),ViabilidadePrazo::AdmissivelCronologicamente);
        assert_eq!(i.testar_prazo_proposto(t(i.teto_estrito_prazo.femtossegundos()-1)),ViabilidadePrazo::AdmissivelCronologicamente);
        assert_eq!(i.testar_prazo_proposto(i.teto_estrito_prazo),ViabilidadePrazo::UltrapassaMarca);
        let mut r2=r.clone();r2.grupos[0].relacoes.clear();assert_eq!(InsumosProcuraDependente::de_registro(&r2,0),Err(ErroBusca::Grupo));
        let mut r2=r.clone();r2.marcas_ativas.pop();assert_eq!(InsumosProcuraDependente::de_registro(&r2,0),Err(ErroBusca::Grupo));
        let mut r2=r.clone();r2.limites_observado.maximo=i.teto_estrito_prazo;assert_eq!(InsumosProcuraDependente::de_registro(&r2,0),Err(ErroBusca::Prazo));
        println!("S372 primeiras fontes empatadas preservadas, bordas temporais estritas, nenhuma escolha de prazo");
    }
    #[test]
    fn s422_uma_magnitude_por_upro_sem_fundir_identidades(){
        use super::super::intervalo_causal::{BaseTemporal,TempoDependente,RegistroRilDependente,GrupoRilDependente,MarcaIntervalar,IntervaloInstante};
        let t=Instante::de_femtossegundos;
        let tempo=TempoDependente{base:BaseTemporal(0),atraso:crate::Duracao::de_femtossegundos(0)};
        let li=IntervaloInstante{minimo:t(100),maximo:t(104)};
        let id=|o,ramo,e|IdentidadeMarca{origem:OrigemPcrt::Uint(o),ramo,emissao:e};
        let a=id(1,1,1);let b=id(1,2,2);let c=id(2,0,1);let d=id(3,0,1);
        let m=|id,mag|(MarcaIntervalar{id,fonte:t(1),magnitude:mag,chegou:li},tempo);
        let mut r=RegistroRilDependente{local:Localidade::SomaUstr{id:5,voxel:Voxel::novo(0,0,0)},celula:CelulaRil{r:1,i:2,l:3},observado:tempo,limites_observado:li,
            marcas_ativas:vec![m(a,2),m(b,2),m(c,5),m(d,9)],
            grupos:vec![GrupoRilDependente{ids:vec![a,b,c,d],relacoes:vec![(a,c),(b,c)]}]};
        let mut x=InsumosProcuraDependente::de_registro(&r,0).unwrap();
        let resolver=|m:MarcaIntervalar,_|Ok(if m.id.origem==a.origem{17}else{19});
        let i=x.inventario_upros_constituintes(resolver).unwrap();
        assert_eq!(i.upros.len(),2);assert_eq!(i.soma_observada,Some(7));
        assert_eq!(i.upros[0].participantes,vec![a,b]);assert_eq!(i.upros[1].participantes,vec![c]);
        // A quarta marca é do grupo mas não participa da relação.
        // Mesmo ramo/origem não é critério automático de identidade.
        assert_eq!(x.inventario_upros_constituintes(|m,_|Ok(m.id.emissao+10*m.id.ramo)).unwrap().upros.len(),3);
        r.marcas_ativas[1].0.magnitude=3;
        x=InsumosProcuraDependente::de_registro(&r,0).unwrap();
        let i=x.inventario_upros_constituintes(resolver).unwrap();
        assert_eq!(i.soma_observada,None);assert_eq!(i.upros[0].magnitude_observada,None);
        println!("S422 duas Upros, três incidências constituintes, soma observada 7 e não 9; conflito de magnitude não escolhe representante");
    }
    #[test]
    fn s416_pico_na_janela_e_normalizacao_nao_acumulam_sessoes(){
        let t=Instante::de_femtossegundos;let w=crate::Duracao::de_femtossegundos(1_000_000_000_000);
        for n in [2u128,200,8000]{
            let juntos=(0..n).map(|_|(t(5),1)).collect::<Vec<_>>();
            let separados=(0..n).map(|k|(t(k*2*w.femtossegundos()),1)).collect::<Vec<_>>();
            assert_eq!(pico_exato(juntos,w).unwrap(),n);
            assert_eq!(pico_exato(separados,w).unwrap(),1);
            if n>=200{let ondas=(0..n).map(|k|(t((k/10)*2*w.femtossegundos()),1)).collect::<Vec<_>>();assert_eq!(pico_exato(ondas,w).unwrap(),10);}
        }
        assert_eq!(pico_exato(vec![(t(0),1),(t(w.femtossegundos()),1)],w).unwrap(),1);
        assert_eq!(pico_exato(vec![(t(0),1),(t(w.femtossegundos()-1),1)],w).unwrap(),2);
        assert_eq!(pico_exato(vec![(t(1),7),(t(1),13),(t(w.femtossegundos()+1),11)],w).unwrap(),20);
        println!("S416: 2, 200 e 8000 eventos dispersos têm pico 1; simultâneos têm pico igual à soma, borda exclusiva; nenhuma escolha de referência");
    }
    #[test]
    fn s214_sem_resposta_exige_busca_resolvida_e_nao_alonga_prazo(){
        let t=Instante::de_femtossegundos;let mut b=BuscaConstitutiva::nova(&grupo(10,1),t(1000),1).unwrap();
        assert_eq!(b.resultado(t(999)).unwrap(),ResultadoBusca::EmCurso{pendencias:1});
        assert_eq!(b.fechar(t(999)),Err(ErroBusca::Pendencia));assert_eq!(b.primeira(),t(1));
        b.repeticao_identificada(t(11)).unwrap();assert_eq!(b.prazo(),t(1000));
        b.resolver_evento(1,t(20),&[2,3]).unwrap();
        assert_eq!(b.resolver_evento(2,t(21),&[3]),Err(ErroBusca::Identidade));assert_eq!(b.pendencias(),2);
        b.resolver_evento(2,t(21),&[]).unwrap();
        assert_eq!(b.resultado(t(22)).unwrap(),ResultadoBusca::EmCurso{pendencias:1});
        // Sem região fisicamente observada não há fábrica automática.
        b.resolver_evento(3,t(23),&[]).unwrap();
        assert_eq!(b.resultado(t(24)).unwrap(),ResultadoBusca::SemRegiaoObservada);
        let invalido=GrupoMarcaRil{grupo:grupo(25,7),local:Some(CelulaRil{r:1,i:1,l:1}),medidas:vec![],relacoes_compativeis:vec![],marcas_nao_auditivas:1};
        b.observar_mediadora(&invalido).unwrap();assert_eq!(b.resultado(t(25)).unwrap(),ResultadoBusca::SemRegiaoObservada);
        let mut z=BuscaConstitutiva::nova(&grupo(10,1),t(1000),1).unwrap();
        z.registrar_resposta_validada(42,t(11)).unwrap();assert_eq!(z.fechar(t(12)).unwrap(),ResultadoBusca::RespostaConfirmada{uint:42});
        let mut exp=BuscaConstitutiva::nova(&grupo(10,1),t(1000),1).unwrap();
        assert_eq!(exp.fechar(t(1000)).unwrap(),ResultadoBusca::Expirada);
        println!("S214 pendência impede ausência; repetição conserva marca/prazo; resposta válida bloqueia nova Uint; sem região não autoriza criar");
    }

    #[test]
    fn s430_escala_efetiva_sem_modulacao_nem_contagem_de_repeticoes(){
        use super::super::estabilidade::{magnitude_sem_modulacao,CONFIANCA_INICIAL,ESCALA};
        use crate::adam::sdom::{integracao::{Uint,Arrival,MotivoDecisao},parametros::UINT_DURACAO_CONTRIBUICAO_INICIAL};
        let id=|o,e|IdentidadeMarca{origem:OrigemPcrt::Uint(o),ramo:0,emissao:e};
        let a=id(1,1);let b=id(1,2);let c=id(2,1);
        let mut inv=InventarioUprosConstituintes{upros:vec![
            UproConstituinte{upro:17,participantes:vec![a,b],magnitude_observada:Some(1)},
            UproConstituinte{upro:19,participantes:vec![c],magnitude_observada:Some(1)}
        ],soma_observada:Some(2)};
        let r=inv.referencia_inicial_sem_modulacao().unwrap();
        assert_eq!(r.identidades,vec![17,19]);assert_eq!(r.magnitude_efetiva,200_000);assert_eq!(r.escala,ESCALA);
        assert_eq!(magnitude_sem_modulacao(0),Ok(0));assert_eq!(magnitude_sem_modulacao(ESCALA),Ok(u64::from(ESCALA)));
        assert!(magnitude_sem_modulacao(ESCALA+1).is_err());
        let u=Uint::nova_inicial_constitutiva(r.magnitude_efetiva).unwrap();
        let a=Arrival{id:1,origin:1,emission:1,branch:0,at:0,duration:UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(),magnitude:magnitude_sem_modulacao(CONFIANCA_INICIAL).unwrap()};
        // Bancada contrafactual: mesma escala no limiar e no
        // efeito. Não é a chegada material à primeira Uint real.
        let(_,p)=u.auditar_passo(0,&[a]).unwrap();
        assert_eq!((p.lhs,p.rhs),(1_000_000,600_000));assert_eq!(p.motivo,MotivoDecisao::Disparou);
        let(_,p)=u.auditar_passo(0,&[Arrival{magnitude:60_000,..a}]).unwrap();assert_eq!(p.motivo,MotivoDecisao::IgualLimiar);
        let(_,p)=u.auditar_passo(0,&[Arrival{magnitude:59_999,..a}]).unwrap();assert_eq!(p.motivo,MotivoDecisao::AbaixoLimiar);
        inv.upros[1].magnitude_observada=Some(2);assert!(inv.referencia_inicial_sem_modulacao().is_err());
        inv.upros[1].magnitude_observada=Some(1);inv.upros[1].participantes.push(b);assert!(inv.referencia_inicial_sem_modulacao().is_err());
        println!("S430 2 Upros únicas, 3 marcas: referência 0,2, limiar 0,06; mesma escala inteira, sem neuromodulação; somente controle");
    }

}

impl BuscaConstitutiva{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        use super::grupos_locais::checkpoint_marcas::put_marca;
        let mut b=b"V21BSC01".to_vec();for t in [self.primeira,self.prazo,self.agora]{b.extend(t.femtossegundos().to_le_bytes());}
        b.push(u8::from(self.fechada));match self.resposta{None=>b.push(0),Some(u)=>{b.push(1);b.extend(u.to_le_bytes());}}
        b.extend(self.resolvidos.to_le_bytes());b.extend((self.marcas.len()as u64).to_le_bytes());
        for &m in self.marcas.values(){put_marca(&mut b,m);if b.len()>max{return None;}}
        for x in [&self.pendentes,&self.vistos]{b.extend((x.len()as u64).to_le_bytes());for &v in x{b.extend(v.to_le_bytes());if b.len()>max{return None;}}}
        b.extend((self.elegiveis.len()as u64).to_le_bytes());
        for (&u,cs) in &self.elegiveis{b.extend(u.to_le_bytes());b.extend((cs.len()as u64).to_le_bytes());for c in cs{b.extend([c.r,c.i,c.l]);if b.len()>max{return None;}}}
        (b.len()<=max).then_some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],c:&crate::adam::transducao::origens_fisicas::CatalogoRaizesCandidato,max:usize,max_n:u64)->Option<Self>{
        use crate::adam::sdom::ustr_encaminhamento::LeitorSinal;use super::grupos_locais::checkpoint_marcas::get_marca;
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21BSC01"{return None;}
        let primeira=l.instante()?;let prazo=l.instante()?;let agora=l.instante()?;let fechada=match l.u8()?{0=>false,1=>true,_=>return None};
        let resposta=match l.u8()?{0=>None,1=>Some(l.u64()?),_=>return None};let resolvidos=l.u64()?;
        let quant=|l:&mut LeitorSinal<'_>|{let n=l.u64()?;(n<=max_n).then_some(n)};
        let n=quant(&mut l)?;if n==0{return None;}let mut marcas=BTreeMap::new();let mut ant=None;
        for _ in 0..n{let m=get_marca(&mut l,c)?;if m.chegou>agora||prazo>=m.fonte.somar(VIDA_MARCA)?||ant.is_some_and(|x|m.id<=x){return None;}ant=Some(m.id);marcas.insert(m.id,m);}
        if marcas.values().map(|m|m.fonte).min()!=Some(primeira)||primeira>=prazo{return None;}
        let set=|l:&mut LeitorSinal<'_>|->Option<BTreeSet<u64>>{let n=quant(l)?;let mut s=BTreeSet::new();let mut ant=None;for _ in 0..n{let v=l.u64()?;if ant.is_some_and(|x|v<=x){return None;}ant=Some(v);s.insert(v);}Some(s)};
        let pendentes=set(&mut l)?;let vistos=set(&mut l)?;
        if !pendentes.is_subset(&vistos)||resolvidos.checked_add(pendentes.len()as u64)?!=vistos.len()as u64||vistos.is_empty(){return None;}
        let mut elegiveis=BTreeMap::new();let mut ant=None;for _ in 0..quant(&mut l)?{let u=l.u64()?;if ant.is_some_and(|x|u<=x){return None;}ant=Some(u);
            let n=quant(&mut l)?;if n==0{return None;}let mut cs=BTreeSet::new();let mut ant=None;
            for _ in 0..n{let x=CelulaRil{r:l.u8()?,i:l.u8()?,l:l.u8()?};if [x.r,x.i,x.l].into_iter().any(|a|a>=64)||ant.is_some_and(|a|x<=a){return None;}ant=Some(x);cs.insert(x);}elegiveis.insert(u,cs);}
        let b=Self{marcas,primeira,prazo,pendentes,vistos,resolvidos,elegiveis,resposta,agora,fechada};
        if !l.fim()||b.checkpoint(max)?.as_slice()!=d{return None;}Some(b)
    }
}
#[cfg(test)]
#[test]
fn s489_checkpoint_busca(){
        if std::env::var_os("V21_CHECKPOINT_MODO").is_none(){return;}
    use crate::{Voxel,adam::pcrt::grupos_locais::{OrigemPcrt,RegistroPcrtLocal,BordaJanelaFonte}};
    let fixture=crate::adam::sdom::ril_configuracao::carregar_fixture();let c=fixture.raizes();let t=Instante::de_femtossegundos;
    let max=1<<20;let pasta=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&pasta).unwrap();
    let produzir=std::env::var("V21_CHECKPOINT_MODO").unwrap()=="produzir";
    let loc=Localidade::SomaUstr{id:3,voxel:Voxel::novo(1,2,3)};
    let mut m=MarcaLocal{id:IdentidadeMarca{origem:OrigemPcrt::Utrd(c.iter().next().unwrap().origem),ramo:0,emissao:0},fonte:t(1),magnitude:1,chegou:t(10)};
    let (mut r,mut b)=if produzir{
        let mut r=RegistroPcrtLocal::novo(loc);r.receber_lote(loc,t(10),&[m]).unwrap();let gs=r.grupos(t(10),BordaJanelaFonte::Estrita).unwrap();let mut b=BuscaConstitutiva::nova(&gs[0],t(100),42).unwrap();b.resolver_evento(42,t(11),&[43,44]).unwrap();
        b.elegiveis.insert(3,BTreeSet::from([CelulaRil{r:7,i:38,l:34}]));
        std::fs::write(pasta.join("agenda.bin"),b.checkpoint(max).unwrap()).unwrap();std::fs::write(pasta.join("marcas.bin"),r.checkpoint(max).unwrap()).unwrap();(r,b)
    }else{(RegistroPcrtLocal::restaurar_checkpoint(&std::fs::read(pasta.join("marcas.bin")).unwrap(),c,max,100).unwrap(),BuscaConstitutiva::restaurar_checkpoint(&std::fs::read(pasta.join("agenda.bin")).unwrap(),c,max,100).unwrap())};
    m.chegou=t(12);let x=r.receber_lote(loc,t(12),&[m]).unwrap();assert_eq!(x,vec![super::grupos_locais::ResultadoMarca::Repetida]);assert_eq!(r.marca_vigente(m.id,t(12)).unwrap().unwrap().chegou,t(10));
    assert_eq!(b.resolver_evento(43,t(12),&[42]),Err(ErroBusca::Identidade));b.resolver_evento(43,t(12),&[]).unwrap();b.resolver_evento(44,t(13),&[]).unwrap();
    assert_eq!(b.fechar(t(13)).unwrap(),ResultadoBusca::ProntaParaVolume{ustrs:vec![3]});let mut v=b.checkpoint(max).unwrap();v.extend(r.checkpoint(max).unwrap());
    if produzir{std::fs::write(pasta.join("continuo.bin"),v).unwrap();println!("S489 referência: marcas e busca sem renovar prazo");}
    else{assert_eq!(v,std::fs::read(pasta.join("continuo.bin")).unwrap());println!("S489 retomada: marcas, pendências, mediadora e fechamento idênticos");}
}

impl InsumosProcuraDependente{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        use super::{grupos_locais::checkpoint_marcas::{put_local,put_id},intervalo_causal::checkpoint_intervalos::{put_t,put_l,put_m}};
        let mut b=b"V21PRD01".to_vec();put_local(&mut b,self.local);b.extend([self.celula.r,self.celula.i,self.celula.l]);
        put_t(&mut b,self.observado);put_l(&mut b,self.limites);
        b.extend((self.marcas.len()as u64).to_le_bytes());for &(m,t) in &self.marcas{put_m(&mut b,m);put_t(&mut b,t);if b.len()>max{return None;}}
        b.extend((self.relacoes.len()as u64).to_le_bytes());for &(a,z) in &self.relacoes{put_id(&mut b,a);put_id(&mut b,z);if b.len()>max{return None;}}
        // Primeiras fontes e teto são funções da mesma lista.
        // Comprovar que nada divergiu antes de omiti-las do formato.
        let r=self.registro_checkpoint();
        if Self::de_registro(&r,0).ok()?.ne(self){return None;}
        (b.len()<=max).then_some(b)
    }
    fn registro_checkpoint(&self)->super::intervalo_causal::RegistroRilDependente{
        use super::intervalo_causal::{RegistroRilDependente,GrupoRilDependente};
        RegistroRilDependente{local:self.local,celula:self.celula,observado:self.observado,limites_observado:self.limites,
            marcas_ativas:self.marcas.clone(),grupos:vec![GrupoRilDependente{ids:self.marcas.iter().map(|(m,_)|m.id).collect(),relacoes:self.relacoes.clone()}]}
    }
    pub(crate) fn restaurar_checkpoint<E:Copy+Eq>(d:&[u8],a:&super::intervalo_causal::AgendaDependente<E>,c:&crate::adam::transducao::origens_fisicas::CatalogoRaizesCandidato,max:usize,max_n:u64)->Option<Self>{
        use crate::adam::sdom::ustr_encaminhamento::LeitorSinal;
        use super::{grupos_locais::checkpoint_marcas::{get_local,get_id},intervalo_causal::{checkpoint_intervalos::{get_t,get_l,get_m},RegistroRilDependente,GrupoRilDependente,OrdemProvada}};
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21PRD01"{return None;}
        let local=get_local(&mut l)?;if !matches!(local,Localidade::SomaUstr{..}){return None;}
        let celula=CelulaRil{r:l.u8()?,i:l.u8()?,l:l.u8()?};if [celula.r,celula.i,celula.l].into_iter().any(|x|x>=64){return None;}
        let observado=get_t(&mut l)?;let limites_observado=get_l(&mut l)?;
        let x=a.limites(observado).ok()?;if x.minimo<limites_observado.minimo||x.maximo>limites_observado.maximo{return None;}
        let n=l.u64()?;if n==0||n>max_n{return None;}let mut marcas_ativas=vec![];let mut ids=vec![];
        for _ in 0..n{let m=get_m(&mut l,c)?;let t=get_t(&mut l)?;let x=a.limites(t).ok()?;
            if x.minimo<m.chegou.minimo||x.maximo>m.chegou.maximo||!matches!(a.ordem(t,observado).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
            ids.push(m.id);marcas_ativas.push((m,t));}
        let n=l.u64()?;if n==0||n>max_n{return None;}let mut relacoes=vec![];for _ in 0..n{relacoes.push((get_id(&mut l,c)?,get_id(&mut l,c)?));}
        if !l.fim(){return None;}
        let r=RegistroRilDependente{local,celula,observado,limites_observado,marcas_ativas,grupos:vec![GrupoRilDependente{ids,relacoes}]};
        let b=Self::de_registro(&r,0).ok()?;
        (b.checkpoint(max)?.as_slice()==d).then_some(b)
    }
}
#[cfg(test)]
#[test]
fn s491_checkpoint_procura_dependente(){
    use super::intervalo_causal::{AgendaDependente,RegistroRilDependente,GrupoRilDependente,BaseTemporal,TempoDependente,IntervaloInstante,MarcaIntervalar};
    use super::grupos_locais::OrigemPcrt;
    let fixture=crate::adam::sdom::ril_configuracao::carregar_fixture();let c=fixture.raizes();let t=Instante::de_femtossegundos;
    let dt=crate::Duracao::de_femtossegundos;
    let mut agenda=AgendaDependente::<u64>::nova();let a=BaseTemporal(0);let z=BaseTemporal(1);
    let li=IntervaloInstante::novo(t(100),t(150)).unwrap();let lz=li.somar(dt(7)).unwrap();
    agenda.base(a,li).unwrap();agenda.base(z,lz).unwrap();agenda.correlacionar(a,z,dt(7)).unwrap();
    let ta=TempoDependente{base:a,atraso:dt(0)};let tz=TempoDependente{base:z,atraso:dt(0)};
    let id=|u,e|IdentidadeMarca{origem:OrigemPcrt::Uint(u),ramo:0,emissao:e};
    let (id1,id2,id3)=(id(1,1),id(1,2),id(2,1));let m=|id,fonte,chegou,tm|(MarcaIntervalar{id,fonte:t(fonte),magnitude:1,chegou},tm);
    let r=RegistroRilDependente{local:Localidade::SomaUstr{id:7,voxel:crate::Voxel::novo(1,2,3)},celula:CelulaRil{r:7,i:38,l:34},observado:tz,limites_observado:lz,marcas_ativas:vec![m(id1,1,li,ta),m(id2,1,lz,tz),m(id3,2,lz,tz)],grupos:vec![GrupoRilDependente{ids:vec![id1,id2,id3],relacoes:vec![(id1,id3),(id2,id3)]}]};
    let p=InsumosProcuraDependente::de_registro(&r,0).unwrap();let d=p.checkpoint(1<<20).unwrap();
    let q=InsumosProcuraDependente::restaurar_checkpoint(&d,&agenda,c,1<<20,100).unwrap();
    assert_eq!(p,q);assert_eq!(q.primeiras[0].fontes_simultaneas,vec![id1,id2]);
    assert!(InsumosProcuraDependente::restaurar_checkpoint(&d[..d.len()-1],&agenda,c,1<<20,100).is_none());
    let mut sem=AgendaDependente::<u64>::nova();sem.base(a,li).unwrap();sem.base(z,lz).unwrap();
    assert!(InsumosProcuraDependente::restaurar_checkpoint(&d,&sem,c,1<<20,100).is_none());
    println!("S491 procura dependente: aliases verificados, marcas e primeiras fontes sem arredondamento");
}
