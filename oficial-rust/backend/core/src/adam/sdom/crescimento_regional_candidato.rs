//! S227: crescimento primário cego no RIL, usando o índice ativo
//! causal S225/226, direção local S203/S212 e relógio S201.
//! Cada bloco é só horizonte de prova. Não é endereço de destino,
//! não altera velocidade, não pré-ocupa material. Sem guiamento
//! aferente/filopódios/poda ainda; este é o mecanismo inicial a
//! acoplar aos eventos Cpro, das Ustrs e das Uints.
use std::collections::BTreeMap;
use crate::{Instante,Voxel,adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
use super::{malha_snapshot_indice::MalhaRegionalIndexada,upro_avanco_tempo::{AvancoLocalGuardado,DirecaoLocal,ErroAvanco},
    upro_tempo::LimitesComprimento,upro_geometria::{TrechoUpro,Espessura,ErroUproGeom},upro_crescimento_tempo::FS_PM_BASAL,
    upro_avancos_ativos::{MapaAvancosCandidato,AvancoAtivo,FronteiraAvanco,ErroAtivos},
    upro_material_dinamico::{SegmentoMaterial,GuardaUpro},upro_crescimento_local_ril::{guardar_passo_refinado,guardar_passo_primitivo_2d,GuardaTrecho,ErroGuarda},
    upro_direcao_local::{escolher_refinando,ChaveEmpate,EscolhaDirecao,Permissao,ErroDirecao},
    upro_barreira_axial::{primeira_barreira_blocos,BarreiraAxial,ErroBarreira},upro_bloco_contorno::{bloco_ustr_estatico,ErroBlocoLocal},
    cpro_estado_candidato::{IncidenciaCpro,EncontroPonta,LugarPonta},upro_avanco_tempo::ResultadoEncontro};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPrimario{Ativos(ErroAtivos),Avanco(ErroAvanco),Geometria(ErroUproGeom),Guarda(ErroGuarda),Direcao(ErroDirecao),Barreira(ErroBarreira),Bloco(ErroBlocoLocal),Capacidade,Causalidade,Identidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PendentePrimario{DirecaoIndeterminada,SemPassoLocal,VolumeIndeterminado,VolumeUstrIndeterminado,VolumeUproIndeterminado,CurvaNecessaria}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NascimentoPrimario{pub upro:u64,pub origem:OrigemTransdutiva,pub saida:Voxel,pub sg:i8,pub instante:Instante}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IncidenciaNaPontaRegional{pub upro:u64,pub plano:Option<u64>,pub incidencia:IncidenciaCpro,pub instante:Instante,pub voxel:Voxel,pub direcao_material:DirecaoLocal,pub disco_regional:bool}
/// Identidade material; cada referência é uma peça realmente
/// existente, e não seu envelope. Um mesmo Upro pode ter referências
/// na junção reta histórica. Propriedade física nunca é duplicada.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct ReferenciaMaterialUpro{pub id:u64,pub upro:u64,pub ramo:u64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConsultaMaterialUpro{pub certos:Vec<ReferenciaMaterialUpro>,pub refinar:Vec<ReferenciaMaterialUpro>}
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ResultadoFacePonta{Certificada(ReferenciaMaterialUpro),Impedida,Refinar}
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IncidenciaNaPontaCurva{pub upro:u64,pub peca:u64,pub incidencia:IncidenciaCpro,pub instante:Instante,pub pose_em:Instante,pub elapsed:u128}
struct RamoPrimario{
    origem:OrigemTransdutiva,ponta:Voxel,preferencia:[i64;3],atual:Option<DirecaoLocal>,impedida:Option<DirecaoLocal>,
    epoca:Instante,cre:[u64;3],con:[u64;3],cpro:LimitesComprimento,chave:ChaveEmpate,
    plano:Option<u64>,inicio_plano:Voxel,pendente:Option<PendentePrimario>,direcao_material:DirecaoLocal,
    em_voo:BTreeMap<u64,IncidenciaCpro>,previsoes:BTreeMap<u64,IncidenciaNaPontaRegional>,
}
fn qs(n:[u64;3])->Vec<u128>{n.into_iter().enumerate().filter(|(_,x)|*x>0).map(|(i,x)|u128::from(x).pow(2)*(i as u128+1)).collect()}
fn passos(a:Voxel,b:Voxel,d:DirecaoLocal)->Result<u64,ErroPrimario>{
    let delta=[a.x.abs_diff(b.x),a.y.abs_diff(b.y),a.z.abs_diff(b.z)];let k=*delta.iter().max().unwrap();
    if d.ponto(a,k).map_err(ErroPrimario::Avanco)?!=b{return Err(ErroPrimario::Identidade);}Ok(k)
}
#[cfg(feature="certificacao-numerica")]
fn guarda_curvas_no_cilindro<'a>(s:TrechoUpro,t:Instante,max:u64,pecas:impl Iterator<Item=super::upro_peca_universo::PecaMaterialRef<'a>>)->Result<Permissao,ErroPrimario>{
    use super::{upro_peca_universo::contra_cilindro,upro_guarda_curva::GuardaCurva};
    let mut inc=false;
    for a in pecas{
        if let Some(p)=a.certificar(t,128).map_err(|_|ErroPrimario::Capacidade)?{
            match contra_cilindro(&p,s,max).map_err(|_|ErroPrimario::Capacidade)?.0{
                GuardaCurva::Colisao{..}=>return Ok(Permissao::Impedida),
                GuardaCurva::Indeterminada=>inc=true,_=>{}
            }
        }
        let fim=a.fim().map_err(|_|ErroPrimario::Causalidade)?;
        if fim>t{
            let p=a.certificar(fim,128).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
            // Conflito com matéria futura NÃO é colisão atual.
            // Sem resolução temporal mista, não autorizar passagem.
            if contra_cilindro(&p,s,max).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{inc=true;}
        }
    }
    Ok(if inc{Permissao::Indeterminada}else{Permissao::Livre})
}
/// S346: plano da substituição dupla já guardado contra a malha
/// real, mas ainda não publicado. A agenda só pode publicá-lo
/// junto com o corte original e as previsões substitutas.
#[cfg(feature="certificacao-numerica")]
pub(super) struct ReavaliacaoRegionalFracionaria{
    pub corte:super::upro_peca_universo::PecaInterrompida,
    pub dupla:super::upro_peca_universo::ReavaliacaoFracionaria,
    pub encontros:Vec<IncidenciaNaPontaCurva>,
    pub ids_substituidos:[u64;2],
    bases:[[u64;3];2],
    proximo:u64,
}
#[cfg(feature="certificacao-numerica")]
pub(super) struct ContinuacaoFracionaria{
    pub pecas:Vec<super::upro_peca_universo::PecaFracionaria>,
    pub encontros:Vec<IncidenciaNaPontaCurva>,
    pub fim:Instante,
    proximo:u64,
}
pub struct CrescimentoRegionalCandidato{mapa:MapaAvancosCandidato,ramos:BTreeMap<u64,RamoPrimario>,proximo_id:u64,semente:u64,
    #[cfg(feature="certificacao-numerica")] modo_curva:bool,
    #[cfg(feature="certificacao-numerica")] curva_ativa:BTreeMap<u64,super::upro_peca_universo::PecaUniverso>,
    #[cfg(feature="certificacao-numerica")] curvas:Vec<super::upro_peca_universo::PecaUniverso>,
    #[cfg(feature="certificacao-numerica")] interrompidas:Vec<super::upro_peca_universo::PecaInterrompida>,
    #[cfg(feature="certificacao-numerica")] fracionarias_ativas:BTreeMap<u64,super::upro_peca_universo::PecaFracionaria>,
    #[cfg(feature="certificacao-numerica")] fracionarias:Vec<super::upro_peca_universo::PecaFracionaria>,
    #[cfg(feature="certificacao-numerica")] bases_fracionarias:BTreeMap<u64,[u64;3]>,
    #[cfg(feature="certificacao-numerica")] tateador:BTreeMap<u64,super::upro_tateamento::Tateador>,
    #[cfg(feature="certificacao-numerica")] sonda_ativa:BTreeMap<u64,super::upro_tateamento::Sonda>,
    #[cfg(feature="certificacao-numerica")] previsoes_curvas:BTreeMap<(u64,u64),IncidenciaNaPontaCurva>,
    #[cfg(feature="certificacao-numerica")] imoveis_curvos:BTreeMap<u64,(u64,Instante)>,
    #[cfg(feature="certificacao-numerica")] imobilidade_curva_ativa:bool,
}
impl CrescimentoRegionalCandidato{
    pub fn novo(semente:u64)->Result<Self,ErroPrimario>{Ok(Self{mapa:MapaAvancosCandidato::novo(25_000_000,10000).map_err(ErroPrimario::Ativos)?,ramos:BTreeMap::new(),proximo_id:1,semente,
        #[cfg(feature="certificacao-numerica")] modo_curva:false,
        #[cfg(feature="certificacao-numerica")] curva_ativa:BTreeMap::new(),
        #[cfg(feature="certificacao-numerica")] curvas:vec![],
        #[cfg(feature="certificacao-numerica")] interrompidas:vec![],
        #[cfg(feature="certificacao-numerica")] fracionarias_ativas:BTreeMap::new(),
        #[cfg(feature="certificacao-numerica")] fracionarias:vec![],
        #[cfg(feature="certificacao-numerica")] bases_fracionarias:BTreeMap::new(),
        #[cfg(feature="certificacao-numerica")] tateador:BTreeMap::new(),
        #[cfg(feature="certificacao-numerica")] sonda_ativa:BTreeMap::new(),
        #[cfg(feature="certificacao-numerica")] previsoes_curvas:BTreeMap::new(),
        #[cfg(feature="certificacao-numerica")] imoveis_curvos:BTreeMap::new(),
        #[cfg(feature="certificacao-numerica")] imobilidade_curva_ativa:false,})}
    pub fn mapa(&self)->&MapaAvancosCandidato{&self.mapa}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn pecas_materiais(&self)->impl Iterator<Item=super::upro_peca_universo::PecaMaterialRef<'_>>{
        use super::upro_peca_universo::PecaMaterialRef::*;
        self.curvas.iter().chain(self.curva_ativa.values()).map(Inteira)
            .chain(self.interrompidas.iter().map(Cortada))
            .chain(self.fracionarias.iter().chain(self.fracionarias_ativas.values()).map(Fracionaria))
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn tem_estado_fracionario(&self)->bool{!self.bases_fracionarias.is_empty()}
    #[cfg(all(test,feature="certificacao-numerica"))]
    pub(super) fn guarda_cilindro_misto_controle(&self,a:Voxel,b:Voxel,t:Instante)->Result<Permissao,ErroPrimario>{
        guarda_curvas_no_cilindro(TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroPrimario::Geometria)?,t,100_000,self.pecas_materiais())
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn previsao_curva_atual(&self,e:IncidenciaNaPontaCurva)->bool{self.previsoes_curvas.get(&(e.upro,e.incidencia.ordinal))==Some(&e)}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn quantidade_pecas_fracionarias(&self)->(usize,usize,usize){(self.interrompidas.len(),self.fracionarias_ativas.len(),self.fracionarias.len())}
    /// S316: leitura única de material histórico/ativo, sejam
    /// cilindros inteiros antigos ou prefixos analíticos. Não usa
    /// matéria futura inteira. Para t futuro o chamador Motor deve
    /// primeiro verificar o horizonte da agenda.
    pub fn material_historico_misto(&self,p:Voxel,t:Instante)->Result<ConsultaMaterialUpro,ErroPrimario>{
        let mut certos=self.mapa.material_historico(p,t).map_err(ErroPrimario::Ativos)?.into_iter()
            .map(|s|ReferenciaMaterialUpro{id:s.id,upro:s.upro,ramo:s.ramo}).collect::<Vec<_>>();
        #[allow(unused_mut)] let mut refinar=vec![];
        #[cfg(feature="certificacao-numerica")]
        {
            use super::upro_arco_certificado::MateriaArco;
            for a in self.pecas_materiais(){
                let(id,upro,ramo,_)=a.identidade();let v=ReferenciaMaterialUpro{id,upro,ramo};
                for bits in [96,192,384]{
                    let Some(x)=a.certificar(t,bits).map_err(|_|ErroPrimario::Capacidade)?else{break;};
                    let(l,h)=x.limites();
                    if p.x<l.x||p.y<l.y||p.z<l.z||p.x>h.x||p.y>h.y||p.z>h.z{break;}
                    match x.material_novo(p).map_err(|_|ErroPrimario::Capacidade)?{
                        MateriaArco::Dentro=>{certos.push(v);break;},
                        MateriaArco::Fora=>break,
                        MateriaArco::Refinar if bits==384=>refinar.push(v),
                        MateriaArco::Refinar=>{}
                    }
                }
            }
        }
        certos.sort_unstable();certos.dedup();refinar.sort_unstable();refinar.dedup();
        if certos.iter().map(|s|s.upro).collect::<std::collections::BTreeSet<_>>().len()>1{return Err(ErroPrimario::Causalidade);}
        Ok(ConsultaMaterialUpro{certos,refinar})
    }
    /// S337: certificado conservador de ausência de matéria em
    /// caixa no quantum consultado. A matéria é monotônica neste
    /// motor sem poda; não confundir Refinar com caixa livre.
    pub(super) fn caixa_material_mista_livre(&self,c:crate::espaco::influencia::Caixa,t:Instante)->Result<bool,ErroPrimario>{
        let l=c.min();let h=c.max();
        for x in self.mapa.segmentos_historicos_em_caixa(c,t).map_err(ErroPrimario::Ativos)?{
            if !x.trecho.caixa_fora(l,h){return Ok(false);}
        }
        #[cfg(feature="certificacao-numerica")]
        for a in self.pecas_materiais(){
            use super::upro_arco_certificado::MateriaArco;
            let Some(p)=a.certificar(t,128).map_err(|_|ErroPrimario::Capacidade)?else{continue;};
            let(ml,mh)=p.limites();
            if h.x<ml.x||h.y<ml.y||h.z<ml.z||l.x>mh.x||l.y>mh.y||l.z>mh.z{continue;}
            if p.caixa(l,h,true).map_err(|_|ErroPrimario::Capacidade)?!=MateriaArco::Fora{return Ok(false);}
        }
        Ok(true)
    }
    /// S357: estabilidade de TODA a caixa durante o período,
    /// não apenas do raio de um testemunho. Sem poda neste motor.
    /// Com matéria monotônica, prefixos retilíneos idênticos nos
    /// extremos provam igualdade; arco sobreposto em crescimento
    /// é recusado salvo prova conservadora de exterioridade.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn material_estavel_em_caixa(&self,c:crate::espaco::influencia::Caixa,de:Instante,ate:Instante)->Result<bool,ErroPrimario>{
        if de>ate||self.proxima_fronteira().is_some_and(|x|x<=ate){return Ok(false);}
        let mut a=self.mapa.segmentos_historicos_em_caixa(c,de).map_err(ErroPrimario::Ativos)?;
        let mut b=self.mapa.segmentos_historicos_em_caixa(c,ate).map_err(ErroPrimario::Ativos)?;
        a.retain(|x|!x.trecho.caixa_fora(c.min(),c.max()));b.retain(|x|!x.trecho.caixa_fora(c.min(),c.max()));
        a.sort_by_key(|x|x.id);b.sort_by_key(|x|x.id);
        if a!=b{return Ok(false);}
        for p in self.pecas_materiais(){
            if p.fim().map_err(|_|ErroPrimario::Capacidade)?<=de||p.inicio().map_err(|_|ErroPrimario::Capacidade)?>ate{continue;}
            let Some(v)=p.certificar(ate,128).map_err(|_|ErroPrimario::Capacidade)?else{continue;};
            let(l,h)=v.limites();let(lo,hi)=(c.min(),c.max());
            if hi.x<l.x||hi.y<l.y||hi.z<l.z||lo.x>h.x||lo.y>h.y||lo.z>h.z{continue;}
            if v.caixa(lo,hi,true).map_err(|_|ErroPrimario::Capacidade)?!=super::upro_arco_certificado::MateriaArco::Fora{return Ok(false);}
        }
        Ok(true)
    }
    pub fn proxima_fronteira(&self)->Option<Instante>{
        let t=self.mapa.proxima_fronteira();
        #[cfg(feature="certificacao-numerica")] if let Some(f)=self.curva_ativa.values().map(|a|a.fim().expect("arco já certificado")).chain(self.fracionarias_ativas.values().map(|a|a.fim().expect("peça já certificada"))).min(){return Some(t.map_or(f,|t|t.min(f)));}
        t
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn origem_da_upro(&self,id:u64)->Option<OrigemTransdutiva>{self.ramos.get(&id).map(|r|r.origem)}
    pub fn quantidade(&self)->usize{self.ramos.len()}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn identidades_upros(&self)->impl Iterator<Item=u64>+'_ {self.ramos.keys().copied()}
    pub fn pendentes(&self)->Vec<(u64,PendentePrimario)>{self.ramos.iter().filter_map(|(&id,r)|r.pendente.map(|p|(id,p))).collect()}
    pub fn ponta_confirmada(&self,id:u64)->Option<Voxel>{self.ramos.get(&id).map(|r|r.ponta)}
    pub fn pendentes_detalhe(&self)->Vec<(u64,Voxel,[i64;3],Option<DirecaoLocal>,PendentePrimario)>{self.ramos.iter().filter_map(|(&id,r)|r.pendente.map(|p|(id,r.ponta,r.preferencia,r.atual,p))).collect()}
    /// Entrada causal na saída do feixe, depois de nascer e percorrer
    /// a própria Cpro. Comprimento físico Cpro certificado, não horário
    /// arredondado. A guia inteira continua dado de hardware.
    pub(crate) fn admitir_nascimentos(&mut self,malha:&MalhaRegionalIndexada,t:Instante,novos:Vec<(NascimentoPrimario,LimitesComprimento)>)->Result<(),ErroPrimario>{
        let mut ids=Vec::new();
        for (n,cpro) in novos{
            if n.instante!=t||![-1,1].contains(&n.sg){return Err(ErroPrimario::Causalidade);}
            if self.ramos.contains_key(&n.upro){return Err(ErroPrimario::Identidade);}
            self.ramos.insert(n.upro,RamoPrimario{origem:n.origem,ponta:n.saida,preferencia:[0,i64::from(n.sg),0],atual:None,impedida:None,
                epoca:t,cre:[0;3],con:[0;3],cpro,chave:ChaveEmpate{semente:self.semente,upro:n.upro,ramo:0,decisao:0},
                plano:None,inicio_plano:n.saida,pendente:None,direcao_material:DirecaoLocal::nova([0,n.sg,0]).map_err(ErroPrimario::Avanco)?,em_voo:BTreeMap::new(),previsoes:BTreeMap::new()});ids.push(n.upro);
        }
        self.planejar(malha,t,&ids)
    }
    fn planejar(&mut self,malha:&MalhaRegionalIndexada,t:Instante,ids:&[u64])->Result<(),ErroPrimario>{
        let mut propostas=Vec::new();
        for &id in ids{
            #[cfg(feature="certificacao-numerica")] if self.bases_fracionarias.contains_key(&id){return Err(ErroPrimario::Causalidade);}
            let r=self.ramos.get_mut(&id).ok_or(ErroPrimario::Identidade)?;
            if r.plano.is_some(){return Err(ErroPrimario::Causalidade);}
            let p=r.ponta;let lado=r.origem.utrd;
            let verificar=|d:DirecaoLocal,k:u64,max:u64|->Result<Permissao,ErroPrimario>{
                let q=d.ponto(p,k).map_err(ErroPrimario::Avanco)?;
                let t0=TrechoUpro::novo(p,q,Espessura::inicial()).map_err(ErroPrimario::Geometria)?;
                let st=SegmentoMaterial{id:u64::MAX,upro:id,ramo:0,trecho:t0};
                let u=if k==1{guardar_passo_primitivo_2d(malha,lado,p,q,max)}else{guardar_passo_refinado(malha,lado,p,q,max)}.map_err(ErroPrimario::Guarda)?.0;
                let g=self.mapa.guardar_em(st,t,max).map_err(ErroPrimario::Ativos)?;
                #[cfg(feature="certificacao-numerica")]
                let c={
                    use super::upro_peca_universo::PecaMaterialRef::*;
                    guarda_curvas_no_cilindro(t0,t,max,self.curvas.iter().chain(self.curva_ativa.values()).map(Inteira)
                        .chain(self.interrompidas.iter().map(Cortada))
                        .chain(self.fracionarias.iter().chain(self.fracionarias_ativas.values()).map(Fracionaria)))?
                };
                #[cfg(not(feature="certificacao-numerica"))]
                let c=Permissao::Livre;
                if matches!(u,GuardaTrecho::ColisaoCertificada{..})||matches!(g,GuardaUpro::Colisao{..})||c==Permissao::Impedida{Ok(Permissao::Impedida)}
                else if u==GuardaTrecho::LivreQuantoUstr&&g==GuardaUpro::LivreQuantoUpros&&c==Permissao::Livre{Ok(Permissao::Livre)}else{Ok(Permissao::Indeterminada)}
            };
            let mut falha=None;
            let (escolha,max)=escolher_refinando(r.preferencia,r.chave,r.atual,&[100_000,1_000_000,5_000_000],|d,max|{
                if r.impedida==Some(d){return Ok(Permissao::Impedida);}
                match verificar(d,1,max){Ok(x)=>Ok(x),Err(e)=>{falha=Some(e);Err(ErroDirecao::Capacidade)}}
            }).map_err(|e|falha.unwrap_or(ErroPrimario::Direcao(e)))?;
            let d=match escolha{
                EscolhaDirecao::Escolhida{direcao,..}=>direcao,
                EscolhaDirecao::Indeterminada=>{r.pendente=Some(PendentePrimario::DirecaoIndeterminada);continue;},
                EscolhaDirecao::SemPassoLocal=>{r.pendente=Some(PendentePrimario::SemPassoLocal);continue;},
            };
            #[cfg(feature="certificacao-numerica")]
            if self.modo_curva&&r.atual.is_some_and(|v|v.componentes().map(i64::from)==r.preferencia)&&d.componentes().map(i64::from)!=r.preferencia{
                // A primeira mudança de direção não instala um
                // cilindro quebrado. Preserva a ponta e toda matéria.
                r.pendente=Some(PendentePrimario::CurvaNecessaria);continue;
            }
            let mudou=r.atual!=Some(d);
            if mudou{r.chave.decisao=r.chave.decisao.checked_add(1).ok_or(ErroPrimario::Capacidade)?;}
            r.impedida=None;r.atual=Some(d);
            let comps=d.componentes();let em_preferida=comps.map(i64::from)==r.preferencia;
            let k=if em_preferida{
                // Em reta axial, observar até 50µm, somente horizonte
                // computacional. A primeira barreira é refinada até
                // pm exato; não assumir passagem quando indefinida.
                let q=d.ponto(p,50_000_000).map_err(ErroPrimario::Avanco)?;
                match primeira_barreira_blocos(malha,p,q,max).map_err(ErroPrimario::Barreira)?.0{
                    BarreiraAxial::LivreAte{pm}=>pm,
                    BarreiraAxial::Primeira{pm,..}=>pm.saturating_sub(1),
                    BarreiraAxial::Indeterminada{a_partir_pm}=>a_partir_pm.saturating_sub(1).max(1),
                }
            }else{bloco_ustr_estatico(malha,lado,p,r.preferencia,d,1_000_000,max).map_err(ErroPrimario::Bloco)?};
            if k==0{r.pendente=Some(PendentePrimario::VolumeUstrIndeterminado);continue;}
            // Ustr verificada pelo horizonte acima. A prova de matéria
            // Upro atualmente existente pode limitar antes. Prefixos
            // do cilindro retilíneo são aninhados.
            let(mut lo,mut hi)=(0,k);
            while lo<hi{
                let mid=lo+(hi-lo)/2+(hi-lo)%2;
                let q=d.ponto(p,mid).map_err(ErroPrimario::Avanco)?;
                let seg=SegmentoMaterial{id:u64::MAX,upro:id,ramo:0,trecho:TrechoUpro::novo(p,q,Espessura::inicial()).map_err(ErroPrimario::Geometria)?};
                #[cfg(feature="certificacao-numerica")]
                let c={
                    use super::upro_peca_universo::PecaMaterialRef::*;
                    guarda_curvas_no_cilindro(seg.trecho,t,max,self.curvas.iter().chain(self.curva_ativa.values()).map(Inteira)
                        .chain(self.interrompidas.iter().map(Cortada))
                        .chain(self.fracionarias.iter().chain(self.fracionarias_ativas.values()).map(Fracionaria)))?
                };
                #[cfg(not(feature="certificacao-numerica"))]
                let c=Permissao::Livre;
                if self.mapa.guardar_em(seg,t,max).map_err(ErroPrimario::Ativos)?==GuardaUpro::LivreQuantoUpros&&c==Permissao::Livre{lo=mid;}else{hi=mid-1;}
            }
            if lo==0{r.pendente=Some(PendentePrimario::VolumeUproIndeterminado);continue;}
            let mut av=AvancoLocalGuardado::novo(p,d,lo,r.epoca,LimitesComprimento::novo(&qs(r.cre)),r.cpro.com_prefixo(&qs(r.con)),FS_PM_BASAL).map_err(ErroPrimario::Avanco)?;
            if mudou&&av.inicio().map_err(ErroPrimario::Avanco)?<t{
                // Direção alterada por evento físico antes do próximo
                // centro: tempo já gasto não cria comprimento na nova
                // direção. Checkpoint sem mudança preserva o resíduo.
                r.epoca=t;r.cre=[0;3];
                av=AvancoLocalGuardado::novo(p,d,lo,r.epoca,LimitesComprimento::novo(&[]),r.cpro.com_prefixo(&qs(r.con)),FS_PM_BASAL).map_err(ErroPrimario::Avanco)?;
            }
            if av.inicio().map_err(ErroPrimario::Avanco)?>t||av.nascimento(1).map_err(ErroPrimario::Avanco)?<=t{return Err(ErroPrimario::Causalidade);}
            let pid=self.proximo_id;self.proximo_id=self.proximo_id.checked_add(1).ok_or(ErroPrimario::Capacidade)?;
            propostas.push(AvancoAtivo{id:pid,upro:id,ramo:0,avanco:av,espessura:Espessura::inicial()});
        }
        // Nenhum prefixo publicado antes de conferir conjuntamente as
        // propostas simultâneas. Erro deixa o lote como pendência.
        let ativos=propostas.iter().map(|p|(p.upro,p.id)).collect::<Vec<_>>();
        self.mapa.admitir_guardados(t,propostas,100_000).map_err(ErroPrimario::Ativos)?;
        for (id,pid) in ativos{let r=self.ramos.get_mut(&id).unwrap();r.plano=Some(pid);r.inicio_plano=r.ponta;r.pendente=None;}
        Ok(())
    }
    /// Incidência que de fato atravessou a Cpro. Não é um buffer
    /// de incidências perdidas na ponta em crescimento dentro dela.
    /// Preservar a fonte enquanto percorre a matéria já constituída.
    pub fn admitir_incidencia(&mut self,upro:u64,e:EncontroPonta,t:Instante)->Result<(),ErroPrimario>{
        if e.lugar!=LugarPonta::NaSaidaCpro||e.instante!=t{return Err(ErroPrimario::Causalidade);}
        let r=self.ramos.get_mut(&upro).ok_or(ErroPrimario::Identidade)?;
        if r.origem!=e.incidencia.origem||r.em_voo.contains_key(&e.incidencia.ordinal){return Err(ErroPrimario::Identidade);}
        r.em_voo.insert(e.incidencia.ordinal,e.incidencia);Ok(())
    }
    /// Propostas temporais só dentro do plano físico corrente. A
    /// fronteira obriga reavaliar; jamais estaciona a ponta por
    /// conveniência de cálculo. Eventos antigos carregam plano ID.
    pub fn prever_encontros(&mut self,upro:u64,agora:Instante)->Result<Vec<IncidenciaNaPontaRegional>,ErroPrimario>{
        #[cfg(feature="certificacao-numerica")]
        if self.tem_curva(upro){
            // Durante a primeira curva a admissão provou ausência de
            // qualquer encontro antes do fim; depois de fim, a
            // pendência impede avanço/extrapolação até o disco curvo.
            return Ok(vec![]);
        }
        let r=self.ramos.get_mut(&upro).ok_or(ErroPrimario::Identidade)?;
        let mut ret=vec![];
        for &e in r.em_voo.values(){
            let ev=if let Some(pid)=r.plano{
                let a=self.mapa.ativo(pid).ok_or(ErroPrimario::Identidade)?;
                match a.avanco.encontro(e.fonte).map_err(ErroPrimario::Avanco)?{
                    ResultadoEncontro::Ponta{instante,voxel,passo}=>Some(IncidenciaNaPontaRegional{upro,plano:Some(pid),incidencia:e,instante,voxel,
                        direcao_material:if passo==0{r.direcao_material}else{a.avanco.direcao()},disco_regional:passo>0||r.con.iter().any(|&x|x>0)}),
                    ResultadoEncontro::ReavaliarNaFronteira{..}=>None,
                }
            }else{
                // Ponta comprovada somente no instante da fronteira;
                // não presumir que permanecerá parada na pendência.
                let d=r.cpro.atraso_com(&qs(r.con),crate::espaco::influencia::VelocidadeLimite::CONDUCAO_UPRO).map_err(|e|ErroPrimario::Avanco(ErroAvanco::Tempo(e)))?.duracao;
                let chegou=e.fonte.somar(d).ok_or(ErroPrimario::Capacidade)?;
                if chegou==agora{Some(IncidenciaNaPontaRegional{upro,plano:None,incidencia:e,instante:agora,voxel:r.ponta,direcao_material:r.direcao_material,disco_regional:r.con.iter().any(|&x|x>0)})}else{None}
            };
            if let Some(x)=ev{
                if x.instante<agora{return Err(ErroPrimario::Causalidade);}
                if r.previsoes.get(&e.ordinal)!=Some(&x){r.previsoes.insert(e.ordinal,x);ret.push(x);}
            }
        }
        ret.sort_by_key(|x|(x.instante,x.incidencia.ordinal));Ok(ret)
    }
    /// Confirma somente a previsão ainda atual no quantum. Um plano
    /// reemplaçado não perde a incidência; agenda velha é inofensiva.
    pub fn confirmar_encontro(&mut self,e:IncidenciaNaPontaRegional,t:Instante)->Result<Option<IncidenciaNaPontaRegional>,ErroPrimario>{
        if t!=e.instante{return Err(ErroPrimario::Causalidade);}
        let r=self.ramos.get_mut(&e.upro).ok_or(ErroPrimario::Identidade)?;
        if r.previsoes.get(&e.incidencia.ordinal)!=Some(&e)||r.plano!=e.plano{return Ok(None);}
        if r.em_voo.get(&e.incidencia.ordinal)!=Some(&e.incidencia){return Err(ErroPrimario::Identidade);}
        if let Some(pid)=r.plano{
            let a=self.mapa.ativo(pid).ok_or(ErroPrimario::Identidade)?;
            let k=a.avanco.ponta_em(t).map_err(ErroPrimario::Avanco)?;
            if a.avanco.posicao(k).map_err(ErroPrimario::Avanco)?!=e.voxel{return Err(ErroPrimario::Causalidade);}
        }else if r.ponta!=e.voxel{return Err(ErroPrimario::Identidade);}
        r.previsoes.remove(&e.incidencia.ordinal);r.em_voo.remove(&e.incidencia.ordinal);Ok(Some(e))
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn habilitar_curva_real(&mut self)->Result<(),ErroPrimario>{
        if !self.ramos.is_empty(){return Err(ErroPrimario::Causalidade);}
        self.modo_curva=true;Ok(())
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn curvas_confirmadas(&self)->&[super::upro_peca_universo::PecaUniverso]{&self.curvas}
    #[cfg(feature="certificacao-numerica")]
    fn calcular_encontros_curvos(r:&RamoPrimario,upro:u64,id:u64,t:Instante)->Result<Vec<IncidenciaNaPontaCurva>,ErroPrimario>{
        use super::upro_encontro_curvo::{encontro_curvo,EncontroCurvo};
        let con=r.cpro.com_prefixo(&qs(r.con));let mut ret=vec![];
        for &i in r.em_voo.values(){
            match encontro_curvo(&con,t,i.fonte,1,FS_PM_BASAL).map_err(|_|ErroPrimario::Causalidade)?{
                EncontroCurvo::Disco{instante,elapsed}=>{
                    if instante<=t{return Err(ErroPrimario::Causalidade);}
                    ret.push(IncidenciaNaPontaCurva{upro,peca:id,incidencia:i,instante,pose_em:instante,elapsed});
                },
                EncontroCurvo::Reavaliar{..}=>{}
            }
        }
        ret.sort_by_key(|x|(x.instante,x.incidencia.ordinal));Ok(ret)
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn confirmar_encontro_curvo(&mut self,e:IncidenciaNaPontaCurva,t:Instante)->Result<bool,ErroPrimario>{
        if e.instante!=t{return Err(ErroPrimario::Causalidade);}
        let k=(e.upro,e.incidencia.ordinal);
        if self.previsoes_curvas.get(&k)!=Some(&e){return Ok(false);}
        let a=self.pecas_materiais().find(|a|a.identidade().0==e.peca&&a.identidade().1==e.upro).ok_or(ErroPrimario::Identidade)?;
        if e.pose_em>t||e.pose_em.femtossegundos().checked_sub(a.inicio().map_err(|_|ErroPrimario::Causalidade)?.femtossegundos())!=Some(e.elapsed)||e.pose_em>a.fim().map_err(|_|ErroPrimario::Causalidade)?{return Err(ErroPrimario::Causalidade);}
        if e.pose_em<t&&self.imoveis_curvos.get(&e.upro)!=Some(&(e.peca,e.pose_em)){return Err(ErroPrimario::Causalidade);}
        if a.certificar(e.pose_em,128).map_err(|_|ErroPrimario::Capacidade)?.is_none(){return Err(ErroPrimario::Causalidade);}
        let r=self.ramos.get_mut(&e.upro).ok_or(ErroPrimario::Identidade)?;
        if r.em_voo.get(&e.incidencia.ordinal)!=Some(&e.incidencia){return Err(ErroPrimario::Identidade);}
        self.previsoes_curvas.remove(&k);r.em_voo.remove(&e.incidencia.ordinal);Ok(true)
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn limite_face_curva(&self,e:IncidenciaNaPontaCurva)->Result<super::upro_pose_curva::LimiteDiscoAnalitico,ErroPrimario>{
        let a=self.pecas_materiais().find(|a|a.identidade().0==e.peca&&a.identidade().1==e.upro).ok_or(ErroPrimario::Identidade)?;
        a.certificar(e.pose_em,128).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?
            .limite_terminal().map_err(|_|ErroPrimario::Capacidade)
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn caixa_face_curva(&self,e:IncidenciaNaPontaCurva)->Result<crate::espaco::influencia::Caixa,ErroPrimario>{
        let a=self.pecas_materiais().find(|a|a.identidade().0==e.peca&&a.identidade().1==e.upro).ok_or(ErroPrimario::Identidade)?;
        let p=a.certificar(e.pose_em,128).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
        let(l,h)=p.limites();
        // A face pode partir do centro a 1pm do disco contínuo
        // e o exterior estar a mais 1pm; não reduzir antes da busca.
        crate::espaco::influencia::Caixa::nova(l.deslocar(-2,-2,-2).ok_or(ErroPrimario::Capacidade)?,h.deslocar(2,2,2).ok_or(ErroPrimario::Capacidade)?).map_err(|_|ErroPrimario::Capacidade)
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn buscar_face_curva(&self,malha:&MalhaRegionalIndexada,e:IncidenciaNaPontaCurva,alvo:Voxel,max:u64)->Result<crate::adam::pcrt::disco_terminal::BuscaFace,ErroPrimario>{
        let a=self.pecas_materiais().find(|a|a.identidade().0==e.peca&&a.identidade().1==e.upro).ok_or(ErroPrimario::Identidade)?;
        let p=a.certificar(e.pose_em,128).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
        super::upro_busca_face_curva::face_mais_proxima_curva(&p,alvo,max,|f|self.face_exposta_curva(malha,e,f).map_err(|_|super::upro_peca_universo::ErroPeca::Material)).map_err(|_|ErroPrimario::Capacidade)
    }
    #[cfg(feature="certificacao-numerica")]
    fn pose_ponta_contato(&self,upro:u64,li:crate::adam::pcrt::intervalo_causal::IntervaloInstante)
      ->Result<Option<(super::upro_peca_universo::PecaMaterialRef<'_>,Instante)>,ErroPrimario>{
        use super::upro_peca_universo::PecaMaterialRef;
        if !self.ramos.contains_key(&upro)||li.minimo>li.maximo{return Ok(None);}
        let mut possiveis=Vec::new();
        if let Some(a)=self.curva_ativa.get(&upro){possiveis.push((PecaMaterialRef::Inteira(a),li.minimo,false));}
        if let Some(a)=self.fracionarias_ativas.get(&upro){possiveis.push((PecaMaterialRef::Fracionaria(a),li.minimo,false));}
        if let Some(&(id,pose))=self.imoveis_curvos.get(&upro){
            let mut ps=self.pecas_materiais().filter(|a|a.identidade().0==id&&a.identidade().1==upro);
            let Some(p)=ps.next()else{return Err(ErroPrimario::Identidade);};
            if ps.next().is_some(){return Err(ErroPrimario::Identidade);}
            possiveis.push((p,pose,true));
        }
        if possiveis.len()!=1{return Ok(None);}
        let (peca,pose,imovel)=possiveis.pop().unwrap();
        let (_,u,_,_)=peca.identidade();
        if u!=upro||pose>li.minimo||pose<peca.inicio().map_err(|_|ErroPrimario::Causalidade)?||
            pose>peca.fim().map_err(|_|ErroPrimario::Causalidade)?{return Ok(None);}
        if !imovel&&(li.minimo!=li.maximo||pose>=peca.fim().map_err(|_|ErroPrimario::Causalidade)?){return Ok(None);}
        Ok(Some((peca,pose)))
    }
    /// Retorna prova de ausência somente quando TODAS as faces
    /// dentro da esfera foram excluídas; testemunho não é adesão.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn buscar_contato_ponta<F>(&self,upro:u64,li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,
      centro:Voxel,raio:u64,max:u64,mut material:F)->Result<Option<crate::adam::pcrt::disco_terminal::BuscaFace>,ErroPrimario>
    where F:FnMut(crate::adam::pcrt::dispersao::FaceMaterial)->crate::adam::pcrt::disco_terminal::Exposicao{
        use crate::adam::pcrt::disco_terminal::Exposicao;
        use super::upro_peca_universo::ErroPeca;
        let Some((peca,pose))=self.pose_ponta_contato(upro,li)?else{return Ok(None);};
        let Some(p)=peca.certificar(pose,192).map_err(|_|ErroPrimario::Capacidade)?else{return Ok(None);};
        let b=super::upro_busca_face_curva::face_mais_proxima_curva_limitada(&p,centro,u128::from(raio).pow(2),max,|f|{
            Ok(match self.certificar_face_ponta_contato(upro,li,f).map_err(|_|ErroPeca::Material)?{
                ResultadoFacePonta::Certificada(_)=>material(f),
                ResultadoFacePonta::Impedida=>Exposicao::Impedida,
                ResultadoFacePonta::Refinar=>Exposicao::Indeterminada,
            })
        }).map_err(|_|ErroPrimario::Capacidade)?;
        Ok(Some(b))
    }

    /// S658: verificar a face terminal da Upro SEM depender de
    /// uma incidência passando pela ponta. Uma geometria histórica
    /// qualquer não é a ponta ativa. Em intervalo não exato, só
    /// a pose imóvel certificada e matéria estável são elegíveis.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn certificar_face_ponta_contato(&self,upro:u64,
        li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,
        face:crate::adam::pcrt::dispersao::FaceMaterial)->Result<ResultadoFacePonta,ErroPrimario>{
        use super::upro_arco_certificado::MateriaArco;
        use ResultadoFacePonta::*;
        use crate::adam::pcrt::dispersao::FaceMaterial;
        if !self.ramos.contains_key(&upro)||li.minimo>li.maximo||FaceMaterial::nova(face.corpo,face.exterior).is_err(){return Ok(Impedida);}
        let Some((peca,pose))=self.pose_ponta_contato(upro,li)?else{return Ok(Refinar);};
        let (id,_,ramo,_)=peca.identidade();
        if li.minimo<li.maximo{
            let a=face.corpo;let b=face.exterior;
            let c=crate::espaco::influencia::Caixa::nova(Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)),Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z))).map_err(|_|ErroPrimario::Capacidade)?;
            if !self.material_estavel_em_caixa(c,li.minimo,li.maximo)?{return Ok(Refinar);}
        }
        for bits in [96,192,384]{
            let Some(p)=peca.certificar(pose,bits).map_err(|_|ErroPrimario::Capacidade)?else{return Ok(Refinar);};
            match p.face_terminal(face.corpo,face.exterior).map_err(|_|ErroPrimario::Capacidade)?{
                MateriaArco::Fora=>return Ok(Impedida),
                MateriaArco::Refinar=>continue,
                MateriaArco::Dentro=>{
                    let c=self.material_historico_misto(face.corpo,li.minimo)?;
                    let e=self.material_historico_misto(face.exterior,li.minimo)?;
                    if !e.certos.is_empty()||c.certos.iter().any(|r|r.upro!=upro||r.ramo!=ramo){return Ok(Impedida);}
                    if !c.refinar.is_empty()||!e.refinar.is_empty(){return Ok(Refinar);}
                    if !c.certos.iter().any(|r|r.upro==upro&&r.ramo==ramo){return Ok(Impedida);}
                    return Ok(Certificada(ReferenciaMaterialUpro{id,upro,ramo}));
                }
            }
        }
        Ok(Refinar)
    }

    /// S319: exposição de uma face candidata no quantum efetivo.
    /// O corpo pode ser voxel do cilindro anterior: cap não exige
    /// centro inteiro na pose analítica. A face só existe se o
    /// corpo é da Upro e o exterior não possui matéria real.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn face_exposta_curva(&self,malha:&MalhaRegionalIndexada,e:IncidenciaNaPontaCurva,face:crate::adam::pcrt::dispersao::FaceMaterial)->Result<crate::adam::pcrt::disco_terminal::Exposicao,ErroPrimario>{
        use crate::adam::pcrt::disco_terminal::Exposicao;
        use super::upro_arco_certificado::MateriaArco;
        let a=self.pecas_materiais().find(|a|a.identidade().0==e.peca&&a.identidade().1==e.upro).ok_or(ErroPrimario::Identidade)?;
        if e.pose_em>e.instante||e.pose_em.femtossegundos().checked_sub(a.inicio().map_err(|_|ErroPrimario::Causalidade)?.femtossegundos())!=Some(e.elapsed)||e.pose_em>a.fim().map_err(|_|ErroPrimario::Causalidade)?{return Err(ErroPrimario::Causalidade);}
        for bits in [96,192,384]{
            let p=a.certificar(e.pose_em,bits).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
            match p.face_terminal(face.corpo,face.exterior).map_err(|_|ErroPrimario::Capacidade)?{
                MateriaArco::Fora=>return Ok(Exposicao::Impedida),
                MateriaArco::Refinar=>continue,
                MateriaArco::Dentro=>{
                    let corpo=self.material_historico_misto(face.corpo,e.instante)?;
                    let ext=self.material_historico_misto(face.exterior,e.instante)?;
                    let u=malha.material_local(face.exterior).map_err(|_|ErroPrimario::Capacidade)?;
                    if !ext.certos.is_empty()||!u.certos.is_empty(){return Ok(Exposicao::Impedida);}
                    if !corpo.certos.iter().any(|x|x.upro==e.upro){
                        if corpo.refinar.iter().any(|x|x.upro==e.upro){return Ok(Exposicao::Indeterminada);}
                        return Ok(Exposicao::Impedida);
                    }
                    if !corpo.refinar.is_empty()||!ext.refinar.is_empty()||!u.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                    return Ok(Exposicao::Livre);
                }
            }
        }
        Ok(Exposicao::Indeterminada)
    }
    #[cfg(all(test,feature="certificacao-numerica"))]
    pub(super) fn inserir_controle_incidencia_curva(&mut self,upro:u64,t:Instante)->Result<(),ErroPrimario>{
        let r=self.ramos.get_mut(&upro).ok_or(ErroPrimario::Identidade)?;
        let d=r.cpro.atraso_com(&qs(r.con),crate::espaco::influencia::VelocidadeLimite::CONDUCAO_UPRO).map_err(|_|ErroPrimario::Capacidade)?.duracao.femtossegundos();
        let fonte=Instante::de_femtossegundos(t.femtossegundos().checked_sub(d).and_then(|x|x.checked_add(FS_PM_BASAL/2)).ok_or(ErroPrimario::Capacidade)?);
        let i=IncidenciaCpro{origem:r.origem,ordinal:1_000_000_000,fonte,magnitude:1};
        if r.em_voo.insert(i.ordinal,i).is_some(){return Err(ErroPrimario::Identidade);}
        Ok(())
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn tem_curva(&self,upro:u64)->bool{self.bases_fracionarias.contains_key(&upro)||self.curva_ativa.contains_key(&upro)||self.curvas.iter().any(|a|a.identidade().1==upro)}
    /// S312 primeiro arco no motor real, apenas quando todo horizonte
    /// está provado: sem outra fronteira/evento antes do fim e sem
    /// encontro de incidência durante ele. Não congelar eventos.
    /// Não guarda futura promessa de livre; certifica matéria atual
    /// e limita avanço a 1pm. Outros passos ainda exigem nova preparação.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_primeira_curva(&mut self,malha:&MalhaRegionalIndexada,upro:u64,t:Instante,sonda:super::upro_tateamento::Sonda,tat:super::upro_tateamento::Tateador,eixos:[(usize,i8);3])->Result<(Instante,Vec<IncidenciaNaPontaCurva>),ErroPrimario>{
        if self.tem_estado_fracionario(){return Err(ErroPrimario::Causalidade);}
        use super::{upro_tateamento::EscalaAngular,upro_arco_certificado::{ArcoMaterialCert,teto_curvatura},
            upro_guarda_curva::{PlanoEixos,GuardaCurva,curva_contra_ustr,curva_contra_cilindro},
            upro_pose_curva::{TrajetoAnalitico,QuadroCurvo,PassoPose},upro_arco_universo::ArcoUniverso,
            upro_encontro_curvo::{encontro_curvo,EncontroCurvo}};
        use crate::espaco::influencia::Caixa;
        if !self.modo_curva||self.tem_curva(upro)||sonda.grau==0||sonda.lado.is_none(){return Err(ErroPrimario::Causalidade);}
        let fim=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).ok_or(ErroPrimario::Capacidade)?;
        if self.mapa.proxima_fronteira().is_some_and(|x|x<=fim){return Err(ErroPrimario::Causalidade);}
        let r=self.ramos.get(&upro).ok_or(ErroPrimario::Identidade)?;
        if r.plano.is_some()||r.pendente!=Some(PendentePrimario::CurvaNecessaria){return Err(ErroPrimario::Causalidade);}
        let p=r.ponta;let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).map_err(|_|ErroPrimario::Capacidade)?;
        if sonda.grau>teto_curvatura(esc,0,e).map_err(|_|ErroPrimario::Capacidade)?{return Err(ErroPrimario::Causalidade);}
        let a=ArcoMaterialCert::novo(esc,0,sonda.grau,e,FS_PM_BASAL,FS_PM_BASAL,128).map_err(|_|ErroPrimario::Capacidade)?;
        let plano=PlanoEixos::novo(p,eixos).map_err(|_|ErroPrimario::Capacidade)?;
        let (g,_,_)=curva_contra_ustr(&a,&plano,e,malha,r.origem.utrd,1_000_000).map_err(|_|ErroPrimario::Capacidade)?;
        if g!=GuardaCurva::Livre{return Err(ErroPrimario::Causalidade);}
        // Consultar prefixos que já estarão fisicamente presentes
        // no fim, para prova de separação conservadora durante TODO
        // o arco. Nenhuma outra fronteira pode ocorrer até esse fim.
        let raio=i64::try_from(crate::medidas::raiz_inteira_teto(e.raio2_pm2())).map_err(|_|ErroPrimario::Capacidade)?+1;
        let cx=Caixa::nova(p.deslocar(-raio,-raio,-raio).ok_or(ErroPrimario::Capacidade)?,p.deslocar(raio,raio,raio).ok_or(ErroPrimario::Capacidade)?).map_err(|_|ErroPrimario::Capacidade)?;
        for b in self.mapa.segmentos_historicos_em_caixa(cx,fim).map_err(ErroPrimario::Ativos)?{
            if curva_contra_cilindro(&a,&plano,e,b.trecho,1_000_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Err(ErroPrimario::Causalidade);}
        }
        let encontros=Self::calcular_encontros_curvos(r,upro,self.proximo_id,t)?;
        let mut base=[[0i64;3];3];for (j,&(k,s)) in eixos.iter().enumerate(){base[j][k]=i64::from(s);}
        if base[0]!=r.preferencia{return Err(ErroPrimario::Causalidade);}
        let quadro=QuadroCurvo::de_eixos(base).map_err(|_|ErroPrimario::Capacidade)?;
        let traj=TrajetoAnalitico::novo(p,esc,e);
        let id=self.proximo_id;
        let arco=ArcoUniverso::novo(id,upro,0,t,traj,PassoPose{quadro,k0:0,k1:sonda.grau,pm:1}).map_err(|_|ErroPrimario::Capacidade)?;
        if arco.fim().map_err(|_|ErroPrimario::Capacidade)?!=fim{return Err(ErroPrimario::Causalidade);}
        let a=super::upro_peca_universo::PecaUniverso::Arco(arco);
        let peca=a.certificar(fim,192).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
        // Prova negativa contra cilindros planejados completos.
        // Não tratar reserva futura como obstáculo físico atual.
        for b in self.mapa.prospectivos_em_caixa(cx).map_err(ErroPrimario::Ativos)?{
            if super::upro_peca_universo::contra_cilindro(&peca,b.trecho,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Err(ErroPrimario::Causalidade);}
        }
        // Qualquer peça de outra origem (histórica ou em voo)
        // continua matéria real. A futura simultaneidade só é
        // admitida pelo lote conjunto, não por inserção sequencial.
        if self.curva_ativa.values().any(|b|b.fim().ok().is_some_and(|f|f<=fim)){return Err(ErroPrimario::Causalidade);}
        for b in self.curvas.iter().chain(self.curva_ativa.values()){
            if super::upro_peca_universo::contra_peca(&a,b,fim,192,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre||
               super::upro_peca_universo::contra_peca(b,&a,fim,192,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Err(ErroPrimario::Causalidade);}
        }
        let mut ver=tat;ver.confirmar_avanco(sonda).map_err(|_|ErroPrimario::Causalidade)?;
        // Publicar só depois das GUARDAS. O primeiro novo voxel
        // será consultável no prefixo real, não já no início.
        self.proximo_id=id.checked_add(1).ok_or(ErroPrimario::Capacidade)?;
        let r=self.ramos.get_mut(&upro).unwrap();r.pendente=None;r.previsoes.clear();r.epoca=t;r.cre=[0;3];
        self.tateador.insert(upro,tat);self.sonda_ativa.insert(upro,sonda);
        for e in &encontros{self.previsoes_curvas.insert((e.upro,e.incidencia.ordinal),*e);}
        self.curva_ativa.insert(upro,a);Ok((fim,encontros))
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn prever_encontros_curvos_ativos(&mut self,u:u64,agora:Instante)->Result<Vec<IncidenciaNaPontaCurva>,ErroPrimario>{
        if let Some(a)=self.fracionarias_ativas.get(&u){
            use super::upro_encontro_curvo::{encontro_fracionario,EncontroCurvo};
            let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
            let con=r.cpro.com_prefixo(&qs(*self.bases_fracionarias.get(&u).ok_or(ErroPrimario::Identidade)?));
            let inicio=a.inicio().map_err(|_|ErroPrimario::Causalidade)?;
            let dur=a.fim().map_err(|_|ErroPrimario::Causalidade)?.femtossegundos()-inicio.femtossegundos();
            let mut ret=vec![];
            for &i in r.em_voo.values(){
                if let EncontroCurvo::Disco{instante,elapsed}=encontro_fracionario(&con,a.prefixo().crescimento_fs(),inicio,i.fonte,dur,FS_PM_BASAL).map_err(|_|ErroPrimario::Causalidade)?{
                    if instante<agora{return Err(ErroPrimario::Causalidade);}
                    let e=IncidenciaNaPontaCurva{upro:u,peca:a.identidade().0,incidencia:i,instante,pose_em:instante,elapsed};
                    if !self.previsao_curva_atual(e){ret.push(e);}
                }
            }
            for &e in &ret{self.previsoes_curvas.insert((u,e.incidencia.ordinal),e);}return Ok(ret);
        }
        let Some(a)=self.curva_ativa.get(&u)else{return Ok(vec![]);};
        let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
        let t=a.inicio().map_err(|_|ErroPrimario::Causalidade)?;
        let mut ret=vec![];
        for e in Self::calcular_encontros_curvos(r,u,a.identidade().0,t)?{
            if e.instante<agora{return Err(ErroPrimario::Causalidade);}
            if self.previsoes_curvas.get(&(u,e.incidencia.ordinal))!=Some(&e){self.previsoes_curvas.insert((u,e.incidencia.ordinal),e);ret.push(e);}
        }Ok(ret)
    }
    #[cfg(all(test,feature="certificacao-numerica"))]
    pub(super) fn controle_incidencia_saida(&self,u:u64,agora:Instante)->Result<EncontroPonta,ErroPrimario>{
        let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
        let d=r.cpro.atraso_com(&[],crate::espaco::influencia::VelocidadeLimite::CONDUCAO_UPRO).map_err(|_|ErroPrimario::Capacidade)?.duracao.femtossegundos();
        let fonte=Instante::de_femtossegundos(agora.femtossegundos().checked_sub(d).ok_or(ErroPrimario::Capacidade)?);
        Ok(EncontroPonta{incidencia:IncidenciaCpro{origem:r.origem,ordinal:1_000_000_001,fonte,magnitude:1},instante:agora,lugar:LugarPonta::NaSaidaCpro})
    }
    #[cfg(all(test,feature="certificacao-numerica"))]
    pub(super) fn voo_controle_preservado(&self,u:u64)->bool{self.ramos.get(&u).is_some_and(|r|r.em_voo.contains_key(&1_000_000_001))}
    /// SemPasso por Ustr estática é não crescimento LOCAL, não
    /// desligamento do universo. Até mudança material, preserva o
    /// último disco, o comprimento e todas as incidências em voo.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn habilitar_imobilidade_curva(&mut self){self.imobilidade_curva_ativa=true;}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn imovel_curvo(&self,u:u64)->bool{self.imoveis_curvos.contains_key(&u)}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn prever_encontros_imoveis(&mut self,u:u64,t:Instante)->Result<Vec<IncidenciaNaPontaCurva>,ErroPrimario>{
        let Some(&(id,pose_em))=self.imoveis_curvos.get(&u)else{return Ok(vec![]);};
        let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
        let a=self.curvas.iter().find(|a|a.identidade().0==id&&a.identidade().1==u).ok_or(ErroPrimario::Identidade)?;
        let elapsed=pose_em.femtossegundos().checked_sub(a.inicio().map_err(|_|ErroPrimario::Causalidade)?.femtossegundos()).ok_or(ErroPrimario::Causalidade)?;
        let d=r.cpro.atraso_com(&qs(r.con),crate::espaco::influencia::VelocidadeLimite::CONDUCAO_UPRO).map_err(|_|ErroPrimario::Capacidade)?.duracao;
        let mut ret=vec![];
        for &i in r.em_voo.values(){
            let instante=i.fonte.somar(d).ok_or(ErroPrimario::Capacidade)?;
            if instante<t{return Err(ErroPrimario::Causalidade);}
            let e=IncidenciaNaPontaCurva{upro:u,peca:id,incidencia:i,instante,pose_em,elapsed};
            if self.previsoes_curvas.get(&(u,i.ordinal))!=Some(&e){self.previsoes_curvas.insert((u,i.ordinal),e);ret.push(e);}
        }
        ret.sort_by_key(|x|(x.instante,x.incidencia.ordinal));Ok(ret)
    }
    /// Fronteira já admitida de curva, sem nascimento/replano
    /// de cilindro na mesma data. Outra ponta pode atravessá-la
    /// se seus prefixos independentes foram guardados.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn fronteira_curva_conhecida(&self,t:Instante)->bool{
        !self.mapa.proxima_fronteira().is_some_and(|f|f<=t)&&(self.curva_ativa.values().any(|a|a.fim().ok()==Some(t))||self.fracionarias_ativas.values().any(|a|a.fim().ok()==Some(t)))
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn grau_curvo(&self,u:u64)->Option<u64>{
        if self.bases_fracionarias.contains_key(&u){
            return self.fracionarias.iter().rev().find(|a|a.identidade().1==u)?.trajeto_ao_fim().ok()?.passos().last()?.fim.grau_exato();
        }
        self.tateador.get(&u).map(|x|x.estado().grau)
    }
    /// S333: várias pontas reais já analíticas no mesmo quantum.
    /// Preparar todas antes de publicar. Recuperar k=0 NÃO
    /// arredonda a pose fracionária de volta à antiga âncora.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn preparar_lote_pendentes_curvos(&self,malha:&MalhaRegionalIndexada,t:Instante)->Result<Option<Vec<super::upro_lote_curvo::PropostaLoteCurvo>>,ErroPrimario>{
        if self.tem_estado_fracionario(){return Ok(None);}
        use super::{upro_lote_curvo::{EstadoSonda,LoteCurvo,resolver_lote_curvo},
            upro_peca_universo::{PecaUniverso,ErroPeca,contra_peca,contra_cilindro,contra_ustr},
            upro_arco_certificado::teto_curvatura,upro_pose_curva::{PassoPose,QuadroCurvo},upro_guarda_curva::GuardaCurva,
            upro_direcao_local::sorteio_reprodutivel};
        use crate::espaco::influencia::Caixa;
        let fim=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).ok_or(ErroPrimario::Capacidade)?;
        if self.mapa.proxima_fronteira().is_some_and(|x|x<=fim)||self.curva_ativa.values().any(|x|x.fim().ok().is_some_and(|f|f<=t)){return Ok(None);}
        let pd=self.pendentes();if pd.is_empty()||pd.iter().any(|x|x.1!=PendentePrimario::CurvaNecessaria){return Ok(None);}
        let mut est=BTreeMap::new();let mut dados=BTreeMap::new();
        use super::{upro_tateamento::{Tateador,EscalaAngular},upro_pose_curva::TrajetoAnalitico,upro_peca_universo::{primeiro_conflito,ConflitoTemporal}};
        let mut retas_iniciais=vec![];let mut contatos=BTreeMap::<u64,Voxel>::new();
        // Provar primeiro conflitos das preferências retilíneas
        // simultâneas. Esse testemunho inicial pode escolher o lado
        // antes de testar qualquer alternativa, não por seu sucesso.
        for (idx,(u,_)) in pd.iter().copied().enumerate(){
            if self.tem_curva(u){continue;}
            let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
            let sg=r.preferencia[1];if r.preferencia!=[0,sg,0]||sg.abs()!=1{return Ok(None);}
            let q=QuadroCurvo::de_eixos([[0,sg,0],[1,0,0],[0,0,1]]).map_err(|_|ErroPrimario::Capacidade)?;
            let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).map_err(|_|ErroPrimario::Capacidade)?;
            let id=self.proximo_id.checked_add(u64::try_from(idx).map_err(|_|ErroPrimario::Capacidade)?).ok_or(ErroPrimario::Capacidade)?;
            let a=PecaUniverso::nova(id,u,0,t,TrajetoAnalitico::novo(r.ponta,esc,e),PassoPose{quadro:q,k0:0,k1:0,pm:1}).map_err(|_|ErroPrimario::Capacidade)?;
            retas_iniciais.push(a);
        }
        for i in 0..retas_iniciais.len(){for j in i+1..retas_iniciais.len(){
            let(a,b)=(&retas_iniciais[i],&retas_iniciais[j]);
            if let ConflitoTemporal::Colisao{voxel,..}=primeiro_conflito(a,b,fim,100_000).map_err(|_|ErroPrimario::Capacidade)?{
                for u in [a.identidade().1,b.identidade().1]{contatos.entry(u).or_insert(voxel);}
            }
        }}
        for (idx,(u,_)) in pd.into_iter().enumerate(){
            let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
            let anterior=self.curvas.iter().rev().find(|a|a.identidade().1==u);
            let (trajet,epoca,tat,mut quadro)=if let Some(a)=anterior{
                if a.fim().map_err(|_|ErroPrimario::Causalidade)?!=t{return Ok(None);}
                let traj=a.trajeto_ao_fim().map_err(|_|ErroPrimario::Causalidade)?;
                let q=traj.passos().last().ok_or(ErroPrimario::Identidade)?.quadro.clone();
                (traj,a.identidade().3,*self.tateador.get(&u).ok_or(ErroPrimario::Identidade)?,q)
            }else{
                let sg=r.preferencia[1];if r.preferencia!=[0,sg,0]||sg.abs()!=1{return Ok(None);}
                let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).map_err(|_|ErroPrimario::Capacidade)?;
                let q=QuadroCurvo::de_eixos([[0,sg,0],[1,0,0],[0,0,1]]).map_err(|_|ErroPrimario::Capacidade)?;
                (TrajetoAnalitico::novo(r.ponta,esc,e),t,Tateador::novo(esc),q)
            };
            let st=tat.estado();let teto=teto_curvatura(trajet.escala(),st.grau,trajet.espessura()).map_err(|_|ErroPrimario::Capacidade)?;
            let lado=if let Some(l)=st.lado{l}else{
                let mut chave=r.chave;chave.decisao=chave.decisao.checked_add(u64::try_from(trajet.comprimento_pm()).map_err(|_|ErroPrimario::Capacidade)?).ok_or(ErroPrimario::Capacidade)?;
                let (mut k,_)=sorteio_reprodutivel(chave,4).map_err(ErroPrimario::Direcao)?;
                if anterior.is_none(){
                    if let Some(&v)=contatos.get(&u){
                        let dx=i128::from(v.x)-i128::from(r.ponta.x);let dz=i128::from(v.z)-i128::from(r.ponta.z);
                        // Em contato de duas propostas, afastar o
                        // setor transversal dominante, fixando lado.
                        if dx.abs()>dz.abs(){k=if dx>0{1}else{0};}
                        else if dz.abs()>dx.abs(){k=if dz>0{3}else{2};}
                    }
                }
                let sg=r.preferencia[1];if r.preferencia!=[0,sg,0]||sg.abs()!=1{return Ok(None);}
                let e=[[[0,sg,0],[1,0,0],[0,0,1]],[[0,sg,0],[-1,0,0],[0,0,1]],[[0,sg,0],[0,0,1],[1,0,0]],[[0,sg,0],[0,0,-1],[1,0,0]]];
                quadro=QuadroCurvo::de_eixos(e[k]).map_err(|_|ErroPrimario::Capacidade)?;k as u64
            };
            let id=self.proximo_id.checked_add(u64::try_from(idx).map_err(|_|ErroPrimario::Capacidade)?).ok_or(ErroPrimario::Capacidade)?;
            est.insert(u,EstadoSonda{tat,teto,lado_inicial:lado});dados.insert(u,(id,epoca,trajet,quadro,st.grau,r.origem.utrd));
        }
        let res=resolver_lote_curvo(est,t,100_000,|u,s|{
            let(id,epoca,traj,q,k0,lado)=dados.get(&u).ok_or(ErroPeca::Geometria)?;
            let a=PecaUniverso::nova(*id,u,0,*epoca,traj.clone(),PassoPose{quadro:q.clone(),k0:*k0,k1:s.grau,pm:1})?;
            let p=a.certificar(fim,192)?.ok_or(ErroPeca::Tempo)?;
            let cls=|g|match g{GuardaCurva::Livre=>Permissao::Livre,GuardaCurva::Colisao{..}=>Permissao::Impedida,GuardaCurva::Indeterminada=>Permissao::Indeterminada};
            let(g,_n,_)=contra_ustr(&p,malha,*lado,100_000)?;if g!=GuardaCurva::Livre{return Ok((cls(g),None));}
            let(l,h)=p.limites();let cx=Caixa::nova(l,h).map_err(|_|ErroPeca::Capacidade)?;
            for b in self.mapa.segmentos_historicos_em_caixa(cx,fim).map_err(|_|ErroPeca::Material)?{
                let(g,_)=contra_cilindro(&p,b.trecho,100_000)?;if g!=GuardaCurva::Livre{return Ok((cls(g),None));}
            }
            for b in self.mapa.prospectivos_em_caixa(cx).map_err(|_|ErroPeca::Material)?{
                if contra_cilindro(&p,b.trecho,100_000)?.0!=GuardaCurva::Livre{return Ok((Permissao::Indeterminada,None));}
            }
            for b in &self.curvas{
                let(g,_)=contra_peca(&a,b,fim,192,100_000)?;if g!=GuardaCurva::Livre{return Ok((cls(g),None));}
            }
            use super::upro_peca_universo::{guardar_contra_ativa,GuardaAssincrona};
            for b in self.curva_ativa.values(){
                match guardar_contra_ativa(&a,b,t,fim,100_000)?{
                    GuardaAssincrona::Livre=>{},
                    GuardaAssincrona::ObstaculoExistente{..}=>return Ok((Permissao::Impedida,None)),
                    // Não jogar a responsabilidade na ponta que
                    // propôs depois. Falta transação de prefixo
                    // parcial com reavaliação das duas.
                    GuardaAssincrona::Concorrencia{..}|GuardaAssincrona::Refinar=>return Ok((Permissao::Indeterminada,None)),
                }
            }
            Ok((Permissao::Livre,Some(a)))
        }).map_err(|_|ErroPrimario::Capacidade)?;
        match res{
            LoteCurvo::Pronto{propostas,rejeicoes}=>{
                #[cfg(test)] println!("S333 lote pendente preparado {} propostas, {} conflitos conjuntos",propostas.len(),rejeicoes.len());
                Ok(Some(propostas))
            },
            LoteCurvo::Pendente{..}=>Ok(None)
        }
    }
    /// S349: descobrir, não impor, competição futura no planejador.
    /// Escopo inicial: uma primeira reta axial já ativa, uma
    /// primeira ponta axial pendente. A nova reta tem de estar
    /// livre contra todo obstáculo EXISTENTE; a primeira colisão
    /// prospectiva entre ambas é o motivo da reavaliação dupla.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn descobrir_reavaliacao_dupla(&self,malha:&MalhaRegionalIndexada,t:Instante)
        ->Result<Option<(u64,super::upro_peca_universo::PecaUniverso,super::upro_peca_universo::PecaFracionaria,super::upro_peca_universo::PecaFracionaria)>,ErroPrimario>{
        use super::{upro_peca_universo::{PecaUniverso,PecaFracionaria,guardar_contra_ativa,GuardaAssincrona,contra_peca,contra_ustr,contra_cilindro},
            upro_pose_curva::{QuadroCurvo,TrajetoAnalitico,PassoPose,PassoAngular},upro_arco_certificado::AnguloAnalitico,
            upro_tateamento::EscalaAngular,upro_guarda_curva::GuardaCurva,upro_direcao_local::sorteio_reprodutivel};
        use crate::espaco::influencia::Caixa;
        if self.tem_estado_fracionario()||self.curva_ativa.len()!=1{return Ok(None);}
        let pd=self.pendentes();if pd.len()!=1||pd[0].1!=PendentePrimario::CurvaNecessaria{return Ok(None);}
        let (&u,a)=self.curva_ativa.iter().next().ok_or(ErroPrimario::Identidade)?;
        let v=pd[0].0;if u==v||self.tem_curva(v)||a.inicio().map_err(|_|ErroPrimario::Causalidade)?>=t||a.fim().map_err(|_|ErroPrimario::Causalidade)?<=t{return Ok(None);}
        let ra=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;let rb=self.ramos.get(&v).ok_or(ErroPrimario::Identidade)?;
        if a.prefixo().comprimento_pm()!=0||a.prefixo().origem()!=ra.ponta{return Ok(None);}
        let full=a.trajeto_ao_fim().map_err(|_|ErroPrimario::Capacidade)?;
        let pa=full.passos().last().ok_or(ErroPrimario::Identidade)?;
        if pa.k0!=0||pa.k1!=0{return Ok(None);}
        let sa=ra.preferencia[1];let sb=rb.preferencia[1];
        if ra.preferencia!=[0,sa,0]||rb.preferencia!=[0,sb,0]||sa.abs()!=1||sb.abs()!=1{return Ok(None);}
        let ta=pa.quadro.tangente(full.escala(),0).map_err(|_|ErroPrimario::Capacidade)?;
        if !(0..3).all(|i|ta[i]==ra.preferencia[i]){return Ok(None);}
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).map_err(|_|ErroPrimario::Capacidade)?;
        let quadro=|sg:i64,k:usize|->Result<QuadroCurvo,ErroPrimario>{
            let e=[[[0,sg,0],[1,0,0],[0,0,1]],[[0,sg,0],[-1,0,0],[0,0,1]],[[0,sg,0],[0,0,1],[1,0,0]],[[0,sg,0],[0,0,-1],[1,0,0]]];
            QuadroCurvo::de_eixos(e[k]).map_err(|_|ErroPrimario::Capacidade)
        };
        let bid=self.proximo_id;
        let b=PecaUniverso::nova(bid,v,0,t,TrajetoAnalitico::novo(rb.ponta,esc,e),PassoPose{quadro:quadro(sb,0)?,k0:0,k1:0,pm:1}).map_err(|_|ErroPrimario::Capacidade)?;
        let fim=b.fim().map_err(|_|ErroPrimario::Causalidade)?;
        if self.mapa.proxima_fronteira().is_some_and(|x|x<=fim){return Ok(None);}
        // Não mover A porque uma proposta B que já esbarra
        // em outro obstáculo existente jamais chegaria ao conflito.
        let mat=b.certificar(fim,192).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
        if contra_ustr(&mat,malha,rb.origem.utrd,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Ok(None);}
        let(l,h)=mat.limites();let cx=Caixa::nova(l,h).map_err(|_|ErroPrimario::Capacidade)?;
        for x in self.mapa.segmentos_historicos_em_caixa(cx,fim).map_err(ErroPrimario::Ativos)?.into_iter().chain(self.mapa.prospectivos_em_caixa(cx).map_err(ErroPrimario::Ativos)?){
            if contra_cilindro(&mat,x.trecho,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Ok(None);}
        }
        for x in &self.curvas{
            if contra_peca(&b,x,fim,192,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Ok(None);}
        }
        let GuardaAssincrona::Concorrencia{primeiro,voxel}=guardar_contra_ativa(&b,a,t,fim,100_000).map_err(|_|ErroPrimario::Capacidade)?else{return Ok(None);};
        if primeiro<=t{return Ok(None);}
        // O voxel testemunha a direção transversal do obstáculo
        // em relação a cada ponta. Nessas retas axiais, x e z da
        // âncora são exatamente x e z da ponta, mesmo em meio pm.
        let lateral=|r:&RamoPrimario|->Result<usize,ErroPrimario>{
            let dx=i128::from(voxel.x)-i128::from(r.ponta.x);let dz=i128::from(voxel.z)-i128::from(r.ponta.z);
            if dx.abs()>dz.abs(){return Ok(if dx>0{1}else{0});}
            if dz.abs()>dx.abs(){return Ok(if dz>0{3}else{2});}
            Ok(sorteio_reprodutivel(r.chave,4).map_err(ErroPrimario::Direcao)?.0)
        };
        let af=PecaFracionaria::de_inteira(a).map_err(|_|ErroPrimario::Capacidade)?;
        let bf=PecaFracionaria::de_inteira(&b).map_err(|_|ErroPrimario::Capacidade)?;
        let clip=af.interromper(t).map_err(|_|ErroPrimario::Causalidade)?;
        let zero=AnguloAnalitico::grade(0);let um=AnguloAnalitico::grade(1);
        // Rejeição da sonda reta de AMBAS pelo mesmo testemunho.
        // Próxima tentativa é o menor incremento, não escolher
        // ângulos por resultado. Se ela não passar a transação
        // regional, parar neste escopo; não confundir incerteza
        // da prova com autorização para aumentar o desvio.
        let na=PecaFracionaria::nova(bid,u,0,a.identidade().3,clip.trajeto_ao_fim().map_err(|_|ErroPrimario::Capacidade)?,PassoAngular{quadro:quadro(sa,lateral(ra)?)?,inicio:zero.clone(),fim:um.clone(),fs:FS_PM_BASAL}).map_err(|_|ErroPrimario::Capacidade)?;
        let nb=PecaFracionaria::nova(bid.checked_add(1).ok_or(ErroPrimario::Capacidade)?,v,0,t,bf.prefixo().clone(),PassoAngular{quadro:quadro(sb,lateral(rb)?)?,inicio:zero,fim:um,fs:FS_PM_BASAL}).map_err(|_|ErroPrimario::Capacidade)?;
        #[cfg(test)] println!("S349 conflito prospectivo encontrado pelo planejador, quantum {:?}, voxel {:?}; ambas retas rejeitadas",primeiro,voxel);
        Ok(Some((u,b,na,nb)))
    }
    /// S346: primeiro estágio da transação em estado regional.
    /// Não basta o certificado do par: testar a matéria da malha,
    /// cilindros existentes/prospectivos, todas as demais peças
    /// e previsões causais. Nenhuma mutação no relógio ou corpos.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn preparar_reavaliacao_dupla(&self,malha:&MalhaRegionalIndexada,t:Instante,
        u:u64,b:&super::upro_peca_universo::PecaUniverso,
        na:super::upro_peca_universo::PecaFracionaria,nb:super::upro_peca_universo::PecaFracionaria)
        ->Result<Option<ReavaliacaoRegionalFracionaria>,ErroPrimario>{
        use super::{upro_peca_universo::{PecaFracionaria,PecaInterrompida,certificar_reavaliacao_fracionaria,contra_fracionaria_inteira,contra_fracionaria_interrompida,contra_ustr,contra_cilindro},
            upro_guarda_curva::GuardaCurva,upro_encontro_curvo::{encontro_fracionario,EncontroCurvo}};
        use crate::espaco::influencia::Caixa;
        let err=|_|ErroPrimario::Capacidade;
        let a=self.curva_ativa.get(&u).ok_or(ErroPrimario::Identidade)?;
        let (ia,_,_,_)=a.identidade();let (ib,v,ramo,_)=b.identidade();
        let ra=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
        let rb=self.ramos.get(&v).ok_or(ErroPrimario::Identidade)?;
        // Escopo inicial: uma nova ponta (sem trajeto curvo
        // anterior) e uma peça ativa. Não autorizar estado desconhecido.
        if self.tem_estado_fracionario()||self.curva_ativa.len()!=1||self.pendentes().iter().any(|(id,_)|*id!=v)||!self.modo_curva||u==v||ramo!=0||self.tem_curva(v)||ra.plano.is_some()||rb.plano.is_some()||
           rb.pendente!=Some(PendentePrimario::CurvaNecessaria)||b.prefixo().origem()!=rb.ponta||
           b.prefixo().comprimento_pm()!=0||b.prefixo().espessura()!=Espessura::inicial(){return Ok(None);}
        let (ida,_,_,_)=na.identidade();let (idb,_,_,_)=nb.identidade();
        let next=self.proximo_id.checked_add(1).ok_or(ErroPrimario::Capacidade)?;
        if ib!=self.proximo_id||ida==idb||[ida,idb].iter().any(|&id|id!=self.proximo_id&&id!=next){return Err(ErroPrimario::Identidade);}
        // Previsões já vencidas ou no quantum corrente têm de ser
        // consumidas na agenda antes de trocar a expressão da ponta.
        if self.previsoes_curvas.values().any(|e|(e.upro==u||e.upro==v)&&e.instante<=t){return Ok(None);}
        let af=PecaFracionaria::de_inteira(a).map_err(err)?;let bf=PecaFracionaria::de_inteira(b).map_err(err)?;
        let Some(dupla)=certificar_reavaliacao_fracionaria(&af,&bf,t,na,nb,100_000).map_err(err)?else{return Ok(None);};
        // A nova Upro ainda não tem curva: exigir a tangente
        // inicial física, sem depender de prefixo vazio.
        let full=dupla.b.trajeto_ao_fim().map_err(err)?;
        let passo=full.passos().first().ok_or(ErroPrimario::Identidade)?;
        if passo.inicio!=super::upro_arco_certificado::AnguloAnalitico::grade(0){return Ok(None);}
        let tg=passo.quadro.tangente(full.escala(),0).map_err(|_|ErroPrimario::Capacidade)?;
        if !(0..3).all(|i|tg[i]==rb.preferencia[i]){return Ok(None);}
        let corte=PecaInterrompida::nova(a.clone(),t).map_err(err)?;
        let fim=dupla.a.fim().map_err(err)?.max(dupla.b.fim().map_err(err)?);
        if self.mapa.proxima_fronteira().is_some_and(|f|f<=fim){return Ok(None);}
        let mut encontros=vec![];let mut bases=[[0;3];2];
        for (idx,(n,r,old)) in [(&dupla.a,ra,a.prefixo().comprimento_pm()),(&dupla.b,rb,0)].into_iter().enumerate(){
            let mat=n.certificar(fim,192).map_err(err)?.ok_or(ErroPrimario::Causalidade)?;
            if contra_ustr(&mat,malha,r.origem.utrd,100_000).map_err(err)?.0!=GuardaCurva::Livre{return Ok(None);}
            let(l,h)=mat.limites();let cx=Caixa::nova(l,h).map_err(|_|ErroPrimario::Capacidade)?;
            for x in self.mapa.segmentos_historicos_em_caixa(cx,fim).map_err(ErroPrimario::Ativos)?.into_iter().chain(self.mapa.prospectivos_em_caixa(cx).map_err(ErroPrimario::Ativos)?){
                if contra_cilindro(&mat,x.trecho,100_000).map_err(err)?.0!=GuardaCurva::Livre{return Ok(None);}
            }
            for x in self.curvas.iter().chain(self.curva_ativa.values()).filter(|x|x.identidade().0!=ia){
                if contra_fracionaria_inteira(n,x,fim,192,100_000).map_err(err)?.0!=GuardaCurva::Livre{return Ok(None);}
            }
            if contra_fracionaria_interrompida(n,&corte,fim,192,100_000).map_err(err)?.0!=GuardaCurva::Livre{return Ok(None);}
            let mut con=r.con;con[0]=con[0].checked_sub(u64::try_from(old).map_err(|_|ErroPrimario::Capacidade)?).ok_or(ErroPrimario::Causalidade)?;
            bases[idx]=con;
            let prefixo=r.cpro.com_prefixo(&qs(con));
            let dur=n.fim().map_err(err)?.femtossegundos()-t.femtossegundos();
            for &i in r.em_voo.values(){
                match encontro_fracionario(&prefixo,n.prefixo().crescimento_fs(),t,i.fonte,dur,FS_PM_BASAL).map_err(|_|ErroPrimario::Causalidade)?{
                    EncontroCurvo::Disco{instante,elapsed}=>{
                        if instante<=t{return Ok(None);}
                        encontros.push(IncidenciaNaPontaCurva{upro:n.identidade().1,peca:n.identidade().0,incidencia:i,instante,pose_em:instante,elapsed});
                    },
                    EncontroCurvo::Reavaliar{..}=>{},
                }
            }
        }
        encontros.sort_by_key(|e|(e.instante,e.upro,e.incidencia.ordinal));
        Ok(Some(ReavaliacaoRegionalFracionaria{corte,dupla,encontros,ids_substituidos:[ia,ib],bases,proximo:next.checked_add(1).ok_or(ErroPrimario::Capacidade)?}))
    }
    /// S348: próximo picômetro de cada ponta fracionária que
    /// chegou à fronteira. Mesmo quadro lateral enquanto desvia;
    /// primeiro tentar retornar à preferência, depois graus
    /// crescentes. Provar todo o material, não só a linha central.
    /// Caso de nova escolha lateral a partir de zero ou nova
    /// concorrência assíncrona fica explicitamente por integrar.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn preparar_continuacao_fracionaria(&self,malha:&MalhaRegionalIndexada,t:Instante)->Result<Option<ContinuacaoFracionaria>,ErroPrimario>{
        use super::{upro_peca_universo::{PecaFracionaria,contra_fracionaria,contra_fracionaria_inteira,contra_fracionaria_interrompida,contra_cilindro,contra_ustr,primeiro_conflito_fracionario,ConflitoTemporal},
            upro_arco_certificado::{AnguloAnalitico,teto_curvatura},upro_pose_curva::PassoAngular,upro_guarda_curva::GuardaCurva,
            upro_encontro_curvo::{encontro_fracionario,EncontroCurvo}};
        use crate::espaco::influencia::Caixa;
        let pd=self.pendentes();
        if pd.is_empty()||!self.fracionarias_ativas.is_empty()||!self.curva_ativa.is_empty()||pd.iter().any(|(u,p)|*p!=PendentePrimario::CurvaNecessaria||!self.bases_fracionarias.contains_key(u)){return Ok(None);}
        let fim=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).ok_or(ErroPrimario::Capacidade)?;
        if self.mapa.proxima_fronteira().is_some_and(|f|f<=fim){return Ok(None);}
        let total=u64::try_from(pd.len()).map_err(|_|ErroPrimario::Capacidade)?;
        let proximo=self.proximo_id.checked_add(total).ok_or(ErroPrimario::Capacidade)?;
        let mut est=BTreeMap::new();
        for (idx,(u,_)) in pd.into_iter().enumerate(){
            let a=self.fracionarias.iter().rev().find(|a|a.identidade().1==u).ok_or(ErroPrimario::Identidade)?;
            if a.fim().map_err(|_|ErroPrimario::Causalidade)?!=t||self.previsoes_curvas.keys().any(|(id,_)|*id==u){return Ok(None);}
            let traj=a.trajeto_ao_fim().map_err(|_|ErroPrimario::Capacidade)?;
            let p=traj.passos().last().ok_or(ErroPrimario::Identidade)?;
            let Some(k)=p.fim.grau_exato()else{return Ok(None);};
            let teto=teto_curvatura(traj.escala(),k,traj.espessura()).map_err(|_|ErroPrimario::Capacidade)?;
            let id=self.proximo_id.checked_add(u64::try_from(idx).map_err(|_|ErroPrimario::Capacidade)?).ok_or(ErroPrimario::Capacidade)?;
            est.insert(u,(id,a.identidade().3,traj.clone(),p.quadro.clone(),k,teto,k.saturating_sub(1)));
        }
        let mut propostas=BTreeMap::new();let mut regerar=est.keys().copied().collect::<std::collections::BTreeSet<_>>();
        loop{
            for u in std::mem::take(&mut regerar){
                let s=est.get_mut(&u).ok_or(ErroPrimario::Identidade)?;
                let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
                let mut aceito=None;
                for grau in s.6..=s.5{
                    // Ao recuperar zero, uma nova obstrução exige
                    // escolha lateral nova e guardada, não assumir
                    // que o plano lateral anterior serve.
                    if s.4==0&&grau>0{return Ok(None);}
                    let a=PecaFracionaria::nova(s.0,u,0,s.1,s.2.clone(),PassoAngular{quadro:s.3.clone(),inicio:AnguloAnalitico::grade(s.4),fim:AnguloAnalitico::grade(grau),fs:FS_PM_BASAL}).map_err(|_|ErroPrimario::Capacidade)?;
                    let mut classe=GuardaCurva::Indeterminada;
                    for bits in [96,192,384]{
                        let mat=a.certificar(fim,bits).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
                        let g=contra_ustr(&mat,malha,r.origem.utrd,100_000).map_err(|_|ErroPrimario::Capacidade)?.0;
                        if g!=GuardaCurva::Livre{classe=g;if matches!(g,GuardaCurva::Colisao{..}){break;}else{continue;}}
                        let(l,h)=mat.limites();let cx=Caixa::nova(l,h).map_err(|_|ErroPrimario::Capacidade)?;
                        let mut g=GuardaCurva::Livre;
                        for b in self.mapa.segmentos_historicos_em_caixa(cx,fim).map_err(ErroPrimario::Ativos)?.into_iter().chain(self.mapa.prospectivos_em_caixa(cx).map_err(ErroPrimario::Ativos)?){
                            g=contra_cilindro(&mat,b.trecho,100_000).map_err(|_|ErroPrimario::Capacidade)?.0;if g!=GuardaCurva::Livre{break;}
                        }
                        if g==GuardaCurva::Livre{for b in &self.curvas{
                            g=contra_fracionaria_inteira(&a,b,fim,bits,100_000).map_err(|_|ErroPrimario::Capacidade)?.0;if g!=GuardaCurva::Livre{break;}
                        }}
                        if g==GuardaCurva::Livre{for b in &self.interrompidas{
                            g=contra_fracionaria_interrompida(&a,b,fim,bits,100_000).map_err(|_|ErroPrimario::Capacidade)?.0;if g!=GuardaCurva::Livre{break;}
                        }}
                        if g==GuardaCurva::Livre{for b in &self.fracionarias{
                            g=contra_fracionaria(&a,b,fim,bits,100_000).map_err(|_|ErroPrimario::Capacidade)?.0;if g!=GuardaCurva::Livre{break;}
                        }}
                        classe=g;if g!=GuardaCurva::Indeterminada{break;}
                    }
                    match classe{
                        GuardaCurva::Livre=>{aceito=Some(a);s.6=grau;break;},
                        GuardaCurva::Colisao{..}=>{},
                        GuardaCurva::Indeterminada=>return Ok(None),
                    }
                }
                let Some(a)=aceito else{return Ok(None);};propostas.insert(u,a);
            }
            let ps=propostas.values().collect::<Vec<_>>();
            for i in 0..ps.len(){for j in i+1..ps.len(){
                match primeiro_conflito_fracionario(ps[i],ps[j],fim,100_000).map_err(|_|ErroPrimario::Capacidade)?{
                    ConflitoTemporal::LivreAte(f) if f==fim=>{},
                    ConflitoTemporal::Colisao{..}=>{regerar.insert(ps[i].identidade().1);regerar.insert(ps[j].identidade().1);},
                    _=>return Ok(None)
                }
            }}
            if regerar.is_empty(){break;}
            for u in &regerar{let s=est.get_mut(u).ok_or(ErroPrimario::Identidade)?;s.6=s.6.checked_add(1).ok_or(ErroPrimario::Capacidade)?;propostas.remove(u);}
        }
        let pecas=propostas.into_values().collect::<Vec<_>>();let mut encontros=vec![];
        for a in &pecas{
            let u=a.identidade().1;let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
            let con=r.cpro.com_prefixo(&qs(*self.bases_fracionarias.get(&u).ok_or(ErroPrimario::Identidade)?));
            for &i in r.em_voo.values(){
                match encontro_fracionario(&con,a.prefixo().crescimento_fs(),t,i.fonte,FS_PM_BASAL,FS_PM_BASAL).map_err(|_|ErroPrimario::Causalidade)?{
                    EncontroCurvo::Disco{instante,elapsed}=>{
                        if instante<=t{return Ok(None);}
                        encontros.push(IncidenciaNaPontaCurva{upro:u,peca:a.identidade().0,incidencia:i,instante,pose_em:instante,elapsed});
                    },EncontroCurvo::Reavaliar{..}=>{}
                }
            }
        }
        encontros.sort_by_key(|e|(e.instante,e.upro,e.incidencia.ordinal));
        Ok(Some(ContinuacaoFracionaria{pecas,encontros,fim,proximo}))
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn publicar_continuacao_fracionaria(&mut self,p:ContinuacaoFracionaria){
        self.proximo_id=p.proximo;
        for a in p.pecas{
            let u=a.identidade().1;let r=self.ramos.get_mut(&u).expect("ramo preparado");
            r.pendente=None;self.fracionarias_ativas.insert(u,a);
        }
        for e in p.encontros{self.previsoes_curvas.insert((e.upro,e.incidencia.ordinal),e);}
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn crescimento_fracionario_confirmado(&self,u:u64)->Option<u128>{
        self.fracionarias.iter().rev().find(|a|a.identidade().1==u)?.trajeto_ao_fim().ok().map(|t|t.crescimento_fs())
    }
    /// Consumir plano que acabou de ser preparado por &self e
    /// agendado atomicamente pelo Motor; nenhum cálculo falível
    /// entre publicar os novos eventos e trocar os prefixos.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn publicar_reavaliacao_dupla(&mut self,p:ReavaliacaoRegionalFracionaria){
        let u=p.dupla.a.identidade().1;let v=p.dupla.b.identidade().1;
        let a=self.curva_ativa.remove(&u).expect("plano da mesma transação");
        assert_eq!(a.identidade().0,p.ids_substituidos[0]);assert!(self.fracionarias_ativas.is_empty());
        self.interrompidas.push(p.corte);
        self.proximo_id=p.proximo;
        self.previsoes_curvas.retain(|(id,_),_|*id!=u&&*id!=v);
        for e in p.encontros{self.previsoes_curvas.insert((e.upro,e.incidencia.ordinal),e);}
        for (idx,a) in [p.dupla.a,p.dupla.b].into_iter().enumerate(){
            let id=a.identidade().1;let r=self.ramos.get_mut(&id).expect("ramo preparado");
            r.pendente=None;r.previsoes.clear();
            self.tateador.remove(&id);self.sonda_ativa.remove(&id);
            self.bases_fracionarias.insert(id,p.bases[idx]);self.fracionarias_ativas.insert(id,a);
        }
    }
    /// S330: transação do lote já preparado por tateadores. Todas
    /// as sondas devem ser livres, inclusive entre si. Não confundir
    /// aceitação da proposta com material confirmado no fim.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_lote_curvo(&mut self,malha:&MalhaRegionalIndexada,t:Instante,mut ps:Vec<super::upro_lote_curvo::PropostaLoteCurvo>)->Result<Option<(Instante,Vec<IncidenciaNaPontaCurva>)>,ErroPrimario>{
        if self.tem_estado_fracionario(){return Ok(None);}
        use super::{upro_peca_universo::{contra_peca,contra_cilindro,contra_ustr,primeiro_conflito,ConflitoTemporal},upro_guarda_curva::GuardaCurva};
        use crate::espaco::influencia::Caixa;
        if !self.modo_curva||ps.is_empty(){return Err(ErroPrimario::Causalidade);}
        let fim=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).ok_or(ErroPrimario::Capacidade)?;
        if self.mapa.proxima_fronteira().is_some_and(|x|x<=fim)||self.curva_ativa.values().any(|x|x.fim().ok().is_some_and(|f|f<=t)){return Ok(None);}
        ps.sort_by_key(|p|p.upro);
        let mut ids=std::collections::BTreeSet::new();let mut us=std::collections::BTreeSet::new();let mut encontros=vec![];
        let total=u64::try_from(ps.len()).map_err(|_|ErroPrimario::Capacidade)?;
        let proximo=self.proximo_id.checked_add(total).ok_or(ErroPrimario::Capacidade)?;
        for p in &ps{
            let(id,u,ramo,_)=p.peca.identidade();
            if u!=p.upro||ramo!=0||id<self.proximo_id||id>=proximo||!ids.insert(id)||!us.insert(u)||self.curva_ativa.contains_key(&u){return Err(ErroPrimario::Identidade);}
            if p.peca.inicio().map_err(|_|ErroPrimario::Causalidade)?!=t||p.peca.fim().map_err(|_|ErroPrimario::Causalidade)?!=fim{return Err(ErroPrimario::Causalidade);}
            let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
            if r.pendente!=Some(PendentePrimario::CurvaNecessaria)||r.plano.is_some(){return Err(ErroPrimario::Causalidade);}
            let old=self.curvas.iter().rev().find(|a|a.identidade().1==u);
            if let Some(old)=old{
                if old.trajeto_ao_fim().map_err(|_|ErroPrimario::Causalidade)?!=*p.peca.prefixo()||old.fim().map_err(|_|ErroPrimario::Causalidade)?!=t{return Err(ErroPrimario::Causalidade);}
            }else{
                if p.peca.prefixo().origem()!=r.ponta||p.peca.prefixo().comprimento_pm()!=0||p.peca.prefixo().espessura()!=Espessura::inicial(){return Err(ErroPrimario::Causalidade);}
            }
            let full=p.peca.trajeto_ao_fim().map_err(|_|ErroPrimario::Causalidade)?;
            let passo=full.passos().last().ok_or(ErroPrimario::Identidade)?;
            if passo.k0!=p.tat.estado().grau||passo.k1!=p.sonda.grau{return Err(ErroPrimario::Causalidade);}
            let mut tat=p.tat;tat.confirmar_avanco(p.sonda).map_err(|_|ErroPrimario::Causalidade)?;
            if old.is_none(){
                let tg=passo.quadro.tangente(full.escala(),passo.k0).map_err(|_|ErroPrimario::Capacidade)?;
                if !(0..3).all(|i|tg[i]==r.preferencia[i]){return Err(ErroPrimario::Causalidade);}
            }
            let mat=p.peca.certificar(fim,192).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
            if contra_ustr(&mat,malha,r.origem.utrd,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Ok(None);}
            let(l,h)=mat.limites();let cx=Caixa::nova(l,h).map_err(|_|ErroPrimario::Capacidade)?;
            for b in self.mapa.segmentos_historicos_em_caixa(cx,fim).map_err(ErroPrimario::Ativos)?.into_iter().chain(self.mapa.prospectivos_em_caixa(cx).map_err(ErroPrimario::Ativos)?){
                if contra_cilindro(&mat,b.trecho,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Ok(None);}
            }
            for b in &self.curvas{
                if contra_peca(&p.peca,b,fim,192,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{return Ok(None);}
            }
            use super::upro_peca_universo::{guardar_contra_ativa,GuardaAssincrona};
            for b in self.curva_ativa.values(){
                if guardar_contra_ativa(&p.peca,b,t,fim,100_000).map_err(|_|ErroPrimario::Capacidade)?!=GuardaAssincrona::Livre{return Ok(None);}
            }
            encontros.extend(Self::calcular_encontros_curvos(r,u,id,t)?);
        }
        for i in 0..ps.len(){for j in i+1..ps.len(){
            if !matches!(primeiro_conflito(&ps[i].peca,&ps[j].peca,fim,100_000).map_err(|_|ErroPrimario::Capacidade)?,ConflitoTemporal::LivreAte(f) if f==fim){return Ok(None);}
        }}
        // Nenhuma mutação física/estado de avanço antes deste ponto.
        self.proximo_id=proximo;
        for p in ps{
            let u=p.upro;let r=self.ramos.get_mut(&u).ok_or(ErroPrimario::Identidade)?;
            if !self.tateador.contains_key(&u){r.epoca=t;r.cre=[0;3];}
            r.pendente=None;r.previsoes.clear();
            self.tateador.insert(u,p.tat);self.sonda_ativa.insert(u,p.sonda);self.curva_ativa.insert(u,p.peca);
        }
        encontros.sort_by_key(|e|(e.instante,e.upro,e.incidencia.ordinal));
        for e in &encontros{self.previsoes_curvas.insert((e.upro,e.incidencia.ordinal),*e);}
        Ok(Some((fim,encontros)))
    }
    #[cfg(all(test,feature="certificacao-numerica"))]
    pub(super) fn preparar_controle_lote_curvo(&mut self,malha:&MalhaRegionalIndexada,p:Voxel,t:Instante)->Result<Vec<super::upro_lote_curvo::PropostaLoteCurvo>,ErroPrimario>{
        use super::{upro_lote_curvo::{EstadoSonda,LoteCurvo,resolver_lote_curvo},upro_tateamento::{EscalaAngular,Tateador},
            upro_pose_curva::{QuadroCurvo,TrajetoAnalitico,PassoPose},upro_peca_universo::PecaUniverso};
        if !self.ramos.is_empty(){return Err(ErroPrimario::Identidade);}
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).map_err(|_|ErroPrimario::Capacidade)?;
        let q=p.deslocar(800000,-2,0).ok_or(ErroPrimario::Capacidade)?;
        let t0=Instante::de_femtossegundos(t.femtossegundos().checked_sub(10*FS_PM_BASAL).ok_or(ErroPrimario::Capacidade)?);
        let mut antigos=vec![];
        for (u,tip,sg) in [(10u64,p,-1i8),(11,q,1)]{
            let d=DirecaoLocal::nova([0,sg,0]).map_err(ErroPrimario::Avanco)?;
            let inicio=tip.deslocar(0,-10*i64::from(sg),0).ok_or(ErroPrimario::Capacidade)?;
            let av=AvancoLocalGuardado::novo(inicio,d,10,t0,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&[]),FS_PM_BASAL).map_err(ErroPrimario::Avanco)?;
            let origem=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:7,ponto:(u-10) as u32};
            let id=self.proximo_id;self.proximo_id+=1;
            if av.fim().map_err(ErroPrimario::Avanco)?!=t{return Err(ErroPrimario::Causalidade);}
            if guardar_passo_refinado(malha,origem.utrd,inicio,tip,100_000).map_err(ErroPrimario::Guarda)?.0!=GuardaTrecho::LivreQuantoUstr{return Err(ErroPrimario::Causalidade);}
            antigos.push(AvancoAtivo{id,upro:u,ramo:0,avanco:av,espessura:e});
            self.ramos.insert(u,RamoPrimario{origem,ponta:tip,preferencia:[0,i64::from(sg),0],atual:Some(d),impedida:None,
                epoca:t,cre:[0;3],con:[10,0,0],cpro:LimitesComprimento::novo(&[]),chave:ChaveEmpate{semente:self.semente,upro:u,ramo:0,decisao:0},
                plano:None,inicio_plano:tip,pendente:Some(PendentePrimario::CurvaNecessaria),direcao_material:d,em_voo:BTreeMap::new(),previsoes:BTreeMap::new()});
        }
        self.mapa.admitir_guardados(t0,antigos,100000).map_err(ErroPrimario::Ativos)?;
        let f=self.mapa.resolver_fronteira(t,100000).map_err(ErroPrimario::Ativos)?;if f.len()!=2{return Err(ErroPrimario::Causalidade);}
        let qa=QuadroCurvo::de_eixos([[0,-1,0],[-1,0,0],[0,0,1]]).map_err(|_|ErroPrimario::Capacidade)?;
        let qb=QuadroCurvo::de_eixos([[0,1,0],[1,0,0],[0,0,1]]).map_err(|_|ErroPrimario::Capacidade)?;
        let mut est=BTreeMap::new();for u in [11,10]{est.insert(u,EstadoSonda{tat:Tateador::novo(esc),teto:1,lado_inicial:u});}
        let lote=resolver_lote_curvo(est,t,100_000,|u,s|{
            let(p,q)=if u==10{(p,qa.clone())}else{(q,qb.clone())};
            let a=PecaUniverso::nova(self.proximo_id+u-10,u,0,t,TrajetoAnalitico::novo(p,esc,e),PassoPose{quadro:q,k0:0,k1:s.grau,pm:1})?;
            Ok((Permissao::Livre,Some(a)))
        }).map_err(|_|ErroPrimario::Capacidade)?;
        let LoteCurvo::Pronto{propostas,rejeicoes}=lote else{return Err(ErroPrimario::Causalidade);};
        assert_eq!(rejeicoes.len(),1);assert!(propostas.iter().all(|p|p.sonda.grau==1));
        println!("S330 controle dois corpos existentes; ambas propostas conflitantes foram rejeitadas, substitutas guardadas");
        Ok(propostas)
    }
    /// Controle instrumental S340: uma das duas pontas de S330
    /// é mantida imóvel até o próprio instante de lançamento.
    /// O cilindro anterior permanece matéria, não reserva.
    #[cfg(all(test,feature="certificacao-numerica"))]
    pub(super) fn controle_pendencia_curva(&mut self,u:u64,pendente:bool)->Result<(),ErroPrimario>{
        let r=self.ramos.get_mut(&u).ok_or(ErroPrimario::Identidade)?;
        if r.plano.is_some()||self.curva_ativa.contains_key(&u)||self.curvas.iter().any(|a|a.identidade().1==u){return Err(ErroPrimario::Causalidade);}
        if r.pendente!=if pendente{None}else{Some(PendentePrimario::CurvaNecessaria)}{return Err(ErroPrimario::Causalidade);}
        r.pendente=if pendente{Some(PendentePrimario::CurvaNecessaria)}else{None};Ok(())
    }
    /// S314: próxima sonda na MESMA pose e mesmo plano. Não usar
    /// r.ponta (âncora inicial) como ponta após desvio. Por enquanto
    /// a fronteira é admissível somente sob horizonte sem eventos.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_passo_seguinte(&mut self,malha:&MalhaRegionalIndexada,t:Instante,upro:u64)->Result<Option<(Instante,Vec<IncidenciaNaPontaCurva>)>,ErroPrimario>{
        if self.tem_estado_fracionario(){return Ok(None);}
        use super::{upro_tateamento::{ResultadoSonda,Sonda},upro_direcao_local::Permissao,
            upro_arco_certificado::teto_curvatura,upro_peca_universo::{PecaUniverso,contra_peca,contra_ustr,contra_cilindro},
            upro_guarda_curva::GuardaCurva,upro_pose_curva::PassoPose,upro_encontro_curvo::{encontro_curvo,EncontroCurvo}};
        use crate::espaco::influencia::Caixa;
        if !self.modo_curva||self.curva_ativa.contains_key(&upro)||self.sonda_ativa.contains_key(&upro){return Err(ErroPrimario::Causalidade);}
        let anterior=self.curvas.iter().rev().find(|a|a.identidade().1==upro).ok_or(ErroPrimario::Identidade)?;
        let (id_anterior,u,ramo,epoca)=anterior.identidade();
        if anterior.fim().map_err(|_|ErroPrimario::Causalidade)?!=t{return Err(ErroPrimario::Causalidade);}
        let fim=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).ok_or(ErroPrimario::Capacidade)?;
        if self.mapa.proxima_fronteira().is_some_and(|x|x<=fim)||self.curva_ativa.values().any(|b|b.fim().ok().is_some_and(|x|x<=t)){return Ok(None);}
        let r=self.ramos.get(&u).ok_or(ErroPrimario::Identidade)?;
        if r.plano.is_some()||r.pendente!=Some(PendentePrimario::CurvaNecessaria){return Err(ErroPrimario::Causalidade);}
        let encontros=Self::calcular_encontros_curvos(r,u,self.proximo_id,t)?;
        let traj=anterior.trajeto_ao_fim().map_err(|_|ErroPrimario::Causalidade)?;
        let ultimo=traj.passos().last().ok_or(ErroPrimario::Identidade)?;
        let mut tat=*self.tateador.get(&u).ok_or(ErroPrimario::Identidade)?;
        let atual=tat.estado();
        // Grau zero conclui o episódio de contorno; uma nova
        // escolha de lado exigirá contato novo, não a escolha antiga.
        let Some(lado)=atual.lado else{return Ok(None);};
        if ultimo.k1!=atual.grau||id_anterior>=self.proximo_id{return Err(ErroPrimario::Causalidade);}
        let teto=teto_curvatura(traj.escala(),atual.grau,traj.espessura()).map_err(|_|ErroPrimario::Capacidade)?;
        let id=self.proximo_id;let mut escolhida=None;let mut erro=None;let mut todas_ustr=true;
        let res=tat.propor_ate(teto,||lado,|s:Sonda|{
            let mut ustr_colidiu=false;
            let mut consultar=||->Result<(Permissao,Option<PecaUniverso>),ErroPrimario>{
                let a=match PecaUniverso::nova(id,u,ramo,epoca,traj.clone(),PassoPose{quadro:ultimo.quadro.clone(),k0:atual.grau,k1:s.grau,pm:1}){
                    Ok(a)=>a,Err(_)=>return Ok((Permissao::Impedida,None))};
                if a.inicio().map_err(|_|ErroPrimario::Causalidade)?!=t||a.fim().map_err(|_|ErroPrimario::Causalidade)?!=fim{return Err(ErroPrimario::Causalidade);}
                let cls=|g|match g{GuardaCurva::Livre=>Permissao::Livre,GuardaCurva::Colisao{..}=>Permissao::Impedida,GuardaCurva::Indeterminada=>Permissao::Indeterminada};
                for bits in [128,192]{
                    let p=a.certificar(fim,bits).map_err(|_|ErroPrimario::Capacidade)?.ok_or(ErroPrimario::Causalidade)?;
                    let(g,n,_)=contra_ustr(&p,malha,r.origem.utrd,100_000).map_err(|_|ErroPrimario::Capacidade)?;
                    #[cfg(test)] println!("S314 segundo passo sonda={:?} prova Ustr={:?} caixas={} bits={}",s,g,n,bits);
                    if g==GuardaCurva::Indeterminada&&bits<192{continue;}
                    if g!=GuardaCurva::Livre{ustr_colidiu=matches!(g,GuardaCurva::Colisao{..});return Ok((cls(g),None));}
                    let(l,h)=p.limites();
                    let mut ind=false;
                    if l.x<=h.x&&l.y<=h.y&&l.z<=h.z{
                        let cx=Caixa::nova(l,h).map_err(|_|ErroPrimario::Capacidade)?;
                        for b in self.mapa.segmentos_historicos_em_caixa(cx,fim).map_err(ErroPrimario::Ativos)?{
                            let(g,n)=contra_cilindro(&p,b.trecho,100_000).map_err(|_|ErroPrimario::Capacidade)?;
                            #[cfg(test)] println!("S314 sonda={:?} cilindro Upro={} id={} prova={:?} caixas={}",s,b.upro,b.id,g,n);
                            if matches!(g,GuardaCurva::Colisao{..}){return Ok((Permissao::Impedida,None));}
                            ind|=g==GuardaCurva::Indeterminada;
                        }
                        for b in self.mapa.prospectivos_em_caixa(cx).map_err(ErroPrimario::Ativos)?{
                            if contra_cilindro(&p,b.trecho,100_000).map_err(|_|ErroPrimario::Capacidade)?.0!=GuardaCurva::Livre{ind=true;}
                        }
                    }
                    for b in &self.curvas{
                        let(g,n)=contra_peca(&a,b,fim,bits,100_000).map_err(|_|ErroPrimario::Capacidade)?;
                        #[cfg(test)] println!("S314 sonda={:?} peça anterior {:?} guarda={:?} caixas={}",s,b.identidade(),g,n);
                        if matches!(g,GuardaCurva::Colisao{..}){return Ok((Permissao::Impedida,None));}
                        ind|=g==GuardaCurva::Indeterminada;
                    }
                    use super::upro_peca_universo::{guardar_contra_ativa,GuardaAssincrona};
                    for b in self.curva_ativa.values(){
                        match guardar_contra_ativa(&a,b,t,fim,100_000).map_err(|_|ErroPrimario::Capacidade)?{
                            GuardaAssincrona::Livre=>{},
                            GuardaAssincrona::ObstaculoExistente{..}=>return Ok((Permissao::Impedida,None)),
                            GuardaAssincrona::Concorrencia{..}|GuardaAssincrona::Refinar=>ind=true,
                        }
                    }
                    if !ind{return Ok((Permissao::Livre,Some(a)));}
                }
                Ok((Permissao::Indeterminada,None))
            };
            let res=consultar();todas_ustr&=ustr_colidiu;
            match res{Ok((p,a))=>{escolhida=a;p},Err(e)=>{erro=Some(e);Permissao::Indeterminada}}
        }).map_err(|_|ErroPrimario::Causalidade)?;
        if let Some(e)=erro{return Err(e);}
        let ResultadoSonda::Proposta(s)=res else{
            #[cfg(test)] println!("S314 tateador mantém pendência: {:?}",res);
            if self.imobilidade_curva_ativa&&todas_ustr&&res==ResultadoSonda::SemPasso{
                // Todas as sondas admitidas pela curvatura/ângulo
                // colidiram com matéria Ustr estática, não reserva
                // futura de outra Upro. Nenhuma matéria removida.
                self.tateador.insert(u,tat);
                self.imoveis_curvos.insert(u,(id_anterior,t));
                self.ramos.get_mut(&u).ok_or(ErroPrimario::Identidade)?.pendente=None;
                #[cfg(test)] println!("S329 Upro {} imobilizada em {:?} por prova local Ustr; universo não é imóvel",u,t);
            }
            return Ok(None);
        };
        let a=escolhida.ok_or(ErroPrimario::Identidade)?;
        self.proximo_id=id.checked_add(1).ok_or(ErroPrimario::Capacidade)?;
        self.tateador.insert(u,tat);self.sonda_ativa.insert(u,s);self.curva_ativa.insert(u,a);
        let r=self.ramos.get_mut(&u).unwrap();r.pendente=None;r.previsoes.clear();
        for e in &encontros{self.previsoes_curvas.insert((e.upro,e.incidencia.ordinal),*e);}
        Ok(Some((fim,encontros)))
    }
    pub fn resolver_fronteira(&mut self,malha:&MalhaRegionalIndexada,t:Instante)->Result<Vec<FronteiraAvanco>,ErroPrimario>{
        #[cfg(feature="certificacao-numerica")]
        if self.fracionarias_ativas.values().any(|a|a.fim().ok()==Some(t)){
            if self.mapa.proxima_fronteira().is_some_and(|f|f<=t)||self.curva_ativa.values().any(|a|a.fim().ok()==Some(t)){return Err(ErroPrimario::Causalidade);}
            let us=self.fracionarias_ativas.iter().filter_map(|(&u,a)|(a.fim().ok()==Some(t)).then_some(u)).collect::<Vec<_>>();
            for u in us{
                let a=self.fracionarias_ativas.remove(&u).ok_or(ErroPrimario::Identidade)?;
                self.ramos.get_mut(&u).ok_or(ErroPrimario::Identidade)?.pendente=Some(PendentePrimario::CurvaNecessaria);
                // Comprimento fracionário continua no trajeto, não
                // somar 1 ao contador inteiro nem arredondar r.ponta.
                self.fracionarias.push(a);
            }
            return Ok(vec![]);
        }
        #[cfg(feature="certificacao-numerica")]
        if self.curva_ativa.values().any(|a|a.fim().ok()==Some(t)){
            if self.mapa.proxima_fronteira().is_some_and(|f|f<=t){return Err(ErroPrimario::Causalidade);}
            let prontos=self.curva_ativa.iter().filter_map(|(&u,a)|(a.fim().ok()==Some(t)).then_some(u)).collect::<Vec<_>>();
            for u in prontos{
            let a=self.curva_ativa.remove(&u).ok_or(ErroPrimario::Identidade)?;
            let r=self.ramos.get_mut(&u).ok_or(ErroPrimario::Identidade)?;
            r.con[0]=r.con[0].checked_add(1).ok_or(ErroPrimario::Capacidade)?;r.cre[0]=r.cre[0].checked_add(1).ok_or(ErroPrimario::Capacidade)?;
            // Pose curva permanece em a; r.ponta é somente a última
            // âncora inteira, jamais usada como novo disco curvo.
            r.pendente=Some(PendentePrimario::CurvaNecessaria);
            let sonda=self.sonda_ativa.remove(&u).ok_or(ErroPrimario::Identidade)?;
            self.tateador.get_mut(&u).ok_or(ErroPrimario::Identidade)?.confirmar_avanco(sonda).map_err(|_|ErroPrimario::Causalidade)?;
            self.curvas.push(a);
            }
            return Ok(vec![]);
        }
        let fronteiras=self.mapa.resolver_fronteira(t,100_000).map_err(ErroPrimario::Ativos)?;
        let mut ids=Vec::new();
        for f in &fronteiras{
            let r=self.ramos.get_mut(&f.upro).ok_or(ErroPrimario::Identidade)?;
            if r.plano!=Some(f.id){return Err(ErroPrimario::Identidade);}
            let k=passos(r.inicio_plano,f.ponto,f.direcao)?;let j=f.direcao.norma2() as usize-1;
            r.con[j]=r.con[j].checked_add(k).ok_or(ErroPrimario::Capacidade)?;
            r.cre[j]=r.cre[j].checked_add(k).ok_or(ErroPrimario::Capacidade)?;
            if f.impedido{
                // Tentativa impedida consumiu tempo, não matéria. A
                // nova escolha parte do último prefixo real no agora.
                r.impedida=Some(f.direcao);r.epoca=t;r.cre=[0;3];
            }
            if k>0{r.direcao_material=f.direcao;}
            r.ponta=f.ponto;r.atual=Some(f.direcao);r.plano=None;r.previsoes.clear();ids.push(f.upro);
        }
        self.planejar(malha,t,&ids)?;Ok(fronteiras)
    }
}


/// Perfil físico congelado; todas as origens potenciais têm saída,
/// mas só NascimentoCpro causal pode instalar a Upro na agenda.
pub struct PlanoCrescimentoRegional{
    perfis:BTreeMap<OrigemTransdutiva,(u64,Voxel,i8)>,
    comprimentos:super::cpro_hardware_candidato::ComprimentosCproFixos,
}
impl PlanoCrescimentoRegional{
    pub fn novo(c:&super::ril_configuracao::ConfiguracaoRilCandidata,saidas:&super::saidas_upro_cpro::SaidasUprosCandidatas,comprimentos:super::cpro_hardware_candidato::ComprimentosCproFixos)->Result<Self,ErroPrimario>{
        let mut perfis=BTreeMap::new();
        for (id,r) in c.raizes().iter().enumerate(){
            let a=super::aproximacao_nucleo_ril::aproximacao(c,saidas,r.origem).map_err(|_|ErroPrimario::Identidade)?;
            let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};
            perfis.insert(r.origem,(u64::try_from(id).map_err(|_|ErroPrimario::Capacidade)?,a.saida,sg));
        }
        Ok(Self{perfis,comprimentos})
    }
    pub fn upro(&self,o:OrigemTransdutiva)->Result<u64,ErroPrimario>{Ok(self.perfis.get(&o).ok_or(ErroPrimario::Identidade)?.0)}
    pub(crate) fn nascimento(&self,o:OrigemTransdutiva,t:Instante)->Result<(NascimentoPrimario,LimitesComprimento),ErroPrimario>{
        let &(upro,saida,sg)=self.perfis.get(&o).ok_or(ErroPrimario::Identidade)?;
        let cpro=self.comprimentos.limites_cpro(o).map_err(|_|ErroPrimario::Identidade)?;
        Ok((NascimentoPrimario{upro,origem:o,saida,sg,instante:t},cpro))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{medidas::DistanciaEntreVoxels,tempo::agenda::Agenda,adam::transducao::{hardware_v18::{HardwareAuditivoV18,HardwareBordaV18,Leitor},transdutor_candidato::TransdutorAuditivoCandidato}};
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ril_configuracao::carregar_fixture,cpro_hardware_candidato::{GeometriaCproCandidata,ler_tempos},aproximacao_nucleo_ril::aproximacao};
    #[derive(Clone,Copy,Debug)]
    enum Evento{Nascimento(usize),Fronteira}
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s407_soma_livre_hoje_requer_reavaliar_futuro(){
        use super::super::{uint_volume_regional::{guardar_nascimento_vs_planos,GuardaNascimentoVsPlanos,VolumeUpro},uint_material_candidato::SomaUintCandidata};
        let mut reg=CrescimentoRegionalCandidato::novo(1).unwrap();
        let a=AvancoAtivo{id:1,upro:1,ramo:0,avanco:AvancoLocalGuardado::novo(Voxel::novo(0,0,0),DirecaoLocal::nova([1,0,0]).unwrap(),20_000_000,Instante::ZERO,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&[]),FS_PM_BASAL).unwrap(),espessura:Espessura::inicial()};
        reg.mapa.admitir_guardados(Instante::ZERO,vec![a],100_000).unwrap();
        let t=Instante::de_femtossegundos(FS_PM_BASAL);
        let soma=SomaUintCandidata{id:41,centro:Voxel::novo(10_000_000,0,0)};
        let antes=reg.material_historico_misto(Voxel::novo(10_000_000,0,0),t).unwrap();
        assert!(antes.certos.is_empty());
        assert_eq!(guardar_nascimento_vs_planos(&reg,soma,t,100_000).unwrap(),GuardaNascimentoVsPlanos::Reavaliar{planos:vec![1]});
        let atual=SomaUintCandidata{id:42,centro:Voxel::novo(0,0,0)};
        assert!(matches!(guardar_nascimento_vs_planos(&reg,atual,t,100_000).unwrap(),GuardaNascimentoVsPlanos::VolumeAtual(VolumeUpro::Colisao{..})));
        let longe=SomaUintCandidata{id:43,centro:Voxel::novo(10_000_000,9_000_000,0)};
        assert_eq!(guardar_nascimento_vs_planos(&reg,longe,t,100_000).unwrap(),GuardaNascimentoVsPlanos::LivreSemReavaliacao);
        assert!(reg.material_historico_misto(Voxel::novo(10_000_000,0,0),t).unwrap().certos.is_empty());
        assert!(reg.mapa.ativo(1).is_some());assert_eq!(reg.mapa.efetivo().quantidade(),0);
        println!("S407 soma livre no quantum mas intersecta plano futuro: requer reavaliação, nenhuma matéria nova ou plano cortado");
    }
    #[test]
    fn s228_incidencia_em_voo_sem_duplicar_encontro(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let malha=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        // Controle instrumental: ponto fora do núcleo, Cpro de
        // 37.000pm com condução exata de 100.000.000fs. Nada a
        // atravessar quanto à Ustr; sem pacote ou Uint inventados.
        let mut m=CrescimentoRegionalCandidato::novo(1).unwrap();
        let origem=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:0,ponto:0};
        let p=Voxel::novo(0,0,0);
        let n=NascimentoPrimario{upro:1,origem,saida:p,sg:1,instante:Instante::ZERO};
        m.admitir_nascimentos(&malha,Instante::ZERO,vec![(n,LimitesComprimento::novo(&[37_000u128.pow(2)]))]).unwrap();
        let f=Instante::de_femtossegundos(10_000_000_000);let chegada=Instante::de_femtossegundos(10_100_000_000);
        let i=IncidenciaCpro{origem,ordinal:0,fonte:f,magnitude:1};
        let e=EncontroPonta{incidencia:i,instante:chegada,lugar:LugarPonta::NaSaidaCpro};
        m.admitir_incidencia(1,e,chegada).unwrap();
        let x=m.prever_encontros(1,chegada).unwrap();assert_eq!(x.len(),1);
        assert_eq!((x[0].instante,x[0].voxel),(chegada,p));assert!(m.prever_encontros(1,chegada).unwrap().is_empty());
        assert_eq!(m.confirmar_encontro(x[0],chegada).unwrap(),Some(x[0]));
        assert_eq!(m.confirmar_encontro(x[0],chegada).unwrap(),None);
        println!("S228 mesma incidência chega uma vez à ponta real, sem buffer de repasses dentro da Cpro");
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s658_face_ponta_sem_incidencia(){
        use super::super::{upro_peca_universo::{PecaUniverso,ErroPeca},upro_pose_curva::{TrajetoAnalitico,QuadroCurvo,PassoPose},upro_tateamento::EscalaAngular};
        use crate::adam::pcrt::{intervalo_causal::IntervaloInstante,disco_terminal::Exposicao};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let malha=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let mut reg=CrescimentoRegionalCandidato::novo(0x53444f4d).unwrap();
        let t=Instante::de_femtossegundos(10*FS_PM_BASAL);
        let p=Voxel::novo(-5576482585,6770000000,-68535427);
        let ps=reg.preparar_controle_lote_curvo(&malha,p,t).unwrap();let u=ps[0].upro;
        // Geometria instrumental analítica, sem inventar chegada
        // do estímulo: prova do contrato, não formação do motor.
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let a=PecaUniverso::nova(123,u,0,t,TrajetoAnalitico::novo(p,esc,e),PassoPose{quadro:q,k0:0,k1:1,pm:1}).unwrap();
        let fim=a.fim().unwrap();let pre=a.certificar(fim,128).unwrap().unwrap();
        reg.curvas.push(a);reg.imoveis_curvos.insert(u,(123,fim));
        let li=IntervaloInstante::novo(fim,fim).unwrap();
        let alvo=p.deslocar(10,-100000,0).unwrap();
        let f=super::super::upro_busca_face_curva::face_mais_proxima_curva(&pre,alvo,100000,|x|Ok(match reg.certificar_face_ponta_contato(u,li,x).map_err(|_|ErroPeca::Material)?{
            ResultadoFacePonta::Certificada(_)=>Exposicao::Livre,ResultadoFacePonta::Impedida=>Exposicao::Impedida,ResultadoFacePonta::Refinar=>Exposicao::Indeterminada,
        })).unwrap().melhor.expect("face de ponta analítica efetiva").face;
        assert_eq!(reg.certificar_face_ponta_contato(u,li,f).unwrap(),ResultadoFacePonta::Certificada(ReferenciaMaterialUpro{id:123,upro:u,ramo:0}));
        let inv=crate::adam::pcrt::dispersao::FaceMaterial::nova(f.exterior,f.corpo).unwrap();
        assert!(!matches!(reg.certificar_face_ponta_contato(u,li,inv).unwrap(),ResultadoFacePonta::Certificada(_)));
        let antes=IntervaloInstante::novo(t,t).unwrap();assert!(!matches!(reg.certificar_face_ponta_contato(u,antes,f).unwrap(),ResultadoFacePonta::Certificada(_)));
        let perto=reg.buscar_contato_ponta(u,li,f.exterior,0,100000,|_|Exposicao::Livre).unwrap().unwrap();
        assert!(perto.melhor.is_some()&&perto.provada);
        assert_eq!(perto.melhor.unwrap().distancia2_pm,0);
        let longe=reg.buscar_contato_ponta(u,li,p.deslocar(1_000_000,1_000_000,0).unwrap(),0,0,|_|panic!("fora da esfera")).unwrap().unwrap();
        assert!(longe.melhor.is_none()&&longe.provada);
        let desconhecido=reg.buscar_contato_ponta(u,li,f.exterior,0,100000,|_|Exposicao::Indeterminada).unwrap().unwrap();
        assert!(desconhecido.melhor.is_none()&&!desconhecido.provada);
        reg.imoveis_curvos.remove(&u);
        assert!(reg.buscar_contato_ponta(u,li,f.exterior,0,100000,|_|Exposicao::Livre).unwrap().is_none());
        assert_eq!(reg.certificar_face_ponta_contato(u,li,f).unwrap(),ResultadoFacePonta::Refinar);
        println!("S659 busca restrita ao corpo: testemunho, ausência provada, indeterminação e ponta histórica separados");
        println!("S658 mesma face física certificada sem incidência; face invertida, instante anterior e peça histórica não autorizam contato");
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s346_reavaliacao_dupla_na_malha_regional_sem_retroacao(){
        use super::super::{upro_tateamento::{Tateador,ResultadoSonda},upro_peca_universo::{PecaUniverso,PecaFracionaria},
            upro_arco_certificado::{AnguloAnalitico,MateriaArco},upro_pose_curva::PassoAngular};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let malha=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let mut reg=CrescimentoRegionalCandidato::novo(0x53444f4d).unwrap();
        reg.habilitar_curva_real().unwrap();
        let t=Instante::de_femtossegundos(10*FS_PM_BASAL);
        let p=Voxel::novo(-5576482585,6770000000,-68535427);
        let mut ps=reg.preparar_controle_lote_curvo(&malha,p,t).unwrap();ps.sort_by_key(|x|x.upro);
        let b0=ps.pop().unwrap();let mut a0=ps.pop().unwrap();
        let afull=a0.peca.trajeto_ao_fim().unwrap();let mut ap=afull.passos().last().unwrap().clone();ap.k1=0;
        let (aid,u,ramo,_)=a0.peca.identidade();
        a0.peca=PecaUniverso::nova(aid,u,ramo,t,a0.peca.prefixo().clone(),ap.clone()).unwrap();
        let mut tat=Tateador::novo(afull.escala());
        let ResultadoSonda::Proposta(sonda)=tat.propor(||panic!("reta não sorteia"),|_|Permissao::Livre).unwrap()else{panic!()};
        a0.tat=tat;a0.sonda=sonda;
        reg.controle_pendencia_curva(11,false).unwrap();
        reg.inserir_controle_incidencia_curva(u,t).unwrap();
        let (_,old_events)=reg.admitir_lote_curvo(&malha,t,vec![a0]).unwrap().expect("reta inicial livre");
        assert_eq!(old_events.len(),1);
        let agora=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
        assert!(old_events[0].instante>agora);
        let bfull=b0.peca.trajeto_ao_fim().unwrap();let mut bp=bfull.passos().last().unwrap().clone();bp.k1=0;
        let (bid,v,ramo,_)=b0.peca.identidade();
        let b=PecaUniverso::nova(bid,v,ramo,agora,b0.peca.prefixo().clone(),bp.clone()).unwrap();
        reg.controle_pendencia_curva(v,true).unwrap();
        let a=reg.curva_ativa.get(&u).unwrap();
        let af=PecaFracionaria::de_inteira(a).unwrap();let bf=PecaFracionaria::de_inteira(&b).unwrap();
        let clip=af.interromper(agora).unwrap();
        let zero=AnguloAnalitico::grade(0);let um=AnguloAnalitico::grade(1);
        let na=PecaFracionaria::nova(bid,u,0,t,clip.trajeto_ao_fim().unwrap(),PassoAngular{quadro:ap.quadro,inicio:zero.clone(),fim:um.clone(),fs:FS_PM_BASAL}).unwrap();
        let nb=PecaFracionaria::nova(bid+1,v,0,agora,bf.prefixo().clone(),PassoAngular{quadro:bp.quadro,inicio:zero,fim:um,fs:FS_PM_BASAL}).unwrap();
        let antes=reg.material_historico_misto(p.deslocar(0,-1,0).unwrap(),agora).unwrap();
        let plano=reg.preparar_reavaliacao_dupla(&malha,agora,u,&b,na,nb).unwrap().expect("guardas regionais");
        assert_eq!(plano.ids_substituidos,[aid,bid]);assert_eq!(plano.corte.fim(),agora);
        assert!(plano.dupla.conflito_anterior>agora);assert_eq!(plano.encontros.len(),1);
        assert_eq!((plano.encontros[0].instante,plano.encontros[0].incidencia),(old_events[0].instante,old_events[0].incidencia));
        assert_eq!(plano.encontros[0].peca,bid);assert_eq!(plano.encontros[0].elapsed,old_events[0].instante.femtossegundos()-agora.femtossegundos());
        assert_eq!(plano.corte.certificar(agora,192).unwrap().unwrap().material_novo(p.deslocar(0,-1,0).unwrap()).unwrap(),MateriaArco::Fora);
        assert_eq!(reg.proximo_id,bid);assert_eq!(reg.curva_ativa.len(),1);assert_eq!(reg.previsoes_curvas.get(&(u,old_events[0].incidencia.ordinal)),Some(&old_events[0]));
        assert_eq!(reg.material_historico_misto(p.deslocar(0,-1,0).unwrap(),agora).unwrap(),antes);
        println!("S346 duas reavaliações certificadas na malha RIL real, corte {:?}, conflito futuro {:?}, mesma incidência em {:?} com nova peça, mapa ainda inalterado",agora,plano.dupla.conflito_anterior,plano.encontros[0].instante);
    }
    #[test]
    fn s227_duas_origens_reais_na_agenda_de_crescimento(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let malha=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let mut trans=TransdutorAuditivoCandidato::novo_relogio_amostral(hw,b).unwrap();
        let raw=trans.processar(&p,&p,500000).unwrap();
        let c=carregar_fixture();let g=GeometriaCproCandidata::ler(&c,&std::fs::read(h.join("guias-distais-s159.bin")).unwrap(),&std::fs::read(h.join("saidas-s172.bin")).unwrap(),&std::fs::read(h.join("fan-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let mut perfis=vec![];let mut agenda=Agenda::nova();
        // Reprodução dos dois primeiros casos impedidos de S213.
        for (idx,faixa) in [9,11].into_iter().enumerate(){
            let o=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa,ponto:0};
            let nasc=raw.emissoes.iter().filter(|e|e.origem==o).map(|e|e.instante_candidato).min().unwrap();
            let t=nasc.somar(tempos[&o].crescimento.duracao).unwrap();
            let a=aproximacao(&c,g.distal().saidas(),o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};
            let ps=g.percurso(o).unwrap().windows(2).map(|x|DistanciaEntreVoxels::medir(x[0],x[1]).unwrap().quadrado_pm2()).collect::<Vec<_>>();
            let n=NascimentoPrimario{upro:idx as u64,origem:o,saida:a.saida,sg,instante:t};perfis.push((n,LimitesComprimento::novo(&ps)));
            agenda.agendar(t,Evento::Nascimento(idx)).unwrap();
        }
        let mut motor=CrescimentoRegionalCandidato::novo(0x53444f4d).unwrap();
        let mut ultima=None;let(mut fronteiras,mut voltas,mut impedimentos,mut eventos)=(0,0,0,0);
        let mut desviadas=std::collections::BTreeSet::new();let mut ultimo_instante=Instante::ZERO;
        while let Some(l)=agenda.abrir_proximo().unwrap(){
            let t=l.instante;ultimo_instante=t;eventos+=1;
            if motor.proxima_fronteira()==Some(t){
                let f=motor.resolver_fronteira(&malha,t).unwrap();fronteiras+=f.len();
                for f in f{
                    if f.impedido{impedimentos+=1;}
                    if f.direcao.componentes()!=[0,perfis[f.upro as usize].0.sg,0]{desviadas.insert(f.upro);voltas+=1;}
                }
            }
            let mut novos=vec![];
            for e in l.eventos{if let Evento::Nascimento(i)=e{novos.push(perfis[i].clone());}}
            if !novos.is_empty(){motor.admitir_nascimentos(&malha,t,novos).unwrap();}
            if let Some(t)=motor.proxima_fronteira(){if ultima!=Some(t){agenda.agendar(t,Evento::Fronteira).unwrap();ultima=Some(t);}}
            agenda.fechar().unwrap();
            if !motor.pendentes().is_empty()||fronteiras>=80||(desviadas.len()==2&&voltas>=8){break;}
        }
        assert_eq!(motor.quantidade(),2);assert!(fronteiras>0);
        println!("S227 nascimentos={} eventos_agenda={} fronteiras={} desvios_observados={} Upros_com_desvio={} impedimentos_simultaneos_ou_preexistentes={} t_fs={} segmentos_confirmados={} pendentes={:?} (bancada regional sem guiamento ou demais Upros)",motor.quantidade(),eventos,fronteiras,voltas,desviadas.len(),impedimentos,ultimo_instante.femtossegundos(),motor.mapa().efetivo().quantidade(),motor.pendentes_detalhe());
    }
}

/// S485: memória por ramo primário. Preservar relógios,
/// comprimentos, chave de sorteio e incidências ainda em voo,
/// inclusive previsões antigas que devem ser invalidadas pelo
/// próprio motor, não apagadas durante a restauração.
mod checkpoint_ramo{
    use super::*;
    use super::super::ustr_encaminhamento::LeitorSinal;
    use crate::adam::transducao::origens_fisicas::CatalogoRaizesCandidato;
    fn put_v(b:&mut Vec<u8>,v:Voxel){for x in [v.x,v.y,v.z]{b.extend(x.to_le_bytes());}}
    fn get_v(l:&mut LeitorSinal<'_>)->Option<Voxel>{Some(Voxel::novo(l.i64()?,l.i64()?,l.i64()?))}
    fn put_o(b:&mut Vec<u8>,o:OrigemTransdutiva){b.push(match o.utrd{UtrdAuditiva::Esquerda=>0,UtrdAuditiva::Direita=>1});b.push(o.faixa);b.extend(o.ponto.to_le_bytes());}
    fn get_o(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<OrigemTransdutiva>{
        let utrd=match l.u8()?{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return None};let faixa=l.u8()?;let ponto=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);let o=OrigemTransdutiva{utrd,faixa,ponto};c.consultar(o).ok()?;Some(o)
    }
    pub(super) fn put_i(b:&mut Vec<u8>,a:IncidenciaCpro){put_o(b,a.origem);b.extend(a.ordinal.to_le_bytes());b.extend(a.fonte.femtossegundos().to_le_bytes());b.extend(a.magnitude.to_le_bytes());}
    pub(super) fn get_i(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<IncidenciaCpro>{
        let i=IncidenciaCpro{origem:get_o(l,c)?,ordinal:l.u64()?,fonte:l.instante()?,magnitude:l.u64()?};(i.magnitude!=0).then_some(i)
    }
    fn put_dir(b:&mut Vec<u8>,d:DirecaoLocal){for x in d.componentes(){b.push(x as u8);}}
    fn get_dir(l:&mut LeitorSinal<'_>)->Option<DirecaoLocal>{DirecaoLocal::nova([l.u8()? as i8,l.u8()? as i8,l.u8()? as i8]).ok()}
    fn put_opt(b:&mut Vec<u8>,n:Option<u64>){match n{None=>b.push(0),Some(n)=>{b.push(1);b.extend(n.to_le_bytes());}}}
    fn get_opt(l:&mut LeitorSinal<'_>)->Option<Option<u64>>{match l.u8()?{0=>Some(None),1=>Some(Some(l.u64()?)),_=>None}}
    fn put_inc_ponta(b:&mut Vec<u8>,e:IncidenciaNaPontaRegional){b.extend(e.upro.to_le_bytes());put_opt(b,e.plano);put_i(b,e.incidencia);b.extend(e.instante.femtossegundos().to_le_bytes());put_v(b,e.voxel);put_dir(b,e.direcao_material);b.push(u8::from(e.disco_regional));}
    fn get_inc_ponta(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<IncidenciaNaPontaRegional>{
        let e=IncidenciaNaPontaRegional{upro:l.u64()?,plano:get_opt(l)?,incidencia:get_i(l,c)?,instante:l.instante()?,voxel:get_v(l)?,direcao_material:get_dir(l)?,disco_regional:match l.u8()?{0=>false,1=>true,_=>return None}};
        (e.instante>=e.incidencia.fonte).then_some(e)
    }
    pub(super) fn codificar(r:&RamoPrimario,max:usize)->Option<Vec<u8>>{
        let mut b=b"V21RAM01".to_vec();put_o(&mut b,r.origem);put_v(&mut b,r.ponta);
        for x in r.preferencia{b.extend(x.to_le_bytes());}
        for d in [r.atual,r.impedida]{match d{None=>b.push(0),Some(d)=>{b.push(1);put_dir(&mut b,d);}}}
        b.extend(r.epoca.femtossegundos().to_le_bytes());for x in r.cre.into_iter().chain(r.con){b.extend(x.to_le_bytes());}
        let c=r.cpro.intervalos();b.push(u8::try_from(c.len()).ok()?);
        for &(k,l,h) in c{b.extend(k.to_le_bytes());b.extend(l.to_le_bytes());b.extend(h.to_le_bytes());}
        for x in [r.chave.semente,r.chave.upro,r.chave.ramo,r.chave.decisao]{b.extend(x.to_le_bytes());}
        put_opt(&mut b,r.plano);put_v(&mut b,r.inicio_plano);
        b.push(match r.pendente{None=>0,Some(PendentePrimario::DirecaoIndeterminada)=>1,Some(PendentePrimario::SemPassoLocal)=>2,
            Some(PendentePrimario::VolumeIndeterminado)=>3,Some(PendentePrimario::VolumeUstrIndeterminado)=>4,Some(PendentePrimario::VolumeUproIndeterminado)=>5,Some(PendentePrimario::CurvaNecessaria)=>6});
        put_dir(&mut b,r.direcao_material);
        b.extend((r.em_voo.len()as u64).to_le_bytes());for &a in r.em_voo.values(){if b.len().checked_add(38)?>max{return None;}put_i(&mut b,a);}
        b.extend((r.previsoes.len()as u64).to_le_bytes());for &a in r.previsoes.values(){if b.len().checked_add(100)?>max{return None;}put_inc_ponta(&mut b,a);}
        (b.len()<=max).then_some(b)
    }
    pub(super) fn decodificar(d:&[u8],c:&CatalogoRaizesCandidato,max:usize,max_n:u64,semente:u64,upro:u64)->Option<RamoPrimario>{
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21RAM01"{return None;}
        let origem=get_o(&mut l,c)?;let ponta=get_v(&mut l)?;
        let preferencia=[l.i64()?,l.i64()?,l.i64()?];
        if preferencia==[0;3]{return None;}
        let opt_dir=|l:&mut LeitorSinal<'_>|->Option<Option<DirecaoLocal>>{match l.u8()?{0=>Some(None),1=>Some(Some(get_dir(l)?)),_=>None}};
        let atual=opt_dir(&mut l)?;let impedida=opt_dir(&mut l)?;
        let epoca=l.instante()?;let cre=[l.u64()?,l.u64()?,l.u64()?];let con=[l.u64()?,l.u64()?,l.u64()?];
        let n=l.u8()?;if n==0||n>7{return None;}let mut es=vec![];
        for _ in 0..n{let k=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);let a=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let b=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);es.push((k,a,b));}
        let cpro=LimitesComprimento::de_intervalos(es).ok()?;
        let chave=ChaveEmpate{semente:l.u64()?,upro:l.u64()?,ramo:l.u64()?,decisao:l.u64()?};
        if chave.semente!=semente||chave.upro!=upro||chave.ramo!=0{return None;}
        let plano=get_opt(&mut l)?;let inicio_plano=get_v(&mut l)?;
        let pendente=match l.u8()?{0=>None,1=>Some(PendentePrimario::DirecaoIndeterminada),2=>Some(PendentePrimario::SemPassoLocal),3=>Some(PendentePrimario::VolumeIndeterminado),4=>Some(PendentePrimario::VolumeUstrIndeterminado),5=>Some(PendentePrimario::VolumeUproIndeterminado),6=>Some(PendentePrimario::CurvaNecessaria),_=>return None};
        let direcao_material=get_dir(&mut l)?;
        let n=l.u64()?;if n>max_n{return None;}let mut em_voo=BTreeMap::new();let mut ant=None;
        for _ in 0..n{let a=get_i(&mut l,c)?;if a.origem!=origem||ant.is_some_and(|i|a.ordinal<=i){return None;}ant=Some(a.ordinal);em_voo.insert(a.ordinal,a);}
        let n=l.u64()?;if n>max_n{return None;}let mut previsoes=BTreeMap::new();let mut ant=None;
        for _ in 0..n{let e=get_inc_ponta(&mut l,c)?;let i=e.incidencia.ordinal;if e.upro!=upro||em_voo.get(&i)!=Some(&e.incidencia)||ant.is_some_and(|a|i<=a){return None;}ant=Some(i);previsoes.insert(i,e);}
        l.fim().then_some(RamoPrimario{origem,ponta,preferencia,atual,impedida,epoca,cre,con,cpro,chave,plano,inicio_plano,pendente,direcao_material,em_voo,previsoes})
    }
    #[cfg(test)]
    #[test]
    fn s485_checkpoint_ramo(){
        let c=super::super::ril_configuracao::carregar_fixture();let c=c.raizes();let origem=c.iter().next().unwrap().origem;let t=Instante::de_femtossegundos;
        let d=DirecaoLocal::nova([0,-1,0]).unwrap();let i=IncidenciaCpro{origem,ordinal:3,fonte:t(201),magnitude:7};
        let p=Voxel::novo(-10,7,8);let e=IncidenciaNaPontaRegional{upro:7,plano:Some(9),incidencia:i,instante:t(207),voxel:p,direcao_material:d,disco_regional:true};
        let a=RamoPrimario{origem,ponta:p,preferencia:[0,-1,0],atual:Some(d),impedida:None,epoca:t(199),cre:[1,2,3],con:[4,5,6],cpro:LimitesComprimento::novo(&[37_000u128.pow(2),2]),chave:ChaveEmpate{semente:55,upro:7,ramo:0,decisao:1234},plano:Some(9),inicio_plano:p,pendente:Some(PendentePrimario::CurvaNecessaria),direcao_material:d,em_voo:BTreeMap::from([(3,i)]),previsoes:BTreeMap::from([(3,e)])};
        let b=codificar(&a,1<<20).unwrap();let r=decodificar(&b,c,1<<20,100,55,7).unwrap();
        assert_eq!(codificar(&r,1<<20).unwrap(),b);assert_eq!(r.em_voo,a.em_voo);assert_eq!(r.previsoes,a.previsoes);assert_eq!(r.chave.decisao,1234);
        assert!(decodificar(&b,c,1<<20,100,56,7).is_none());
        for n in 0..b.len(){assert!(decodificar(&b[..n],c,1<<20,100,55,7).is_none());}
        println!("S485 ramo e incidências em trânsito: chave de sorteio, relógios, comprimentos e previsões intactos");
    }
}

#[cfg(feature="certificacao-numerica")]
mod checkpoint_regional{
    use super::*;
    use super::super::{ustr_encaminhamento::LeitorSinal,upro_peca_universo::{PecaUniverso,PecaInterrompida,PecaFracionaria},upro_tateamento::{Tateador,Sonda}};
    use crate::adam::transducao::origens_fisicas::CatalogoRaizesCandidato;
    fn num(b:&mut Vec<u8>,n:u64){b.extend(n.to_le_bytes());}
    fn tempo(b:&mut Vec<u8>,t:Instante){b.extend(t.femtossegundos().to_le_bytes());}
    fn blob(b:&mut Vec<u8>,v:Vec<u8>,max:usize)->Option<()>{if b.len().checked_add(8)?.checked_add(v.len())?>max{return None;}num(b,v.len()as u64);b.extend(v);Some(())}
    fn ler_blob<'a>(l:&mut LeitorSinal<'a>,max:usize)->Option<&'a[u8]>{let n=usize::try_from(l.u64()?).ok()?;if n>max{return None;}l.ler(n)}
    fn quant(l:&mut LeitorSinal<'_>,max:u64)->Option<u64>{let n=l.u64()?;(n<=max).then_some(n)}
    fn booleano(l:&mut LeitorSinal<'_>)->Option<bool>{match l.u8()?{0=>Some(false),1=>Some(true),_=>None}}
    impl CrescimentoRegionalCandidato{
        /// Snapshot somente em fronteira fechada da agenda. Nenhuma
        /// nova decisão de crescimento, sorteio ou liberação ao ler.
        pub(crate) fn checkpoint(&self,agora:Instante,max:usize)->Option<Vec<u8>>{
            let mut b=b"V21REG01".to_vec();tempo(&mut b,agora);num(&mut b,self.semente);num(&mut b,self.proximo_id);
            b.push(u8::from(self.modo_curva));b.push(u8::from(self.imobilidade_curva_ativa));
            blob(&mut b,self.mapa.checkpoint(agora,max)?,max)?;
            num(&mut b,self.ramos.len()as u64);
            for (&k,r) in &self.ramos{num(&mut b,k);blob(&mut b,checkpoint_ramo::codificar(r,max)?,max)?;}
            macro_rules! mapa_peca{($m:expr)=>{num(&mut b,$m.len()as u64);for (&k,v) in $m{num(&mut b,k);blob(&mut b,v.checkpoint(max)?,max)?;}}}
            macro_rules! lista_peca{($m:expr)=>{num(&mut b,$m.len()as u64);for v in $m{blob(&mut b,v.checkpoint(max)?,max)?;}}}
            mapa_peca!(&self.curva_ativa);lista_peca!(&self.curvas);lista_peca!(&self.interrompidas);
            mapa_peca!(&self.fracionarias_ativas);lista_peca!(&self.fracionarias);
            num(&mut b,self.bases_fracionarias.len()as u64);for (&k,v) in &self.bases_fracionarias{num(&mut b,k);for a in v{num(&mut b,*a);}}
            num(&mut b,self.tateador.len()as u64);for (&k,v) in &self.tateador{num(&mut b,k);blob(&mut b,v.checkpoint(),max)?;}
            num(&mut b,self.sonda_ativa.len()as u64);for (&k,v) in &self.sonda_ativa{num(&mut b,k);num(&mut b,v.grau);match v.lado{None=>b.push(0),Some(x)=>{b.push(1);num(&mut b,x);}}}
            num(&mut b,self.previsoes_curvas.len()as u64);
            for v in self.previsoes_curvas.values(){num(&mut b,v.upro);num(&mut b,v.peca);checkpoint_ramo::put_i(&mut b,v.incidencia);tempo(&mut b,v.instante);tempo(&mut b,v.pose_em);b.extend(v.elapsed.to_le_bytes());}
            num(&mut b,self.imoveis_curvos.len()as u64);for (&k,&(id,t)) in &self.imoveis_curvos{num(&mut b,k);num(&mut b,id);tempo(&mut b,t);}
            (b.len()<=max).then_some(b)
        }
        pub(crate) fn restaurar_checkpoint(d:&[u8],agora:Instante,c:&CatalogoRaizesCandidato,max:usize,max_n:u64,max_caixas:u64)->Option<Self>{
            if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21REG01"||l.instante()?!=agora{return None;}
            let semente=l.u64()?;let proximo_id=l.u64()?;if proximo_id==0{return None;}
            let modo_curva=booleano(&mut l)?;let imobilidade_curva_ativa=booleano(&mut l)?;
            let mapa=MapaAvancosCandidato::restaurar_checkpoint(ler_blob(&mut l,max)?,agora,max,max_n,max_caixas,(25_000_000,10000))?;
            let mut ramos=BTreeMap::new();
            for _ in 0..quant(&mut l,max_n)?{let k=l.u64()?;let r=checkpoint_ramo::decodificar(ler_blob(&mut l,max)?,c,max,max_n,semente,k)?;if r.epoca>agora||ramos.insert(k,r).is_some(){return None;}}
            macro_rules! mapa_peca{($ty:ty)=>{{let mut m=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let k=l.u64()?;let v=<$ty>::restaurar_checkpoint(ler_blob(&mut l,max)?,max,max_n)?;if v.identidade().1!=k||!ramos.contains_key(&k)||m.insert(k,v).is_some(){return None;}}m}}}
            macro_rules! lista_peca{($ty:ty)=>{{let mut v=vec![];for _ in 0..quant(&mut l,max_n)?{let x=<$ty>::restaurar_checkpoint(ler_blob(&mut l,max)?,max,max_n)?;if !ramos.contains_key(&x.identidade().1){return None;}v.push(x);}v}}}
            let curva_ativa=mapa_peca!(PecaUniverso);let curvas=lista_peca!(PecaUniverso);let interrompidas=lista_peca!(PecaInterrompida);
            let fracionarias_ativas=mapa_peca!(PecaFracionaria);let fracionarias=lista_peca!(PecaFracionaria);
            let mut bases_fracionarias=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let k=l.u64()?;let v=[l.u64()?,l.u64()?,l.u64()?];if !ramos.contains_key(&k)||bases_fracionarias.insert(k,v).is_some(){return None;}}
            let mut tateador=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let k=l.u64()?;let v=Tateador::restaurar_checkpoint(ler_blob(&mut l,max)?)?;if !ramos.contains_key(&k)||tateador.insert(k,v).is_some(){return None;}}
            let mut sonda_ativa=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let k=l.u64()?;let grau=l.u64()?;let lado=if booleano(&mut l)?{Some(l.u64()?)}else{None};let v=Sonda{grau,lado};let mut tat=*tateador.get(&k)?;tat.confirmar_avanco(v).ok()?;if !curva_ativa.contains_key(&k)||sonda_ativa.insert(k,v).is_some(){return None;}}
            let mut previsoes_curvas=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{
                let upro=l.u64()?;let peca=l.u64()?;let incidencia=checkpoint_ramo::get_i(&mut l,c)?;let instante=l.instante()?;let pose_em=l.instante()?;let elapsed=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);
                let v=IncidenciaNaPontaCurva{upro,peca,incidencia,instante,pose_em,elapsed};if instante<agora||pose_em>instante||incidencia.fonte>instante||ramos.get(&upro)?.em_voo.get(&incidencia.ordinal)!=Some(&incidencia)||previsoes_curvas.insert((upro,incidencia.ordinal),v).is_some(){return None;}
            }
            let mut imoveis_curvos=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let k=l.u64()?;let id=l.u64()?;let t=l.instante()?;if !ramos.contains_key(&k)||t>agora||id>=proximo_id||imoveis_curvos.insert(k,(id,t)).is_some(){return None;}}
            let out=Self{mapa,ramos,proximo_id,semente,modo_curva,curva_ativa,curvas,interrompidas,fracionarias_ativas,fracionarias,bases_fracionarias,tateador,sonda_ativa,previsoes_curvas,imoveis_curvos,imobilidade_curva_ativa};
            if !l.fim(){return None;}let mut ids=std::collections::BTreeSet::new();
            for p in out.pecas_materiais(){let(id,_,ramo,_)=p.identidade();if ramo!=0||id>=proximo_id||id==0||!ids.insert(id){return None;}}
            for (&u,r) in &out.ramos{if let Some(id)=r.plano{let a=out.mapa.ativo(id)?;if id>=proximo_id||a.upro!=u||a.ramo!=0{return None;}}}
            for e in out.previsoes_curvas.values(){let p=out.pecas_materiais().find(|p|p.identidade().0==e.peca&&p.identidade().1==e.upro)?;
                if e.pose_em>p.fim().ok()?||e.pose_em.femtossegundos().checked_sub(p.inicio().ok()?.femtossegundos())?!=e.elapsed{return None;}}
            // Verificar representação canônica, inclusive ordem das
            // listas históricas; não reajustar nem completar o estado.
            if out.checkpoint(agora,max)?.as_slice()!=d{return None;}Some(out)
        }
    }
    #[test]
    fn s487_checkpoint_regional(){
        if std::env::var_os("V21_CHECKPOINT_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,upro_tateamento::ResultadoSonda};
        let path=std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap();
        let malha=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let fixture=super::super::ril_configuracao::carregar_fixture();let c=fixture.raizes();
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();
        let t=Instante::de_femtossegundos(10*FS_PM_BASAL);let agora=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
        let p=Voxel::novo(-5576482585,6770000000,-68535427);let max=16<<20;
        let mut reg=if std::env::var("V21_CHECKPOINT_MODO").unwrap()=="produzir"{
            let mut r=CrescimentoRegionalCandidato::novo(0x53444f4d).unwrap();r.habilitar_curva_real().unwrap();
            let mut ps=r.preparar_controle_lote_curvo(&malha,p,t).unwrap();ps.sort_by_key(|x|x.upro);
            let _b=ps.pop().unwrap();let mut a=ps.pop().unwrap();let af=a.peca.trajeto_ao_fim().unwrap();let mut ap=af.passos().last().unwrap().clone();ap.k1=0;
            let(id,u,ramo,_)=a.peca.identidade();a.peca=PecaUniverso::nova(id,u,ramo,t,a.peca.prefixo().clone(),ap).unwrap();
            let mut tat=Tateador::novo(af.escala());let ResultadoSonda::Proposta(sonda)=tat.propor(||panic!("reta não sorteia"),|_|Permissao::Livre).unwrap()else{panic!()};
            a.tat=tat;a.sonda=sonda;r.controle_pendencia_curva(11,false).unwrap();r.inserir_controle_incidencia_curva(u,t).unwrap();
            let (_,ev)=r.admitir_lote_curvo(&malha,t,vec![a]).unwrap().unwrap();assert_eq!(ev.len(),1);assert!(ev[0].instante>agora);
            let b=r.checkpoint(agora,max).unwrap();std::fs::write(dir.join("regional.bin"),&b).unwrap();
            assert!(CrescimentoRegionalCandidato::restaurar_checkpoint(&b[..b.len()-1],agora,c,max,1000,100000).is_none());r
        }else{let b=std::fs::read(dir.join("regional.bin")).unwrap();CrescimentoRegionalCandidato::restaurar_checkpoint(&b,agora,c,max,1000,100000).unwrap()};
        let e=*reg.previsoes_curvas.values().next().unwrap();let antes=reg.material_historico_misto(p,agora).unwrap();
        assert!(reg.confirmar_encontro_curvo(e,e.instante).unwrap());assert!(!reg.confirmar_encontro_curvo(e,e.instante).unwrap());
        let dados=format!("{:?}|{:?}|{:?}",e,antes,reg.material_historico_misto(p,e.instante).unwrap());let finalizado=reg.checkpoint(e.instante,max).unwrap();
        if std::env::var("V21_CHECKPOINT_MODO").unwrap()=="produzir"{std::fs::write(dir.join("continuo.bin"),finalizado).unwrap();std::fs::write(dir.join("eventos.txt"),dados).unwrap();println!("S487 referência regional: peça ativa, incidência em voo e material confirmado");}
        else{assert_eq!(std::fs::read(dir.join("continuo.bin")).unwrap(),finalizado);assert_eq!(std::fs::read_to_string(dir.join("eventos.txt")).unwrap(),dados);println!("S487 retomada regional: material e encontro posterior idênticos, sem duplicação");}
    }
}
