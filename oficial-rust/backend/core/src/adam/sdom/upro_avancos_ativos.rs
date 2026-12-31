//! S225: índice PROSPECTIVO de avanços versus matéria cristalizada.
//! Trajetos preparados não são ocupação. A agenda externa usa o
//! primeiro conflito ou fronteira de plano como quantum obrigatório.
//! No mesmo quantum, matéria preexistente conserva proprietário;
//! tentativa nova simultânea impede AMBAS, conforme Paulo 15h45.
//! Não escolher ganhador por ID ou sequência de chamadas.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Instante,Voxel,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use super::{upro_avanco_tempo::{AvancoLocalGuardado,DirecaoLocal,ErroAvanco},
    upro_material_dinamico::{MaterialUprosCandidato,SegmentoMaterial,GuardaUpro,ErroMapaUpro,intersecao,Intersecao},
    upro_geometria::{Espessura,TrechoUpro,ErroUproGeom},
    upro_conflito_tempo::{primeiro_conflito,tipo_conflito,ConflitoTempo,TipoConflito,ErroConflitoTempo}};
#[derive(Clone,Debug)]
pub struct AvancoAtivo{pub id:u64,pub upro:u64,pub ramo:u64,pub avanco:AvancoLocalGuardado,pub espessura:Espessura}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ConflitoPrevisto{pub a:u64,pub b:u64,pub instante:Instante,pub tipo:TipoConflito,pub voxel:Voxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FronteiraAvanco{pub id:u64,pub upro:u64,pub ramo:u64,pub ponto:Voxel,pub instante:Instante,pub direcao:DirecaoLocal,pub impedido:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAtivos{Indice(ErroIndice),Material(ErroMapaUpro),Geometria(ErroUproGeom),Avanco(ErroAvanco),Conflito(ErroConflitoTempo),
    Identidade,Causalidade,Indeterminado,ColisaoEstatica,Bloqueado}
impl AvancoAtivo{
    fn segmento(&self,t:Instante)->Result<Option<SegmentoMaterial>,ErroAtivos>{
        let inicio=self.avanco.inicio().map_err(ErroAtivos::Avanco)?;
        if t<inicio{return Ok(None);}
        if t>self.avanco.fim().map_err(ErroAtivos::Avanco)?{return Err(ErroAtivos::Causalidade);}
        let k=self.avanco.ponta_em(t).map_err(ErroAtivos::Avanco)?;
        if k==0{return Ok(None);}
        let p=self.avanco.posicao(k).map_err(ErroAtivos::Avanco)?;
        let trecho=TrechoUpro::novo(self.avanco.origem(),p,self.espessura).map_err(ErroAtivos::Geometria)?;
        Ok(Some(SegmentoMaterial{id:self.id,upro:self.upro,ramo:self.ramo,trecho}))
    }
    fn planejado(&self)->Result<SegmentoMaterial,ErroAtivos>{
        self.segmento(self.avanco.fim().map_err(ErroAtivos::Avanco)?)?.ok_or(ErroAtivos::Causalidade)
    }
}
#[derive(Clone,Debug)]
struct PrefixoHistorico{plano:AvancoAtivo,ate:Instante}
pub struct MapaAvancosCandidato{
    prospectivo:IndiceEspacial,efetivo:MaterialUprosCandidato,ativos:BTreeMap<u64,AvancoAtivo>,
    conflitos:BTreeMap<(u64,u64),ConflitoPrevisto>,historico:BTreeMap<u64,PrefixoHistorico>,bloqueado:bool,ultimo_confirmado:Option<Instante>,
}
impl MapaAvancosCandidato{
    pub fn novo(lado:i64,limite:u64)->Result<Self,ErroAtivos>{Ok(Self{prospectivo:IndiceEspacial::novo(lado,limite).map_err(ErroAtivos::Indice)?,
        efetivo:MaterialUprosCandidato::novo(lado,limite).map_err(ErroAtivos::Material)?,ativos:BTreeMap::new(),conflitos:BTreeMap::new(),historico:BTreeMap::new(),bloqueado:false,ultimo_confirmado:None})}
    pub fn efetivo(&self)->&MaterialUprosCandidato{&self.efetivo}
    pub fn ativo(&self,id:u64)->Option<&AvancoAtivo>{self.ativos.get(&id)}
    pub fn proxima_fronteira(&self)->Option<Instante>{
        let a=self.ativos.values().filter_map(|a|a.avanco.fim().ok()).min();let b=self.conflitos.values().map(|x|x.instante).min();
        match(a,b){(Some(a),Some(b))=>Some(a.min(b)),(a,None)|(None,a)=>a}
    }
    /// Consulta de propostas completas NÃO significa matéria atual.
    /// Usada exclusivamente para provar ausência de interferência
    /// futura enquanto a agenda mista ainda não resolve todos pares.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn prospectivos_em_caixa(&self,c:Caixa)->Result<Vec<SegmentoMaterial>,ErroAtivos>{
        if self.bloqueado{return Err(ErroAtivos::Bloqueado);}
        self.prospectivo.consultar(c).map_err(ErroAtivos::Indice)?.into_iter().map(|id|{
            self.ativos.get(&id).ok_or(ErroAtivos::Identidade)?.planejado()
        }).collect()
    }
    pub fn conflitos(&self)->impl Iterator<Item=&ConflitoPrevisto>{self.conflitos.values()}
    /// Inserir somente propostas já guardadas quanto a Ustr/Uint.
    /// O índice provisório pode ser alterado na preparação interna,
    /// mas não publica matéria. Se falhar, desfaz inserções do lote.
    pub fn admitir_guardados(&mut self,agora:Instante,ps:Vec<AvancoAtivo>,max_caixas:u64)->Result<Vec<ConflitoPrevisto>,ErroAtivos>{
        if self.bloqueado{return Err(ErroAtivos::Bloqueado);}
        if self.ultimo_confirmado.is_some_and(|x|agora<x)||self.proxima_fronteira().is_some_and(|t|t<=agora){return Err(ErroAtivos::Causalidade);}
        let mut novos=BTreeMap::new();let mut pares=BTreeMap::new();let mut inseridos=Vec::new();
        let res=(||->Result<(),ErroAtivos>{
            for p in ps{
                // Um checkpoint pode cair entre dois nascimentos de voxel.
                // Preservar o relógio contínuo desde o último centro;
                // nenhuma matéria nova deste plano pode ter nascido já.
                if p.avanco.inicio().map_err(ErroAtivos::Avanco)?>agora||p.avanco.nascimento(1).map_err(ErroAtivos::Avanco)?<=agora{return Err(ErroAtivos::Causalidade);}
                if self.ativos.contains_key(&p.id)||novos.contains_key(&p.id){return Err(ErroAtivos::Identidade);}
                if self.ativos.values().chain(novos.values()).any(|x:&AvancoAtivo|x.upro==p.upro&&x.ramo==p.ramo){return Err(ErroAtivos::Identidade);}
                let material=p.planejado()?;
                match self.efetivo.guardar(material,max_caixas).map_err(ErroAtivos::Material)?{
                    GuardaUpro::Colisao{..}=>return Err(ErroAtivos::ColisaoEstatica),GuardaUpro::Indeterminada{..}=>return Err(ErroAtivos::Indeterminado),_=>{}
                }
                let caixa=material.trecho.caixa_material().map_err(ErroAtivos::Geometria)?;
                for id in self.prospectivo.consultar(caixa).map_err(ErroAtivos::Indice)?{
                    let q=self.ativos.get(&id).or_else(||novos.get(&id)).ok_or(ErroAtivos::Identidade)?;
                    if p.upro==q.upro{continue;}
                    let(a,b)=if p.id<q.id{(&p,q)}else{(q,&p)};
                    match primeiro_conflito(&a.avanco,&b.avanco,a.espessura,b.espessura,max_caixas).map_err(ErroAtivos::Conflito)?{
                        ConflitoTempo::Primeiro{instante,voxel}=>{
                            let tipo=tipo_conflito(&a.avanco,&b.avanco,instante,a.espessura,b.espessura,max_caixas).map_err(ErroAtivos::Conflito)?;
                            if tipo==TipoConflito::Indeterminado{return Err(ErroAtivos::Indeterminado);}
                            if instante<=agora{return Err(ErroAtivos::Causalidade);}
                            pares.insert((a.id,b.id),ConflitoPrevisto{a:a.id,b:b.id,instante,tipo,voxel});
                        },
                        ConflitoTempo::Indeterminado{..}=>return Err(ErroAtivos::Indeterminado),_=>{}
                    }
                }
                self.prospectivo.inserir_ou_atualizar(p.id,caixa).map_err(ErroAtivos::Indice)?;
                inseridos.push(p.id);novos.insert(p.id,p);
            }Ok(())
        })();
        if let Err(e)=res{
            for id in inseridos{if self.prospectivo.remover(id).is_err(){self.bloqueado=true;return Err(ErroAtivos::Bloqueado);}}
            return Err(e);
        }
        let ret=pares.values().copied().collect();self.conflitos.extend(pares);self.ativos.extend(novos);Ok(ret)
    }
    /// Matéria efetiva antes da próxima fronteira obrigatória.
    /// Depois dela consultar sem resolver eventos seria antever
    /// o que não nasceu (ou ocupar ambos os lados do conflito).
    pub fn material_em(&self,p:Voxel,t:Instante)->Result<Vec<SegmentoMaterial>,ErroAtivos>{
        if self.bloqueado{return Err(ErroAtivos::Bloqueado);}
        if self.ultimo_confirmado.is_some_and(|x|t<x)||self.proxima_fronteira().is_some_and(|x|x<=t){return Err(ErroAtivos::Causalidade);}
        let mut ret=Vec::new();
        for s in self.efetivo.candidatos(Caixa::ponto(p)).map_err(ErroAtivos::Material)?{if s.trecho.contem(p).map_err(ErroAtivos::Geometria)?{ret.push(s);}}
        for id in self.prospectivo.consultar(Caixa::ponto(p)).map_err(ErroAtivos::Indice)?{
            let a=self.ativos.get(&id).ok_or(ErroAtivos::Identidade)?;
            if let Some(s)=a.segmento(t)?{if s.trecho.contem(p).map_err(ErroAtivos::Geometria)?{ret.push(s);}}
        }
        if ret.iter().map(|s|s.upro).collect::<BTreeSet<_>>().len()>1{return Err(ErroAtivos::Causalidade);}
        Ok(ret)
    }
    /// S226: guarda de proposta contra matéria realmente presente
    /// neste quantum, incluindo prefixos ativos. Não usa o cilindro
    /// futuro inteiro da outra Upro como obstáculo.
    pub fn guardar_em(&self,p:SegmentoMaterial,t:Instante,max:u64)->Result<GuardaUpro,ErroAtivos>{
        if self.bloqueado{return Err(ErroAtivos::Bloqueado);}
        if self.ultimo_confirmado.is_some_and(|x|t<x)||self.proxima_fronteira().is_some_and(|x|x<=t){return Err(ErroAtivos::Causalidade);}
        let inicial=self.efetivo.guardar(p,max).map_err(ErroAtivos::Material)?;
        if matches!(inicial,GuardaUpro::Colisao{..}){return Ok(inicial);}
        let mut pendente=match inicial{GuardaUpro::Indeterminada{segmento}=>Some(segmento),_=>None};
        let c=p.trecho.caixa_material().map_err(ErroAtivos::Geometria)?;
        for id in self.prospectivo.consultar(c).map_err(ErroAtivos::Indice)?{
            let a=self.ativos.get(&id).ok_or(ErroAtivos::Identidade)?;
            if p.upro==a.upro{continue;}
            if let Some(s)=a.segmento(t)?{
                match intersecao(p.trecho,s.trecho,max).map_err(ErroAtivos::Material)?.0{
                    Intersecao::Colisao(voxel)=>return Ok(GuardaUpro::Colisao{segmento:id,voxel}),
                    Intersecao::Indeterminada=>{if pendente.is_none(){pendente=Some(id);}},_=>{}
                }
            }
        }
        Ok(match pendente{Some(segmento)=>GuardaUpro::Indeterminada{segmento},None=>GuardaUpro::LivreQuantoUpros})
    }
    /// Trilha temporal de matéria confirmada: reconstituir prefixo
    /// pelo relógio real (não armazenar uma célula por pm). Consulta
    /// retrospectiva permanece separada de matéria corrente. Só
    /// válida neste contrato monotônico, sem remoção por poda ainda.
    pub fn segmentos_historicos_em_caixa(&self,c:Caixa,t:Instante)->Result<Vec<SegmentoMaterial>,ErroAtivos>{
        if self.bloqueado{return Err(ErroAtivos::Bloqueado);}
        if self.proxima_fronteira().is_some_and(|x|x<=t){return Err(ErroAtivos::Causalidade);}
        let mut ret=Vec::new();
        for s in self.efetivo.candidatos(c).map_err(ErroAtivos::Material)?{
            let h=self.historico.get(&s.id).ok_or(ErroAtivos::Identidade)?;
            if let Some(a)=h.plano.segmento(t.min(h.ate))?{ret.push(a);}
        }
        for id in self.prospectivo.consultar(c).map_err(ErroAtivos::Indice)?{
            let a=self.ativos.get(&id).ok_or(ErroAtivos::Identidade)?;
            if let Some(s)=a.segmento(t)?{ret.push(s);}
        }
        Ok(ret)
    }
    pub fn material_historico(&self,p:Voxel,t:Instante)->Result<Vec<SegmentoMaterial>,ErroAtivos>{
        if self.bloqueado{return Err(ErroAtivos::Bloqueado);}
        if self.proxima_fronteira().is_some_and(|x|x<=t){return Err(ErroAtivos::Causalidade);}
        let mut ret=Vec::new();
        for s in self.efetivo.candidatos(Caixa::ponto(p)).map_err(ErroAtivos::Material)?{
            let h=self.historico.get(&s.id).ok_or(ErroAtivos::Identidade)?;
            if let Some(a)=h.plano.segmento(t.min(h.ate))?{if a.trecho.contem(p).map_err(ErroAtivos::Geometria)?{ret.push(a);}}
        }
        for id in self.prospectivo.consultar(Caixa::ponto(p)).map_err(ErroAtivos::Indice)?{
            let a=self.ativos.get(&id).ok_or(ErroAtivos::Identidade)?;
            if let Some(s)=a.segmento(t)?{if s.trecho.contem(p).map_err(ErroAtivos::Geometria)?{ret.push(s);}}
        }
        if ret.iter().map(|s|s.upro).collect::<BTreeSet<_>>().len()>1{return Err(ErroAtivos::Causalidade);}
        Ok(ret)
    }
    /// Resolver simultaneamente TODOS os fins/conflitos do primeiro
    /// quantum. Reavaliar as direções impedidas com nova observação
    /// de matéria; nunca desenhar uma trajetória futura como material.
    pub fn resolver_fronteira(&mut self,t:Instante,max_caixas:u64)->Result<Vec<FronteiraAvanco>,ErroAtivos>{
        self.resolver_limite(t,&BTreeSet::new(),max_caixas)
    }
    /// S408: quando nova matéria alterar um plano futuro,
    /// cristalizar apenas o prefixo que EXISTE no quantum
    /// de publicação. Não chamar o corte de colisão e não
    /// aplicar mudança de direção. O consumidor precisa
    /// replanejar as propostas e revalidar incidências.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn resolver_checkpoint_material(&mut self,t:Instante,planos:&BTreeSet<u64>,max_caixas:u64)->Result<Vec<FronteiraAvanco>,ErroAtivos>{
        if planos.is_empty()||self.proxima_fronteira().is_none_or(|f|f<=t)||
            self.ultimo_confirmado.is_some_and(|x|t<x)||planos.iter().any(|id|!self.ativos.contains_key(id)){
            return Err(ErroAtivos::Causalidade);
        }
        self.resolver_limite(t,planos,max_caixas)
    }
    fn resolver_limite(&mut self,t:Instante,forcados:&BTreeSet<u64>,max_caixas:u64)->Result<Vec<FronteiraAvanco>,ErroAtivos>{
        if self.bloqueado{return Err(ErroAtivos::Bloqueado);}
        if forcados.is_empty()&&self.proxima_fronteira()!=Some(t){return Err(ErroAtivos::Causalidade);}
        if !forcados.is_empty()&&self.proxima_fronteira().is_none_or(|x|x<=t){return Err(ErroAtivos::Causalidade);}
        let mut impedidos=BTreeSet::new();
        for x in self.conflitos.values().filter(|x|x.instante==t){
            match x.tipo{
                TipoConflito::AContraBExistente=>{impedidos.insert(x.a);},
                TipoConflito::BContraAExistente=>{impedidos.insert(x.b);},
                TipoConflito::AmbasContraExistente|TipoConflito::SimultaneoNovo=>{impedidos.insert(x.a);impedidos.insert(x.b);},
                TipoConflito::Indeterminado=>return Err(ErroAtivos::Indeterminado),
            }
        }
        let mut terminar=impedidos.clone();terminar.extend(forcados.iter().copied());for a in self.ativos.values(){if a.avanco.fim().map_err(ErroAtivos::Avanco)?==t{terminar.insert(a.id);}}
        // Ao terminar um plano, sua matéria consolidada pode afetar
        // o FUTURO de outro que tinha horizonte comum mais curto.
        // Fechar também o prefixo atual dessas propostas e reavaliar,
        // sem marcar impedimento nem mudar direção por mero checkpoint.
        // Fecho transitivo porque seus prefixos também passam ao índice.
        let mut conferir=terminar.iter().copied().collect::<Vec<_>>();
        let mut k=0;
        while k<conferir.len(){
            let id=conferir[k];k+=1;let a=self.ativos.get(&id).ok_or(ErroAtivos::Identidade)?;
            let tempo=if impedidos.contains(&id){Instante::de_femtossegundos(t.femtossegundos().checked_sub(1).ok_or(ErroAtivos::Causalidade)?)}else{t};
            let Some(s)=a.segmento(tempo)?else{continue;};
            let caixa=s.trecho.caixa_material().map_err(ErroAtivos::Geometria)?;
            for id in self.prospectivo.consultar(caixa).map_err(ErroAtivos::Indice)?{
                if terminar.contains(&id){continue;}
                let b=self.ativos.get(&id).ok_or(ErroAtivos::Identidade)?;
                if a.upro==b.upro{continue;}
                let futuro=b.planejado()?;
                if intersecao(s.trecho,futuro.trecho,max_caixas).map_err(ErroAtivos::Material)?.0!=Intersecao::Separados{
                    terminar.insert(id);conferir.push(id);
                }
            }
        }
        let mut ps=Vec::new();let mut out=Vec::new();let mut historicos=Vec::new();
        for id in &terminar{
            let a=self.ativos.get(id).ok_or(ErroAtivos::Identidade)?;let bloqueado=impedidos.contains(id);
            let tempo=if bloqueado{Instante::de_femtossegundos(t.femtossegundos().checked_sub(1).ok_or(ErroAtivos::Causalidade)?)}else{t};
            let k=a.avanco.ponta_em(tempo).map_err(ErroAtivos::Avanco)?;
            let ponto=a.avanco.posicao(k).map_err(ErroAtivos::Avanco)?;
            if let Some(s)=a.segmento(tempo)?{
                if self.efetivo.guardar(s,max_caixas).map_err(ErroAtivos::Material)?!=GuardaUpro::LivreQuantoUpros{return Err(ErroAtivos::Causalidade);}
                ps.push(s);historicos.push((*id,PrefixoHistorico{plano:a.clone(),ate:tempo}));
            }
            out.push(FronteiraAvanco{id:*id,upro:a.upro,ramo:a.ramo,ponto,instante:t,direcao:a.avanco.direcao(),impedido:bloqueado});
        }
        if !MaterialUprosCandidato::conflitos_lote(&ps,max_caixas).map_err(ErroAtivos::Material)?.is_empty(){return Err(ErroAtivos::Causalidade);}
        let mut inseridos=vec![];
        for s in ps{
            match self.efetivo.inserir_confirmado(s,max_caixas){
                Ok(GuardaUpro::LivreQuantoUpros)=>inseridos.push(s.id),
                _=>{for id in inseridos{if self.efetivo.retirar(id).is_err(){self.bloqueado=true;return Err(ErroAtivos::Bloqueado);}}return Err(ErroAtivos::Material(ErroMapaUpro::Capacidade));}
            }
        }
        // IDs existentes no índice foram validados no início; falha
        // inesperada fecha a bancada sem expor continuação parcial.
        for id in &terminar{if self.prospectivo.remover(*id).is_err(){self.bloqueado=true;return Err(ErroAtivos::Bloqueado);}self.ativos.remove(id);}
        self.conflitos.retain(|(a,b),_|!terminar.contains(a)&&!terminar.contains(b));self.historico.extend(historicos);self.ultimo_confirmado=Some(t);
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{upro_tempo::LimitesComprimento,upro_crescimento_tempo::FS_PM_BASAL};
    fn av(id:u64,a:Voxel,d:[i8;3])->AvancoAtivo{
        AvancoAtivo{id,upro:id,ramo:0,avanco:AvancoLocalGuardado::novo(a,DirecaoLocal::nova(d).unwrap(),10,Instante::ZERO,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&[]),FS_PM_BASAL).unwrap(),espessura:Espessura::inicial()}
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s408_checkpoint_material_antes_de_fronteira_preserva_so_prefixo(){
        let a=av(1,Voxel::novo(0,0,0),[1,0,0]);
        let mut m=MapaAvancosCandidato::novo(25_000_000,1000).unwrap();
        m.admitir_guardados(Instante::ZERO,vec![a],100000).unwrap();
        let t=Instante::de_femtossegundos(2*FS_PM_BASAL+FS_PM_BASAL/2);
        let f0=m.proxima_fronteira().unwrap();
        assert!(f0>t);
        assert!(m.resolver_checkpoint_material(t,&BTreeSet::from([999]),100000).is_err());
        assert_eq!(m.proxima_fronteira(),Some(f0));
        let fs=m.resolver_checkpoint_material(t,&BTreeSet::from([1]),100000).unwrap();
        assert_eq!(fs.len(),1);assert_eq!(fs[0].ponto,Voxel::novo(2,0,0));
        assert_eq!(fs[0].instante,t);assert!(!fs[0].impedido);
        assert!(m.ativo(1).is_none());assert!(m.proxima_fronteira().is_none());
        assert_eq!(m.material_historico(Voxel::novo(2,0,0),t).unwrap().len(),1);
        assert!(m.material_historico(Voxel::novo(3,0,0),t).unwrap().is_empty());
        assert!(m.material_historico(Voxel::novo(3,0,0),f0).unwrap().is_empty());
        assert!(m.material_historico(Voxel::novo(2,0,0),Instante::de_femtossegundos(2*FS_PM_BASAL-1)).unwrap().is_empty());
        println!("S408 checkpoint material preserva 2pm de crescimento confirmado, não ocupa futuro ou marca colisão; tempo fracionário preservado para replanejamento");
    }
    #[test]
    fn s226_historia_material_nao_antecipa_voxel_e_guard_em_nao_reserva_futuro(){
        let a=av(1,Voxel::novo(0,0,0),[1,0,0]);let mut m=MapaAvancosCandidato::novo(25_000_000,1000).unwrap();
        m.admitir_guardados(Instante::ZERO,vec![a],100000).unwrap();
        let t=Instante::de_femtossegundos(2*FS_PM_BASAL);
        let x=SegmentoMaterial{id:20,upro:2,ramo:0,trecho:TrechoUpro::novo(Voxel::novo(5,0,0),Voxel::novo(8,0,0),Espessura::inicial()).unwrap()};
        assert_eq!(m.guardar_em(x,t,100000).unwrap(),GuardaUpro::LivreQuantoUpros);
        let t5=Instante::de_femtossegundos(5*FS_PM_BASAL);
        assert!(matches!(m.guardar_em(x,t5,100000).unwrap(),GuardaUpro::Colisao{..}));
        let fim=m.proxima_fronteira().unwrap();m.resolver_fronteira(fim,100000).unwrap();
        let p=Voxel::novo(5,0,0);
        assert!(m.material_historico(p,Instante::de_femtossegundos(t5.femtossegundos()-1)).unwrap().is_empty());
        assert_eq!(m.material_historico(p,t5).unwrap().len(),1);
        assert!(m.material_em(p,t5).is_err());
        println!("S226 guarda usa só prefixo efetivo; reconstituição histórica não antecipa nascimento do voxel");
    }
    #[test]
    fn s225_fim_de_plano_revalida_futuro_de_outro(){
        let mut m=MapaAvancosCandidato::novo(25_000_000,1000).unwrap();
        let mut a=av(1,Voxel::novo(0,0,0),[1,0,0]);
        a.avanco=AvancoLocalGuardado::novo(Voxel::novo(0,0,0),DirecaoLocal::nova([1,0,0]).unwrap(),2,Instante::ZERO,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&[]),FS_PM_BASAL).unwrap();
        let b=av(2,Voxel::novo(10,0,0),[-1,0,0]);
        assert!(m.admitir_guardados(Instante::ZERO,vec![a,b],100000).unwrap().is_empty());
        let t=Instante::de_femtossegundos(2*FS_PM_BASAL);let f=m.resolver_fronteira(t,100000).unwrap();
        assert_eq!(f.len(),2);assert!(f.iter().all(|x|!x.impedido));assert_eq!((f[0].ponto.x,f[1].ponto.x),(2,8));
        assert_eq!(m.material_em(Voxel::novo(5,0,0),t).unwrap().len(),0);
        assert_eq!(m.material_em(Voxel::novo(2,0,0),Instante::ZERO),Err(ErroAtivos::Causalidade));
        assert!(m.proxima_fronteira().is_none());
        println!("S225 checkpoint material revalida horizonte alheio afetado, sem marcar obstáculo fictício");
    }
    #[test]
    fn s225_disputa_simultanea_ambas_reavaliam_sem_material_futuro(){
        let a=av(1,Voxel::novo(-2,0,0),[1,0,0]);let b=av(2,Voxel::novo(2,0,0),[-1,0,0]);
        let mut m=MapaAvancosCandidato::novo(25_000_000,1000).unwrap();
        let x=m.admitir_guardados(Instante::ZERO,vec![b,a],100000).unwrap();assert_eq!(x.len(),1);assert_eq!(x[0].tipo,TipoConflito::SimultaneoNovo);
        let t=Instante::de_femtossegundos(2*FS_PM_BASAL);assert_eq!(m.proxima_fronteira(),Some(t));let z=Voxel::novo(0,0,0);
        assert_eq!(m.efetivo().quantidade(),0);assert!(m.material_em(z,Instante::de_femtossegundos(t.femtossegundos()-1)).unwrap().is_empty());
        assert_eq!(m.material_em(z,t),Err(ErroAtivos::Causalidade));
        let f=m.resolver_fronteira(t,100000).unwrap();assert_eq!(f.len(),2);assert!(f.iter().all(|x|x.impedido));
        assert_eq!((f[0].ponto.x,f[1].ponto.x),(-1,1));assert_eq!(m.efetivo().quantidade(),2);
        assert!(m.material_em(z,t).unwrap().is_empty());assert!(m.proxima_fronteira().is_none());
        println!("S225 conflito simultâneo no quantum {}, ambas voltam à direção local; voxel nunca ocupado",t.femtossegundos());
    }
}

/// S479: salvar matéria consolidada, planos ainda ativos,
/// histórico de cada prefixo e conflitos que limitam avanço.
/// Não cristalizar a parte futura para simplificar a retomada.
/// Reconstruir índices e cotejar colisões previstas por pares.
fn cod_avanco(p:&AvancoAtivo)->Option<Vec<u8>>{
    let mut b=vec![];for x in [p.id,p.upro,p.ramo]{b.extend(x.to_le_bytes());}
    b.extend(p.espessura.raio2_pm2().to_le_bytes());let a=p.avanco.checkpoint()?;
    b.extend(a);Some(b)
}
fn dec_avanco(d:&[u8])->Option<AvancoAtivo>{
    use super::ustr_encaminhamento::LeitorSinal;
    let mut l=LeitorSinal::novo(d);let id=l.u64()?;let upro=l.u64()?;let ramo=l.u64()?;
    let r=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);
    Some(AvancoAtivo{id,upro,ramo,espessura:Espessura::de_checkpoint(r)?,avanco:AvancoLocalGuardado::restaurar_checkpoint(d.get(40..)?)?})
}
impl MapaAvancosCandidato{
    pub(crate) fn checkpoint(&self,agora:Instante,max:usize)->Option<Vec<u8>>{
        if self.bloqueado||self.proxima_fronteira().is_some_and(|t|t<=agora)||self.ultimo_confirmado.is_some_and(|t|t>agora){return None;}
        let(lado,limite)=self.prospectivo.parametros_checkpoint();
        let mut b=b"V21MAP01".to_vec();b.extend(lado.to_le_bytes());b.extend(limite.to_le_bytes());b.extend(agora.femtossegundos().to_le_bytes());
        match self.ultimo_confirmado{None=>b.push(0),Some(t)=>{b.push(1);b.extend(t.femtossegundos().to_le_bytes());}}
        let put=|b:&mut Vec<u8>,p:&[u8]|->Option<()>{
            if b.len().checked_add(8)?.checked_add(p.len())?>max{return None;}
            b.extend((p.len()as u64).to_le_bytes());b.extend(p);Some(())
        };
        put(&mut b,&self.efetivo.checkpoint(max)?)?;
        b.extend((self.ativos.len()as u64).to_le_bytes());for p in self.ativos.values(){put(&mut b,&cod_avanco(p)?)?;}
        b.extend((self.historico.len()as u64).to_le_bytes());for p in self.historico.values(){b.extend(p.ate.femtossegundos().to_le_bytes());put(&mut b,&cod_avanco(&p.plano)?)?;}
        b.extend((self.conflitos.len()as u64).to_le_bytes());
        for p in self.conflitos.values(){
            b.extend(p.a.to_le_bytes());b.extend(p.b.to_le_bytes());b.extend(p.instante.femtossegundos().to_le_bytes());
            b.push(match p.tipo{TipoConflito::AContraBExistente=>0,TipoConflito::BContraAExistente=>1,TipoConflito::AmbasContraExistente=>2,TipoConflito::SimultaneoNovo=>3,TipoConflito::Indeterminado=>return None});
            for x in [p.voxel.x,p.voxel.y,p.voxel.z]{b.extend(x.to_le_bytes());}
        }
        (b.len()<=max).then_some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],agora:Instante,max:usize,max_n:u64,max_caixas:u64,cfg:(i64,u64))->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21MAP01"||(l.i64()?,l.u64()?)!=cfg||l.instante()?!=agora{return None;}
        let ultimo=match l.u8()?{0=>None,1=>Some(l.instante()?),_=>return None};if ultimo.is_some_and(|t|t>agora){return None;}
        let item=|l:&mut LeitorSinal<'_>|->Option<Vec<u8>>{let n=usize::try_from(l.u64()?).ok()?;Some(l.ler(n)?.to_vec())};
        let mut m=Self::novo(cfg.0,cfg.1).ok()?;m.ultimo_confirmado=ultimo;
        m.efetivo=MaterialUprosCandidato::restaurar_checkpoint(&item(&mut l)?,max,max_n,max_caixas,cfg)?;
        let n=l.u64()?;if n>max_n{return None;}let mut ant=None;let mut ramos=BTreeSet::new();
        for _ in 0..n{
            let p=dec_avanco(&item(&mut l)?)?;
            if ant.is_some_and(|x|p.id<=x)||p.avanco.inicio().ok()?>agora||p.avanco.fim().ok()?<=agora||!ramos.insert((p.upro,p.ramo))||m.efetivo.segmento_checkpoint(p.id).is_some(){return None;}
            ant=Some(p.id);let c=p.planejado().ok()?.trecho.caixa_material().ok()?;
            m.prospectivo.inserir_ou_atualizar(p.id,c).ok()?;m.ativos.insert(p.id,p);
        }
        let n=l.u64()?;if n>max_n||n!=m.efetivo.quantidade()as u64{return None;}let mut ant=None;
        for _ in 0..n{let ate=l.instante()?;let p=dec_avanco(&item(&mut l)?)?;
            if ant.is_some_and(|x|p.id<=x)||ultimo.is_none_or(|t|ate>t)||m.ativos.contains_key(&p.id)||p.segmento(ate).ok()??!=m.efetivo.segmento_checkpoint(p.id)?{return None;}
            ant=Some(p.id);m.historico.insert(p.id,PrefixoHistorico{plano:p,ate});
        }
        let n=l.u64()?;if n>max_n{return None;}let mut ant=None;
        for _ in 0..n{
            let a=l.u64()?;let b=l.u64()?;let instante=l.instante()?;
            let tipo=match l.u8()?{0=>TipoConflito::AContraBExistente,1=>TipoConflito::BContraAExistente,2=>TipoConflito::AmbasContraExistente,3=>TipoConflito::SimultaneoNovo,_=>return None};
            let voxel=Voxel::novo(l.i64()?,l.i64()?,l.i64()?);
            if a>=b||ant.is_some_and(|x|(a,b)<=x)||instante<=agora||!m.ativos.contains_key(&a)||!m.ativos.contains_key(&b){return None;}ant=Some((a,b));m.conflitos.insert((a,b),ConflitoPrevisto{a,b,instante,tipo,voxel});
        }
        if !l.fim(){return None;}
        // Independente da ordem serializada, reauditar os pares
        // que podem se tocar, inclusive ausência de conflito salvo.
        let mut prova=BTreeMap::new();let mut pares=0u64;
        for (&id,a) in &m.ativos{
            let c=a.planejado().ok()?.trecho.caixa_material().ok()?;
            for j in m.prospectivo.consultar(c).ok()?{
                if j<=id{continue;}let b=&m.ativos[&j];if a.upro==b.upro{continue;}
                pares=pares.checked_add(1)?;if pares>max_n{return None;}
                match primeiro_conflito(&a.avanco,&b.avanco,a.espessura,b.espessura,max_caixas).ok()?{
                    ConflitoTempo::Primeiro{instante,voxel}=>{
                        let tipo=tipo_conflito(&a.avanco,&b.avanco,instante,a.espessura,b.espessura,max_caixas).ok()?;
                        if tipo==TipoConflito::Indeterminado||instante<=agora{return None;}
                        prova.insert((id,j),ConflitoPrevisto{a:id,b:j,instante,tipo,voxel});
                    },
                    ConflitoTempo::Indeterminado{..}=>return None,_=>{}
                }
            }
        }
        if prova!=m.conflitos{return None;}Some(m)
    }
}
#[cfg(test)]
mod checkpoint_mapa{
    use super::*;
    use super::super::{upro_tempo::LimitesComprimento,upro_crescimento_tempo::FS_PM_BASAL};
    const CFG:(i64,u64)=(25_000_000,1000);const L:usize=1<<20;
    fn av(id:u64,a:Voxel,d:[i8;3],n:u64,epoca:Instante)->AvancoAtivo{
        AvancoAtivo{id,upro:id,ramo:0,avanco:AvancoLocalGuardado::novo(a,DirecaoLocal::nova(d).unwrap(),n,epoca,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&[]),FS_PM_BASAL).unwrap(),espessura:Espessura::inicial()}
    }
    fn t(k:u128)->Instante{Instante::de_femtossegundos(k*FS_PM_BASAL)}
    fn corte()->Instante{Instante::de_femtossegundos(3*FS_PM_BASAL/2)}
    fn preparar()->MapaAvancosCandidato{
        let mut m=MapaAvancosCandidato::novo(CFG.0,CFG.1).unwrap();
        let c=av(3,Voxel::novo(0,10_000_000,0),[1,0,0],1,t(0));
        let a=av(1,Voxel::novo(-2,0,0),[1,0,0],10,t(0));let b=av(2,Voxel::novo(2,0,0),[-1,0,0],10,t(0));
        m.admitir_guardados(t(0),vec![c,b,a],100000).unwrap();assert_eq!(m.resolver_fronteira(t(1),100000).unwrap().len(),1);
        assert_eq!(m.efetivo.quantidade(),1);assert_eq!(m.ativos.len(),2);assert_eq!(m.conflitos.len(),1);m
    }
    fn continuar(mut m:MapaAvancosCandidato)->Vec<u8>{
        let mut tr=vec![];let z=Voxel::novo(0,0,0);
        assert!(m.material_em(z,corte()).unwrap().is_empty());
        let a=m.resolver_fronteira(t(2),100000).unwrap();assert_eq!(a.len(),2);assert!(a.iter().all(|x|x.impedido));
        tr.extend(format!("{a:?}").into_bytes());
        assert!(m.material_historico(z,t(2)).unwrap().is_empty());assert_eq!(m.efetivo.quantidade(),3);
        tr.extend(m.checkpoint(t(2),L).unwrap());tr
    }
    #[test]
    fn s479_checkpoint_mapa(){
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);
        let dec=|d:&[u8]|MapaAvancosCandidato::restaurar_checkpoint(d,corte(),L,100,100000,CFG);
        if modo=="retomar"{let p=pasta.unwrap();let d=std::fs::read(p.join("agenda.bin")).unwrap();assert_eq!(continuar(dec(&d).unwrap()),std::fs::read(p.join("continuo.bin")).unwrap());println!("S479 mapa retomado, conflitos e histórico preservados");return;}
        let a=preparar();let d=a.checkpoint(corte(),L).unwrap();let b=dec(&d).unwrap();
        assert_eq!(b.checkpoint(corte(),L).unwrap(),d);
        for n in 0..d.len(){assert!(dec(&d[..n]).is_none());}
        let e=continuar(a);assert_eq!(continuar(b),e);
        if modo=="produzir"{let p=pasta.unwrap();std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("agenda.bin"),d).unwrap();std::fs::write(p.join("continuo.bin"),e).unwrap();}
        println!("S479 mapa ativo: história, matéria e conflito simultâneo sem ganhar por ID");
    }
}
