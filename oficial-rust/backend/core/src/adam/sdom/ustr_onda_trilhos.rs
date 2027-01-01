//! S208: propagação regenerativa pela malha material ESTÁTICA.
//! Redução candidata das entradas duplicadas; a primeira chegada a
//! cada soma e toda passagem em ponta de saída continuam efetivas.
//! Cada trecho mantém seu próprio quantum S117 (não distância reta).
//! Não inclui dispersão extracelular ou alteração de forma durante
//! o intervalo. Injetar outras entradas antes de avançar o horizonte;
//! não aplicar cache estático a uma rede mutável sem revalidação.
use std::{cmp::Reverse,collections::{BinaryHeap,BTreeMap}};
use crate::Instante;
use super::{ustr_plano_regional::{PlanoRegionalCandidato,ErroPlanoRegional},ustr_trilhos::PontaRef};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroOnda{Plano(ErroPlanoRegional),Capacidade,Retroativa}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum EfeitoOnda{Soma(u64),Ponta(PontaRef)}
#[derive(Default)]
pub struct OndaTrilhosCandidata{
    chegadas:BinaryHeap<Reverse<(Instante,u64)>>,
    pontas:BinaryHeap<Reverse<(Instante,PontaRef)>>,
    melhores:BTreeMap<u64,Instante>,
    efetivas:BTreeMap<u64,Instante>,
    ultimo:Option<Instante>,
}
impl OndaTrilhosCandidata{
    pub fn nova()->Self{Self::default()}
    /// Entradas múltiplas do mesmo sinal preservam a primeira chegada.
    /// Diferentes sinais precisam de ondas/identidades independentes.
    pub fn entrada(&mut self,ustr:u64,t:Instante)->Result<(),ErroOnda>{
        if self.ultimo.is_some_and(|v|t<v){return Err(ErroOnda::Retroativa);}
        if self.efetivas.contains_key(&ustr){return Ok(());}
        if self.melhores.get(&ustr).is_none_or(|&a|t<a){
            self.melhores.insert(ustr,t);self.chegadas.push(Reverse((t,ustr)));
        }Ok(())
    }
    fn limpar(&mut self){
        while let Some(&Reverse((t,id)))=self.chegadas.peek(){
            if self.efetivas.contains_key(&id)||self.melhores.get(&id)!=Some(&t){self.chegadas.pop();}else{break;}
        }
    }
    pub fn proximo(&mut self)->Option<Instante>{
        self.limpar();
        match(self.chegadas.peek(),self.pontas.peek()){
            (Some(Reverse((a,_))),Some(Reverse((b,_))))=>Some((*a).min(*b)),
            (Some(Reverse((a,_))),None)=>Some(*a),
            (None,Some(Reverse((b,_))))=>Some(*b),_=>None,
        }
    }
    /// Processa só um quantum; a agenda geral deve intercalar outros
    /// mecanismos em ordem. Não publicar a onda inteira de antemão.
    pub fn passo(&mut self,p:&PlanoRegionalCandidato)->Result<Option<(Instante,Vec<EfeitoOnda>)>,ErroOnda>{
        let Some(t)=self.proximo()else{return Ok(None);};
        let mut out=vec![];
        loop{
            self.limpar();
            let Some(&Reverse((a,id)))=self.chegadas.peek()else{break;};if a!=t{break;}
            self.chegadas.pop();self.efetivas.insert(id,t);out.push(EfeitoOnda::Soma(id));
            for pr in p.pontas(id).map_err(ErroOnda::Plano)?{
                let r=p.trilho(pr).map_err(ErroOnda::Plano)?;
                let s=t.somar(r.duracao).ok_or(ErroOnda::Capacidade)?;
                self.pontas.push(Reverse((s,pr)));
                if let Some((q,j))=r.juncao{
                    let qt=p.trilho(q).map_err(ErroOnda::Plano)?;
                    let chegou=s.somar(j).and_then(|x|x.somar(qt.duracao)).ok_or(ErroOnda::Capacidade)?;
                    self.entrada(q.ustr,chegou)?;
                }
            }
        }
        while let Some(&Reverse((a,pr)))=self.pontas.peek(){if a!=t{break;}self.pontas.pop();out.push(EfeitoOnda::Ponta(pr));}
        self.ultimo=Some(t);out.sort_unstable();Ok(Some((t,out)))
    }
    pub fn quantidade_estacoes(&self)->usize{self.efetivas.len()}
}

/// S274: trilhos estáticos, identidade feedforward e atrasos exatos
/// aplicados a uma base temporal incerta. Nenhuma chegada ou saída
/// recebe timestamp escolhido. Saídas são solicitações de terminal,
/// não emissão extracelular; qualquer efeito que dependa de matéria
/// móvel ou outro mecanismo deve ser provado antes da admissão real.
use crate::{Duracao,adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,EventoDependente,TempoDependente,IntervaloInstante,ProximoDependente,ErroIntervalo}};
use super::ustr_encaminhamento::Sinal;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EfeitoDependente{pub sinal:Sinal,pub efeito:EfeitoOnda}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroOndaDependente{Agenda(ErroIntervalo),Plano(ErroPlanoRegional),Capacidade}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum PassoDependente{Vazio,Refinar(Vec<BaseTemporal>),Efeitos(Vec<EventoDependente<EfeitoDependente>>)}
pub struct OndaDependenteCandidata{
    agenda:AgendaDependente<EfeitoDependente>,
    vistos:BTreeMap<(Sinal,u64),TempoDependente>,
    proximo_id:u64,
}
/// S577: catálogo fechado, candidato de memória compartilhada. Não é
/// uma autorização para avançar relógio nem para apagar marcas históricas.
/// Os limites de cada base são os da publicação, não de um refinamento futuro.
/// Metadados de fonte, magnitude e marcas explícitas permanecem no Motor.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct CaudaPassivaCertificada{
    entradas:BTreeMap<Sinal,(BaseTemporal,u64,IntervaloInstante)>,
    mapas:BTreeMap<u64,BTreeMap<u64,u128>>,
    corte:TempoDependente,
    proximo_id:u64,
}
impl CaudaPassivaCertificada{
    pub(super) fn visita(&self,s:Sinal,u:u64)->Option<(TempoDependente,IntervaloInstante)>{
        let &(base,r,lim)=self.entradas.get(&s)?;
        let atraso=Duracao::de_femtossegundos(*self.mapas.get(&r)?.get(&u)?);
        Some((TempoDependente{base,atraso},lim.somar(atraso).ok()?))
    }
    pub(super) fn estacao(&self,u:u64)->Vec<(Sinal,TempoDependente,IntervaloInstante)>{
        self.entradas.keys().filter_map(|&s|self.visita(s,u).map(|(t,l)|(s,t,l))).collect()
    }
    fn checkpoint(&self,config:[u8;32],max:usize)->Option<Vec<u8>>{
        use super::ustr_encaminhamento::codificar_sinal;
        let mut b=b"V21CAU01".to_vec();b.extend(config);
        b.extend(self.corte.base.0.to_le_bytes());b.extend(self.corte.atraso.femtossegundos().to_le_bytes());
        b.extend(self.proximo_id.to_le_bytes());b.extend((self.entradas.len()as u64).to_le_bytes());
        for (&s,&(base,r,i)) in &self.entradas{
            codificar_sinal(&mut b,s);b.extend(base.0.to_le_bytes());b.extend(r.to_le_bytes());
            b.extend(i.minimo.femtossegundos().to_le_bytes());b.extend(i.maximo.femtossegundos().to_le_bytes());
            if b.len()>max{return None;}
        }
        b.extend((self.mapas.len()as u64).to_le_bytes());
        for (&r,m) in &self.mapas{
            b.extend(r.to_le_bytes());b.extend((m.len()as u64).to_le_bytes());
            for (&u,&d) in m{b.extend(u.to_le_bytes());b.extend(d.to_le_bytes());if b.len()>max{return None;}}
        }
        (b.len()<=max).then_some(b)
    }
    /// O leitor não confere novamente a malha (responsabilidade da
    /// restauração científica). Não transforma dados em prova autônoma.
    fn ler(d:&[u8],config:[u8;32],max:usize,max_n:u64)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);
        if l.ler(8)?!=b"V21CAU01"||l.ler(32)?!=config{return None;}
        let corte=TempoDependente{base:BaseTemporal(l.u64()?),atraso:Duracao::de_femtossegundos(l.instante()?.femtossegundos())};
        let proximo_id=l.u64()?;let n=l.u64()?;if n>max_n{return None;}let mut entradas=BTreeMap::new();let mut ant=None;
        for _ in 0..n{
            let s=l.sinal()?;if ant.is_some_and(|x|s<=x){return None;}ant=Some(s);
            let base=BaseTemporal(l.u64()?);let r=l.u64()?;let i=IntervaloInstante::novo(l.instante()?,l.instante()?).ok()?;
            entradas.insert(s,(base,r,i));
        }
        let n=l.u64()?;if n>max_n{return None;}let mut mapas=BTreeMap::new();let mut ant=None;let mut total=0u64;
        for _ in 0..n{
            let r=l.u64()?;if ant.is_some_and(|x|r<=x){return None;}ant=Some(r);
            let m=l.u64()?;total=total.checked_add(m)?;if total>max_n{return None;}
            let mut mapa=BTreeMap::new();let mut au=None;
            for _ in 0..m{let u=l.u64()?;if au.is_some_and(|x|u<=x){return None;}au=Some(u);mapa.insert(u,l.instante()?.femtossegundos());}
            if mapa.get(&r)!=Some(&0){return None;}mapas.insert(r,mapa);
        }
        if !l.fim()||entradas.values().any(|(_,r,_)|!mapas.contains_key(r))||
            mapas.keys().any(|r|!entradas.values().any(|(_,x,_)|x==r)){return None;}
        Some(Self{entradas,mapas,corte,proximo_id})
    }
}
impl OndaDependenteCandidata{
    pub(super) fn relogios_para_prova(&self)->&AgendaDependente<EfeitoDependente>{&self.agenda}
    /// S385: reconstrução transacional de um prefixo estático
    /// cujo consumidor já certificou todas as primeiras visitas
    /// estritamente anteriores ao corte e inibiu suas liberações
    /// locais. Não escolhe instante, não fabrica visita elegível.
    /// Agenda antiga fica intacta; os relógios/correlações e IDs
    /// dos pedidos pendentes ainda relevantes são conservados.
    pub(super) fn preparar_prefixo_inibido(&self,p:&PlanoRegionalCandidato,
        entradas:&BTreeMap<Sinal,(BaseTemporal,u64)>,
        vistos:BTreeMap<(Sinal,u64),TempoDependente>,corte:TempoDependente)
        ->Result<(Self,usize,usize,usize),ErroOndaDependente>{
        self.preparar_prefixo_com_gate(p,entradas,vistos,corte,&BTreeMap::new(),|_,_|Some(false))
    }
    /// S394: mesma transação de prefixo, mas conserva decisões
    /// positivas de gate. Qualquer terminal AUTORIZADO antes
    /// do corte invalida a abreviação. Os pedidos autorizados
    /// futuros ou simultâneos ao corte permanecem na agenda.
    /// Terminais anteriormente abreviados com decisão falsa
    /// não são reintroduzidos.
    pub(super) fn preparar_prefixo_com_gate<F>(&self,p:&PlanoRegionalCandidato,
        entradas:&BTreeMap<Sinal,(BaseTemporal,u64)>,
        vistos:BTreeMap<(Sinal,u64),TempoDependente>,corte:TempoDependente,
        compactados:&BTreeMap<(Sinal,u64),u16>,decisao:F)
        ->Result<(Self,usize,usize,usize),ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        self.preparar_prefixo_com_gate_interno(p,entradas,vistos,corte,compactados,&BTreeMap::new(),false,decisao)
    }
    /// S413: preparar visitas de prefixo sem eliminar nem
    /// antecipar a emissão de terminal autorizado. Os já
    /// consumidos têm identidade e relógio provados pelo
    /// consumidor físico; os não consumidos permanecem na
    /// agenda mesmo se sua ordem precede o corte. Chamada
    /// só admissível quando o Motor certificou independência
    /// física até a janela. Não consome nem emite nada.
    pub(super) fn preparar_prefixo_com_gate_retendo<F>(&self,p:&PlanoRegionalCandidato,
        entradas:&BTreeMap<Sinal,(BaseTemporal,u64)>,vistos:BTreeMap<(Sinal,u64),TempoDependente>,
        corte:TempoDependente,compactados:&BTreeMap<(Sinal,u64),u16>,
        consumidos:&BTreeMap<(Sinal,PontaRef),TempoDependente>,decisao:F)
        ->Result<(Self,usize,usize,usize),ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        self.preparar_prefixo_com_gate_interno(p,entradas,vistos,corte,compactados,consumidos,true,decisao)
    }
    fn preparar_prefixo_com_gate_interno<F>(&self,p:&PlanoRegionalCandidato,
        entradas:&BTreeMap<Sinal,(BaseTemporal,u64)>,vistos:BTreeMap<(Sinal,u64),TempoDependente>,
        corte:TempoDependente,compactados:&BTreeMap<(Sinal,u64),u16>,
        consumidos:&BTreeMap<(Sinal,PontaRef),TempoDependente>,reter_autorizados:bool,decisao:F)
        ->Result<(Self,usize,usize,usize),ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let erro=||ErroOndaDependente::Agenda(ErroIntervalo::Causalidade);
        for (&k,&t) in &self.vistos{if vistos.get(&k)!=Some(&t){return Err(erro());}}
        for (&(s,u),&t) in &vistos{
            if !entradas.contains_key(&s)||!p.existe(u)||decisao(s,u).is_none()||self.agenda.ordem(t,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Antes{return Err(erro());}
        }
        let chave=|e:EventoDependente<EfeitoDependente>|(e.efeito.sinal,e.efeito.efeito,e.tempo.base,e.tempo.atraso.femtossegundos());
        let mut antigos=BTreeMap::<_,Vec<_>>::new();
        for e in self.agenda.eventos_pendentes(){
            let s=e.efeito.sinal;
            if !entradas.contains_key(&s){return Err(erro());}
            match e.efeito.efeito{
                EfeitoOnda::Soma(u)=>{
                    if let Some(&t)=vistos.get(&(s,u)){
                        // Uma chegada redundante não pode ser
                        // anterior à primeira visita certificada.
                        if self.agenda.ordem(e.tempo,t).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                        continue;
                    }
                },
                EfeitoOnda::Ponta(pr)=>{
                    if !vistos.contains_key(&(s,pr.ustr))||pr.prolongamento>=14{return Err(erro());}
                    let sim=decisao(s,pr.ustr).ok_or_else(erro)?;
                    if compactados.get(&(s,pr.ustr)).is_some_and(|v|v&(1<<pr.prolongamento)!=0)||consumidos.contains_key(&(s,pr)){return Err(erro());}
                    if self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{
                        if sim{if !reter_autorizados{return Err(erro());}}else{continue;}
                    }
                }
            }
            antigos.entry(chave(e)).or_default().push(e.id);
        }
        let mut agenda=self.agenda.copia_relogios();
        let(mut id,mut preservados)=(self.proximo_id,0usize);
        let mut agendar=|tempo:TempoDependente,efeito:EfeitoDependente|->Result<(),ErroOndaDependente>{
            let k=(efeito.sinal,efeito.efeito,tempo.base,tempo.atraso.femtossegundos());
            let n=if let Some(n)=antigos.get_mut(&k).and_then(|v|v.pop()){preservados+=1;n}else{
                let n=id;id=id.checked_add(1).ok_or(ErroOndaDependente::Capacidade)?;n
            };
            agenda.agendar(EventoDependente{id:n,tempo,efeito}).map_err(ErroOndaDependente::Agenda)
        };
        for (&s,&(base,u)) in entradas{
            let t=TempoDependente{base,atraso:Duracao::de_femtossegundos(0)};
            if let Some(&v)=vistos.get(&(s,u)){if v!=t{return Err(erro());}}
            else{
                if self.agenda.ordem(t,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                agendar(t,EfeitoDependente{sinal:s,efeito:EfeitoOnda::Soma(u)})?;
            }
        }
        let(mut terminais_abreviados,mut redundantes)=(0usize,0usize);
        let mut consumidos_conferidos=std::collections::BTreeSet::new();
        for (&(s,u),&t) in &vistos{
            for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                let saida=t.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                let sim=decisao(s,u).ok_or_else(erro)?;
                if pr.prolongamento>=14{return Err(erro());}
                let omitido=compactados.get(&(s,u)).is_some_and(|v|v&(1<<pr.prolongamento)!=0);
                let antes=self.agenda.ordem(saida,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes;
                if let Some(&v)=consumidos.get(&(s,pr)){
                    if !sim||omitido||v!=saida||!antes||!consumidos_conferidos.insert((s,pr)){return Err(erro());}
                }else if antes{
                    if sim{
                        if !reter_autorizados{return Err(erro());}
                        agendar(saida,EfeitoDependente{sinal:s,efeito:EfeitoOnda::Ponta(pr)})?;
                    }else{terminais_abreviados+=1;}
                }else if omitido{
                    if sim{return Err(erro());}
                }else{agendar(saida,EfeitoDependente{sinal:s,efeito:EfeitoOnda::Ponta(pr)})?;}
                if let Some((q,j))=r.juncao{
                    let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                    let filho=saida.somar(j).and_then(|v|v.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                    if let Some(&v)=vistos.get(&(s,q.ustr)){
                        if self.agenda.ordem(filho,v).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                        redundantes+=1;continue;
                    }
                    if self.agenda.ordem(filho,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                    agendar(filho,EfeitoDependente{sinal:s,efeito:EfeitoOnda::Soma(q.ustr)})?;
                }
            }
        }
        if antigos.values().any(|x|!x.is_empty())||consumidos_conferidos.len()!=consumidos.len(){return Err(erro());}
        Ok((Self{agenda,vistos,proximo_id:id},terminais_abreviados,redundantes,preservados))
    }
    /// S540: reconstrução incremental candidata para comparar
    /// com a reconstrução integral certificada. Exige que a onda
    /// anterior já tenha sido construída pelo prefixo integral,
    /// sem alteração de entradas, geometria, relógios ou gate.
    /// Não substitui a implementação referencial neste controle.
    /// S574: prova suficiente para uma cauda fechada, sem
    /// nova liberação. Não altera vistos/fila/IDs. A referência
    /// incremental não criaria evento algum para o sufixo
    /// passivo se TODOS os discos e filhos já forem anteriores
    /// ao corte, destinos tiverem chegada mais antiga ou igual,
    /// e todos efeitos pendentes forem visitas redundantes ou
    /// terminais efetivamente inibidos. Retém a exigência de
    /// reconstrução de todas visitas antes de aceitar descritor.
    pub(super) fn provar_cauda_sem_ids<F,G>(&self,p:&PlanoRegionalCandidato,
        entradas:&BTreeMap<Sinal,(BaseTemporal,u64)>,mapas:&BTreeMap<u64,BTreeMap<u64,u128>>,corte:TempoDependente,
        compactados:&BTreeMap<(Sinal,u64),u16>,consumidos:&BTreeMap<(Sinal,PontaRef),TempoDependente>,
        passiva:F,decisao:G)->Option<(usize,usize,u64)>
    where F:Fn(u64)->bool,G:Fn(Sinal,u64)->Option<bool>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let tempo=|s:Sinal,u:u64|->Option<TempoDependente>{let &(base,r)=entradas.get(&s)?;let &d=mapas.get(&r)?.get(&u)?;Some(TempoDependente{base,atraso:Duracao::de_femtossegundos(d)})};
        for (&(s,u),&t) in &self.vistos{if tempo(s,u)?!=t{return None;}}
        let mut pendentes=0usize;
        for e in self.agenda.eventos_pendentes(){
            let s=e.efeito.sinal;
            if self.agenda.ordem(e.tempo,corte).ok()?!=OrdemProvada::Antes{return None;}
            match e.efeito.efeito{
                EfeitoOnda::Soma(u)=>{
                    if !matches!(self.agenda.ordem(tempo(s,u)?,e.tempo).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
                },
                EfeitoOnda::Ponta(pr)=>{
                    let &t=self.vistos.get(&(s,pr.ustr))?;
                    if decisao(s,pr.ustr)?||pr.prolongamento>=14||
                        compactados.get(&(s,pr.ustr)).is_some_and(|v|v&(1<<pr.prolongamento)!=0)||consumidos.contains_key(&(s,pr))||
                        t.somar(p.trilho(pr).ok()?.duracao).ok()?!=e.tempo{return None;}
                }
            }
            pendentes+=1;
        }
        for (&(s,pr),&t) in consumidos{
            let a=tempo(s,pr.ustr)?;
            if !decisao(s,pr.ustr)?||pr.prolongamento>=14||
                compactados.get(&(s,pr.ustr)).is_some_and(|v|v&(1<<pr.prolongamento)!=0)||
                a.somar(p.trilho(pr).ok()?.duracao).ok()?!=t||
                self.agenda.ordem(t,corte).ok()?!=OrdemProvada::Antes{return None;}
        }
        let mut novas=0usize;
        for (&s,&(base,r)) in entradas{
            let mapa=mapas.get(&r)?;if mapa.get(&r)!=Some(&0){return None;}
            for (&u,&d) in mapa{
                let t=TempoDependente{base,atraso:Duracao::de_femtossegundos(d)};
                if self.agenda.ordem(t,corte).ok()?!=OrdemProvada::Antes{return None;}
                if self.vistos.contains_key(&(s,u)){continue;}
                if !passiva(u)||!p.existe(u){return None;}novas+=1;
                for pr in p.pontas(u).ok()?{
                    if pr.prolongamento>=14||consumidos.contains_key(&(s,pr))||
                        compactados.get(&(s,u)).is_some_and(|v|v&(1<<pr.prolongamento)!=0){return None;}
                    let tr=p.trilho(pr).ok()?;let saida=t.somar(tr.duracao).ok()?;
                    if self.agenda.ordem(saida,corte).ok()?!=OrdemProvada::Antes{return None;}
                    if let Some((q,j))=tr.juncao{
                        let filho=saida.somar(j).ok()?.somar(p.trilho(q).ok()?.duracao).ok()?;
                        if self.agenda.ordem(filho,corte).ok()?!=OrdemProvada::Antes||
                           !matches!(self.agenda.ordem(tempo(s,q.ustr)?,filho).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
                    }
                }
            }
        }
        Some((novas,pendentes,self.proximo_id))
    }

    /// S577: só construir após a prova S574 e conservar os limites históricos.
    pub(super) fn certificar_cauda<F,G>(&self,p:&PlanoRegionalCandidato,
        entradas:&BTreeMap<Sinal,(BaseTemporal,u64)>,mapas:&BTreeMap<u64,BTreeMap<u64,u128>>,corte:TempoDependente,
        compactados:&BTreeMap<(Sinal,u64),u16>,consumidos:&BTreeMap<(Sinal,PontaRef),TempoDependente>,
        passiva:F,decisao:G)->Option<CaudaPassivaCertificada>
    where F:Fn(u64)->bool,G:Fn(Sinal,u64)->Option<bool>{
        let (_,_,proximo_id)=self.provar_cauda_sem_ids(p,entradas,mapas,corte,compactados,consumidos,passiva,decisao)?;
        let mut e=BTreeMap::new();let mut m=BTreeMap::new();
        for (&s,&(base,r)) in entradas{
            let lim=self.agenda.limites(TempoDependente{base,atraso:Duracao::de_femtossegundos(0)}).ok()?;
            e.insert(s,(base,r,lim));if !m.contains_key(&r){m.insert(r,mapas.get(&r)?.clone());}
        }
        Some(CaudaPassivaCertificada{entradas:e,mapas:m,corte,proximo_id})
    }

    pub(super) fn preparar_prefixo_incremental_auditado<F>(&self,p:&PlanoRegionalCandidato,
        entradas:&BTreeMap<Sinal,(BaseTemporal,u64)>,vistos:BTreeMap<(Sinal,u64),TempoDependente>,corte:TempoDependente,
        compactados:&BTreeMap<(Sinal,u64),u16>,consumidos:&BTreeMap<(Sinal,PontaRef),TempoDependente>,decisao:F)
        ->Result<Self,ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let erro=||ErroOndaDependente::Agenda(ErroIntervalo::Causalidade);
        for (&k,&t) in &self.vistos{if vistos.get(&k)!=Some(&t){return Err(erro());}}
        let mut agenda=self.agenda.copia_relogios();
        let mut id=self.proximo_id;
        for e in self.agenda.eventos_pendentes(){
            let s=e.efeito.sinal;if !entradas.contains_key(&s){return Err(erro());}
            match e.efeito.efeito{
                EfeitoOnda::Soma(u)=>{
                    if let Some(&t)=vistos.get(&(s,u)){
                        if self.agenda.ordem(e.tempo,t).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                        continue;
                    }
                    if self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                },
                EfeitoOnda::Ponta(pr)=>{
                    if !self.vistos.contains_key(&(s,pr.ustr))||pr.prolongamento>=14||
                       compactados.get(&(s,pr.ustr)).is_some_and(|v|v&(1<<pr.prolongamento)!=0)||consumidos.contains_key(&(s,pr)){return Err(erro());}
                    if !decisao(s,pr.ustr).ok_or_else(erro)?&&self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{continue;}
                }
            }
            agenda.agendar(e).map_err(ErroOndaDependente::Agenda)?;
        }
        for (&(s,pr),&t) in consumidos{
            let a=*vistos.get(&(s,pr.ustr)).ok_or_else(erro)?;
            let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
            if !decisao(s,pr.ustr).ok_or_else(erro)?||pr.prolongamento>=14||
                compactados.get(&(s,pr.ustr)).is_some_and(|v|v&(1<<pr.prolongamento)!=0)||
                a.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?!=t||
                self.agenda.ordem(t,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Antes{return Err(erro());}
        }
        for (&s,&(base,u)) in entradas{
            let t=TempoDependente{base,atraso:Duracao::de_femtossegundos(0)};
            if let Some(&v)=vistos.get(&(s,u)){if v!=t{return Err(erro());}}
            else if self.agenda.ordem(t,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
        }
        let mut agendar=|tempo:TempoDependente,efeito:EfeitoDependente|->Result<(),ErroOndaDependente>{
            let n=id;id=id.checked_add(1).ok_or(ErroOndaDependente::Capacidade)?;
            agenda.agendar(EventoDependente{id:n,tempo,efeito}).map_err(ErroOndaDependente::Agenda)
        };
        for (&(s,u),&t) in &vistos{
            if self.vistos.contains_key(&(s,u)){continue;}
            if !entradas.contains_key(&s)||!p.existe(u)||self.agenda.ordem(t,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Antes{return Err(erro());}
            let sim=decisao(s,u).ok_or_else(erro)?;
            for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                if pr.prolongamento>=14{return Err(erro());}
                let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                let saida=t.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                if consumidos.contains_key(&(s,pr))||compactados.get(&(s,u)).is_some_and(|v|v&(1<<pr.prolongamento)!=0){return Err(erro());}
                if sim||self.agenda.ordem(saida,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Antes{
                    agendar(saida,EfeitoDependente{sinal:s,efeito:EfeitoOnda::Ponta(pr)})?;
                }
                if let Some((q,j))=r.juncao{
                    let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                    let filho=saida.somar(j).and_then(|v|v.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                    if let Some(&v)=vistos.get(&(s,q.ustr)){
                        if self.agenda.ordem(filho,v).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                    }else{
                        if self.agenda.ordem(filho,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Antes{return Err(erro());}
                        agendar(filho,EfeitoDependente{sinal:s,efeito:EfeitoOnda::Soma(q.ustr)})?;
                    }
                }
            }
        }
        Ok(Self{agenda,vistos,proximo_id:id})
    }
    pub(super) fn mesmos_eventos_e_ids(&self,outro:&Self)->bool{
        if self.vistos!=outro.vistos||self.proximo_id!=outro.proximo_id{return false;}
        let mut a=self.agenda.eventos_pendentes().collect::<Vec<_>>();
        let mut b=outro.agenda.eventos_pendentes().collect::<Vec<_>>();
        a.sort_unstable_by_key(|x|x.id);b.sort_unstable_by_key(|x|x.id);
        a==b
    }

    /// S631: inventário físico de agenda, com ID instrumental em
    /// coluna separada para auditar os IDs preexistentes.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn inventario_fisico_s631(&self)->Vec<(Sinal,EfeitoOnda,BaseTemporal,Duracao,u64)>{
        let mut out=self.agenda.eventos_pendentes().map(|e|(e.efeito.sinal,e.efeito.efeito,e.tempo.base,e.tempo.atraso,e.id)).collect::<Vec<_>>();
        out.sort_unstable();out
    }

    pub fn nova()->Self{Self{agenda:AgendaDependente::nova(),vistos:BTreeMap::new(),proximo_id:0}}
    pub fn entrada(&mut self,base:BaseTemporal,intervalo:IntervaloInstante,ustr:u64,sinal:Sinal)->Result<(),ErroOndaDependente>{
        self.agenda.base(base,intervalo).map_err(ErroOndaDependente::Agenda)?;
        let tempo=TempoDependente{base,atraso:Duracao::de_femtossegundos(0)};
        let id=self.proximo_id;self.proximo_id=id.checked_add(1).ok_or(ErroOndaDependente::Capacidade)?;
        self.agenda.agendar(EventoDependente{id,tempo,efeito:EfeitoDependente{sinal,efeito:EfeitoOnda::Soma(ustr)}}).map_err(ErroOndaDependente::Agenda)
    }
    pub(super) fn correlacionar(&mut self,a:BaseTemporal,b:BaseTemporal,d:Duracao)->Result<bool,ErroOndaDependente>{self.agenda.correlacionar(a,b,d).map_err(ErroOndaDependente::Agenda)}
    pub fn refinar(&mut self,base:BaseTemporal,i:IntervaloInstante)->Result<(),ErroOndaDependente>{self.agenda.refinar(base,i).map_err(ErroOndaDependente::Agenda)}
    pub fn limites(&self,t:TempoDependente)->Result<IntervaloInstante,ErroOndaDependente>{self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)}
    pub(super) fn ordem_tempos(&self,a:TempoDependente,b:TempoDependente)->Result<crate::adam::pcrt::intervalo_causal::OrdemProvada,ErroIntervalo>{self.agenda.ordem(a,b)}
    pub(super) fn limites_tempos(&self,t:TempoDependente)->Result<IntervaloInstante,ErroIntervalo>{self.agenda.limites(t)}
    pub fn limite_minimo(&self)->Result<Option<Instante>,ErroOndaDependente>{self.agenda.limite_minimo().map_err(ErroOndaDependente::Agenda)}
    pub fn proximo(&self)->Result<ProximoDependente<EfeitoDependente>,ErroOndaDependente>{self.agenda.proximo().map_err(ErroOndaDependente::Agenda)}
    /// S364: testemunhar as primeiras visitas em estações
    /// distintas de um prefixo fechado. A ordem entre estações
    /// não é escolhida. Nenhum filho pode alcançar o prefixo.
    /// Não consumir qualquer evento nesta consulta.
    pub(super) fn prefixo_somas_separadas(&self,p:&PlanoRegionalCandidato)->Result<Option<(Vec<EventoDependente<EfeitoDependente>>,Instante)>,ErroOndaDependente>{
        self.prefixo_chaves_separadas(p,false)
    }
    /// S366: efeitos de sinais diferentes no mesmo soma
    /// são independentes apenas se o consumidor demonstrar
    /// a inelegibilidade de TODAS as chegadas desse soma.
    pub(super) fn prefixo_chaves_separadas(&self,p:&PlanoRegionalCandidato,mesma_ustr:bool)->Result<Option<(Vec<EventoDependente<EfeitoDependente>>,Instante)>,ErroOndaDependente>{
        let l=self.agenda.prefixo_sobreposto().map_err(ErroOndaDependente::Agenda)?;
        if l.is_empty(){return Ok(None);}
        let mut teto=Instante::ZERO;
        for e in &l{teto=teto.max(self.agenda.limites(e.tempo).map_err(ErroOndaDependente::Agenda)?.maximo);}
        let mut us=std::collections::BTreeSet::new();let mut chaves=BTreeMap::new();
        for e in &l{
            let EfeitoOnda::Soma(u)=e.efeito.efeito else{continue;};
            if !mesma_ustr&&!us.insert(u){return Ok(None);}
            if let Some(&v)=self.vistos.get(&(e.efeito.sinal,u)){
                use crate::adam::pcrt::intervalo_causal::OrdemProvada;
                if mesma_ustr&&matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){continue;}
                return Ok(None);
            }
            if let Some(&v)=chaves.get(&(e.efeito.sinal,u)){
                // O primeiro da lista por limite inferior só
                // é adotado porque a ordem real é demonstrada
                // nesta mesma chave; o outro é redundante.
                use crate::adam::pcrt::intervalo_causal::OrdemProvada;
                if mesma_ustr&&matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){continue;}
                return Ok(None);
            }
            chaves.insert((e.efeito.sinal,u),e.tempo);
            for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                let t=e.tempo.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                if let Some((q,j))=r.juncao{
                    let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                    let t=t.somar(j).and_then(|x|x.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                    if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                }
            }
        }
        Ok(Some((l,teto)))
    }
    /// S363: observar apenas solicitações de pontas, sem ordem
    /// relativa escolhida. Não há novos filhos nem mudança de
    /// vistos: cada solicitação permanece com seu TempoDependente.
    pub(super) fn prefixo_terminais_independentes(&self)->Result<Option<Vec<EventoDependente<EfeitoDependente>>>,ErroOndaDependente>{
        let l=self.agenda.prefixo_sobreposto().map_err(ErroOndaDependente::Agenda)?;
        if l.iter().any(|e|matches!(e.efeito.efeito,EfeitoOnda::Soma(_))){
            println!("S363b prefixo indeterminado inclui soma: {} eventos, {} estações",l.len(),l.iter().filter(|e|matches!(e.efeito.efeito,EfeitoOnda::Soma(_))).count());
            for e in l.iter().filter(|e|matches!(e.efeito.efeito,EfeitoOnda::Soma(_))).take(12){println!("S363b soma no prefixo {:?} {:?}",e,self.agenda.limites(e.tempo));}
        }
        Ok((!l.is_empty()&&l.iter().all(|e|matches!(e.efeito.efeito,EfeitoOnda::Ponta(_)))).then_some(l))
    }
    pub(super) fn consumir_terminais_independentes(&mut self,l:&[EventoDependente<EfeitoDependente>])->Result<Vec<EventoDependente<EfeitoDependente>>,ErroOndaDependente>{
        if !matches!(self.prefixo_terminais_independentes()?,Some(ref p) if p==l){return Err(ErroOndaDependente::Agenda(ErroIntervalo::Causalidade));}
        self.agenda.remover_prefixo_independente(l).map_err(ErroOndaDependente::Agenda)?;
        Ok(l.to_vec())
    }
    /// S390: retirar apenas eventos agendados que já não têm
    /// efeito causal. Um terminal do qual a estação decidiu
    /// NÃO liberar SPP não tem filhos; sua identidade e tempo
    /// continuam reconstruíveis da primeira visita e trilho.
    /// Não avançar relógio nem antecipar emissão autorizada.
    /// Limite material/exato estrito, fornecido pelo Motor.
    pub(super) fn compactar_inibidos<F>(&mut self,limite:Instante,anteriores:&BTreeMap<(Sinal,u64),u16>,mut inibido:F)
        ->Result<(BTreeMap<(Sinal,u64),u16>,usize),ErroOndaDependente>
    where F:FnMut(Sinal,u64)->Result<bool,ErroOndaDependente>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let mut remover=vec![];let mut mask=BTreeMap::<(Sinal,u64),u16>::new();let mut redundantes=0;
        for e in self.agenda.eventos_pendentes(){
            if self.agenda.limites(e.tempo).map_err(ErroOndaDependente::Agenda)?.maximo>=limite{continue;}
            match e.efeito.efeito{
                EfeitoOnda::Ponta(pr)=>{
                    if !inibido(e.efeito.sinal,pr.ustr)?{continue;}
                    if pr.prolongamento>=14||!self.vistos.contains_key(&(e.efeito.sinal,pr.ustr)){return Err(ErroOndaDependente::Agenda(ErroIntervalo::Causalidade));}
                    let bit=1u16<<pr.prolongamento;
                    if anteriores.get(&(e.efeito.sinal,pr.ustr)).is_some_and(|v|v&bit!=0){return Err(ErroOndaDependente::Agenda(ErroIntervalo::Identidade));}
                    let m=mask.entry((e.efeito.sinal,pr.ustr)).or_default();
                    if *m&bit!=0{return Err(ErroOndaDependente::Agenda(ErroIntervalo::Identidade));}
                    *m|=bit;remover.push(e);
                },
                EfeitoOnda::Soma(u)=>{
                    if let Some(&v)=self.vistos.get(&(e.efeito.sinal,u)){
                        if matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){
                            remover.push(e);redundantes+=1;
                        }
                    }
                }
            }
        }
        if !remover.is_empty(){self.agenda.remover_sublote_certificado(&remover).map_err(ErroOndaDependente::Agenda)?;}
        Ok((mask,redundantes))
    }

    /// S389: fronteira de um prefixo estático previamente
    /// certificado. Seleciona somente o primeiro gatilho
    /// elegível, quando os eventos concorrentes não podem
    /// alterar seu soma antes de sua chegada. O consumidor
    /// ainda deve provar os terminais concorrentes inibidos,
    /// a elegibilidade local e a ausência de efeitos materiais.
    /// A fila original fica intacta nesta consulta.
    pub(super) fn lote_gatilho_certificado(&self,p:&PlanoRegionalCandidato,ustr:u64,sinal:Sinal,corte:TempoDependente)
        ->Result<Option<(Vec<EventoDependente<EfeitoDependente>>,Vec<EventoDependente<EfeitoDependente>>)>,ErroOndaDependente>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.vistos.contains_key(&(sinal,ustr)){return Ok(None);}
        let teto=self.agenda.limites(corte).map_err(ErroOndaDependente::Agenda)?.maximo;
        let mut lote=vec![];let mut concorrentes=vec![];
        for e in self.agenda.eventos_pendentes(){
            let ordem=self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?;
            if ordem==OrdemProvada::Depois{continue;}
            if ordem==OrdemProvada::Antes{return Ok(None);} // prefixo materializado era incompleto
            match e.efeito.efeito{
                EfeitoOnda::Soma(u) if u==ustr=>{
                    if e.efeito.sinal!=sinal||ordem!=OrdemProvada::MesmoQuantum{return Ok(None);} // outro insumo local não resolvido
                    lote.push(e);
                },
                EfeitoOnda::Soma(u)=>{
                    // A outra estação pode ser anterior ou
                    // posterior, mas não cria um efeito filho
                    // dentro da incerteza sobre o gatilho.
                    if let Some(&v)=self.vistos.get(&(e.efeito.sinal,u)){
                        if !matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return Ok(None);}
                    }else{
                        for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                            let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                            let t=e.tempo.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                            if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            if let Some((q,j))=r.juncao{
                                let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                                let w=t.somar(j).and_then(|x|x.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                                if self.agenda.limites(w).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            }
                        }
                    }
                    concorrentes.push(e);
                },
                EfeitoOnda::Ponta(_)=>concorrentes.push(e)
            }
        }
        if lote.is_empty(){return Ok(None);}
        // Os filhos do próprio gatilho também não podem
        // anteceder seu limite superior de tempo, caso
        // contrário o consumidor só poderá avançar refinando.
        for pr in p.pontas(ustr).map_err(ErroOndaDependente::Plano)?{
            let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
            let t=corte.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
            if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
        }
        Ok(Some((lote,concorrentes)))
    }
    pub(super) fn passo_gatilho_certificado(&mut self,p:&PlanoRegionalCandidato,ustr:u64,sinal:Sinal,corte:TempoDependente,lote:&[EventoDependente<EfeitoDependente>])->Result<PassoDependente,ErroOndaDependente>{
        if !matches!(self.lote_gatilho_certificado(p,ustr,sinal,corte)?,Some((ref l,_)) if l==lote){return Err(ErroOndaDependente::Agenda(ErroIntervalo::Causalidade));}
        self.passo_lote(p,lote.to_vec(),false,true)
    }
    /// S399: testemunho de pendência física de cada partida
    /// autorizada. Só pedidos REAIS com limite inferior posterior
    /// ao horizonte; nenhuma suposta expiração ou estado global.
    pub(super) fn partidas_com_pedido_posterior(&self,teto:Instante,partidas:&std::collections::BTreeSet<(u64,Sinal)>)
        ->Result<std::collections::BTreeSet<(u64,Sinal)>,ErroOndaDependente>{
        let mut out=std::collections::BTreeSet::new();
        for e in self.agenda.eventos_pendentes(){
            let EfeitoOnda::Ponta(pr)=e.efeito.efeito else{continue;};
            let k=(pr.ustr,e.efeito.sinal);
            if partidas.contains(&k)&&!out.contains(&k)&&self.agenda.limites(e.tempo).map_err(ErroOndaDependente::Agenda)?.minimo>teto{
                out.insert(k);
            }
            if out.len()==partidas.len(){break;}
        }
        Ok(out)
    }
    /// S400: uma única varredura de pedidos de partidas
    /// efetivamente autorizadas, sem inferir filhos inexistentes.
    pub(super) fn pedidos_de_partidas(&self,partidas:&std::collections::BTreeSet<(u64,Sinal)>)->Vec<(Sinal,PontaRef,TempoDependente)>{
        self.agenda.eventos_pendentes().filter_map(|e|{
            match e.efeito.efeito{EfeitoOnda::Ponta(pr) if partidas.contains(&(pr.ustr,e.efeito.sinal))=>Some((e.efeito.sinal,pr,e.tempo)),_=>None}
        }).collect()
    }
    /// S415: pedidos de ponta REAIS, retidos pelo prefixo
    /// S414, cujo tempo é anterior à janela provada. O Motor
    /// precisa demonstrar ausência de efeito em receptor e
    /// nenhuma alteração material antes de consumir todos.
    /// Nenhum desempate temporal ou pedido fabricado.
    pub(super) fn pontas_autorizadas_antes<F>(&self,corte:TempoDependente,gate:F)->Result<Vec<EventoDependente<EfeitoDependente>>,ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let mut out=vec![];
        for e in self.agenda.eventos_pendentes(){
            let EfeitoOnda::Ponta(pr)=e.efeito.efeito else{continue;};
            if self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Antes{continue;}
            if gate(e.efeito.sinal,pr.ustr).ok_or(ErroOndaDependente::Agenda(ErroIntervalo::Causalidade))?{out.push(e);}
        }
        Ok(out)
    }
    pub(super) fn consumir_pontas_autorizadas_antes<F>(&mut self,p:&PlanoRegionalCandidato,corte:TempoDependente,
        lote:&[EventoDependente<EfeitoDependente>],gate:F)->Result<PassoDependente,ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        if lote.is_empty()||self.pontas_autorizadas_antes(corte,gate)?!=lote{return Err(ErroOndaDependente::Agenda(ErroIntervalo::Causalidade));}
        self.passo_lote(p,lote.to_vec(),false,true)
    }
    /// S405: eventos concorrentes de trilho podem ficar
    /// na fila diante do fim de uma procura de ida se nenhum
    /// novo filho de soma puder surgir antes do teto do fim.
    /// Terminais autorizados já admitidos na fila só são
    /// independentes se a partida respectiva continua
    /// fisicamente incompleta além do teto. Não consome nada.
    pub(super) fn concorrentes_independentes_do_fim<F>(&self,p:&PlanoRegionalCandidato,corte:TempoDependente,terminal_seguro:F)
        ->Result<Option<(usize,usize)>,ErroOndaDependente>
    where F:Fn(Sinal,u64)->bool{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let teto=self.agenda.limites(corte).map_err(ErroOndaDependente::Agenda)?.maximo;
        let(mut somas,mut terminais)=(0usize,0usize);
        for e in self.agenda.eventos_pendentes(){
            if self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?==OrdemProvada::Depois{continue;}
            let s=e.efeito.sinal;
            match e.efeito.efeito{
                EfeitoOnda::Ponta(pr)=>{
                    if !terminal_seguro(s,pr.ustr){return Ok(None);}
                    terminais+=1;
                },
                EfeitoOnda::Soma(u)=>{
                    somas+=1;
                    if let Some(&v)=self.vistos.get(&(s,u)){
                        if !matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return Ok(None);}
                        continue;
                    }
                    for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                        let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                        let t=e.tempo.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                        if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                        if let Some((q,j))=r.juncao{
                            let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                            let w=t.somar(j).and_then(|v|v.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                            if self.agenda.limites(w).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                        }
                    }
                }
            }
        }
        Ok(Some((somas,terminais)))
    }
    /// S437: observar todos efeitos que podem anteceder ou
    /// coincidir com corte dependente, sem consumir ou ordenar.
    pub(super) fn efeitos_podem_preceder(&self,corte:TempoDependente)
        ->Result<Vec<EventoDependente<EfeitoDependente>>,ErroOndaDependente>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let mut out=vec![];
        for e in self.agenda.eventos_pendentes(){
            if self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Depois{out.push(e);}
        }
        Ok(out)
    }
    /// S411: nenhuma resposta SPI ainda em trânsito pode
    /// ser ignorada ao processar uma janela de resposta.
    /// Crivo conservador de TODA volta anterior/simultânea
    /// ou de ordem indeterminada, não uma consulta de Uint.
    pub(super) fn voltas_podem_preceder(&self,corte:TempoDependente)->Result<bool,ErroOndaDependente>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        for e in self.agenda.eventos_pendentes(){
            if matches!(e.efeito.sinal,Sinal::Volta{..})&&
                self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Depois{return Ok(true);}
        }
        Ok(false)
    }
    /// S401: a expiração é efeito do relógio dependente,
    /// não um avanço pelo menor limite inferior da fila.
    pub(super) fn fila_estritamente_posterior(&self,corte:TempoDependente)->Result<bool,ErroOndaDependente>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let teto=self.agenda.limites(corte).map_err(ErroOndaDependente::Agenda)?.maximo;
        if self.agenda.limite_minimo().map_err(ErroOndaDependente::Agenda)?.is_none_or(|m|m>teto){return Ok(true);}
        for e in self.agenda.eventos_pendentes(){
            if self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Depois{return Ok(false);}
        }
        Ok(true)
    }
    /// Inventário S398: apenas pedidos efetivamente na agenda.
    pub(super) fn pedidos_de_partida(&self,s:Sinal,u:u64)->Vec<(PontaRef,TempoDependente)>{
        self.agenda.eventos_pendentes().filter_map(|e|{
            if e.efeito.sinal!=s{return None;}
            match e.efeito.efeito{EfeitoOnda::Ponta(pr) if pr.ustr==u=>Some((pr,e.tempo)),_=>None}
        }).collect()
    }
    /// S396: consumir somente os terminais físicos já agendados
    /// da primeira fronteira autorizada. Nenhum evento anterior
    /// admissível, nenhuma outra ponta autorizada incerta e nenhum
    /// filho de soma concorrente pode produzir efeito antes do teto.
    /// Não ordenar nem remover concorrentes.
    pub(super) fn passo_primeiros_terminais_gate<F>(&mut self,p:&PlanoRegionalCandidato,
        corte:TempoDependente,esperados:&[(Sinal,PontaRef,TempoDependente)],gate:F)
        ->Result<Option<(PassoDependente,usize)>,ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if esperados.is_empty(){return Ok(None);}
        let teto=self.agenda.limites(corte).map_err(ErroOndaDependente::Agenda)?.maximo;
        let mut lote=vec![];let mut concorrentes=0usize;
        for e in self.agenda.eventos_pendentes(){
            let ordem=self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?;
            if ordem==OrdemProvada::Depois{continue;}
            if ordem==OrdemProvada::Antes{return Ok(None);}
            let s=e.efeito.sinal;
            match e.efeito.efeito{
                EfeitoOnda::Ponta(pr)=>{
                    match gate(s,pr.ustr){
                        Some(true)=>{
                            if ordem!=OrdemProvada::MesmoQuantum||!esperados.contains(&(s,pr,e.tempo))||
                                lote.iter().any(|x:&EventoDependente<EfeitoDependente>|x.efeito==e.efeito){return Ok(None);}
                            lote.push(e);
                        },
                        Some(false)=>concorrentes+=1,
                        None=>return Ok(None),
                    }
                },
                EfeitoOnda::Soma(u)=>{
                    if let Some(&v)=self.vistos.get(&(s,u)){
                        if !matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return Ok(None);}
                    }else{
                        for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                            let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                            let t=e.tempo.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                            if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            if let Some((q,j))=r.juncao{
                                let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                                let w=t.somar(j).and_then(|v|v.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                                if self.agenda.limites(w).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            }
                        }
                    }
                    concorrentes+=1;
                }
            }
        }
        if lote.len()!=esperados.len(){return Ok(None);}
        let es=self.passo_lote(p,lote,false,true)?;
        Ok(Some((es,concorrentes)))
    }
    /// S624: sublote de duas pontas independentes já certificadas pelo motor.
    /// Corte é horizonte de cálculo posterior às referências, nunca evento.
    /// Nenhuma soma é consumida; as pontas não agendam filhos.
    pub(super) fn passo_terminais_independentes_gate<F>(&mut self,p:&PlanoRegionalCandidato,
        corte:TempoDependente,esperados:&[(Sinal,PontaRef,TempoDependente)],gate:F)
        ->Result<Option<(PassoDependente,usize)>,ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if esperados.len()!=2||esperados[0].0==esperados[1].0||esperados[0].1==esperados[1].1||self.agenda.ordem(esperados[0].2,esperados[1].2).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Indeterminada{return Ok(None);}
        for &(_,_,t) in esperados{if self.agenda.ordem(t,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Antes{return Ok(None);}}
        let teto=self.agenda.limites(corte).map_err(ErroOndaDependente::Agenda)?.maximo;
        let mut lote=vec![];let mut concorrentes=0usize;
        for e in self.agenda.eventos_pendentes(){
            let ordem=self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?;
            if ordem==OrdemProvada::Depois{continue;}
            let s=e.efeito.sinal;
            match e.efeito.efeito{
                EfeitoOnda::Ponta(pr)=>{
                    match gate(s,pr.ustr){
                        Some(true)=>{
                            if ordem!=OrdemProvada::Antes||!esperados.contains(&(s,pr,e.tempo))||
                                lote.iter().any(|x:&EventoDependente<EfeitoDependente>|x.efeito==e.efeito){return Ok(None);}
                            lote.push(e);
                        },
                        Some(false)=>concorrentes+=1,
                        None=>return Ok(None),
                    }
                },
                EfeitoOnda::Soma(u)=>{
                    if let Some(&v)=self.vistos.get(&(s,u)){
                        if !matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return Ok(None);}
                    }else{
                        for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                            let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                            let t=e.tempo.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                            if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            if let Some((q,j))=r.juncao{
                                let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                                let w=t.somar(j).and_then(|v|v.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                                if self.agenda.limites(w).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            }
                        }
                    }
                    concorrentes+=1;
                }
            }
        }
        if lote.len()!=esperados.len(){return Ok(None);}
        let es=self.passo_lote(p,lote,false,true)?;
        Ok(Some((es,concorrentes)))
    }
    /// S630: consumir somente pontas autorizadas do trecho certificado,
    /// sem consumir somas ou converter sequência de armazenamento em ordem.
    pub(super) fn passo_terminais_trecho_gate<F>(&mut self,p:&PlanoRegionalCandidato,
        corte:TempoDependente,esperados:&[(Sinal,PontaRef,TempoDependente)],gate:F)
        ->Result<Option<(PassoDependente,usize)>,ErroOndaDependente>
    where F:Fn(Sinal,u64)->Option<bool>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if esperados.is_empty(){return Ok(None);}
        let chaves=esperados.iter().map(|&(s,pr,_)|(s,pr)).collect::<std::collections::BTreeSet<_>>();
        if chaves.len()!=esperados.len(){return Ok(None);}
        for &(_,_,t) in esperados{if self.agenda.ordem(t,corte).map_err(ErroOndaDependente::Agenda)?!=OrdemProvada::Antes{return Ok(None);}}
        let teto=self.agenda.limites(corte).map_err(ErroOndaDependente::Agenda)?.maximo;
        let mut lote=vec![];let mut concorrentes=0usize;
        for e in self.agenda.eventos_pendentes(){
            let ordem=self.agenda.ordem(e.tempo,corte).map_err(ErroOndaDependente::Agenda)?;
            if ordem==OrdemProvada::Depois{continue;}
            let s=e.efeito.sinal;
            match e.efeito.efeito{
                EfeitoOnda::Ponta(pr)=>{
                    match gate(s,pr.ustr){
                        Some(true)=>{
                            if ordem!=OrdemProvada::Antes||!esperados.contains(&(s,pr,e.tempo))||
                                lote.iter().any(|x:&EventoDependente<EfeitoDependente>|x.efeito==e.efeito){return Ok(None);}
                            lote.push(e);
                        },
                        Some(false)=>concorrentes+=1,
                        None=>return Ok(None),
                    }
                },
                EfeitoOnda::Soma(u)=>{
                    if let Some(&v)=self.vistos.get(&(s,u)){
                        if !matches!(self.agenda.ordem(v,e.tempo).map_err(ErroOndaDependente::Agenda)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return Ok(None);}
                    }else{
                        for pr in p.pontas(u).map_err(ErroOndaDependente::Plano)?{
                            let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                            let t=e.tempo.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                            if self.agenda.limites(t).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            if let Some((q,j))=r.juncao{
                                let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                                let w=t.somar(j).and_then(|v|v.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                                if self.agenda.limites(w).map_err(ErroOndaDependente::Agenda)?.minimo<=teto{return Ok(None);}
                            }
                        }
                    }
                    concorrentes+=1;
                }
            }
        }
        if lote.len()!=esperados.len(){return Ok(None);}
        let es=self.passo_lote(p,lote,false,true)?;
        Ok(Some((es,concorrentes)))
    }
    /// O lote tem ordem/simultaneidade provadas. A única mudança de
    /// estado dos trilhos é primeira passagem por (sinal,Ustr).
    /// O primeiro tempo continua dependente da base correspondente.
    /// Não publicar antes de qualquer consumidor causal real.
    pub fn passo(&mut self,p:&PlanoRegionalCandidato)->Result<PassoDependente,ErroOndaDependente>{
        let lote=match self.proximo()?{
            ProximoDependente::Vazia=>return Ok(PassoDependente::Vazio),
            ProximoDependente::Refinar(ids)=>return Ok(PassoDependente::Refinar(ids)),
            ProximoDependente::LoteProvado(l)=>l
        };
        self.passo_lote(p,lote,false,false)
    }
    pub(super) fn visita_confirmada(&self,sinal:Sinal,ustr:u64)->bool{self.vistos.contains_key(&(sinal,ustr))}
    pub(super) fn tempo_visita_confirmada(&self,sinal:Sinal,ustr:u64)->Option<TempoDependente>{self.vistos.get(&(sinal,ustr)).copied()}
    pub(super) fn copiar_visitas_confirmadas(&self)->BTreeMap<(Sinal,u64),TempoDependente>{self.vistos.clone()}
    pub(super) fn chaves_visitas_confirmadas(&self)->impl ExactSizeIterator<Item=(Sinal,u64)>+'_ {self.vistos.keys().copied()}
    /// S365: o Motor já provou que cada soma do componente
    /// é constitutivamente inelegível neste prefixo.
    pub(super) fn passo_prefixo_separado(&mut self,p:&PlanoRegionalCandidato,lote:&[EventoDependente<EfeitoDependente>])->Result<PassoDependente,ErroOndaDependente>{
        if !matches!(self.prefixo_chaves_separadas(p,true)?,Some((ref l,_)) if l==lote){return Err(ErroOndaDependente::Agenda(ErroIntervalo::Causalidade));}
        self.passo_lote(p,lote.to_vec(),true,false)
    }
    fn passo_lote(&mut self,p:&PlanoRegionalCandidato,lote:Vec<EventoDependente<EfeitoDependente>>,indep:bool,certificado:bool)->Result<PassoDependente,ErroOndaDependente>{
        let mut delta=BTreeMap::new();let mut efeitos=vec![];let mut futuros=vec![];let mut id=self.proximo_id;
        let mut agendar=|tempo:TempoDependente,efeito:EfeitoDependente|->Result<(),ErroOndaDependente>{
            self.agenda.limites(tempo).map_err(ErroOndaDependente::Agenda)?;
            let n=id;id=id.checked_add(1).ok_or(ErroOndaDependente::Capacidade)?;
            futuros.push(EventoDependente{id:n,tempo,efeito});Ok(())
        };
        for &e in &lote{
            let sinal=e.efeito.sinal;
            match e.efeito.efeito{
                EfeitoOnda::Soma(ustr)=>{
                    if self.vistos.contains_key(&(sinal,ustr))||delta.contains_key(&(sinal,ustr)){continue;}
                    delta.insert((sinal,ustr),e.tempo);efeitos.push(e);
                    for pr in p.pontas(ustr).map_err(ErroOndaDependente::Plano)?{
                        let r=p.trilho(pr).map_err(ErroOndaDependente::Plano)?;
                        let saida=e.tempo.somar(r.duracao).map_err(ErroOndaDependente::Agenda)?;
                        agendar(saida,EfeitoDependente{sinal,efeito:EfeitoOnda::Ponta(pr)})?;
                        if let Some((q,j))=r.juncao{
                            let qt=p.trilho(q).map_err(ErroOndaDependente::Plano)?;
                            let chegou=saida.somar(j).and_then(|s|s.somar(qt.duracao)).map_err(ErroOndaDependente::Agenda)?;
                            agendar(chegou,EfeitoDependente{sinal,efeito:EfeitoOnda::Soma(q.ustr)})?;
                        }
                    }
                },
                EfeitoOnda::Ponta(_)=>efeitos.push(e),
            }
        }
        // Sem mutar estado antes de validar todos os futuros.
        if certificado{self.agenda.remover_sublote_certificado(&lote).map_err(ErroOndaDependente::Agenda)?;}
        else if indep{self.agenda.remover_prefixo_independente(&lote).map_err(ErroOndaDependente::Agenda)?;}
        else{self.agenda.remover_lote_provado(&lote).map_err(ErroOndaDependente::Agenda)?;}
        for f in futuros{self.agenda.agendar(f).map_err(ErroOndaDependente::Agenda)?;}
        self.vistos.extend(delta);self.proximo_id=id;
        Ok(PassoDependente::Efeitos(efeitos))
    }
}
/// S367: observador estático de primeiras visitas, em atrasos
/// INTEIROS da mesma régua material. Não publica onda nem relógio.
/// Para uma única captação por sinal, a ordem dentro de sua onda
/// depende unicamente desses atrasos; Dijkstra é equivalente ao
/// revezamento feedforward de primeira passagem, pois pesos > 0.
/// Cada terminal é desvelável como visita + duração do trilho.
pub(super) fn atrasos_primeiras_visitas(p:&PlanoRegionalCandidato,raiz:u64,ate:u128)->Result<BTreeMap<u64,u128>,ErroOnda>{
    if !p.existe(raiz){return Err(ErroOnda::Capacidade);}
    let mut fila=BinaryHeap::new();let mut melhores=BTreeMap::new();let mut feitos=BTreeMap::new();
    melhores.insert(raiz,0u128);fila.push(Reverse((0u128,raiz)));
    while let Some(Reverse((t,u)))=fila.pop(){
        if t>ate{break;}
        if melhores.get(&u)!=Some(&t)||feitos.contains_key(&u){continue;}
        feitos.insert(u,t);
        for pr in p.pontas(u).map_err(ErroOnda::Plano)?{
            let r=p.trilho(pr).map_err(ErroOnda::Plano)?;
            if let Some((q,j))=r.juncao{
                let qt=p.trilho(q).map_err(ErroOnda::Plano)?;
                let d=r.duracao.femtossegundos().checked_add(j.femtossegundos()).and_then(|x|x.checked_add(qt.duracao.femtossegundos())).ok_or(ErroOnda::Capacidade)?;
                if d==0{return Err(ErroOnda::Capacidade);}
                let x=t.checked_add(d).ok_or(ErroOnda::Capacidade)?;
                if x<=ate&&melhores.get(&q.ustr).is_none_or(|&v|x<v){
                    if feitos.contains_key(&q.ustr){return Err(ErroOnda::Retroativa);}
                    melhores.insert(q.ustr,x);fila.push(Reverse((x,q.ustr)));
                }
            }
        }
    }
    Ok(feitos)
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::tempo::agenda::Agenda;
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_transporte_candidato::{ProcessadorUstrCandidato,Evento,RegraTempo},ustr_encaminhamento::{Recepcao,Sinal,Ida}};
    /// S574: controle de uma onda inteiramente inibida no
    /// grafo REAL, não teste de formação ou intervenção no
    /// motor. Materializar toda a referência para confirmar
    /// que o descritor não muda IDs nem inventa efeitos.
    #[test]
    fn s577_catalogo_passivo_compartilhado(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs);
        let raiz=240057;let t=Instante::de_femtossegundos;let d=Duracao::de_femtossegundos;
        let mut o=OndaDependenteCandidata::nova();let mut entradas=BTreeMap::new();
        for k in 0..3u64{
            let b=BaseTemporal(k);let s=Sinal::Ida(Ida{upro:1495,ramo:0,emissao:14+k});
            o.entrada(b,IntervaloInstante::novo(t(1+1000*k as u128),t(100+1000*k as u128)).unwrap(),raiz,s).unwrap();
            entradas.insert(s,(b,raiz));
        }
        let mapas=BTreeMap::from([(raiz,atrasos_primeiras_visitas(&p,raiz,60_000_000_000_000_000).unwrap())]);
        let corte=TempoDependente{base:BaseTemporal(0),atraso:d(150_000_000_000_000_000)};
        let c=BTreeMap::new();let co=BTreeMap::new();
        assert!(o.certificar_cauda(&p,&entradas,&mapas,corte,&c,&co,|u|u!=raiz,|_,_|Some(false)).is_none());
        let cat=o.certificar_cauda(&p,&entradas,&mapas,corte,&c,&co,|_|true,|_,_|Some(false)).unwrap();
        let mut vistos=BTreeMap::new();for (&s,&(base,r)) in &entradas{for (&u,&atraso) in &mapas[&r]{vistos.insert((s,u),TempoDependente{base,atraso:d(atraso)});}}
        let refv=o.preparar_prefixo_incremental_auditado(&p,&entradas,vistos,corte,&c,&co,|_,_|Some(false)).unwrap();
        assert_eq!(refv.proximo_id,cat.proximo_id);assert_eq!(refv.agenda.eventos_pendentes().count(),0);
        let cfg=[57;32];let l=128<<20;let b=cat.checkpoint(cfg,l).unwrap();let rest=CaudaPassivaCertificada::ler(&b,cfg,l,2_000_000).unwrap();
        assert_eq!(cat,rest);assert_eq!(rest.checkpoint(cfg,l).unwrap(),b);
        assert!(CaudaPassivaCertificada::ler(&b,[58;32],l,2_000_000).is_none());
        assert!(CaudaPassivaCertificada::ler(&b[..b.len()-1],cfg,l,2_000_000).is_none());
        for (&(s,u),&tempo) in &refv.vistos{
            assert_eq!(rest.visita(s,u),Some((tempo,refv.agenda.limites(tempo).unwrap())));
        }
        for &u in mapas[&raiz].keys(){assert_eq!(rest.estacao(u).len(),3);}
        assert!(rest.estacao(u64::MAX).is_empty());
        let bruto=refv.checkpoint(cfg,l,2_000_000).unwrap();
        println!("S577 catálogo passivo íntegro: {} visitas, {} raízes, {} bytes descritor vs {} bytes onda literal, todos tempos e limites iguais, 0 novos IDs",refv.vistos.len(),rest.mapas.len(),b.len(),bruto.len());
    }

    #[test]
    fn s574_cauda_passiva_sem_novos_ids(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs);
        let base=BaseTemporal(0);let raiz=240057;let s=Sinal::Ida(Ida{upro:1495,ramo:0,emissao:14});
        let t=Instante::de_femtossegundos;let dur=Duracao::de_femtossegundos;
        let mut o=OndaDependenteCandidata::nova();o.entrada(base,IntervaloInstante::novo(t(1),t(100)).unwrap(),raiz,s).unwrap();
        let entradas=BTreeMap::from([(s,(base,raiz))]);
        let mapa=atrasos_primeiras_visitas(&p,raiz,60_000_000_000_000_000).unwrap();
        let mapas=BTreeMap::from([(raiz,mapa)]);
        let corte=TempoDependente{base,atraso:dur(150_000_000_000_000_000)};
        let c=BTreeMap::new();let co=BTreeMap::new();
        assert!(o.provar_cauda_sem_ids(&p,&entradas,&mapas,corte,&c,&co,|u|u!=raiz,|_,_|Some(false)).is_none());
        assert!(o.provar_cauda_sem_ids(&p,&entradas,&mapas,TempoDependente{base,atraso:dur(0)},&c,&co,|_|true,|_,_|Some(false)).is_none());
        let (n,pend,id)=o.provar_cauda_sem_ids(&p,&entradas,&mapas,corte,&c,&co,|_|true,|_,_|Some(false)).expect("S574 prova suficiente");
        let vistos=mapas[&raiz].iter().map(|(&u,&d)|((s,u),TempoDependente{base,atraso:dur(d)})).collect::<BTreeMap<_,_>>();
        let refv=o.preparar_prefixo_incremental_auditado(&p,&entradas,vistos.clone(),corte,&c,&co,|_,_|Some(false)).unwrap();
        assert_eq!(refv.vistos,vistos);assert_eq!(refv.proximo_id,id);assert_eq!(id,o.proximo_id);assert_eq!(refv.agenda.eventos_pendentes().count(),0);
        assert_eq!(n,vistos.len());assert_eq!(o.vistos.len(),0);
        println!("S574 prova e referência: {n} visitas passivas reais, {pend} efeitos anteriores, nenhum novo ID, fila vazia; controle de onda inibida");
    }

    /// S388: verificação independente da transação de prefixo
    /// comprimido contra a agenda literal da mesma malha real.
    /// Controle de uma onda inibida, não uma rodada constitutiva.
    #[test]
    fn s394_prefixo_corta_antes_do_primeiro_terminal_autorizado(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs);
        let s=Sinal::Ida(Ida{upro:1495,ramo:0,emissao:14});
        let base=BaseTemporal(0);let raiz=240057;
        let t=Instante::de_femtossegundos;let d=Duracao::de_femtossegundos;
        let inicio=t(1_000_000_000_000_000);let min=p.pontas(raiz).unwrap().into_iter().map(|q|p.trilho(q).unwrap().duracao.femtossegundos()).min().unwrap();
        let corte=TempoDependente{base,atraso:d(min)};
        let mut modelo=OndaDependenteCandidata::nova();
        modelo.entrada(base,IntervaloInstante::novo(inicio,inicio).unwrap(),raiz,s).unwrap();
        let entradas=BTreeMap::from([(s,(base,raiz))]);let vistos=BTreeMap::from([((s,raiz),TempoDependente{base,atraso:d(0)})]);
        let (mut novo,n,_,_)=modelo.preparar_prefixo_com_gate(&p,&entradas,vistos.clone(),corte,&BTreeMap::new(),|ss,u|Some(ss==s&&u==raiz)).unwrap();
        assert_eq!(n,0);
        let ProximoDependente::LoteProvado(es)=novo.proximo().unwrap()else{panic!()};
        assert!(es.iter().all(|e|matches!(e.efeito.efeito,EfeitoOnda::Ponta(p) if p.ustr==raiz)&&e.tempo==corte));
        let esperados=es.iter().map(|e|{
            let EfeitoOnda::Ponta(pr)=e.efeito.efeito else{panic!()};(s,pr,e.tempo)
        }).collect::<Vec<_>>();
        // A lista ausente ou incorreta não pode consumir evento.
        let partidas=std::collections::BTreeSet::from([(raiz,s)]);
        assert_eq!(novo.partidas_com_pedido_posterior(inicio,&partidas).unwrap(),partidas);
        assert!(novo.partidas_com_pedido_posterior(Instante::de_femtossegundos(u128::MAX),&partidas).unwrap().is_empty());
        let antes_corte=TempoDependente{base,atraso:d(min-1)};
        assert!(novo.fila_estritamente_posterior(antes_corte).unwrap());
        assert!(!novo.fila_estritamente_posterior(corte).unwrap());
        let antes=novo.proximo().unwrap();
        assert!(novo.passo_primeiros_terminais_gate(&p,corte,&[],|_,_|Some(true)).unwrap().is_none());
        assert_eq!(antes,novo.proximo().unwrap());
        let Some((PassoDependente::Efeitos(real),_))=novo.passo_primeiros_terminais_gate(&p,corte,&esperados,|ss,u|Some(ss==s&&u==raiz)).unwrap()else{panic!("terminal real")};
        assert_eq!(real,es);
        println!("S396 primeiro terminal da agenda preservou evento e id originais");
        let tarde=TempoDependente{base,atraso:d(min+1)};
        assert!(modelo.preparar_prefixo_com_gate(&p,&entradas,vistos.clone(),tarde,&BTreeMap::new(),|_,_|Some(true)).is_err());
        let (retendo,_,_,_)=modelo.preparar_prefixo_com_gate_retendo(&p,&entradas,vistos.clone(),tarde,&BTreeMap::new(),&BTreeMap::new(),|ss,u|Some(ss==s&&u==raiz)).unwrap();
        let ProximoDependente::LoteProvado(earlier)=retendo.proximo().unwrap()else{panic!("S413 pedidos anteriores retidos");};
        assert_eq!(earlier,es);
        let consumidos=esperados.iter().map(|(s,pr,t)|((*s,*pr),*t)).collect::<BTreeMap<_,_>>();
        assert!(retendo.preparar_prefixo_com_gate_retendo(&p,&entradas,vistos.clone(),tarde,&BTreeMap::new(),&consumidos,|_,_|Some(true)).is_err());
        let (depois,_,_,_)=novo.preparar_prefixo_com_gate_retendo(&p,&entradas,vistos,tarde,&BTreeMap::new(),&consumidos,|_,_|Some(true)).unwrap();
        assert!(depois.pedidos_de_partida(s,raiz).iter().all(|(pr,t)|consumidos.get(&(s,*pr))!=Some(t)));
        println!("S413 terminal anterior retido até consumo físico, terminal já consumido não retorna; duplicação recusada");
        println!("S394 prefixo com gate positivo preserva pedido no corte, rejeita corte um fs depois");
    }
    #[test]
    fn s388_prefixo_inibido_equivalente_a_agenda_literal(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs);
        let s=Sinal::Ida(Ida{upro:1494,ramo:0,emissao:12});
        let base=BaseTemporal(0);let raiz=234232;
        let t=Instante::de_femtossegundos;let d=Duracao::de_femtossegundos;
        let inicio=t(1_000_000_000_000_000);let corte=TempoDependente{base,atraso:d(3_000_000_000_000_000)};
        let mut literal=OndaDependenteCandidata::nova();
        literal.entrada(base,IntervaloInstante::novo(inicio,inicio).unwrap(),raiz,s).unwrap();
        let mut modelo=OndaDependenteCandidata::nova();
        modelo.entrada(base,IntervaloInstante::novo(inicio,inicio).unwrap(),raiz,s).unwrap();
        let mapa=atrasos_primeiras_visitas(&p,raiz,corte.atraso.femtossegundos()).unwrap();
        let vistos=mapa.iter().filter_map(|(&u,&a)|(a<corte.atraso.femtossegundos()).then_some(((s,u),TempoDependente{base,atraso:d(a)}))).collect::<BTreeMap<_,_>>();
        let entradas=BTreeMap::from([(s,(base,raiz))]);
        let (mut novo,abreviados,_,_)=modelo.preparar_prefixo_inibido(&p,&entradas,vistos.clone(),corte).unwrap();
        let limite=inicio.somar(corte.atraso).unwrap();
        let mut terminais=0usize;let mut visitas=0usize;
        loop{
            match literal.proximo().unwrap(){
                ProximoDependente::LoteProvado(l)=>{
                    if literal.limites(l[0].tempo).unwrap().minimo>=limite{break;}
                    let PassoDependente::Efeitos(es)=literal.passo(&p).unwrap()else{panic!()};
                    for e in es{match e.efeito.efeito{EfeitoOnda::Soma(_)=>visitas+=1,EfeitoOnda::Ponta(_)=>terminais+=1}}
                },
                ProximoDependente::Vazia=>break,
                ProximoDependente::Refinar(_)=>panic!("bases exatas"),
            }
        }
        assert_eq!(literal.vistos,vistos);assert_eq!(novo.vistos,literal.vistos);
        assert_eq!(terminais,abreviados);assert_eq!(visitas,vistos.len());assert!(visitas>100&&terminais>1000);
        let filas=|o:&OndaDependenteCandidata|{
            let mut v=o.agenda.eventos_pendentes().filter_map(|e|{
                if let EfeitoOnda::Soma(u)=e.efeito.efeito{if o.vistos.contains_key(&(e.efeito.sinal,u)){return None;}}
                Some((e.efeito.sinal,e.efeito.efeito,e.tempo.base,e.tempo.atraso.femtossegundos()))
            }).collect::<Vec<_>>();v.sort_unstable();v
        };
        assert_eq!(filas(&literal),filas(&novo));
        let coletar=|o:&mut OndaDependenteCandidata|{
            let mut v=vec![];while v.len()<200{
                let PassoDependente::Efeitos(es)=o.passo(&p).unwrap()else{panic!()};
                v.extend(es.into_iter().map(|e|(e.efeito.sinal,e.efeito.efeito,e.tempo.base,e.tempo.atraso.femtossegundos())));
            }v
        };
        let mut a=coletar(&mut literal);let mut b=coletar(&mut novo);a.sort_unstable();b.sort_unstable();assert_eq!(a,b);
        println!("S388 prefixo literal: {visitas} visitas, {terminais} terminais inibidos; fila futura não redundante e próximos efeitos idênticos");
    }
    #[test]
    fn s274_onda_dependente_contra_trilhos_exatos_dos_tres_spps(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs);
        let dados=[(28800337577344783724u128,28800337577347697973u128,28800337577346961791u128),
            (28800337812894612424,28800337812897311393,28800337812896569967),
            (28800338129436477671,28800338129439449677,28800338129438697719)];
        let mut sim=OndaDependenteCandidata::nova();let mut esperado=vec![];
        let fim=Instante::de_femtossegundos(dados[0].2+3_000_000_000_000_000);
        let sinal=|i:usize|Sinal::Ida(Ida{upro:1494,ramo:0,emissao:12+i as u64});
        for (i,(lo,hi,ex)) in dados.into_iter().enumerate(){
            let i0=IntervaloInstante::novo(Instante::de_femtossegundos(lo),Instante::de_femtossegundos(hi)).unwrap();
            sim.entrada(BaseTemporal(i as u64),i0,234232,sinal(i)).unwrap();
            let mut refx=OndaTrilhosCandidata::nova();refx.entrada(234232,Instante::de_femtossegundos(ex)).unwrap();
            while refx.proximo().is_some_and(|t|t<=fim){
                let(t,es)=refx.passo(&p).unwrap().unwrap();
                esperado.extend(es.into_iter().map(|e|(t,sinal(i),e)));
            }
        }
        esperado.sort_unstable();
        let mut observado=vec![];let(mut refinadas,mut lotes_simbolicos)=(std::collections::BTreeSet::new(),0u64);
        loop{
            match sim.proximo().unwrap(){
                ProximoDependente::Vazia=>break,
                ProximoDependente::Refinar(ids)=>{
                    for id in ids{
                        let t=Instante::de_femtossegundos(dados[id.0 as usize].2);
                        sim.refinar(id,IntervaloInstante::novo(t,t).unwrap()).unwrap();refinadas.insert(id);
                    }
                },
                ProximoDependente::LoteProvado(v)=>{
                    let mut refinar=vec![];let mut terminou=true;
                    for x in &v{
                        let t=sim.limites(x.tempo).unwrap();
                        if t.minimo<=fim{terminou=false;if t.maximo>fim{refinar.push(x.tempo.base);}}
                    }
                    if terminou{break;}
                    if !refinar.is_empty(){
                        for id in refinar{
                            let t=Instante::de_femtossegundos(dados[id.0 as usize].2);
                            sim.refinar(id,IntervaloInstante::novo(t,t).unwrap()).unwrap();refinadas.insert(id);
                        }
                        continue;
                    }
                    let PassoDependente::Efeitos(es)=sim.passo(&p).unwrap()else{panic!()};
                    if es.iter().any(|e|{let t=sim.limites(e.tempo).unwrap();t.minimo<t.maximo}){lotes_simbolicos+=1;}
                    for e in es{
                        // Somente oráculo offline: não injetar esse
                        // timestamp na agenda simbólica.
                        let ex=Instante::de_femtossegundos(dados[e.tempo.base.0 as usize].2).somar(e.tempo.atraso).unwrap();
                        let i=sim.limites(e.tempo).unwrap();assert!(i.minimo<=ex&&ex<=i.maximo);
                        observado.push((ex,e.efeito.sinal,e.efeito.efeito));
                    }
                }
            }
        }
        observado.sort_unstable();assert_eq!(observado,esperado);
        println!("S274 {} efeitos trilhos iguais ao oráculo, bases refinadas={} lotes ainda simbólicos={} (somente trilhos estáticos, sem emissão exterior)",observado.len(),refinadas.len(),lotes_simbolicos);
    }
    #[test]
    fn s208_onda_equivalente_a_eventos_materiais_ate_horizonte(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let ids=[0,z.quantidade() as u64/2,z.quantidade() as u64-1];
        let p=PlanoRegionalCandidato::novo(z.clone(),RegraTempo::TetoGeometricoDiretoFs);
        let mut process=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs));
        let mut a=Agenda::nova();let mut o=OndaTrilhosCandidata::nova();
        let s=Sinal::Ida(Ida{upro:99,ramo:0,emissao:0});
        for (i,id) in ids.into_iter().enumerate(){
            let t=Instante::ZERO.somar(Duracao::de_femtossegundos(i as u128*200_000_000_000_000)).unwrap();
            a.agendar(t,Evento::ChegadaEstacao{ustr:id,s}).unwrap();o.entrada(id,t).unwrap();
        }
        let horizonte=Instante::de_femtossegundos(3_000_000_000_000_000);
        let(mut l,mut r,mut eventos_literais)=(Vec::new(),Vec::new(),0);
        while a.proximo().is_some_and(|t|t<=horizonte){
            let x=a.abrir_proximo().unwrap().unwrap();let b=process.preparar(x.instante,x.eventos).unwrap();
            for &(t,e) in b.futuros(){a.agendar(t,e).unwrap();}
            a.fechar().unwrap();
            for e in process.confirmar(b).unwrap(){
                eventos_literais+=1;
                match e.evento{Evento::ChegadaEstacao{ustr,..} if e.encaminhar==Some(Recepcao::Encaminhar)=>l.push((e.tempo,EfeitoOnda::Soma(ustr))),
                    Evento::SaidaPonta{p,..}=>l.push((e.tempo,EfeitoOnda::Ponta(p))),_=>{}}
            }
        }
        while o.proximo().is_some_and(|t|t<=horizonte){let (t,x)=o.passo(&p).unwrap().unwrap();r.extend(x.into_iter().map(|e|(t,e)));}
        l.sort_unstable();r.sort_unstable();assert_eq!(l,r);assert!(o.proximo().is_some());
        println!("S208 horizonte=3s entradas=3 estações={} efeitos_exatos={} eventos_literais={} sem encerrar onda (somente trilhos estáticos)",o.quantidade_estacoes(),r.len(),eventos_literais);
    }
}

/// S481: sinal/efeito dependente, bases e visitas preservados.
/// Uma visita já efetiva não pode desaparecer nem ser refeita
/// por perda da memória entre máquinas. Hash do plano é
/// responsabilidade do coordenador científico.
fn cod_efeito_dep(e:&EfeitoDependente)->Result<Vec<u8>,ErroIntervalo>{
    use super::ustr_encaminhamento::codificar_sinal;
    let mut b=vec![];codificar_sinal(&mut b,e.sinal);
    match e.efeito{EfeitoOnda::Soma(u)=>{b.push(0);b.extend(u.to_le_bytes());},EfeitoOnda::Ponta(p)=>{b.push(1);b.extend(p.ustr.to_le_bytes());b.push(p.prolongamento);}}
    Ok(b)
}
fn dec_efeito_dep(d:&[u8])->Result<EfeitoDependente,ErroIntervalo>{
    use super::ustr_encaminhamento::LeitorSinal;
    let mut l=LeitorSinal::novo(d);
    let sinal=l.sinal().ok_or(ErroIntervalo::Identidade)?;let tag=l.u8().ok_or(ErroIntervalo::Identidade)?;let u=l.u64().ok_or(ErroIntervalo::Identidade)?;
    let efeito=match tag{0=>EfeitoOnda::Soma(u),1=>{let p=l.u8().ok_or(ErroIntervalo::Identidade)?;if p>=14{return Err(ErroIntervalo::Identidade);}EfeitoOnda::Ponta(PontaRef{ustr:u,prolongamento:p})},_=>return Err(ErroIntervalo::Identidade)};
    if !l.fim(){return Err(ErroIntervalo::Identidade);}Ok(EfeitoDependente{sinal,efeito})
}
impl OndaDependenteCandidata{
    pub(crate) fn checkpoint(&self,config:[u8;32],max:usize,max_n:u64)->Option<Vec<u8>>{
        use super::ustr_encaminhamento::codificar_sinal;
        let mut b=b"V21OND01".to_vec();b.extend(config);b.extend(self.proximo_id.to_le_bytes());
        let a=self.agenda.checkpoint(max,max_n,cod_efeito_dep).ok()?;
        if b.len().checked_add(16)?.checked_add(a.len())?>max||self.vistos.len()as u64>max_n{return None;}
        b.extend((a.len()as u64).to_le_bytes());b.extend(a);b.extend((self.vistos.len()as u64).to_le_bytes());
        for (&(s,u),&t) in &self.vistos{
            self.agenda.limites(t).ok()?;let mut p=vec![];codificar_sinal(&mut p,s);p.extend(u.to_le_bytes());p.extend(t.base.0.to_le_bytes());p.extend(t.atraso.femtossegundos().to_le_bytes());
            if b.len().checked_add(p.len())?>max{return None;}b.extend(p);
        }Some(b)
    }
    /// S642: agrupar visitas explícitas por identidade do sinal
    /// quando a base é única e os atrasos cabem exatamente em u64.
    /// Não deduzir visita, não eliminar identidade nem qualquer ID
    /// de evento. Fallback legado quando a precondição não vale.
    #[cfg(feature="certificacao-numerica")]
    pub(crate) fn checkpoint_compacto(&self,config:[u8;32],max:usize,max_n:u64)->Option<Vec<u8>>{
        use super::ustr_encaminhamento::codificar_sinal;
        let mut grupos=BTreeMap::new();
        if self.vistos.len()as u64>max_n{return None;}
        for (&(s,_),&t) in &self.vistos{
            if t.atraso.femtossegundos()>u64::MAX as u128{return self.checkpoint(config,max,max_n);}
            let x=grupos.entry(s).or_insert((t.base,0u64));
            if x.0!=t.base{return self.checkpoint(config,max,max_n);}x.1=x.1.checked_add(1)?;
            self.agenda.limites(t).ok()?;
        }
        let a=self.agenda.checkpoint(max,max_n,cod_efeito_dep).ok()?;
        let mut b=b"V21OND02".to_vec();b.extend(config);b.extend(self.proximo_id.to_le_bytes());
        if b.len().checked_add(24)?.checked_add(a.len())?>max{return None;}
        b.extend((a.len()as u64).to_le_bytes());b.extend(a);
        b.extend((self.vistos.len()as u64).to_le_bytes());b.extend((grupos.len()as u64).to_le_bytes());
        let mut ultimo=None;
        for (&(s,u),&t) in &self.vistos{
            if ultimo!=Some(s){let(base,n)=grupos.get(&s)?;codificar_sinal(&mut b,s);b.extend(base.0.to_le_bytes());b.extend(n.to_le_bytes());ultimo=Some(s);}
            b.extend(u.to_le_bytes());b.extend(u64::try_from(t.atraso.femtossegundos()).ok()?.to_le_bytes());
            if b.len()>max{return None;}
        }
        Some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],config:[u8;32],max:usize,max_n:u64,p:&PlanoRegionalCandidato)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);let v=l.ler(8)?;if v!=b"V21OND01"&&v!=b"V21OND02"||l.ler(32)?!=config{return None;}
        let proximo_id=l.u64()?;let n=usize::try_from(l.u64()?).ok()?;
        let agenda=AgendaDependente::retomar(l.ler(n)?,max,max_n,dec_efeito_dep).ok()?;
        for e in agenda.eventos_pendentes(){
            if e.id>=proximo_id{return None;}
            match e.efeito.efeito{EfeitoOnda::Soma(u)=>{if !p.existe(u){return None;}},EfeitoOnda::Ponta(r)=>{p.trilho(r).ok()?;}}
        }
        let n=l.u64()?;if n>max_n{return None;}let mut vistos=BTreeMap::new();let mut ant=None;
        if v==b"V21OND02"{
            let grupos=l.u64()?;if grupos>n{return None;}
            let mut total=0u64;let mut ant_s=None;
            for _ in 0..grupos{
                let s=l.sinal()?;if ant_s.is_some_and(|x|s<=x){return None;}ant_s=Some(s);
                let base=BaseTemporal(l.u64()?);let count=l.u64()?;total=total.checked_add(count)?;
                if count==0||total>n{return None;}
                let mut ant_u=None;for _ in 0..count{
                    let u=l.u64()?;let t=TempoDependente{base,atraso:Duracao::de_femtossegundos(l.u64()? as u128)};
                    if ant_u.is_some_and(|x|u<=x)||!p.existe(u){return None;}ant_u=Some(u);agenda.limites(t).ok()?;
                    if vistos.insert((s,u),t).is_some(){return None;}
                }
            }
            if total!=n{return None;}
        }else{
        for _ in 0..n{let s=l.sinal()?;let u=l.u64()?;let t=TempoDependente{base:BaseTemporal(l.u64()?),atraso:Duracao::de_femtossegundos(u128::from_le_bytes(l.ler(16)?.try_into().ok()?))};
            if ant.is_some_and(|x|(s,u)<=x)||!p.existe(u){return None;}ant=Some((s,u));agenda.limites(t).ok()?;vistos.insert((s,u),t);
        }
        }
        l.fim().then_some(Self{agenda,vistos,proximo_id})
    }
}
#[cfg(test)]
mod checkpoint_onda{
    use super::*;
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_transporte_candidato::RegraTempo,ustr_encaminhamento::Ida};
    const CFG:[u8;32]=[17;32];const L:usize=32<<20;const N:u64=200000;
    fn plano()->PlanoRegionalCandidato{
        let path=std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap();let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs)
    }
    fn preparar(p:&PlanoRegionalCandidato)->OndaDependenteCandidata{
        let mut a=OndaDependenteCandidata::nova();let i=IntervaloInstante::novo(Instante::de_femtossegundos(10000),Instante::de_femtossegundos(20000)).unwrap();
        // Insumo instrumental, mesma malha fixa de bancada pública.
        let s=Sinal::Ida(Ida{upro:77,ramo:1,emissao:8});
        a.entrada(BaseTemporal(0),i,234232,s).unwrap();
        for _ in 0..10{assert!(matches!(a.passo(p).unwrap(),PassoDependente::Efeitos(_)));}
        assert!(!a.vistos.is_empty());a
    }
    fn continuar(mut a:OndaDependenteCandidata,p:&PlanoRegionalCandidato)->Vec<u8>{
        let mut tr=vec![];let mut efeitos=0;
        for _ in 0..100{
            match a.passo(p).unwrap(){
                PassoDependente::Efeitos(es)=>{efeitos+=es.len();for e in es{
                    tr.extend(e.id.to_le_bytes());tr.extend(e.tempo.base.0.to_le_bytes());tr.extend(e.tempo.atraso.femtossegundos().to_le_bytes());tr.extend(cod_efeito_dep(&e.efeito).unwrap());
                }},
                PassoDependente::Vazio=>break,
                PassoDependente::Refinar(_)=>panic!("base única"),
            }
        }
        assert!(efeitos>20);tr.extend(a.checkpoint(CFG,L,N).unwrap());println!("S481 {efeitos} efeitos dependentes no prefixo posterior");tr
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s642_onda_codec_compacto(){
        if std::env::var_os("V21_MALHA_SNAPSHOT_LEITURA").is_none(){return;}
        let p=plano();let mut a=preparar(&p);
        for _ in 0..1000{match a.passo(&p).unwrap(){PassoDependente::Efeitos(_)=>{},PassoDependente::Vazio=>break,_=>panic!("base única")}}
        let d=a.checkpoint(CFG,L,N).unwrap();let c=a.checkpoint_compacto(CFG,L,N).unwrap();
        assert_eq!(&c[..8],b"V21OND02");assert!(c.len()<d.len());
        let b=OndaDependenteCandidata::restaurar_checkpoint(&c,CFG,L,N,&p).unwrap();
        assert_eq!(b.checkpoint(CFG,L,N).unwrap(),d);
        assert_eq!(b.checkpoint_compacto(CFG,L,N).unwrap(),c);
        assert!(a.mesmos_eventos_e_ids(&b));
        for i in [0,8,c.len()/2,c.len()-1]{assert!(OndaDependenteCandidata::restaurar_checkpoint(&c[..i],CFG,L,N,&p).is_none());}
        println!("S642 Onda explícita: {} visitas; legado {} bytes, compacto {} bytes; eventos/IDs e bytes restaurados",a.vistos.len(),d.len(),c.len());
        assert_eq!(continuar(a,&p),continuar(b,&p));
    }
    #[test]
    fn s481_checkpoint_onda(){
        if std::env::var_os("V21_MALHA_SNAPSHOT_LEITURA").is_none(){return;}
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);let p=plano();
        let dec=|d:&[u8]|OndaDependenteCandidata::restaurar_checkpoint(d,CFG,L,N,&p);
        if modo=="retomar"{let path=pasta.unwrap();let d=std::fs::read(path.join("agenda.bin")).unwrap();assert_eq!(continuar(dec(&d).unwrap(),&p),std::fs::read(path.join("continuo.bin")).unwrap());println!("S481 onda dependente retomada com memória e fila idênticas");return;}
        let a=preparar(&p);let d=a.checkpoint(CFG,L,N).unwrap();let b=dec(&d).unwrap();
        assert_eq!(b.checkpoint(CFG,L,N).unwrap(),d);assert_eq!(a.vistos,b.vistos);assert_eq!(a.proximo().unwrap(),b.proximo().unwrap());
        for i in [0,8,d.len()/2,d.len()-1]{assert!(dec(&d[..i]).is_none());}
        let e=continuar(a,&p);assert_eq!(continuar(b,&p),e);
        if modo=="produzir"{let path=pasta.unwrap();std::fs::create_dir_all(&path).unwrap();std::fs::write(path.join("agenda.bin"),d).unwrap();std::fs::write(path.join("continuo.bin"),e).unwrap();}
        println!("S481 memória de visitas e agenda de onda preservadas, malha de bancada, sem emissão física exterior");
    }
}
