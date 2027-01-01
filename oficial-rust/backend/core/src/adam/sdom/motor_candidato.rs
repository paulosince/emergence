//! S130 — união das peças no relógio comum, sem resultado pré-programado.
//! Mesma agenda para trilhos Ustr e dinâmica local Uint. PCRT (corpo,
//! owner, referência constituída) é distinta do acesso/integração.
//! Chegadas Uint INSTRUMENTAIS são permitidas somente na auditoria;
//! o motor oficial precisará de trajetos Upro e contatos reais, não deste
//! ponto de entrada. Dispersão não é convertida em chegada de Uint.
use std::collections::BTreeMap;
use crate::{Instante,tempo::agenda::{Agenda,ErroAgenda}};
use crate::adam::pcrt::{catalogo_sinais::{CatalogoSinais,RegiaoFuncional,ErroSinal},disco_terminal::{DiscoTerminal,PacoteDiscoUpro,ErroDisco},dispersao::{RAIO_OPERACIONAL_PM,SinalPlasticidade}};
#[cfg(feature="certificacao-numerica")]
use crate::adam::transducao::{transdutor_certificado::{EmissaoUtrdCertificada,LoteUtrdCertificado},origens_fisicas::EmissaoNaRaizCandidata};
use crate::adam::transducao::{transdutor_candidato::LoteUtrdCandidato,origens_fisicas::{CatalogoRaizesCandidato,EmissaoNaRaizExecucao,ErroOrigemFisica},quanta::{teto_fs,teto_amostra_fs}};
use super::{ustr_transporte_candidato::{ProcessadorUstrCandidato,Evento as EventoUstr,RegistroEvento,ErroTransporte},
    uint_estado_candidato::{EstadoUintsCandidato,ErroEstado},integracao::{Arrival,Effect},
    ustr_trilhos::PontaRef,ustr_encaminhamento::Sinal,
    cpro_estado_candidato::{EstadoCproCandidato,ErroCpro,InicioCproCandidato,EncontroPonta,LugarPonta},
    aproximacao_agenda_candidata::{PlanoAproximacaoVaziaCandidato,ErroPlanoAproximacao,MarcoAproximacao,RegistroAproximacao},
    crescimento_regional_candidato::{PlanoCrescimentoRegional,CrescimentoRegionalCandidato,ErroPrimario,NascimentoPrimario,IncidenciaNaPontaRegional,PendentePrimario},upro_avancos_ativos::FronteiraAvanco};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EventoMotor{
    Ustr(EventoUstr),
    #[cfg(feature="certificacao-numerica")]
    Utrd(EmissaoUtrdCertificada),
    #[cfg(feature="certificacao-numerica")]
    UtrdNaRaiz(EmissaoNaRaizCandidata),
    UtrdExecucao(EmissaoNaRaizExecucao),
    EncontroCpro(EncontroPonta),
    MarcoAproximacao(MarcoAproximacao),
    EncontroAproximacao(RegistroAproximacao),
    InicioRegional(crate::adam::transducao::transdutor_candidato::OrigemTransdutiva),
    FronteiraRegional,
    EncontroPontaRegional(IncidenciaNaPontaRegional),
    #[cfg(feature="certificacao-numerica")]
    EncontroPontaCurva(super::crescimento_regional_candidato::IncidenciaNaPontaCurva),
    ChegadaUintInstrumental{uint:u64,entrada:Arrival},
    PrazoUint{uint:u64},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SppRegionalObservado{
    pub encontro:IncidenciaNaPontaRegional,pub sinal:Sinal,
    /// None apenas na saída Cpro sem disco regional já crescido;
    /// nunca fabricar a orientação de uma extremidade antiga.
    pub disco:Option<PacoteDiscoUpro>,
    /// Ausência certificada de receptor Ustr potencial e de Uint
    /// existente. Caso contrário a dispersão ainda precisa resolver.
    pub sem_receptor_potencial:bool,
}
/// Emissão física no disco analítico. Desvelar a face sem
/// arredondar centro/normal. Enquanto não for dispersa, preservá-la.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SppCurvoPendente{pub encontro:super::crescimento_regional_candidato::IncidenciaNaPontaCurva,pub sinal:Sinal}
/// S258: solicitação material de terminal ainda NÃO é emissão.
/// Preservar identidade, fonte e instante até comprovar exposição,
/// dispersão e receptor; não transformar trilho em atalho extracelular.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TerminalPendente{
    pub requisicao:super::ustr_dispersao::RequisicaoDispersao,
    pub dados:crate::adam::pcrt::catalogo_sinais::DadosSinal,
}
/// S259: insumo observável de PCRT, não decisão constitutiva.
/// A chegada efetiva no centro da estação conserva ramo, emissão,
/// grandeza e fonte. Não há grupo fabricado nem Uint instalada.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MarcaEstacaoObservada{
    pub ustr:u64,pub centro:crate::Voxel,pub sinal:Sinal,
    pub marca:crate::adam::pcrt::grupos_locais::MarcaLocal,
}
/// S269: certificado de que o evento EXATO processado antecede
/// estritamente todo efeito possível dos SPPs ainda pendentes.
/// Não é chegada escolhida de nenhum desses SPPs.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct HorizonteCausalInicial{pub quantum:Instante,pub primeiro_efeito:Instante,pub pendentes:usize}
/// S276: estação física com tempo dependente certificado.
/// Não converter para MarcaLocal exata sem refino.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MarcaEstacaoIntervalar{
    pub ustr:u64,pub centro:crate::Voxel,pub sinal:Sinal,
    pub marca:crate::adam::pcrt::intervalo_causal::MarcaIntervalar,
    pub tempo:crate::adam::pcrt::intervalo_causal::TempoDependente,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TerminalIntervalarPendente{
    pub fonte:PontaRef,pub sinal:Sinal,
    pub tempo:crate::adam::pcrt::intervalo_causal::TempoDependente,
    pub limites:crate::adam::pcrt::intervalo_causal::IntervaloInstante,
}
/// S398: estados observáveis dos filhos da primeira procura.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum EstadoPedidoProcura{Agendado,TerminalPendente,EmissaoPendente,Disponivel,Expirado,Impedido}
/// S400: limites por partida, para auditoria causal. Não
/// é a duração da busca (a composição/retorno ficam pendentes).
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Debug,PartialEq,Eq)]
struct LimitesIdaPartida{
    estados:Vec<(u8,EstadoPedidoProcura)>,
    limite_inferior_ausencia:Instante,
    cota_superior_ida:Instante,
    ida_resolvida:bool,
}
/// S404: janela física externa de uma partida local. O fim
/// continua ligado ao relógio da chegada ao soma. Não é
/// evento de fechamento, nem prova de ausência de SPI.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct CotaRespostaPartida{
    captadoras:usize,
    fim_ida:crate::adam::pcrt::intervalo_causal::TempoDependente,
    retorno:crate::Duracao,
    fim_resposta:crate::adam::pcrt::intervalo_causal::TempoDependente,
    limites:crate::adam::pcrt::intervalo_causal::IntervaloInstante,
}
/// S386: emissão de disco Ustr materialmente demonstrada na
/// agenda dependente. A face é SOMENTE testemunho de exposição:
/// a fonte física é a geometria integral da extremidade.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct EmissaoDiscoUstrDependente{
    pub(super) pedido:TerminalIntervalarPendente,
    pub(super) dados:crate::adam::pcrt::catalogo_sinais::DadosSinal,
    pub(super) forma:super::ustr_morfologia::FormaUstr,
    pub(super) testemunho:crate::adam::pcrt::dispersao::FaceMaterial,
    pub(super) fim_disponibilidade:crate::adam::pcrt::intervalo_causal::TempoDependente,
}
#[derive(Debug)]
pub struct LoteIntervalar{pub marcas:Vec<MarcaEstacaoIntervalar>,pub terminais:Vec<TerminalIntervalarPendente>,pub terminais_inibidos_ril:Vec<TerminalIntervalarPendente>}
/// S287 (contrato candidato, sem escolha padrão): delimitar
/// dispersão externa das Ustrs independentemente dos trilhos.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EscopoDispersaoUstr{RedeRepresentacional,IncluiUstr}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TerminalSemReceptorRepresentacional{
    Exato(TerminalPendente),Dependente(TerminalIntervalarPendente)
}
#[derive(Debug)]
pub struct LoteMotor{pub instante:Instante,pub ustr:Vec<RegistroEvento>,pub uints:Vec<(u64,Effect)>,
    pub utrd_execucao:Vec<EmissaoNaRaizExecucao>,
    pub cpro_inicios:Vec<InicioCproCandidato>,
    /// Eventos efetivos no quantum atual. Dentro da Cpro não gera
    /// entrega futura; chegada à saída não equivale a chegada Uint.
    pub cpro_encontros:Vec<EncontroPonta>,
    pub aproximacao_marcos:Vec<MarcoAproximacao>,
    pub aproximacao_encontros:Vec<RegistroAproximacao>,
    pub nascimentos_regionais:Vec<NascimentoPrimario>,pub fronteiras_regionais:Vec<FronteiraAvanco>,
    pub encontros_regionais:Vec<IncidenciaNaPontaRegional>,pub pendencias_regionais:Vec<(u64,PendentePrimario)>,
    pub detalhes_pendencias_regionais:Vec<(u64,crate::Voxel,[i64;3],Option<super::upro_avanco_tempo::DirecaoLocal>,PendentePrimario)>,
    pub spp_regionais:Vec<SppRegionalObservado>,
    #[cfg(feature="certificacao-numerica")] pub spp_curvos:Vec<SppCurvoPendente>,
    pub terminais_pendentes:Vec<TerminalPendente>,
    pub terminais_inibidos_ril:Vec<TerminalPendente>,
    pub marcas_estacoes:Vec<MarcaEstacaoObservada>,
    pub horizonte_causal:Option<HorizonteCausalInicial>,
    pub horizonte_intervalar:Option<Instante>,
    #[cfg(feature="certificacao-numerica")]
    pub utrd_na_fronteira:Vec<EmissaoUtrdCertificada>,
    #[cfg(feature="certificacao-numerica")]
    pub utrd_nas_raizes:Vec<EmissaoNaRaizCandidata>,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMotor{GateRil(crate::adam::pcrt::ril_marcas_locais::ErroMarcaRil),Agenda(ErroAgenda),Ustr(ErroTransporte),Uint(ErroEstado),PrazoNaoAgendado(Instante),Bloqueado,UtrdJaInstalada,LoteUtrdInvalido,OrigemFisica(ErroOrigemFisica),Cpro(ErroCpro),CproJaInstalada,CproSemRaiz,Aproximacao(ErroPlanoAproximacao),AproximacaoNaoVazia,Crescimento(ErroPrimario),CrescimentoJaInstalado,CrescimentoPendente,DispersaoPendente,Sinal(ErroSinal),Disco(ErroDisco),CaptacaoInicialInconsistente,GrupoLocal(crate::adam::pcrt::grupos_locais::ErroGrupoLocal),EventoIntervalarPendente,RefinoIntervalarPendente,FronteiraProcuraPendente,OndaIntervalar(super::ustr_onda_trilhos::ErroOndaDependente),Intervalo(crate::adam::pcrt::intervalo_causal::ErroIntervalo),CertificarCaptacao(super::captacao_disco_ril::ErroCertificarCaptacao)}
/// S373: condição necessária, nunca suficiente, de acesso à
/// superfície de uma futura soma Uint. Todo voxel material Ustr
/// está a ≤25µm de seu centro (S103, não distância pelo território).
/// A esfera Uint tem raio 7,5µm. As duas faces exteriores podem
/// deslocar cada voxel corporal 1pm, e o alcance aceito é ≤2µm.
/// Logo a desigualdade triangular dá um limite de 34.500.002pm.
/// Usa a distância mínima até AABB externa da célula, NÃO
/// presume que todo ponto da caixa pertença à célula.
#[cfg(feature="certificacao-numerica")]
fn pode_alcancar_soma_em_caixa(fonte:crate::Voxel,c:crate::espaco::influencia::Caixa)->bool{
    use super::parametros::{USTR_CREATION_RADIUS_PM,UINT_DIAMETRO_PM};
    let r=(USTR_CREATION_RADIUS_PM as u128)+(UINT_DIAMETRO_PM/2) as u128+RAIO_OPERACIONAL_PM+2;
    let lo=c.min();let hi=c.max();
    let d=[fonte.x.abs_diff(fonte.x.clamp(lo.x,hi.x)),fonte.y.abs_diff(fonte.y.clamp(lo.y,hi.y)),fonte.z.abs_diff(fonte.z.clamp(lo.z,hi.z))];
    // Evitar overflow da soma para coordenadas extremas: se
    // qualquer componente já ultrapassa o limite, prova completa.
    d.iter().all(|&x|u128::from(x)<=r)&&d.into_iter().map(|x|u128::from(x).pow(2)).sum::<u128>()<=r*r
}
/// S437: distância mínima entre a caixa das faces exteriores
/// do disco e a caixa dos centros possíveis de Uint. Somente
/// condição necessária de alcance; a separação é prova, a
/// proximidade não é recepção. Toda matéria mantém os voxels.
#[cfg(feature="certificacao-numerica")]
fn caixas_podem_alcancar(a:crate::espaco::influencia::Caixa,b:crate::espaco::influencia::Caixa,r:u128)->bool{
    let (al,ah,bl,bh)=(a.min(),a.max(),b.min(),b.max());
    let d=[(al.x,ah.x,bl.x,bh.x),(al.y,ah.y,bl.y,bh.y),(al.z,ah.z,bl.z,bh.z)].map(|(l,h,k,j)|{
        if h<k{h.abs_diff(k)}else if j<l{j.abs_diff(l)}else{0}
    });
    if d.iter().any(|&x|u128::from(x)>r){return false;}
    let Some(r2)=r.checked_mul(r)else{return true;};
    let Some(d2)=d.iter().try_fold(0u128,|n,&d|n.checked_add(u128::from(d).pow(2)))else{return true;};
    d2<=r2
}
/// S371: prova consultável vinculada ao estado físico que a
/// originou. O empréstimo impede avançar/mutar o motor enquanto
/// o certificado for usado. Nenhuma chegada exata é publicada.
#[cfg(feature="certificacao-numerica")]
pub(super) struct PrefixoRilCertificado<'m,'a>{
    motor:&'m MotorCandidato<'a>,
    pub(super) registro:crate::adam::pcrt::intervalo_causal::RegistroRilDependente,
    entradas:BTreeMap<Sinal,(crate::adam::pcrt::intervalo_causal::BaseTemporal,u64)>,
    mapas:BTreeMap<u64,BTreeMap<u64,u128>>,
    alvos_ril:std::collections::BTreeSet<u64>,
    pub(super) visitas:u64,pub(super) visitas_incertas:u64,
    pub(super) expirados:u64,pub(super) vivos:u64,pub(super) terminais_incertos:u64,
    pedidos_vivos:Vec<(Sinal,PontaRef,crate::adam::pcrt::intervalo_causal::TempoDependente)>,
}
#[cfg(feature="certificacao-numerica")]
impl PrefixoRilCertificado<'_,'_>{
    /// S378: cota da janela para a primeira liberação LOCAL
    /// autorizada. Uma Uint alcançada fora da célula também
    /// pode responder (Paulo 31/12 09h23). Não usamos a célula
    /// para excluir receptores. Para soma Uint inicial, qualquer
    /// captação SPI em outra Ustr fica no raio
    /// 25µm (emissora) + 2µm (SPP) + 15µm (diâmetro Uint)
    /// + 2µm (SPI) + 25µm (captadora) + 4pm (faces exteriores).
    /// A desigualdade triangular é só cota conservadora, não
    /// trajetória nem prova de recepção/ausência. Geometria
    /// estática; não se aplica a outros corpos ou à rede dinâmica.
    pub(super) fn limites_resposta_liberacao_local(&self,indice:usize,orcamento_fs:u128)
        ->Option<(usize,usize,Instante,crate::Duracao,Instante)>{
        use crate::adam::pcrt::{grupos_locais::Localidade,dispersao::DISPONIBILIDADE};
        use super::{ustr_onda_trilhos::atrasos_primeiras_visitas,ustr_tempo::{atraso,ConvencaoAtraso}};
        let Localidade::SomaUstr{id,..}=self.registro.local else{return None;};
        let insumos=self.insumos_procura(indice)?;
        let o=self.motor.onda_intervalar.as_ref()?;
        let p=self.motor.ustrs.plano_regional()?;
        let ids=insumos.partidas_liberadas(|a,b|o.ordem_tempos(a,b)).ok()?;
        let ss=self.entradas.keys().filter(|&&s|self.motor.sinais.dados(s).is_some_and(|d|ids.contains(&d.id))).copied().collect::<std::collections::BTreeSet<_>>();
        if ss.len()!=ids.len(){return None;}
        let filhos=self.projetar_pedidos_do_grupo(indice)?;
        let pedidos=filhos.iter().filter(|q|ss.contains(&q.sinal)).collect::<Vec<_>>();
        if pedidos.len()!=ss.len()*p.pontas(id).ok()?.len(){return None;}
        let mut fim_ida=insumos.limites.maximo;
        for q in &pedidos{
            let fim=o.limites(q.tempo.somar(DISPONIBILIDADE).ok()?).ok()?.maximo;
            fim_ida=fim_ida.max(fim);
        }
        // Usar a caixa do disco orientado, e não uma origem
        // pontual ou um halo de influência. O raio de consulta
        // cobre TODAS as faces do disco, inclusive as incertas.
        // Depois de chegar à Uint, o SPI pode sair pelo outro
        // lado da soma; nenhuma fronteira RIL é filtro.
        let resto=super::parametros::USTR_CREATION_RADIUS_PM+super::parametros::UINT_DIAMETRO_PM+2*i64::try_from(RAIO_OPERACIONAL_PM).ok()?+3;
        let forma=p.forma(id).ok()?;
        let mut captadoras=std::collections::BTreeSet::new();
        let mut pontas=std::collections::BTreeSet::new();
        for q in &pedidos{pontas.insert(q.fonte);}
        for ponta in pontas{
            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&forma,ponta.prolongamento).ok()?;
            let (lo,hi)=disco.caixa_faces_exteriores().ok()?;
            let t=p.trilho(ponta).ok()?.terminal;
            let canto=crate::Voxel::novo(if t.x.abs_diff(lo.x)>t.x.abs_diff(hi.x){lo.x}else{hi.x},
                if t.y.abs_diff(lo.y)>t.y.abs_diff(hi.y){lo.y}else{hi.y},
                if t.z.abs_diff(lo.z)>t.z.abs_diff(hi.z){lo.z}else{hi.z});
            let d2=crate::medidas::DistanciaEntreVoxels::medir(t,canto)?.quadrado_pm2();
            let r=i64::try_from(crate::medidas::raiz_inteira_teto(d2)).ok()?.checked_add(resto)?;
            // centros_para_esfera inclui 25µm implícitos e
            // limita a consulta local a 42µm. Aqui o raio já
            // incorpora o corpo das captadoras; varredura exata
            // de centros, sem somar o raio novamente nem truncar.
            let rr=u128::try_from(r).ok()?;
            let xs=p.material().snapshot().centros().filter_map(|(u,v)|{
                let d=[t.x.abs_diff(v.x),t.y.abs_diff(v.y),t.z.abs_diff(v.z)];
                (d.iter().all(|&x|u128::from(x)<=rr)&&d.iter().map(|&x|u128::from(x).pow(2)).sum::<u128>()<=rr*rr).then_some(u)
            }).collect::<Vec<_>>();
            println!("S378 disco {:?} terminal {:?} cota {}pm, captadoras={}",ponta,t,r,xs.len());
            captadoras.extend(xs);
        }
        if !captadoras.contains(&id){return None;}
        let retorno=atrasos_primeiras_visitas(p,id,orcamento_fs).ok()?;
        let mut d=0u128;
        for u in &captadoras{d=d.max(*retorno.get(u)?);}
        let interno=atraso(super::parametros::USTR_CREATION_RADIUS_PM as u128,ConvencaoAtraso::PorQuantum).ok()?;
        let volta=crate::Duracao::de_femtossegundos(d.checked_add(interno.femtossegundos())?.checked_add(DISPONIBILIDADE.femtossegundos())?);
        let fim=fim_ida.somar(volta)?;
        if fim>=insumos.teto_estrito_prazo{return None;}
        Some((pedidos.len(),captadoras.len(),fim_ida,volta,fim))
    }

    /// S376: limites físicos externos da procura na região RIL
    /// desta demanda, sob geometria estática e captação de SPI
    /// pela rede de trilhos. Não são um evento publicado, um
    /// prazo de marca, nem prova de que toda a onda foi executada.
    /// A procura real deve resolver recepções e quaisquer efeitos
    /// pendentes antes de autorizar constituição.
    pub(super) fn limites_janela_resposta_estatica(&self,indice:usize,c:&super::ril_configuracao::ConfiguracaoRilCandidata,orcamento_fs:u128)
        ->Option<(usize,Instante,crate::Duracao,Instante)>{
        use crate::adam::{transducao::transdutor_candidato::UtrdAuditiva,pcrt::{grupos_locais::Localidade,intervalo_causal::TempoDependente,dispersao::DISPONIBILIDADE}};
        use super::{ustr_onda_trilhos::atrasos_primeiras_visitas,ustr_tempo::{atraso,ConvencaoAtraso}};
        let Localidade::SomaUstr{id:mediadora,voxel}=self.registro.local else{return None;};
        let insumos=self.insumos_procura(indice)?;
        let p=self.motor.ustrs.plano_regional()?;
        let o=self.motor.onda_intervalar.as_ref()?;
        let mut caixas=vec![];
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            let f=c.campo(lado);
            if f.localizar(voxel).ok()?==Some(insumos.celula){caixas.push(f.caixa_celula(insumos.celula).ok()??);}
        }
        if caixas.is_empty(){return None;}
        // Necessidade geométrica para soma inicial de Uint. Não usa
        // ownership como meio nem presume contato ou recepção.
        let candidatas=p.material().snapshot().centros().filter_map(|(id,v)|
            caixas.iter().any(|&caixa|pode_alcancar_soma_em_caixa(v,caixa)).then_some(id)).collect::<Vec<_>>();
        if candidatas.is_empty()||!candidatas.contains(&mediadora){return None;}
        // Um orçamento de busca não é um tempo do universo.
        // Se faltar qualquer nó relevante, não declarar um limite.
        let retorno=atrasos_primeiras_visitas(p,mediadora,orcamento_fs).ok()?;
        let mut d_volta=0u128;
        for &id in &candidatas{d_volta=d_volta.max(*retorno.get(&id)?);}
        // A distância inteira de captação na matéria Ustr é
        // no máximo 25µm (S103), com a convenção mais conservadora
        // de arredondamento por pm. A rede é não dirigida: as
        // junções compartilham a mesma face e o peso é simétrico.
        let interno=atraso(super::parametros::USTR_CREATION_RADIUS_PM as u128,ConvencaoAtraso::PorQuantum).ok()?;
        let volta=crate::Duracao::de_femtossegundos(d_volta.checked_add(interno.femtossegundos())?.checked_add(DISPONIBILIDADE.femtossegundos())?);
        let mut terminais=BTreeMap::new();
        for &id in &candidatas{
            let mut d=0u128;
            for ponta in p.pontas(id).ok()?{
                let r=p.trilho(ponta).ok()?;
                if let Some((q,j))=r.juncao{
                    let rev=p.trilho(q).ok()?;
                    if rev.juncao!=Some((ponta,j)){return None;}
                }
                d=d.max(r.duracao.femtossegundos());
            }
            terminais.insert(id,d);
        }
        let mut fim_ida=insumos.limites.maximo;
        // Cada marca é a mesma onda prévia, não um reenvio
        // artificial no instante da convergência.
        for (m,_) in &insumos.marcas{
            let s=*self.entradas.keys().find(|&&s|self.motor.sinais.dados(s).is_some_and(|d|d.id==m.id))?;
            let &(base,raiz)=self.entradas.get(&s)?;
            let caminho=self.mapas.get(&raiz)?;
            for &id in &candidatas{
                let d=caminho.get(&id)?.checked_add(terminais[&id])?;
                let t=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)}.somar(DISPONIBILIDADE).ok()?;
                fim_ida=fim_ida.max(o.limites(t).ok()?.maximo);
            }
        }
        // A cota de retorno supõe emissão quando a recepção é
        // avaliada. Caso exista efeito posterior pendente, não
        // permite encerrar por esta cota. Tampouco escolhe o
        // quantum real do último efeito com base em um máximo.
        let fim=fim_ida.somar(volta)?;
        if fim>=insumos.teto_estrito_prazo{return None;}
        Some((candidatas.len(),fim_ida,volta,fim))
    }

    /// S393: localizar o PRIMEIRO pedido terminal autorizável
    /// na onda estática, inclusive todas as outras estações
    /// candidatas RIL. Não decidir ordem por limite inferior:
    /// se qualquer autorização/precedência capaz de interferir
    /// permanecer incerta, não produzir um plano.
    /// Não é emissão, nem autoriza salto de estado.
    pub(super) fn planejar_primeiro_terminal_gate(&self)->Option<(Vec<TerminalIntervalarPendente>,usize,usize)>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,MarcaIntervalar,OrdemProvada};
        let g=self.motor.gate_ril.as_ref()?;
        let p=self.motor.ustrs.plano_regional()?;
        let o=self.motor.onda_intervalar.as_ref()?;
        let i=self.insumos_procura(0)?;
        let ids=i.partidas_liberadas(|a,b|o.ordem_tempos(a,b)).ok()?;
        let iniciais=self.projetar_pedidos_do_grupo(0)?.into_iter().filter(|q|self.motor.sinais.dados(q.sinal).is_some_and(|d|ids.contains(&d.id))).collect::<Vec<_>>();
        let mut teto=*iniciais.iter().min_by_key(|q|q.limites.minimo)?;
        for q in &iniciais{
            match o.ordem_tempos(q.tempo,teto.tempo).ok()?{OrdemProvada::Antes=>teto=*q,OrdemProvada::MesmoQuantum|OrdemProvada::Depois=>{},OrdemProvada::Indeterminada=>return None}
        }
        let mut candidatos=vec![];let(mut avaliadas,mut autorizadas)=(0,0usize);
        // O mesmo superconjunto certificado S368 cobre todos
        // centros onde alguma relação entre fontes poderia
        // ser compatível, não só a primeira mediadora.
        for &u in &self.alvos_ril{
            let centro=p.material().snapshot().centro(u)?;
            let mut ms=vec![];let mut marcas=vec![];
            for (&s,&(base,r)) in &self.entradas{
                let Some(&d)=self.mapas.get(&r)?.get(&u)else{continue;};
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;
                if chegou.minimo>teto.limites.maximo{continue;}
                let dados=self.motor.sinais.dados(s)?;
                let m=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                ms.push((m,tempo));marcas.push((s,m,tempo));
            }
            let pontas=p.pontas(u).ok()?;
            let dmin=pontas.iter().map(|&pr|p.trilho(pr).ok().map(|tr|tr.duracao.femtossegundos())).collect::<Option<Vec<_>>>()?.into_iter().min()?;
            for (s,m,t) in marcas{
                let primeiro=t.somar(crate::Duracao::de_femtossegundos(dmin)).ok()?;
                if o.ordem_tempos(primeiro,teto.tempo).ok()?==OrdemProvada::Depois{continue;}
                avaliadas+=1;
                match g.autoriza_grupo_intervalar(centro,&ms,t,m.id,o).ok()?{
                    Ok(xs)=>{
                        if !xs.contains(&m.id){continue;}
                        autorizadas+=1;
                        for &fonte in &pontas{
                            let tempo=t.somar(p.trilho(fonte).ok()?.duracao).ok()?;
                            if o.ordem_tempos(tempo,teto.tempo).ok()?==OrdemProvada::Depois{continue;}
                            candidatos.push(TerminalIntervalarPendente{fonte,sinal:s,tempo,limites:o.limites(tempo).ok()?});
                        }
                    },
                    Err(bs)=>{
                        println!("S393 partida potencialmente interfere no primeiro terminal: Ustr={u} sinal={s:?} tempo={t:?} bases={bs:?}");return None;
                    }
                }
            }
        }
        let mut vencedor=*candidatos.iter().min_by_key(|q|q.limites.minimo)?;
        for q in &candidatos{
            match o.ordem_tempos(q.tempo,vencedor.tempo).ok()?{
                OrdemProvada::Antes=>vencedor=*q,OrdemProvada::MesmoQuantum|OrdemProvada::Depois=>{},
                OrdemProvada::Indeterminada=>{println!("S393 primeiro terminal com ordem incerta: {vencedor:?} e {q:?}");return None;}
            }
        }
        let primeiros=candidatos.into_iter().filter(|q|o.ordem_tempos(q.tempo,vencedor.tempo).ok()==Some(OrdemProvada::MesmoQuantum)).collect::<Vec<_>>();
        Some((primeiros,avaliadas,autorizadas))
    }

    /// S385: preparar a primeira onda inibida usando a prova
    /// do prefixo. Só as visitas estritamente anteriores entram
    /// no estado inicial; a elegível e as incertas seguem na
    /// agenda. Não publicar presença de grupo ou chegada exata.
    fn preparar_prefixo_gate(&self)->Option<(super::ustr_onda_trilhos::OndaDependenteCandidata,
        BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>,BTreeMap<(u64,Sinal),bool>,Vec<crate::adam::pcrt::intervalo_causal::TempoDependente>,ResumoPrefixoGate)>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,MarcaIntervalar,OrdemProvada};
        let gate=self.motor.gate_ril.as_ref()?;
        if gate.decisoes.values().any(|&sim|sim)||!self.motor.terminais_intervalares.is_empty(){return None;}
        let o=self.motor.onda_intervalar.as_ref()?;
        let p=self.motor.ustrs.plano_regional()?;
        let corte=self.registro.observado;
        let crate::adam::pcrt::grupos_locais::Localidade::SomaUstr{id:mediadora,..}=self.registro.local else{return None;};
        let i=self.insumos_procura(0)?;
        let ids=i.partidas_liberadas(|a,b|o.ordem_tempos(a,b)).ok()?;
        if ids.len()!=1{return None;}
        let mut ss=self.entradas.keys().filter(|&&s|self.motor.sinais.dados(s).is_some_and(|d|d.id==ids[0]));
        let gatilho=*ss.next()?;if ss.next().is_some(){return None;}
        let mut vistos=BTreeMap::new();let mut registros:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>=BTreeMap::new();
        let mut decisoes=BTreeMap::new();let mut limite=Instante::ZERO;let mut ultimos=vec![];
        for (&s,&(base,r)) in &self.entradas{
            if !matches!(s,Sinal::Ida(_)){return None;}
            let dados=self.motor.sinais.dados(s)?;
            for (&id,&d) in &self.mapas[&r]{
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                if o.ordem_tempos(tempo,corte).ok()?!=OrdemProvada::Antes{continue;}
                let chegou=o.limites(tempo).ok()?;
                if chegou.maximo>self.registro.limites_observado.maximo||dados.fonte>chegou.minimo{return None;}
                if vistos.insert((s,id),tempo).is_some()||decisoes.insert((id,s),false).is_some(){return None;}
                let centro=p.material().snapshot().centro(id)?;
                let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                registros.entry(id).or_default().push(MarcaEstacaoIntervalar{ustr:id,centro,sinal:s,marca,tempo});
                if chegou.maximo>limite{limite=chegou.maximo;ultimos.clear();}
                if chegou.maximo==limite{ultimos.push(tempo);}
            }
        }
        // O prefixo original não pode conter uma visita que
        // a reconstrução não explica integralmente. Refinar
        // estreita intervalos; jamais alargá-los.
        for (&id,ms) in &self.motor.registros_intervalares_estacao{for m in ms{
            let n=registros.get(&id)?.iter().find(|x|x.sinal==m.sinal)?;
            if m.tempo!=n.tempo||m.centro!=n.centro||(m.marca.id,m.marca.fonte,m.marca.magnitude)!=(n.marca.id,n.marca.fonte,n.marca.magnitude)||
                n.marca.chegou.minimo<m.marca.chegou.minimo||n.marca.chegou.maximo>m.marca.chegou.maximo{return None;}
        }}
        for (&k,&v) in &gate.decisoes{if decisoes.get(&k)!=Some(&v){return None;}}
        if let Some(t)=self.motor.ultimo_intervalar{if t>limite{limite=t;ultimos=self.motor.ultimo_lote_intervalar.clone();}}
        let n=vistos.len();
        let (onda,terminais_abreviados,redundantes,pendentes_originais_preservados)=o.preparar_prefixo_inibido(p,&self.entradas,vistos,corte).ok()?;
        Some((onda,registros,decisoes,ultimos,ResumoPrefixoGate{corte,mediadora,gatilho,limite,visitas:n,terminais_abreviados,redundantes,pendentes_originais_preservados}))
    }

    /// S375: classificar exposição dos discos dos pedidos PRÉVIOS
    /// do grupo. Não usa um único voxel de referência como fonte;
    /// a face encontrada é testemunho, não emissão pontual. Se
    /// caixa Ustr não for completamente livre/estável quanto às
    /// Upros no intervalo, esta redução não é aplicável.
    pub(super) fn exposicao_pedidos_anteriores(&self,indice:usize,limite:u64)->Option<(usize,usize,Vec<(PontaRef,super::ustr_disco_terminal::DiscoExposto)>)>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let o=self.motor.onda_intervalar.as_ref()?;
        let mut xs=vec![];
        for q in self.projetar_pedidos_do_grupo(indice)?{
            if matches!(o.ordem_tempos(q.tempo,self.registro.observado).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)&&q.limites.maximo<=self.registro.limites_observado.maximo{xs.push(q);}
        }
        self.exposicao_lista(&xs,limite)
    }
    /// S379: só os pedidos derivados da partida liberada pelo
    /// gate RIL. A prova prospectiva exige que nenhum evento
    /// exato ou fronteira de matéria anteceda o último pedido.
    /// Ainda não é emissão da agenda, conserva indeterminações.
    pub(super) fn exposicao_pedidos_liberados(&self,indice:usize,limite:u64)->Option<(usize,usize,Vec<(PontaRef,super::ustr_disco_terminal::DiscoExposto)>)>{
        let i=self.insumos_procura(indice)?;
        let o=self.motor.onda_intervalar.as_ref()?;
        let ids=i.partidas_liberadas(|a,b|o.ordem_tempos(a,b)).ok()?;
        let ss=self.entradas.keys().filter(|&&s|self.motor.sinais.dados(s).is_some_and(|d|ids.contains(&d.id))).copied().collect::<std::collections::BTreeSet<_>>();
        if ss.len()!=ids.len(){return None;}
        let xs=self.projetar_pedidos_do_grupo(indice)?.into_iter().filter(|q|ss.contains(&q.sinal)).collect::<Vec<_>>();
        let ate=xs.iter().map(|q|q.limites.maximo).max()?;
        if self.motor.proximo_instante().is_some_and(|t|t<=ate)||self.motor.regional.as_ref()?.1.proxima_fronteira().is_some_and(|t|t<=ate){return None;}
        self.exposicao_lista(&xs,limite)
    }
    fn exposicao_lista(&self,pedidos:&[TerminalIntervalarPendente],limite:u64)->Option<(usize,usize,Vec<(PontaRef,super::ustr_disco_terminal::DiscoExposto)>)>{
        use super::ustr_disco_terminal::{DiscoUstr,ErroDiscoUstr,caixa_exterior_ocupada};
        use crate::adam::pcrt::{disco_terminal::Exposicao,dispersao::FaceMaterial,grupos_locais::Localidade};
        use crate::espaco::influencia::Caixa;
        let Localidade::SomaUstr{id,voxel}=self.registro.local else{return None;};
        let n=pedidos.len();let(mut de,mut ate)=(Instante::de_femtossegundos(u128::MAX),Instante::ZERO);
        let mut pontas=std::collections::BTreeSet::new();
        for q in pedidos{
            if q.fonte.ustr!=id{return None;}
            de=de.min(q.limites.minimo);ate=ate.max(q.limites.maximo);pontas.insert(q.fonte);
        }
        if n==0{return Some((0,0,vec![]));}
        let reg=&self.motor.regional.as_ref()?.1;
        let raio=super::parametros::USTR_CREATION_RADIUS_PM+2;
        let caixa=Caixa::nova(voxel.deslocar(-raio,-raio,-raio)?,voxel.deslocar(raio,raio,raio)?).ok()?;
        if !reg.material_estavel_em_caixa(caixa,de,ate).ok()?||!reg.caixa_material_mista_livre(caixa,ate).ok()?{return None;}
        let p=self.motor.ustrs.plano_regional()?;
        let ix=p.material();let forma=ix.snapshot().forma(id).ok()?;
        let mut out=vec![];
        for fonte in pontas{
            let disco=DiscoUstr::novo(&forma,fonte.prolongamento).ok()?;
            let t=p.trilho(fonte).ok()?;
            let fs=ix.formas_para_esfera(t.terminal,super::parametros::USTR_PROTUBERANCIA_BASE_DIAM_PM/2+4).ok()?.into_iter().map(|x|x.1).collect::<Vec<_>>();
            let ext=|face:FaceMaterial|{
                let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
                let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
                if !a.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                if !a.unico().is_some_and(|v|v.unidade==id&&v.prolongamentos.contains(&fonte.prolongamento)){return Ok(Exposicao::Impedida);}
                if !b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
            };
            let x=disco.testar_exposicao(limite,ext,|lo,hi|caixa_exterior_ocupada(&fs,lo,hi)).ok()?;
            if let super::ustr_disco_terminal::DiscoExposto::Existe(face)=x{
                if disco.e_terminal(face).ok()?!=Exposicao::Livre||ext(face).ok()?!=Exposicao::Livre{return None;}
            }
            out.push((fonte,x));
        }
        println!("S375 intervalo de matéria Upro estável e ausente em caixa integral {:?}..{:?}",de,ate);
        Some((n,out.len(),out))
    }

    /// S374: pedidos que decorrem das chegadas comprovadas do
    /// grupo à própria estação mediadora, não comandos novos.
    /// Os pedidos depois da elegibilidade são PREVISÕES
    /// condicionadas à permanência dos trilhos; não foram
    /// executados. Preserva a relação com a primeira onda.
    pub(super) fn projetar_pedidos_do_grupo(&self,indice:usize)->Option<Vec<TerminalIntervalarPendente>>{
        use crate::adam::pcrt::grupos_locais::Localidade;
        let Localidade::SomaUstr{id:ustr,..}=self.registro.local else{return None;};
        let insumos=self.insumos_procura(indice)?;
        let p=self.motor.ustrs.plano_regional()?;
        let o=self.motor.onda_intervalar.as_ref()?;
        let mut resultado=vec![];
        for (m,a) in insumos.marcas{
            let s=*self.entradas.keys().find(|&&s|self.motor.sinais.dados(s).is_some_and(|d|d.id==m.id))?;
            let &(base,raiz)=self.entradas.get(&s)?;
            let d=*self.mapas.get(&raiz)?.get(&ustr)?;
            if a.base!=base||a.atraso.femtossegundos()!=d{return None;}
            for fonte in p.pontas(ustr).ok()?{
                let tempo=a.somar(p.trilho(fonte).ok()?.duracao).ok()?;
                resultado.push(TerminalIntervalarPendente{fonte,sinal:s,tempo,limites:o.limites(tempo).ok()?});
            }
        }
        Some(resultado)
    }

    /// S373: crivo de alcance para auditoria da primeira célula
    /// efetivamente elegível. O corpo receptor seria uma esfera
    /// inicial de Uint, NÃO seus possíveis prolongamentos futuros.
    /// Não consulta volume, não seleciona centro, não cria receptor,
    /// não apaga pedidos excluídos DESTA caixa. Todos continuam no
    /// inventário. Nem uma face emissora é presumida exposta.
    pub(super) fn pedidos_possiveis_na_celula(&self,c:&super::ril_configuracao::ConfiguracaoRilCandidata)->Option<(usize,Vec<TerminalIntervalarPendente>)>{
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        use crate::adam::pcrt::grupos_locais::Localidade;
        let Localidade::SomaUstr{voxel,..}=self.registro.local else{return None;};
        let mut caixas=vec![];
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            let f=c.campo(lado);
            if f.localizar(voxel).ok()?==Some(self.registro.celula){
                caixas.push(f.caixa_celula(self.registro.celula).ok()??);
            }
        }
        if caixas.is_empty(){return None;}
        let p=self.motor.ustrs.plano_regional()?;
        let(mut excluidos,mut possiveis)=(0,vec![]);
        for t in self.pedidos_nao_excluidos(){
            let centro=p.material().snapshot().centro(t.fonte.ustr)?;
            // Somente exclui se todo o corpo Ustr, toda possível
            // face externa e toda possível esfera Uint são distantes.
            // Não usa o território de influência como veículo.
            if caixas.iter().any(|&caixa|pode_alcancar_soma_em_caixa(centro,caixa)){
                possiveis.push(t);
            }else{excluidos+=1;}
        }
        Some((excluidos,possiveis))
    }

    /// S372: demanda elegível ainda sem prazo de procura validado.
    /// A consulta conserva as primeiras fontes físicas e TODAS
    /// as marcas do grupo sem transformar o limite em deadline.
    pub(super) fn insumos_procura(&self,indice:usize)->Option<crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente>{
        let x=crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente::de_registro(&self.registro,indice).ok()?;
        for (m,_) in &x.marcas{
            let mut candidatos=self.entradas.keys().filter_map(|&s|self.motor.sinais.dados(s).filter(|d|d.id==m.id));
            let d=candidatos.next()?;
            if candidatos.next().is_some()||d.fonte!=m.fonte||d.magnitude!=m.magnitude{return None;}
        }
        Some(x)
    }

    /// Reconstrução por identidade de qualquer pedido anterior
    /// ou concomitante POSSÍVEL, mesmo certamente expirado.
    /// Não confundir pedido com dispersão ou recepção publicada.
    pub(super) fn pedido(&self,sinal:Sinal,fonte:PontaRef)->Option<TerminalIntervalarPendente>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,OrdemProvada};
        let &(base,r)=self.entradas.get(&sinal)?;
        let d=*self.mapas.get(&r)?.get(&fonte.ustr)?;
        let p=self.motor.ustrs.plano_regional()?;
        let atraso=crate::Duracao::de_femtossegundos(d);
        let tempo=TempoDependente{base,atraso}.somar(p.trilho(fonte).ok()?.duracao).ok()?;
        let o=self.motor.onda_intervalar.as_ref()?;
        if o.ordem_tempos(tempo,self.registro.observado).ok()?==OrdemProvada::Depois{return None;}
        Some(TerminalIntervalarPendente{fonte,sinal,tempo,limites:o.limites(tempo).ok()?})
    }
    pub(super) fn pedidos_nao_excluidos(&self)->impl Iterator<Item=TerminalIntervalarPendente>+'_{
        self.pedidos_vivos.iter().map(|&(s,p,t)|{
            let q=self.pedido(s,p).expect("certificado imutável");debug_assert_eq!(q.tempo,t);q
        })
    }
}
/// S381: decisão local de liberação de SPP, distinta da
/// propagação pelos trilhos. Configuração da carta é imutável.
/// Cada partida no soma recebe uma decisão; o terminal não
/// reavalia posteriormente nem ganha autorização retroativa.
struct GateRilLocal{
    campos:[super::ril_campo::CampoRilCandidato;2],
    escalas:super::ril_campo::EscalasRil,
    decisoes:BTreeMap<(u64,Sinal),bool>,
}
impl GateRilLocal{
    fn novo(c:&super::ril_configuracao::ConfiguracaoRilCandidata,esc:&super::ril_campo::EscalasRil)->Self{
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        Self{campos:[c.campo(UtrdAuditiva::Esquerda).clone(),c.campo(UtrdAuditiva::Direita).clone()],escalas:esc.clone(),decisoes:BTreeMap::new()}
    }
    fn avaliar_exato(&mut self,ustr:u64,r:&crate::adam::pcrt::grupos_locais::RegistroPcrtLocal,agora:Instante,lote:&[(Sinal,crate::adam::pcrt::grupos_locais::MarcaLocal,crate::adam::pcrt::grupos_locais::ResultadoMarca)])->Result<(),ErroMotor>{
        use crate::adam::pcrt::{grupos_locais::{BordaJanelaFonte,ResultadoMarca},ril_marcas_locais::liberar_spps_locais};
        let ids=lote.iter().filter_map(|(s,m,d)|(matches!(s,Sinal::Ida(_))&&*d==ResultadoMarca::Nova).then_some(m.id)).collect::<Vec<_>>();
        let mut autorizados=std::collections::BTreeSet::new();
        if !ids.is_empty(){
            for campo in &self.campos{
                autorizados.extend(liberar_spps_locais(r,agora,BordaJanelaFonte::AteLimite,campo,&self.escalas,&ids).map_err(ErroMotor::GateRil)?);
            }
        }
        let mut delta=BTreeMap::new();
        for &(s,m,_) in lote{
            if !matches!(s,Sinal::Ida(_)){continue;}
            let k=(ustr,s);if self.decisoes.contains_key(&k)||delta.insert(k,autorizados.contains(&m.id)).is_some(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        }
        self.decisoes.extend(delta);Ok(())
    }
    /// S383: mesma carta e regra de liberação no relógio
    /// dependente. A decisão usa apenas os registros da estação
    /// e as chegadas da transação candidata. Não escolher quantum.
    fn autoriza_grupo_intervalar(&self,centro:crate::Voxel,ms:&[(crate::adam::pcrt::intervalo_causal::MarcaIntervalar,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        agora:crate::adam::pcrt::intervalo_causal::TempoDependente,partida:crate::adam::pcrt::grupos_locais::IdentidadeMarca,o:&super::ustr_onda_trilhos::OndaDependenteCandidata)
        ->Result<Result<std::collections::BTreeSet<crate::adam::pcrt::grupos_locais::IdentidadeMarca>,Vec<crate::adam::pcrt::intervalo_causal::BaseTemporal>>,ErroMotor>{
        use crate::adam::pcrt::{grupos_locais::BordaJanelaFonte,intervalo_causal::{provar_grupos_correlacionados,GruposCorrelacionados,projetar_grupos_de_fontes}};
        let mut permitidos=std::collections::BTreeSet::new();
        if ms.first().is_none_or(|(a,_)|ms.iter().all(|(m,_)|m.id.origem==a.id.origem)){return Ok(Ok(permitidos));}
        let mut cs=vec![];
        for campo in &self.campos{
            if let Some(cel)=campo.localizar(centro).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?{cs.push(cel);}
        }
        if cs.is_empty(){return Ok(Ok(permitidos));}
        let grupos=match provar_grupos_correlacionados(ms,agora,BordaJanelaFonte::AteLimite,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).map_err(ErroMotor::Intervalo)?{
            GruposCorrelacionados::Provados(g)=>g,
            GruposCorrelacionados::Refinar{bases,..}=>{
                // S392: refinar só se a presença incerta
                // poderia mudar a liberação desta partida.
                // Nenhuma relação em qualquer grupo possível
                // implica gate falso, não quantum escolhido.
                let mut possiveis=std::collections::BTreeSet::new();let mut certas=std::collections::BTreeSet::new();
                for &cel in &cs{
                    let (i,u)=crate::adam::pcrt::intervalo_causal::crivo_liberacao_limites(ms,agora,BordaJanelaFonte::AteLimite,cel,&self.escalas,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).map_err(ErroMotor::Intervalo)?;
                    certas.extend(i);possiveis.extend(u);
                }
                if certas.contains(&partida){
                    // S397: somente o bit de liberação é
                    // invariante; ms conserva marcas e tempos
                    // incertos para a futura constituição.
                    println!("S397 autorização invariante no subconjunto certo: centro={centro:?}, partida={partida:?}; grupo não desvelado");
                    return Ok(Ok(certas));
                }
                if !possiveis.contains(&partida){
                    return Ok(Ok(permitidos));
                }
                println!("S392 possibilidade de liberação exige refino: centro={centro:?}, partida={partida:?}, bases={bases:?}");
                return Ok(Err(bases));
            },
        };
        let bruto=ms.iter().map(|m|m.0).collect::<Vec<_>>();
        for cel in cs{
            let rel=projetar_grupos_de_fontes(&bruto,&grupos,cel,&self.escalas).map_err(ErroMotor::Intervalo)?;
            for (g,r) in grupos.iter().zip(rel){if !r.is_empty(){permitidos.extend(g.iter().copied());}}
        }
        Ok(Ok(permitidos))
    }
    fn autoriza(&self,ustr:u64,s:Sinal)->Result<bool,ErroMotor>{
        if !matches!(s,Sinal::Ida(_)){return Ok(true);}
        self.decisoes.get(&(ustr,s)).copied().ok_or(ErroMotor::CaptacaoInicialInconsistente)
    }
}
/// S385: resumo de um prefixo de efeitos inibidos, sem
/// selecionar quantum. A matéria inicial permanece no snapshot
/// persistido; cada terminal abreviado é reconstruível pela
/// primeira visita, trilho medido, identidade do sinal e corte.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct ResumoPrefixoGate{
    pub(super) corte:crate::adam::pcrt::intervalo_causal::TempoDependente,
    pub(super) mediadora:u64,
    pub(super) gatilho:Sinal,
    pub(super) limite:Instante,
    pub(super) visitas:usize,
    pub(super) terminais_abreviados:usize,
    pub(super) redundantes:usize,
    pub(super) pendentes_originais_preservados:usize,
}
/// S395: plano de leitura da mesma coorte estática, retido
/// desde antes da primeira partida. Não é um evento nem uma
/// autorização; só pode ser usado imediatamente após S389.
#[cfg(feature="certificacao-numerica")]
struct PlanoPrefixoTerminalGate{
    instante:Instante,
    horizonte:Instante,
    entradas:BTreeMap<Sinal,(crate::adam::pcrt::intervalo_causal::BaseTemporal,u64)>,
    mapas:BTreeMap<u64,BTreeMap<u64,u128>>,
    // Índice derivado; não é estado físico e não entra no checkpoint.
    ordenado:BTreeMap<u64,Vec<(u128,u64)>>,
    alvos_ril:std::collections::BTreeSet<u64>,
    primeiros:Vec<TerminalIntervalarPendente>,
}
#[cfg(feature="certificacao-numerica")]
impl PlanoPrefixoTerminalGate{
    fn ordenar(mapas:&BTreeMap<u64,BTreeMap<u64,u128>>)->BTreeMap<u64,Vec<(u128,u64)>>{
        mapas.iter().map(|(&u,m)|{let mut v=m.iter().map(|(&x,&d)|(d,x)).collect::<Vec<_>>();v.sort_unstable();(u,v)}).collect()
    }
    /// Todos os tempos de UMA raiz e sinal têm a mesma base.
    /// A ordem por atraso é ordem física relativa exata. Depois
    /// da primeira visita provadamente posterior ao corte e à
    /// testemunha (se houver), todo sufixo é também posterior.
    /// Indeterminação não permite interromper a busca.
    fn selecionar_visitas(&self,raiz:u64,base:crate::adam::pcrt::intervalo_causal::BaseTemporal,
        corte:crate::adam::pcrt::intervalo_causal::TempoDependente,testemunha:Option<crate::adam::pcrt::intervalo_causal::TempoDependente>,
        o:&super::ustr_onda_trilhos::OndaDependenteCandidata,rapido:bool)->Option<(BTreeMap<u64,u128>,usize)>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,OrdemProvada};
        let mut v=BTreeMap::new();let mut n=0;
        let mut prova=|u,d|->Option<bool>{
            n+=1;let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
            let ord=o.ordem_tempos(tempo,corte).ok()?;
            if ord==OrdemProvada::Antes{v.insert(u,d);return Some(false);}
            if let Some(t)=testemunha{
                if o.ordem_tempos(tempo,t).ok()?!=OrdemProvada::Depois{println!("S538 visita externa não provada posterior; preservar fronteira {u}");return None;}
            }
            Some(matches!(ord,OrdemProvada::Depois|OrdemProvada::MesmoQuantum))
        };
        if rapido{for &(d,u) in self.ordenado.get(&raiz)?{if prova(u,d)?{break;}}}
        else{for (&u,&d) in self.mapas.get(&raiz)?{prova(u,d)?;}}
        Some((v,n))
    }
    /// S570: para base fixa, a diferença corte−(base+d)
    /// equivale à diferença corte−base menos d, inclusive
    /// aliases. A desigualdade estrita no limite inferior
    /// determina exatamente o prefixo anterior. Nenhum quantum
    /// é arredondado; limite/soma excedidos recusam o candidato.
    fn quantidade_por_limite(&self,raiz:u64,base:crate::adam::pcrt::intervalo_causal::BaseTemporal,
        corte:crate::adam::pcrt::intervalo_causal::TempoDependente,testemunha:Option<crate::adam::pcrt::intervalo_causal::TempoDependente>,
        o:&super::ustr_onda_trilhos::OndaDependenteCandidata)->Option<usize>{
        use crate::adam::pcrt::intervalo_causal::TempoDependente;
        let t0=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)};
        let a=o.relogios_para_prova();
        let (lo,_)=a.diferenca_limites(t0,corte).ok()?;
        let xs=self.ordenado.get(&raiz)?;
        if let Some(&(d,_))=xs.last(){
            i128::try_from(d).ok()?;
            o.limites(t0).ok()?.somar(crate::Duracao::de_femtossegundos(d)).ok()?;
        }
        let k=xs.partition_point(|&(d,_)|i128::try_from(d).is_ok_and(|x|x<lo));
        if let (Some(t),Some(&(d,_)))=(testemunha,xs.get(k)){
            let (_,hi)=a.diferenca_limites(t0,t).ok()?;
            // O primeiro omitido deve ser comprovadamente posterior
            // à testemunha. Todos os demais têm atraso >= esse.
            if i128::try_from(d).ok()?<=hi{return None;}
        }
        Some(k)
    }
    fn selecionar_por_limite(&self,raiz:u64,base:crate::adam::pcrt::intervalo_causal::BaseTemporal,
        corte:crate::adam::pcrt::intervalo_causal::TempoDependente,testemunha:Option<crate::adam::pcrt::intervalo_causal::TempoDependente>,
        o:&super::ustr_onda_trilhos::OndaDependenteCandidata)->Option<BTreeMap<u64,u128>>{
        let k=self.quantidade_por_limite(raiz,base,corte,testemunha,o)?;
        Some(self.ordenado.get(&raiz)?[..k].iter().map(|&(d,u)|(u,d)).collect())
    }
}
pub struct MotorCandidato<'a>{
    agenda:Agenda<EventoMotor>,ustrs:ProcessadorUstrCandidato,uints:EstadoUintsCandidato<'a>,bloqueado:bool,
    utrd_instalada:bool,
    utrd_amostras:Option<u64>,
    #[cfg(feature="certificacao-numerica")] tateamento_automatico:bool,
    cpro:Option<EstadoCproCandidato>,
    aproximacao:Option<PlanoAproximacaoVaziaCandidato>,
    regional:Option<(PlanoCrescimentoRegional,CrescimentoRegionalCandidato)>,regional_agendada:Option<Instante>,
    sinais:CatalogoSinais,dispersoes_pendentes:Vec<SppRegionalObservado>,
    #[cfg(feature="certificacao-numerica")] spp_curvos_pendentes:Vec<SppCurvoPendente>,
    #[cfg(feature="certificacao-numerica")] pesquisas_curvas:BTreeMap<Sinal,super::captacao_disco_ril::PesquisaCaptacaoCurva>,
    captacoes_iniciais:Vec<(Sinal,super::captacao_disco_ril::ReceptorPotencial)>,
    terminais_pendentes:Vec<TerminalPendente>,
    horizonte_causal_ativo:bool,
    limites_pendentes:BTreeMap<Sinal,Instante>,
    registros_estacao: BTreeMap<u64,crate::adam::pcrt::grupos_locais::RegistroPcrtLocal>,
    gate_ril:Option<GateRilLocal>,
    #[cfg(feature="certificacao-numerica")] prefixo_gate:Option<ResumoPrefixoGate>,
    #[cfg(feature="certificacao-numerica")] plano_prefixo_terminal:Option<PlanoPrefixoTerminalGate>,
    #[cfg(feature="certificacao-numerica")] plano_coorte_estatica:Option<PlanoPrefixoTerminalGate>,
    #[cfg(feature="certificacao-numerica")] corte_prefixo_terminal:Option<crate::adam::pcrt::intervalo_causal::TempoDependente>,
    #[cfg(feature="certificacao-numerica")] corte_prefixo_janela:Option<crate::adam::pcrt::intervalo_causal::TempoDependente>,
    #[cfg(feature="certificacao-numerica")] primeiros_terminais_gate:Vec<TerminalIntervalarPendente>,
    #[cfg(feature="certificacao-numerica")] janelas_resposta_gate:BTreeMap<(u64,Sinal),CotaRespostaPartida>,
    #[cfg(feature="certificacao-numerica")] janelas_vencidas_sem_resposta:BTreeMap<(u64,Sinal),crate::adam::pcrt::intervalo_causal::TempoDependente>,
    #[cfg(feature="certificacao-numerica")] cache_geometria_resposta:BTreeMap<u64,(usize,crate::Duracao,crate::Duracao)>,
    #[cfg(feature="certificacao-numerica")] instante_exato_janelas:Option<Instante>,
    #[cfg(feature="certificacao-numerica")] demanda_prefixo_gate:Option<crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente>,
    #[cfg(feature="certificacao-numerica")] brotos_em_curso:super::ustr_volume_uint::BrotosEmCurso,
    #[cfg(feature="certificacao-numerica")] primeiro_broto:Option<u64>,
    #[cfg(feature="certificacao-numerica")] repeticoes_brotamento:BTreeMap<(u64,Sinal),u64>,
    #[cfg(feature="certificacao-numerica")] demandas_nascimento_pendentes:BTreeMap<(u64,Sinal),Vec<crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente>>,
    #[cfg(feature="certificacao-numerica")] demandas_brotos_ativos:BTreeMap<u64,((u64,Sinal),crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente)>,
    #[cfg(feature="certificacao-numerica")] repeticoes_multibrotos:BTreeMap<(u64,Sinal),Vec<(u64,crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente)>>,
    #[cfg(feature="certificacao-numerica")] terminais_gate_abreviados:BTreeMap<(Sinal,u64),u16>,
    bases_gate_refino:Vec<crate::adam::pcrt::intervalo_causal::BaseTemporal>,
    onda_intervalar:Option<super::ustr_onda_trilhos::OndaDependenteCandidata>,
    proxima_base: u64,
    #[cfg(feature="certificacao-numerica")] bases_curvas_intervalares:Vec<(crate::adam::pcrt::intervalo_causal::BaseTemporal,SppCurvoPendente,super::captacao_disco_ril::RecepcaoInicialComLimite)>,
    bases_intervalares:Vec<(crate::adam::pcrt::intervalo_causal::BaseTemporal,Sinal,PacoteDiscoUpro,super::captacao_disco_ril::RecepcaoInicialComLimite)>,
    terminais_intervalares:Vec<TerminalIntervalarPendente>,
    #[cfg(feature="certificacao-numerica")] emissoes_ustr_pendentes:Vec<EmissaoDiscoUstrDependente>,
    #[cfg(feature="certificacao-numerica")] emissoes_ustr_ativas_sem_candidato:Vec<EmissaoDiscoUstrDependente>,
    #[cfg(feature="certificacao-numerica")] emissoes_ustr_expiradas_sem_receptor:Vec<EmissaoDiscoUstrDependente>,
    #[cfg(feature="certificacao-numerica")] terminais_ustr_sem_exposicao:Vec<TerminalIntervalarPendente>,
    ultimo_intervalar:Option<Instante>,
    ultimo_lote_intervalar:Vec<crate::adam::pcrt::intervalo_causal::TempoDependente>,
    refinos_intervalares:Vec<(crate::adam::pcrt::intervalo_causal::BaseTemporal,crate::adam::pcrt::intervalo_causal::IntervaloInstante,Instante)>,
    registros_intervalares_estacao:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>,
    fontes_sessao_fechada:Option<std::collections::BTreeSet<crate::adam::transducao::transdutor_candidato::OrigemTransdutiva>>,
    entrada_instrumental_usada:bool,
    escopo_dispersao_ustr:Option<EscopoDispersaoUstr>,
    terminais_sem_receptor_representacional:Vec<TerminalSemReceptorRepresentacional>,
}
impl<'a> MotorCandidato<'a>{
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn certificar_prefixo_ril_estatico(&self,c:&super::ril_configuracao::ConfiguracaoRilCandidata,esc:&super::ril_campo::EscalasRil,ate:u128)->Option<PrefixoRilCertificado<'_,'a>>{
        use crate::adam::{transducao::transdutor_candidato::UtrdAuditiva,pcrt::{intervalo_causal::{TempoDependente,MarcaIntervalar,provar_grupos_correlacionados,GruposCorrelacionados,projetar_grupos_de_fontes},grupos_locais::BordaJanelaFonte}};
        use super::ustr_onda_trilhos::atrasos_primeiras_visitas;
        if self.bloqueado||!self.horizonte_causal_ativo||self.uints.quantidade()!=0||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)||
            self.entrada_instrumental_usada||self.fontes_sessao_fechada.is_none()||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.registros_estacao.is_empty()||
            !self.terminais_sem_receptor_representacional.is_empty()||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()){return None;}
        let o=self.onda_intervalar.as_ref()?;
        let p=self.ustrs.plano_regional()?;
        if ate==0{return None;}
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas.is_empty(){return None;}
        // S368: superconjunto completo das células que os sinais
        // da coorte poderiam projetar em qualquer soma. Exige um
        // predecessor realmente admitido; não presume que esteja
        // vivo no grupo. Só exclui o que nem em princípio poderia
        // ser compatível, não seleciona endereço de constituição.
        use crate::adam::pcrt::grupos_locais::{OrigemPcrt,IdentidadeMarca};
        use super::ril_campo::RegiaoRelacional;
        let mut fontes=BTreeMap::new();for &s in entradas.keys(){let d=self.sinais.dados(s)?;if fontes.insert(d.id,d.fonte).is_some(){return None;}}
        let mut possiveis=std::collections::BTreeSet::new();
        for (&id,&t) in &fontes{
            let OrigemPcrt::Utrd(a)=id.origem else{continue;};
            let Some(e)=id.emissao.checked_sub(1)else{continue;};
            let Some(&ant)=fontes.get(&IdentidadeMarca{emissao:e,..id})else{continue;};
            let d=crate::Duracao::de_femtossegundos(t.femtossegundos().checked_sub(ant.femtossegundos())?);
            for (&jb,&tb) in &fontes{
                let OrigemPcrt::Utrd(b)=jb.origem else{continue;};
                let (x,y)=(t.femtossegundos(),tb.femtossegundos());
                let lag=if y>=x{i128::try_from(y-x).ok()}else{i128::try_from(x-y).ok().map(|v|-v)};
                if let RegiaoRelacional::Ril(cel)=esc.projetar_fontes(a,b,Some(d),lag){possiveis.insert(cel);}
            }
        }
        let mut alvos=BTreeMap::<_,Vec<u64>>::new();
        for (u,centro) in p.material().snapshot().centros(){
            for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
                if let Some(cel)=c.campo(lado).localizar(centro).ok()?{
                    if possiveis.contains(&cel){alvos.entry(cel).or_default().push(u);}
                }
            }
        }
        println!("S368 células possíveis={}, células com soma={}, somas-alvo={}",possiveis.len(),alvos.len(),alvos.values().map(|v|v.len()).sum::<usize>());
        println!("S368 células potenciais e população: {:?}",possiveis.iter().map(|k|(*k,alvos.get(k).map_or(0,|v|v.len()))).collect::<Vec<_>>());
        let mut mapas=BTreeMap::new();let mut teto=Instante::de_femtossegundos(u128::MAX);
        for &(base,u) in entradas.values(){
            if !mapas.contains_key(&u){
                let d=atrasos_primeiras_visitas(p,u,ate).ok()?;println!("S367 raiz={u} estações={} atraso limite={ate}fs",d.len());mapas.insert(u,d);
            }
            let lo=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).ok()?.minimo;
            teto=teto.min(lo.somar(crate::Duracao::de_femtossegundos(ate))?);
        }
        let mut n=0;
        for ms in self.registros_intervalares_estacao.values(){for m in ms{
            let &(base,u)=entradas.get(&m.sinal)?;let d=*mapas.get(&u)?.get(&m.ustr)?;
            let dados=self.sinais.dados(m.sinal)?;
            if m.tempo!=(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)})||
                (m.marca.id,m.marca.fonte,m.marca.magnitude)!=(dados.id,dados.fonte,dados.magnitude)||
                p.material().snapshot().centro(m.ustr)!=Some(m.centro){return None;}n+=1;
        }}
        let mut nt=0;
        for t in &self.terminais_intervalares{
            let &(base,u)=entradas.get(&t.sinal)?;
            let d=mapas.get(&u)?.get(&t.fonte.ustr)?.checked_add(p.trilho(t.fonte).ok()?.duracao.femtossegundos())?;
            if t.tempo!=(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)}){return None;}nt+=1;
        }
        println!("S367 equivalência no prefixo real: marcas={n}, pedidos={nt}, teto comum={:?}",teto);
        let us=mapas.values().flat_map(|m|m.keys().copied()).collect::<std::collections::BTreeSet<_>>();
        let mut dentro=0usize;let mut ambos=0usize;let mut duvidas=0usize;let mut primeiro=None;let mut alvos_atingidos=0usize;let mut alvos_duas=0usize;let mut duvida_mais_cedo=None;let mut elegiveis=vec![];
        for u in us{
            let centro=p.material().snapshot().centro(u)?;
            let mut celulas=vec![];for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{if let Some(cel)=c.campo(lado).localizar(centro).ok()?{celulas.push(cel);}}
            if celulas.is_empty(){continue;}dentro+=1;
            let celulas=celulas.into_iter().filter(|cel|possiveis.contains(cel)).collect::<Vec<_>>();
            if celulas.is_empty(){continue;}alvos_atingidos+=1;
            let mut ms=vec![];
            for (&s,&(base,r)) in &entradas{
                let Some(&d)=mapas[&r].get(&u)else{continue;};
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;if chegou.minimo>teto{continue;}
                let dados=self.sinais.dados(s)?;
                ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},tempo));
            }
            if ms.first().is_none_or(|(a,_)|ms.iter().all(|(x,_)|x.id.origem==a.id.origem)){continue;}ambos+=1;alvos_duas+=1;
            let bruto=ms.iter().map(|x|x.0).collect::<Vec<_>>();
            for &(m,t) in &ms{
                if m.chegou.maximo>teto{duvidas+=1;duvida_mais_cedo=Some(duvida_mais_cedo.map_or(m.chegou.minimo,|v:Instante|v.min(m.chegou.minimo)));continue;}
                match provar_grupos_correlacionados(&ms,t,BordaJanelaFonte::AteLimite,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).ok()?{
                    GruposCorrelacionados::Provados(gs)=>{
                        for &cel in &celulas{
                            let g=projetar_grupos_de_fontes(&bruto,&gs,cel,esc).ok()?;
                            if g.iter().any(|x|!x.is_empty()){
                                let k=m.chegou.minimo;
                                elegiveis.push((k,u,t,cel,g.clone()));
                                if primeiro.as_ref().is_none_or(|(a,_,_,_,_)|k<*a){primeiro=Some((k,u,t,cel,g));}
                            }
                        }
                    },
                    GruposCorrelacionados::Refinar{..}=>{duvidas+=1;duvida_mais_cedo=Some(duvida_mais_cedo.map_or(m.chegou.minimo,|v:Instante|v.min(m.chegou.minimo)));},
                }
            }
        }
        println!("S368 alcance ESTÁTICO prospectivo: centros no campo={dentro}, somas-alvo atingidos={alvos_atingidos}, alvos com duas origens={alvos_duas}, observações relevantes indeterminadas={duvidas}, dúvida mais cedo={duvida_mais_cedo:?}; menor testemunho compatível (não publicação/não sequência total)={primeiro:?}");
        let _=ambos;
        // S369: uma relação prospectiva não é a primeira só por
        // ter menor limite inferior. Demonstrar precedência de
        // todas as possibilidades relevantes, e que o relógio
        // comum/material não contém outro evento antes do teto.
        use crate::adam::pcrt::{intervalo_causal::OrdemProvada,dispersao::DISPONIBILIDADE};
        let (_,u,t,cel,g)=primeiro?;
        let li=o.limites(t).ok()?;
        let mut empatados=0;let mut incertos=0;
        for (_,_,a,_,_) in &elegiveis{
            match o.ordem_tempos(t,*a).ok()?{
                OrdemProvada::Antes=>{},OrdemProvada::MesmoQuantum=>empatados+=1,
                OrdemProvada::Indeterminada=>incertos+=1,
                OrdemProvada::Depois=>return None,
            }
        }
        let fisico=self.proximo_instante().is_none_or(|a|a>li.maximo)&&
            self.regional.as_ref().is_some_and(|(_,r)|r.pendentes().is_empty()&&r.proxima_fronteira().is_none_or(|x|x>li.maximo))&&
            self.ustrs.quantidade_estados_ativos()==0&&self.uints.quantidade()==0&&!self.tem_dispersao_pendente();
        println!("S369 candidatos constitutivos={} empatados={} ordem indeterminada={} dúvida anterior={:?}, horizonte físico={fisico}, primeiro intervalo={:?}",elegiveis.len(),empatados,incertos,duvida_mais_cedo,li);
        if incertos!=0||empatados!=1||duvida_mais_cedo.is_some_and(|d|d<=li.maximo)||!fisico{return None;}
        // 30s garante todos os percursos possíveis antes deste
        // prefixo, não há aproximação do tempo de chegada.
        if li.maximo>=teto||li.minimo<=self.instante(){return None;}
        if self.ultimo_intervalar.is_some_and(|a|a>=li.minimo){return None;}
        let centro=p.material().snapshot().centro(u)?;
        let mut ms=vec![];
        for (&s,&(base,r)) in &entradas{
            let Some(&d)=mapas[&r].get(&u)else{continue;};
            let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
            let chegou=o.limites(tempo).ok()?;let dados=self.sinais.dados(s)?;
            ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},tempo));
        }
        let GruposCorrelacionados::Provados(gs)=provar_grupos_correlacionados(&ms,t,BordaJanelaFonte::AteLimite,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).ok()?else{return None;};
        println!("S369 PRIMEIRA ELEGIBILIDADE INVARIANTE DO PREFIXO ESTÁTICO: Ustr={u} centro={centro:?} célula={cel:?} tempo={t:?} limites={li:?} relações={g:?} grupo={gs:?}");
        let campo=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].iter().find_map(|&lado|{
            let campo=c.campo(lado);(campo.localizar(centro).ok()?==Some(cel)).then_some(campo)
        })?;
        let registro=crate::adam::pcrt::intervalo_causal::certificar_registro_ril_dependente(
            crate::adam::pcrt::grupos_locais::Localidade::SomaUstr{id:u,voxel:centro},&ms,t,BordaJanelaFonte::AteLimite,campo,esc,
            |a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t )).ok()??;
        if registro.grupos.iter().map(|x|x.relacoes.clone()).collect::<Vec<_>>()!=g||registro.grupos.iter().map(|x|x.ids.clone()).collect::<Vec<_>>()!=gs||registro.limites_observado!=li{return None;}
        println!("S370 registro de elegibilidade dependente conservado: {} marcas completas, {} grupos, nenhuma chegada exata criada",registro.marcas_ativas.len(),registro.grupos.len());
        for &(m,a) in &ms{if gs.iter().flatten().any(|&id|id==m.id){println!("S369 marca constitutiva {:?} tempo={:?}",m,a);}}
        // Inventário simbólico dos pedidos de terminal que podem
        // anteceder ou coincidir com a primeira elegibilidade.
        // Não se descarta nenhum: separa os que certamente expiram
        // antes de qualquer possível nascimento de receptor dos
        // que ainda podem estar disponíveis. Não admitir Uint aqui.
        let(mut visitas,mut visitas_incertas,mut expirados,mut vivos,mut terminais_incertos)=(0u64,0u64,0u64,0u64,0u64);
        let mut pedidos_vivos=vec![];
        for (&s,&(base,r)) in &entradas{
            for (&id,&d) in &mapas[&r]{
                let a=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                match o.ordem_tempos(a,t).ok()?{
                    OrdemProvada::Depois=>continue,
                    OrdemProvada::Indeterminada=>visitas_incertas+=1,
                    _=>visitas+=1,
                }
                for pr in p.pontas(id).ok()?{
                    let e=a.somar(p.trilho(pr).ok()?.duracao).ok()?;
                    match o.ordem_tempos(e,t).ok()?{
                        OrdemProvada::Depois=>continue,
                        OrdemProvada::Indeterminada=>{terminais_incertos+=1;pedidos_vivos.push((s,pr,e));},
                        _=>{
                            let fim=e.somar(DISPONIBILIDADE).ok()?;
                            if matches!(o.ordem_tempos(fim,t).ok()?,OrdemProvada::Antes){expirados+=1;}else{vivos+=1;pedidos_vivos.push((s,pr,e));}
                        }
                    }
                }
            }
        }
        println!("S369 inventário de prefixo: visitas certas={visitas} visitas cruzam limite={visitas_incertas} terminais certamente expirados={expirados} possivelmente disponíveis={vivos} cruzam limite={terminais_incertos}; nenhum pedido apagado");
        Some(PrefixoRilCertificado{motor:self,registro,entradas,mapas,alvos_ril:alvos.values().flatten().copied().collect(),visitas,visitas_incertas,expirados,vivos,terminais_incertos,pedidos_vivos})
    }

    /// S385: substituir somente prefixo anterior à primeira
    /// elegibilidade comprovada, sob prova de malha estática e
    /// ausência de eventos materiais anteriores. A transação
    /// prepara uma nova onda sem alterar a original e aplica
    /// todos os registros e decisões em uma única passagem.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn materializar_prefixo_gate(&mut self,c:&super::ril_configuracao::ConfiguracaoRilCandidata,esc:&super::ril_campo::EscalasRil,ate:u128)->Result<Option<ResumoPrefixoGate>,ErroMotor>{
        if self.gate_ril.is_none()||self.prefixo_gate.is_some()||!self.terminais_intervalares.is_empty(){return Ok(None);}

        let preparado={
            let Some(p)=self.certificar_prefixo_ril_estatico(c,esc,ate)else{return Ok(None);};
            let mut plano=None;
            if std::env::var_os("V21_PLANEJAR_TERMINAL_GATE").is_some(){
                if let Some((xs,n,sim))=p.planejar_primeiro_terminal_gate(){
                    println!("S393 PRIMEIROS pedidos terminal autorizáveis por prova da coorte estática: {xs:?}, partidas relevantes avaliadas={n}, autorizadas={sim}; não são emissão");
                    if std::env::var_os("V21_MATERIALIZAR_TERMINAL_GATE").is_some(){
                        use crate::adam::pcrt::intervalo_causal::TempoDependente;
                        let o=self.onda_intervalar.as_ref().unwrap();
                        let mut horizonte=Instante::de_femtossegundos(u128::MAX);
                        for &(base,_) in p.entradas.values(){
                            let li=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).map_err(ErroMotor::OndaIntervalar)?;
                            horizonte=horizonte.min(li.minimo.somar(crate::Duracao::de_femtossegundos(ate)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?);
                        }
                        plano=Some(PlanoPrefixoTerminalGate{instante:self.instante(),horizonte,entradas:p.entradas.clone(),mapas:p.mapas.clone(),ordenado:PlanoPrefixoTerminalGate::ordenar(&p.mapas),alvos_ril:p.alvos_ril.clone(),primeiros:xs});
                    }
                }else{println!("S393 ordem/autorização da primeira fronteira terminal ainda não provada");}
            }
            p.preparar_prefixo_gate().and_then(|v|p.insumos_procura(0).map(|i|(v,i,plano)))
        };
        let Some(((onda,registros,decisoes,ultimos,resumo),demanda,plano))=preparado else{return Ok(None);};
        self.plano_prefixo_terminal=plano;
        self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=registros;
        self.gate_ril.as_mut().unwrap().decisoes=decisoes;
        self.ultimo_intervalar=Some(resumo.limite);self.ultimo_lote_intervalar=ultimos;
        self.prefixo_gate=Some(resumo);self.demanda_prefixo_gate=Some(demanda);Ok(Some(resumo))
    }
    /// S395: materializar o segundo prefixo somente após a partida
    /// S389 efetiva. Mantém o relógio exato, preserva todos os
    /// registros anteriores e valida cada decisão local. O plano
    /// estático não atravessa qualquer evento material nem terminal
    /// autorizado. Falha de prova deixa o estado inteiramente intacto.
    #[cfg(feature="certificacao-numerica")]
    fn materializar_prefixo_terminal_gate(&mut self)->Option<(usize,usize,usize,usize)>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,MarcaIntervalar,OrdemProvada};
        let plano=self.plano_prefixo_terminal.as_ref()?;
        let primeiro=self.prefixo_gate?;
        let gate=self.gate_ril.as_ref()?;
        if self.corte_prefixo_terminal.is_some()||self.instante()!=plano.instante||
            self.bloqueado||!self.horizonte_causal_ativo||self.entrada_instrumental_usada||
            self.fontes_sessao_fechada.is_none()||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)||
            self.tem_dispersao_pendente()||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty()||
            !self.emissoes_ustr_expiradas_sem_receptor.is_empty()||!self.terminais_ustr_sem_exposicao.is_empty()||
            !self.registros_estacao.is_empty()||!self.terminais_sem_receptor_representacional.is_empty()||
            gate.decisoes.values().filter(|&&v|v).count()!=1||!gate.autoriza(primeiro.mediadora,primeiro.gatilho).ok()?{return None;}
        let o=self.onda_intervalar.as_ref()?;
        let p=self.ustrs.plano_regional()?;
        let corte=plano.primeiros.first()?.tempo;
        let li=o.limites(corte).ok()?;
        if li.maximo>=plano.horizonte||self.ultimo_intervalar.is_none_or(|t|t>=li.minimo)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo)){return None;}
        // Nenhuma entrada nova após o plano original.
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=plano.entradas{return None;}
        for q in &plano.primeiros{
            let l=o.limites(q.tempo).ok()?;
            if l.minimo<q.limites.minimo||l.maximo>q.limites.maximo||
                o.ordem_tempos(q.tempo,corte).ok()?!=OrdemProvada::MesmoQuantum{return None;}
        }
        let mut vistos=BTreeMap::new();
        let mut registros:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>=BTreeMap::new();
        let(mut limite,mut ultimos)=(Instante::ZERO,vec![]);
        for (&s,&(base,r)) in &entradas{
            if !matches!(s,Sinal::Ida(_)){return None;}
            let dados=self.sinais.dados(s)?;
            for (&u,&d) in &plano.mapas[&r]{
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                if o.ordem_tempos(tempo,corte).ok()?!=OrdemProvada::Antes{continue;}
                let chegou=o.limites(tempo).ok()?;
                if chegou.maximo>li.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some(){return None;}
                let centro=p.material().snapshot().centro(u)?;
                let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});
                if chegou.maximo>limite{limite=chegou.maximo;ultimos.clear();}
                if chegou.maximo==limite{ultimos.push(tempo);}
            }
        }
        let mut decisoes=BTreeMap::new();
        for (&u,rs) in &registros{
            if !plano.alvos_ril.contains(&u){
                for m in rs{decisoes.insert((u,m.sinal),false);}
                continue;
            }
            // Incluir também marcas que poderiam preceder a
            // observação apesar de ainda não pertencerem ao prefixo.
            let centro=p.material().snapshot().centro(u)?;
            let mut ms=vec![];
            for (&s,&(base,r)) in &entradas{
                let Some(&d)=plano.mapas[&r].get(&u)else{continue;};
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;
                if chegou.minimo>li.maximo{continue;}
                let dados=self.sinais.dados(s)?;
                ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},tempo));
            }
            for m in rs{
                let sim=match gate.autoriza_grupo_intervalar(centro,&ms,m.tempo,m.marca.id,o).ok()?{
                    Ok(xs)=>xs.contains(&m.marca.id),
                    Err(bs)=>{println!("S395 gate ainda incerto antes do terminal: soma={u} sinal={:?} bases={bs:?}",m.sinal);return None;}
                };
                decisoes.insert((u,m.sinal),sim);
            }
        }
        for (&u,ms) in &self.registros_intervalares_estacao{for m in ms{
            let n=registros.get(&u)?.iter().find(|x|x.sinal==m.sinal)?;
            if m.tempo!=n.tempo||m.centro!=n.centro||(m.marca.id,m.marca.fonte,m.marca.magnitude)!=(n.marca.id,n.marca.fonte,n.marca.magnitude)||
                n.marca.chegou.minimo<m.marca.chegou.minimo||n.marca.chegou.maximo>m.marca.chegou.maximo{return None;}
        }}
        for (&k,&v) in &gate.decisoes{if decisoes.get(&k)!=Some(&v){return None;}}
        let mut iguais=vec![];
        for (&(u,s),&sim) in &decisoes{
            if !sim{continue;}
            let t=*vistos.get(&(s,u))?;
            for pr in p.pontas(u).ok()?{
                let tempo=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                match o.ordem_tempos(tempo,corte).ok()?{
                    OrdemProvada::Antes|OrdemProvada::Indeterminada=>return None,
                    OrdemProvada::Depois=>{},
                    OrdemProvada::MesmoQuantum=>iguais.push((s,pr,tempo)),
                }
            }
        }
        if iguais.len()!=plano.primeiros.len()||plano.primeiros.iter().any(|q|!iguais.contains(&(q.sinal,q.fonte,q.tempo))){return None;}
        let n=vistos.len();let sim=decisoes.values().filter(|&&v|v).count();
        let (onda,inibidos,_,preservados)=match o.preparar_prefixo_com_gate(p,&entradas,vistos,corte,&self.terminais_gate_abreviados,|s,u|decisoes.get(&(u,s)).copied()){
            Ok(v)=>v,Err(e)=>{println!("S395 reconstrução recusada: {e:?}");return None;}
        };
        let primeiros=plano.primeiros.clone();
        if let Some(t)=self.ultimo_intervalar{if t>limite{limite=t;ultimos=self.ultimo_lote_intervalar.clone();}}
        self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=registros;
        self.gate_ril.as_mut()?.decisoes=decisoes;
        self.ultimo_intervalar=Some(limite);self.ultimo_lote_intervalar=ultimos;
        self.corte_prefixo_terminal=Some(corte);self.primeiros_terminais_gate=primeiros;
        self.plano_coorte_estatica=self.plano_prefixo_terminal.take();
        Some((n,sim,inibidos,preservados))
    }
    /// S396: executar a fronteira física real da onda reconstruída.
    /// Os pedidos resultantes vêm dos próprios eventos da agenda,
    /// não da lista do observador. Somente depois deste método a
    /// exposição do disco pode ser avaliada pelo consumidor S386.
    #[cfg(feature="certificacao-numerica")]
    fn processar_primeiros_terminais_gate(&mut self)->Result<Option<LoteIntervalar>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use super::ustr_onda_trilhos::{EfeitoOnda,PassoDependente};
        let Some(corte)=self.corte_prefixo_terminal else{return Ok(None);};
        if self.primeiros_terminais_gate.is_empty()||self.bloqueado||self.uints.quantidade()!=0||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||!self.terminais_pendentes.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||
            !self.emissoes_ustr_ativas_sem_candidato.is_empty()||!self.emissoes_ustr_expiradas_sem_receptor.is_empty()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return Ok(None);}
        let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let li=o.limites(corte).map_err(ErroMotor::OndaIntervalar)?;
        if li.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo)){return Ok(None);}
        let mut esperados=vec![];
        for q in &self.primeiros_terminais_gate{
            let l=o.limites(q.tempo).map_err(ErroMotor::OndaIntervalar)?;
            let d=self.sinais.dados(q.sinal).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
            if !g.autoriza(q.fonte.ustr,q.sinal)?||d.fonte>l.minimo||
                l.minimo<q.limites.minimo||l.maximo>q.limites.maximo||
                o.ordem_tempos(q.tempo,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::MesmoQuantum{return Ok(None);}
            esperados.push((q.sinal,q.fonte,q.tempo));
        }
        let o=self.onda_intervalar.as_mut().unwrap();
        let Some((passo,concorrentes))=o.passo_primeiros_terminais_gate(p,corte,&esperados,|s,u|g.autoriza(u,s).ok()).map_err(ErroMotor::OndaIntervalar)?else{return Ok(None);};
        let PassoDependente::Efeitos(es)=passo else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
        let mut terminais=vec![];
        for e in es{
            let EfeitoOnda::Ponta(fonte)=e.efeito.efeito else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
            let limites=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;
            terminais.push(TerminalIntervalarPendente{fonte,sinal:e.efeito.sinal,tempo:e.tempo,limites});
        }
        let ultimos=terminais.iter().map(|q|q.tempo).collect::<Vec<_>>();
        self.terminais_intervalares.extend_from_slice(&terminais);
        if self.ultimo_intervalar.is_none_or(|t|t<li.maximo){self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=ultimos;}
        else if self.ultimo_intervalar==Some(li.maximo){self.ultimo_lote_intervalar.extend(ultimos);}
        self.primeiros_terminais_gate.clear();
        println!("S396 TERMINAL AUTORIZADO REAL DA AGENDA: {terminais:?}; concorrentes preservados={concorrentes}; nenhuma escolha de quantum");
        Ok(Some(LoteIntervalar{marcas:vec![],terminais,terminais_inibidos_ril:vec![]}))
    }
    /// S532: consumir a primeira fronteira de terminal novo
    /// enquanto a formação material continua. As camadas de
    /// TODOS os brotos que precedem a emissão devem estar
    /// publicadas. Se a próxima coincide, resolver a composição
    /// simultânea antes de publicar (não escolher ordem).
    #[cfg(feature="certificacao-numerica")]
    fn terminal_separado_brotos(&self,pr:PontaRef)->Option<bool>{
        use crate::espaco::influencia::Caixa;
        let forma=self.ustrs.plano_regional()?.forma(pr.ustr).ok()?;
        let disco=super::ustr_disco_terminal::DiscoUstr::novo(&forma,pr.prolongamento).ok()?;
        let (lo,hi)=disco.caixa_faces_exteriores().ok()?;
        let cx=Caixa::nova(lo,hi).ok()?.expandir(RAIO_OPERACIONAL_PM+1).ok()?;
        Some(self.brotos_em_curso.iter().all(|(_,b,_)|b.envolvente().is_some_and(|q|cx.distancia_minima_pm(q)>0)))
    }
    #[cfg(feature="certificacao-numerica")]
    fn processar_novos_terminais_brotos(&mut self)->Result<Option<LoteIntervalar>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use super::ustr_onda_trilhos::{EfeitoOnda,PassoDependente};
        if self.brotos_em_curso.vazio()||self.bloqueado||self.uints.quantidade()!=0||
            self.tem_dispersao_pendente()||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty(){return Ok(None);}
        let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let mut cs=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim||self.janelas_vencidas_sem_resposta.contains_key(&(u,s)){continue;}
            for (pr,t) in o.pedidos_de_partida(s,u){cs.push((s,pr,t,o.limites(t).map_err(ErroMotor::OndaIntervalar)?));}
        }
        let Some(q)=cs.iter().min_by_key(|x|x.3.maximo).copied()else{return Ok(None);};let corte=q.2;let li=q.3;
        // S534: exposição concorrente só após excluir vencimentos
        // e fins de todas as procuras anteriormente abertas.
        for e in &self.emissoes_ustr_ativas_sem_candidato{
            if o.ordem_tempos(e.fim_disponibilidade,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Depois{return Ok(None);}
        }
        for (k,x) in &self.janelas_resposta_gate{
            if !self.janelas_vencidas_sem_resposta.contains_key(k)&&
                o.ordem_tempos(x.fim_resposta,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Depois{return Ok(None);}
        }
        let mut esperados=vec![];
        for x in cs{match o.ordem_tempos(x.2,corte).map_err(ErroMotor::Intervalo)?{
            OrdemProvada::MesmoQuantum=>esperados.push((x.0,x.1,x.2)),
            OrdemProvada::Depois=>{},_=>return Ok(None),
        }}
        if li.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo))||
            o.voltas_podem_preceder(corte).map_err(ErroMotor::OndaIntervalar)?{return Ok(None);}
        let parcial=if let Some(c)=self.brotos_em_curso.cotas(){
            if c.corte!=corte||super::ustr_volume_uint::CotasBrotosNoCorte::propor(&self.brotos_em_curso,o.relogios_para_prova(),corte).as_ref()!=Some(c)||esperados.is_empty(){return Ok(None);}
            for &(_,pr,_) in &esperados{if self.terminal_separado_brotos(pr)!=Some(true){return Ok(None);}}
            true
        }else{false};
        for (_,r,k) in self.brotos_em_curso.iter(){
            let t=r.camada(k).ok_or(ErroMotor::FronteiraProcuraPendente)?;
            let prox=r.camada(k.checked_add(1).ok_or(ErroMotor::FronteiraProcuraPendente)?).ok_or(ErroMotor::FronteiraProcuraPendente)?;
            if !matches!(o.ordem_tempos(t,corte).map_err(ErroMotor::Intervalo)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||
                (!parcial&&o.ordem_tempos(prox,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Depois){return Ok(None);}
        }
        for &(s,pr,t) in &esperados{
            let dados=self.sinais.dados(s).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
            let l=o.limites(t).map_err(ErroMotor::OndaIntervalar)?;
            if dados.fonte>l.minimo||!g.autoriza(pr.ustr,s)?||!self.janelas_resposta_gate.contains_key(&(pr.ustr,s)){return Ok(None);}
        }
        let o=self.onda_intervalar.as_mut().unwrap();
        let Some((passo,concorrentes))=o.passo_primeiros_terminais_gate(p,corte,&esperados,|s,u|g.autoriza(u,s).ok()).map_err(ErroMotor::OndaIntervalar)?else{return Ok(None);};
        let PassoDependente::Efeitos(es)=passo else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
        let mut terminais=vec![];
        for e in es{
            let EfeitoOnda::Ponta(fonte)=e.efeito.efeito else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
            terminais.push(TerminalIntervalarPendente{fonte,sinal:e.efeito.sinal,tempo:e.tempo,limites:o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?});
        }
        let ultimos=terminais.iter().map(|q|q.tempo).collect::<Vec<_>>();
        self.terminais_intervalares.extend_from_slice(&terminais);
        if self.ultimo_intervalar.is_none_or(|t|t<li.maximo){self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=ultimos;}
        else if self.ultimo_intervalar==Some(li.maximo){self.ultimo_lote_intervalar.extend(ultimos);}
        println!("S532 novos pedidos de terminal efetivos: {:?}; concorrentes preservados={concorrentes}; exposição ainda pendente",terminais);
        Ok(Some(LoteIntervalar{marcas:vec![],terminais,terminais_inibidos_ril:vec![]}))
    }

    /// S534: após materializar o prefixo da próxima fronteira,
    /// encerrar apenas disponibilidades cujo fim é o mesmo
    /// quantum provado. Conservar a procura e todos outros efeitos.
    #[cfg(feature="certificacao-numerica")]
    fn expirar_fronteira_brotos(&mut self,corte:crate::adam::pcrt::intervalo_causal::TempoDependente)->Result<Option<usize>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use crate::espaco::influencia::Caixa;
        if self.brotos_em_curso.vazio()||self.bloqueado||self.uints.quantidade()!=0||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.demandas_nascimento_pendentes.is_empty()||!self.terminais_pendentes.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||
            self.emissoes_ustr_ativas_sem_candidato.is_empty()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return Ok(None);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let reg=&self.regional.as_ref().ok_or(ErroMotor::CrescimentoJaInstalado)?.1;
        let li=o.limites(corte).map_err(ErroMotor::OndaIntervalar)?;
        if li.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||!reg.pendentes().is_empty()||
            reg.proxima_fronteira().is_some_and(|t|t<=li.maximo)||
            o.voltas_podem_preceder(corte).map_err(ErroMotor::OndaIntervalar)?{return Ok(None);}
        for (k,x) in &self.janelas_resposta_gate{
            if !self.janelas_vencidas_sem_resposta.contains_key(k)&&
                o.ordem_tempos(x.fim_resposta,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Depois{return Ok(None);}
        }
        if o.concorrentes_independentes_do_fim(p,corte,|s,u|g.autoriza(u,s).ok()==Some(false)).map_err(ErroMotor::OndaIntervalar)?.is_none(){return Ok(None);}
        let parcial=if let Some(c)=self.brotos_em_curso.cotas(){
            if c.corte!=corte||super::ustr_volume_uint::CotasBrotosNoCorte::propor(&self.brotos_em_curso,o.relogios_para_prova(),corte).as_ref()!=Some(c){return Ok(None);}
            true
        }else{false};
        for (_,r,k) in self.brotos_em_curso.iter(){
            let t=r.camada(k).ok_or(ErroMotor::FronteiraProcuraPendente)?;
            let prox=r.camada(k.checked_add(1).ok_or(ErroMotor::FronteiraProcuraPendente)?).ok_or(ErroMotor::FronteiraProcuraPendente)?;
            if o.ordem_tempos(t,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Antes||
                (!parcial&&o.ordem_tempos(prox,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Depois)||
                o.ordem_tempos(r.fim_formacao().ok_or(ErroMotor::FronteiraProcuraPendente)?,corte).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Depois{return Ok(None);}
        }
        let mut indices=vec![];
        for (i,e) in self.emissoes_ustr_ativas_sem_candidato.iter().enumerate(){
            match o.ordem_tempos(e.fim_disponibilidade,corte).map_err(ErroMotor::Intervalo)?{
                OrdemProvada::Depois=>continue,
                OrdemProvada::MesmoQuantum=>{},
                _=>return Ok(None),
            }
            // Uma semente em formação pode alterar matéria local.
            // Excluir sua envolvente completa da área alcançável
            // pelo pacote, inclusive o período anterior ao corte.
            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&e.forma,e.pedido.fonte.prolongamento).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let (a,b)=disco.caixa_faces_exteriores().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let c=Caixa::nova(a,b).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let campo=c.expandir(RAIO_OPERACIONAL_PM).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            for (_,r,_) in self.brotos_em_curso.iter(){
                if campo.distancia_minima_pm(r.envolvente().ok_or(ErroMotor::FronteiraProcuraPendente)?)==0{return Ok(None);}
            }
            if !reg.material_estavel_em_caixa(campo,e.pedido.limites.minimo,li.maximo).map_err(ErroMotor::Crescimento)?{return Ok(None);}
            indices.push(i);
        }
        if indices.is_empty(){return Ok(None);}
        if self.preparar_expiracoes_ustr(&[corte],li.maximo)?!=indices{return Ok(None);}
        let n=indices.len();let mut lotes=vec![];
        for i in indices.into_iter().rev(){let e=self.emissoes_ustr_ativas_sem_candidato.remove(i);lotes.push(e.fim_disponibilidade);self.emissoes_ustr_expiradas_sem_receptor.push(e);}
        if self.ultimo_intervalar.is_none_or(|t|t<li.maximo){self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=lotes;}
        else if self.ultimo_intervalar==Some(li.maximo){self.ultimo_lote_intervalar.extend(lotes);}
        println!("S534 disponibilidades encerradas fisicamente: {n}, corte={corte:?}, ainda ativas={}; janela preservada",self.emissoes_ustr_ativas_sem_candidato.len());
        Ok(Some(n))
    }

    /// S398: inventário causal dos filhos da primeira partida.
    /// Exige exatamente um estado por prolongamento (agenda,
    /// terminal efetivo, emissão pendente, disponível, expirada
    /// ou impedida). Não usa ausência global de Uints e não
    /// encerra procura. O horizonte é apenas cota externa do
    /// componente de ida, não do SPI de retorno.
    #[cfg(feature="certificacao-numerica")]
    fn inventario_primeira_procura(&self)->Option<(Vec<(TerminalIntervalarPendente,EstadoPedidoProcura)>,Instante)>{
        use crate::adam::pcrt::{grupos_locais::Localidade,dispersao::DISPONIBILIDADE};
        let r=self.prefixo_gate?;
        let d=self.demanda_prefixo_gate.as_ref()?;
        let Localidade::SomaUstr{id,..}=d.local else{return None;};
        if id!=r.mediadora{return None;}
        let o=self.onda_intervalar.as_ref()?;
        let p=self.ustrs.plano_regional()?;
        let g=self.gate_ril.as_ref()?;
        if !g.autoriza(id,r.gatilho).ok()?{return None;}
        let dados=self.sinais.dados(r.gatilho)?;
        if d.partidas_liberadas(|a,b|o.ordem_tempos(a,b)).ok()?.as_slice()!=[dados.id]{return None;}
        let marca=self.registros_intervalares_estacao.get(&id)?.iter().find(|x|x.sinal==r.gatilho)?;
        if marca.tempo!=r.corte||(marca.marca.id,marca.marca.fonte,marca.marca.magnitude)!=(dados.id,dados.fonte,dados.magnitude){return None;}
        let mut estados:BTreeMap<PontaRef,(crate::adam::pcrt::intervalo_causal::TempoDependente,EstadoPedidoProcura)>=BTreeMap::new();
        let mut add=|fonte:PontaRef,tempo,estado|->Option<()>{
            if estados.insert(fonte,(tempo,estado)).is_some(){return None;}Some(())
        };
        for (pr,t) in o.pedidos_de_partida(r.gatilho,id){add(pr,t,EstadoPedidoProcura::Agendado)?;}
        for (xs,st) in [(&self.terminais_intervalares,EstadoPedidoProcura::TerminalPendente),(&self.terminais_ustr_sem_exposicao,EstadoPedidoProcura::Impedido)]{
            for q in xs.iter().filter(|q|q.sinal==r.gatilho&&q.fonte.ustr==id){
                add(q.fonte,q.tempo,st)?;
            }
        }
        for (xs,st) in [(&self.emissoes_ustr_pendentes,EstadoPedidoProcura::EmissaoPendente),
            (&self.emissoes_ustr_ativas_sem_candidato,EstadoPedidoProcura::Disponivel),
            (&self.emissoes_ustr_expiradas_sem_receptor,EstadoPedidoProcura::Expirado)]{
            for e in xs.iter().filter(|e|e.pedido.sinal==r.gatilho&&e.pedido.fonte.ustr==id){
                let q=e.pedido;
                if e.dados!=dados||q.tempo.somar(DISPONIBILIDADE).ok()?!=e.fim_disponibilidade{return None;}
                add(q.fonte,q.tempo,st)?;
            }
        }
        let mut out=vec![];let mut horizonte=d.limites.maximo;
        for pr in p.pontas(id).ok()?{
            let tempo=marca.tempo.somar(p.trilho(pr).ok()?.duracao).ok()?;
            let (t,st)=estados.remove(&pr)?;
            if t!=tempo{return None;}
            let limites=o.limites(t).ok()?;
            let fim=if st==EstadoPedidoProcura::Impedido{t}else{t.somar(DISPONIBILIDADE).ok()?};
            horizonte=horizonte.max(o.limites(fim).ok()?.maximo);
            out.push((TerminalIntervalarPendente{fonte:pr,sinal:r.gatilho,tempo,limites},st));
        }
        if !estados.is_empty()||horizonte>=d.teto_estrito_prazo{return None;}
        Some((out,horizonte))
    }

    /// S400: auditar TODAS as partidas efetivas da coorte, não
    /// somente a primeira mediadora. Cada filho tem exatamente
    /// um estado físico e identidade preservados. O limite de
    /// ausência é um limite INFERIOR, não data de nascimento:
    /// uma busca não pode concluir ausência antes de todos
    /// terminais e, se emitidos, suas disponibilidades acabarem.
    /// Retorno SPI e grupo integral ainda são obrigações próprias.
    #[cfg(feature="certificacao-numerica")]
    fn limites_ida_partidas_gate(&self)->Option<BTreeMap<(u64,Sinal),LimitesIdaPartida>>{
        use crate::adam::pcrt::{intervalo_causal::TempoDependente,dispersao::DISPONIBILIDADE};
        let g=self.gate_ril.as_ref()?;
        let o=self.onda_intervalar.as_ref()?;
        let p=self.ustrs.plano_regional()?;
        let ks=g.decisoes.iter().filter_map(|(&k,&v)|v.then_some(k)).collect::<std::collections::BTreeSet<_>>();
        let mut estados=BTreeMap::<(Sinal,PontaRef),(TempoDependente,EstadoPedidoProcura)>::new();
        let mut add=|s:Sinal,pr:PontaRef,t:TempoDependente,e:EstadoPedidoProcura|->Option<()>{
            if !ks.contains(&(pr.ustr,s))||estados.insert((s,pr),(t,e)).is_some(){return None;}Some(())
        };
        for (s,pr,t) in o.pedidos_de_partidas(&ks){add(s,pr,t,EstadoPedidoProcura::Agendado)?;}
        for (xs,st) in [(&self.terminais_intervalares,EstadoPedidoProcura::TerminalPendente),(&self.terminais_ustr_sem_exposicao,EstadoPedidoProcura::Impedido)]{
            for q in xs{
                let li=o.limites(q.tempo).ok()?;
                if li.minimo<q.limites.minimo||li.maximo>q.limites.maximo{return None;}
                add(q.sinal,q.fonte,q.tempo,st)?;
            }
        }
        for (xs,st) in [(&self.emissoes_ustr_pendentes,EstadoPedidoProcura::EmissaoPendente),
            (&self.emissoes_ustr_ativas_sem_candidato,EstadoPedidoProcura::Disponivel),
            (&self.emissoes_ustr_expiradas_sem_receptor,EstadoPedidoProcura::Expirado)]{
            for e in xs{
                let q=e.pedido;let li=o.limites(q.tempo).ok()?;
                if li.minimo<q.limites.minimo||li.maximo>q.limites.maximo||
                    e.dados!=self.sinais.dados(q.sinal)?||e.fim_disponibilidade!=q.tempo.somar(DISPONIBILIDADE).ok()?{return None;}
                add(q.sinal,q.fonte,q.tempo,st)?;
            }
        }
        let mut out=BTreeMap::new();
        for &(u,s) in &ks{
            let dados=self.sinais.dados(s)?;
            let m=self.registros_intervalares_estacao.get(&u)?.iter().find(|x|x.sinal==s)?;
            if (m.marca.id,m.marca.fonte,m.marca.magnitude)!=(dados.id,dados.fonte,dados.magnitude){return None;}
            let lm=o.limites(m.tempo).ok()?;
            let(mut inferior,mut superior)=(lm.minimo,lm.maximo);
            let mut v=vec![];
            for pr in p.pontas(u).ok()?{
                let t=m.tempo.somar(p.trilho(pr).ok()?.duracao).ok()?;
                let (a,st)=estados.remove(&(s,pr))?;if a!=t{return None;}
                let fim=match st{EstadoPedidoProcura::EmissaoPendente|EstadoPedidoProcura::Disponivel|EstadoPedidoProcura::Expirado=>t.somar(DISPONIBILIDADE).ok()?,_=>t};
                inferior=inferior.max(o.limites(fim).ok()?.minimo);
                let fim=if st==EstadoPedidoProcura::Impedido{t}else{t.somar(DISPONIBILIDADE).ok()?};
                superior=superior.max(o.limites(fim).ok()?.maximo);
                v.push((pr.prolongamento,st));
            }
            if v.is_empty()||inferior>superior{return None;}
            let ida_resolvida=v.iter().all(|(_,e)|matches!(e,EstadoPedidoProcura::Expirado|EstadoPedidoProcura::Impedido));
            out.insert((u,s),LimitesIdaPartida{estados:v,limite_inferior_ausencia:inferior,cota_superior_ida:superior,ida_resolvida});
        }
        if !estados.is_empty(){return None;}
        Some(out)
    }
    /// S404: extensão da cota S378 a todas partidas realmente
    /// autorizadas, preservando a base temporal de cada uma.
    /// A geometria externa do disco, o alcance SPP, diâmetro
    /// da possível soma Uint, alcance SPI, captação Ustr e
    /// trilhos físicos delimitam possíveis retornos à mediadora.
    /// Não filtrar pelo RIL do receptor; não consultar se uma
    /// Uint de fato existe. Esta é uma cota condicional de retorno
    /// sob matéria estática, não prazo escolhido nem conclusão.
    #[cfg(feature="certificacao-numerica")]
    fn cotas_resposta_partidas_gate(&self,orcamento:u128)->Option<BTreeMap<(u64,Sinal),CotaRespostaPartida>>{
        self.cotas_resposta_partidas_com_cache(orcamento,&mut BTreeMap::new())
    }
    #[cfg(feature="certificacao-numerica")]
    /// S412: duração física local por geometria e trilhos,
    /// independente da existência real de receptor. Mesma
    /// conta S404, reutilizável sem inventar uma partida.
    #[cfg(feature="certificacao-numerica")]
    fn duracao_resposta_mediadora(&self,u:u64,orcamento:u128)->Option<(usize,crate::Duracao,crate::Duracao)>{
        use crate::adam::pcrt::dispersao::DISPONIBILIDADE;
        use super::{ustr_onda_trilhos::atrasos_primeiras_visitas,ustr_tempo::{atraso,ConvencaoAtraso}};
        let p=self.ustrs.plano_regional()?;
        let resto=super::parametros::USTR_CREATION_RADIUS_PM+super::parametros::UINT_DIAMETRO_PM+2*i64::try_from(RAIO_OPERACIONAL_PM).ok()?+3;
        let forma=p.forma(u).ok()?;
        let mut captadoras=std::collections::BTreeSet::new();
        let mut maior=0u128;
        for pr in p.pontas(u).ok()?{
            let tr=p.trilho(pr).ok()?;
            maior=maior.max(tr.duracao.femtossegundos());
            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&forma,pr.prolongamento).ok()?;
            let (lo,hi)=disco.caixa_faces_exteriores().ok()?;
            let t=tr.terminal;
            let canto=crate::Voxel::novo(if t.x.abs_diff(lo.x)>t.x.abs_diff(hi.x){lo.x}else{hi.x},
                if t.y.abs_diff(lo.y)>t.y.abs_diff(hi.y){lo.y}else{hi.y},
                if t.z.abs_diff(lo.z)>t.z.abs_diff(hi.z){lo.z}else{hi.z});
            let d2=crate::medidas::DistanciaEntreVoxels::medir(t,canto)?.quadrado_pm2();
            let r=i64::try_from(crate::medidas::raiz_inteira_teto(d2)).ok()?.checked_add(resto)?;
            let rr=u128::try_from(r).ok()?;
            captadoras.extend(p.material().snapshot().centros().filter_map(|(id,v)|{
                let d=[t.x.abs_diff(v.x),t.y.abs_diff(v.y),t.z.abs_diff(v.z)];
                (d.iter().all(|&x|u128::from(x)<=rr)&&d.iter().map(|&x|u128::from(x).pow(2)).sum::<u128>()<=rr*rr).then_some(id)
            }));
        }
        if maior==0||!captadoras.contains(&u){return None;}
        let mapa=atrasos_primeiras_visitas(p,u,orcamento).ok()?;
        let mut maior_retorno=0u128;
        for x in &captadoras{maior_retorno=maior_retorno.max(*mapa.get(x)?);}
        let interno=atraso(super::parametros::USTR_CREATION_RADIUS_PM as u128,ConvencaoAtraso::PorQuantum).ok()?;
        let volta=crate::Duracao::de_femtossegundos(maior_retorno.checked_add(interno.femtossegundos())?.checked_add(DISPONIBILIDADE.femtossegundos())?);
        let d=crate::Duracao::de_femtossegundos(maior.checked_add(DISPONIBILIDADE.femtossegundos())?);

        Some((captadoras.len(),d,volta))
    }

    #[cfg(feature="certificacao-numerica")]
    fn cotas_resposta_partidas_com_cache(&self,orcamento:u128,cache:&mut BTreeMap<u64,(usize,crate::Duracao,crate::Duracao)>)->Option<BTreeMap<(u64,Sinal),CotaRespostaPartida>>{
        let o=self.onda_intervalar.as_ref()?;
        let g=self.gate_ril.as_ref()?;
        if self.bloqueado||!self.horizonte_causal_ativo||self.entrada_instrumental_usada||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return None;}
        let ks=g.decisoes.iter().filter_map(|(&k,&v)|v.then_some(k)).collect::<std::collections::BTreeSet<_>>();
        let mut out=BTreeMap::new();
        for &(u,s) in &ks{
            let (n,d,volta)=if let Some(&v)=cache.get(&u){v}else{
                let v=self.duracao_resposta_mediadora(u,orcamento)?;cache.insert(u,v);v
            };
            let dados=self.sinais.dados(s)?;
            let m=self.registros_intervalares_estacao.get(&u)?.iter().find(|x|x.sinal==s)?;
            if (m.marca.id,m.marca.fonte,m.marca.magnitude)!=(dados.id,dados.fonte,dados.magnitude){return None;}
            let fim_ida=m.tempo.somar(d).ok()?;
            let fim_resposta=fim_ida.somar(volta).ok()?;
            let limites=o.limites(fim_resposta).ok()?;
            if limites.maximo>=dados.fonte.somar(super::parametros::VIDA_MARCA)?{return None;}
            out.insert((u,s),CotaRespostaPartida{captadoras:n,fim_ida,retorno:volta,fim_resposta,limites});
        }
        Some(out)
    }

    /// S409 (decisão Paulo 31/12 11h48): registrar os relógios
    /// locais de resposta por partida que REALMENTE foi
    /// autorizada e chegou. Janela = atraso físico dos discos,
    /// disponibilidad SPP e possível retorno SPI, dependente
    /// da base da partida. Nunca retransmitir ou renovar um
    /// relógio existente por repetição. Cache restrito à malha
    /// congelada e ao mesmo relógio material da coorte inicial.
    #[cfg(feature="certificacao-numerica")]
    fn atualizar_janelas_resposta_gate(&mut self)->Result<usize,ErroMotor>{
        let agora=self.instante();
        if self.instante_exato_janelas.is_some_and(|t|t!=agora)||self.uints.quantidade()!=0||self.prefixo_gate.is_none()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return Err(ErroMotor::FronteiraProcuraPendente);}
        let mut cache=self.cache_geometria_resposta.clone();
        let xs=self.cotas_resposta_partidas_com_cache(30_000_000_000_000_000,&mut cache).ok_or(ErroMotor::FronteiraProcuraPendente)?;
        for (k,v) in &self.janelas_resposta_gate{
            let n=xs.get(k).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            if (n.captadoras,n.fim_ida,n.retorno,n.fim_resposta)!=(v.captadoras,v.fim_ida,v.retorno,v.fim_resposta)||
                n.limites.minimo<v.limites.minimo||n.limites.maximo>v.limites.maximo{return Err(ErroMotor::CaptacaoInicialInconsistente);}
        }
        let n=xs.len().checked_sub(self.janelas_resposta_gate.len()).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if n>0{println!("S409 {n} janelas de resposta física iniciadas por partidas efetivas, total={}, relógio material inalterado",xs.len());}
        self.janelas_resposta_gate=xs;self.cache_geometria_resposta=cache;self.instante_exato_janelas=Some(agora);
        Ok(n)
    }
    /// S409: primeira fronteira somente ENTRE relógios já
    /// iniciados. Não considera que a fila de trilhos terminou;
    /// outros gates podem iniciar novas janelas. Ordem de
    /// relógios incerta não pode escolher um vencedor.
    #[cfg(feature="certificacao-numerica")]
    fn primeira_janela_resposta_gate(&self)->Option<Vec<((u64,Sinal),CotaRespostaPartida)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let o=self.onda_intervalar.as_ref()?;
        let mut menor=self.janelas_resposta_gate.values().next()?.fim_resposta;
        // Primeiro encontrar candidato por precedências provadas,
        // depois testar TODOS para não descartar um menor incerto.
        for v in self.janelas_resposta_gate.values(){
            if o.ordem_tempos(v.fim_resposta,menor).ok()?==OrdemProvada::Antes{menor=v.fim_resposta;}
        }
        let mut out=vec![];
        for (&k,&v) in &self.janelas_resposta_gate{
            match o.ordem_tempos(v.fim_resposta,menor).ok()?{
                OrdemProvada::MesmoQuantum=>out.push((k,v)),
                OrdemProvada::Depois=>{},
                _=>return None,
            }
        }
        Some(out)
    }
    /// S411: executar o vencimento da primeira janela LOCAL,
    /// após a ida real resolvida e sem SPI local recebido ou
    /// potencialmente em trânsito antes do fim. Só uma janela
    /// de partida única nesta etapa, empates ficam pendentes
    /// para constituição simultânea futura. Não criar Uint,
    /// não escolher quantum, não consumir eventos concorrentes.
    #[cfg(feature="certificacao-numerica")]
    fn vencer_primeira_janela_sem_resposta(&mut self)->Result<Option<((u64,Sinal),crate::adam::pcrt::intervalo_causal::TempoDependente)>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.bloqueado||!self.horizonte_causal_ativo||self.entrada_instrumental_usada||
            self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||
            !self.janelas_vencidas_sem_resposta.is_empty(){return Ok(None);}
        self.atualizar_janelas_resposta_gate()?;
        let Some(js)=self.primeira_janela_resposta_gate()else{return Ok(None);};
        if js.len()!=1{return Ok(None);}
        let (k,j)=js[0];let (u,s)=k;
        let Sinal::Ida(ida)=s else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
        let xs=self.limites_ida_partidas_gate().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if xs.get(&k).is_none_or(|x|!x.ida_resolvida){println!("S411 ida da primeira janela ainda não resolvida");return Ok(None);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let fim=j.fim_resposta;let li=o.limites(fim).map_err(ErroMotor::OndaIntervalar)?;
        if li.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo)){
            println!("S411 horizonte material/exato anterior à janela");return Ok(None);
        }
        // O retorno deve ser fisicamente recebido neste soma
        // e corresponder à partida. Não usar conhecimento
        // da quantidade de Uints no teste de resposta local.
        for m in self.registros_intervalares_estacao.get(&u).into_iter().flatten(){
            if let Sinal::Volta{responde_a,..}=m.sinal{
                if responde_a==ida&&o.ordem_tempos(m.tempo,fim).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Depois{
                    println!("S411 SPI local recebido ou ordem incerta; não concluir ausência");return Ok(None);
                }
            }
        }
        if o.voltas_podem_preceder(fim).map_err(ErroMotor::OndaIntervalar)?{println!("S411 SPI ainda em trânsito possível");return Ok(None);}
        // Se há trilhos concorrentes antes/ao redor do fim,
        // só deixar na fila se seus filhos não podem anteceder
        // o teto e seus terminais não encerram outra janela.
        let conc=o.concorrentes_independentes_do_fim(p,fim,|ss,uu|{
            match g.autoriza(uu,ss){
                Ok(false)=>true,
                Ok(true)=>self.janelas_resposta_gate.get(&(uu,ss)).is_some_and(|w|
                    (uu,ss)!=k&&o.ordem_tempos(w.fim_resposta,fim).is_ok_and(|a|a==OrdemProvada::Depois)),
                Err(_)=>false
            }
        }).map_err(ErroMotor::OndaIntervalar)?;
        let Some((somas,terminais))=conc else{println!("S411 fila tem efeito potencial antes do fim da janela");return Ok(None);};
        self.janelas_vencidas_sem_resposta.insert(k,fim);
        if self.ultimo_intervalar.is_none_or(|t|t<li.maximo){self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=vec![fim];}
        else if self.ultimo_intervalar==Some(li.maximo){self.ultimo_lote_intervalar.push(fim);}
        println!("S411 JANELA LOCAL DE IDA E VOLTA VENCIDA SEM SPI: {k:?}, fim={fim:?}, limites={li:?}, concorrentes preservados {somas} somas/{terminais} terminais; nenhuma Uint publicada");
        Ok(Some((k,fim)))
    }
    /// S437: certificado de independência APENAS quanto a
    /// possíveis recepções durante a fronteira temporal do primeiro
    /// nascimento. Reusa a guarda S411 (filhos de somas aposteriori),
    /// mas distingue autorização de terminal concorrente de
    /// alcance de sua dispersão. Não escolhe corpo/instante nem
    /// registra integrador, e não trata alcance como recepção.
    #[cfg(feature="certificacao-numerica")]
    fn observar_concorrencia_nascimento(&self)->Option<(usize,usize,usize,usize)>{
        use super::ustr_onda_trilhos::EfeitoOnda;
        use crate::adam::pcrt::grupos_locais::Localidade;
        if self.bloqueado||self.uints.quantidade()!=0||
            self.janelas_vencidas_sem_resposta.len()!=1||self.tem_dispersao_pendente()||
            !self.emissoes_ustr_ativas_sem_candidato.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.terminais_pendentes.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty(){return None;}
        let (&k,&fim)=self.janelas_vencidas_sem_resposta.iter().next()?;
        let d=self.demanda_prefixo_gate.as_ref()?;
        let Localidade::SomaUstr{id,voxel}=d.local else{return None;};
        if id!=k.0{return None;}
        let o=self.onda_intervalar.as_ref()?;
        let li=o.limites(fim).ok()?;
        if self.ultimo_intervalar!=Some(li.maximo)||!self.ultimo_lote_intervalar.contains(&fim)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo){return None;}
        let p=self.ustrs.plano_regional()?;
        let g=self.gate_ril.as_ref()?;
        let mut cs=vec![];
        for c in &g.campos{
            if c.localizar(voxel).ok()?==Some(d.celula){cs.push(c);}
        }
        if cs.len()!=1{return None;}
        let caixa=cs[0].caixa_celula(d.celula).ok()??;
        let reg=&self.regional.as_ref()?.1;
        let r=super::parametros::UINT_DIAMETRO_PM/2;
        let corpos=crate::espaco::influencia::Caixa::nova(caixa.min().deslocar(-r,-r,-r)?,caixa.max().deslocar(r,r,r)?).ok()?;
        if !reg.material_estavel_em_caixa(corpos,li.minimo,li.maximo).ok()?{return None;}
        let conc=o.concorrentes_independentes_do_fim(p,fim,|ss,uu|{
            match g.autoriza(uu,ss){
                Ok(false)=>true,
                Ok(true)=>self.janelas_resposta_gate.get(&(uu,ss)).is_some_and(|w|
                    (uu,ss)!=k&&o.ordem_tempos(w.fim_resposta,fim).is_ok_and(|a|a==crate::adam::pcrt::intervalo_causal::OrdemProvada::Depois)),
                Err(_)=>false
            }
        }).ok()??;
        let (mut somas,mut inibidos,mut distantes,mut potencial)=(0usize,0usize,0usize,0usize);
        for e in o.efeitos_podem_preceder(fim).ok()?{
            match e.efeito.efeito{
                EfeitoOnda::Soma(_)=>somas+=1,
                EfeitoOnda::Ponta(pr)=>{
                    if !g.autoriza(pr.ustr,e.efeito.sinal).ok()?{inibidos+=1;continue;}
                    let f=p.forma(pr.ustr).ok()?;
                    let disco=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                    let (a,b)=disco.caixa_faces_exteriores().ok()?;
                    let dc=crate::espaco::influencia::Caixa::nova(a,b).ok()?;
                    if caixas_podem_alcancar(dc,caixa,r as u128+RAIO_OPERACIONAL_PM+1){
                        potencial+=1;
                        println!("S437 terminal de alcance ainda possível {:?} {:?} limites {:?} fonte {:?} ordem {:?}",pr,e.efeito.sinal,o.limites(e.tempo).ok()?,dc,o.ordem_tempos(e.tempo,fim).ok()?);
                    }else{distantes+=1;}
                }
            }
        }
        if conc!=(somas,inibidos+distantes+potencial){return None;}
        Some((somas,inibidos,distantes,potencial))
    }
    /// S492: preparar a transação MATERIAL da primeira camada,
    /// usando apenas a busca física encerrada, não o centro livre
    /// selecionado por um teste. Todas as direções admissíveis
    /// permanecem propostas. Não instalar Uint nem escolher uma
    /// orientação antes da regra local de deslocamento.
    #[cfg(feature="certificacao-numerica")]
    fn preparar_brotamento_primeira_janela(&self,broto:u64,max:u64)->Option<Vec<super::ustr_volume_uint::RegistroBrotamentoMaterial>>{
        use super::{ustr_volume_uint::{RegistroBrotamentoMaterial,BrotoRetiradaSuperficial,BrotoDependenteCandidato,ConsultaBrotamentoMaterial},ustr_onda_trilhos::EfeitoOnda};
        use crate::adam::pcrt::{grupos_locais::Localidade,intervalo_causal::OrdemProvada};
        let (_,_,_,potencial)=self.observar_concorrencia_nascimento()?;if potencial!=0{return None;}
        let d=self.demanda_prefixo_gate.as_ref()?;let Localidade::SomaUstr{id,voxel}=d.local else{return None;};
        let (&k,&fim)=self.janelas_vencidas_sem_resposta.iter().next()?;
        let janela=self.janelas_resposta_gate.get(&k)?;let prefixo=self.prefixo_gate?;
        let onda=self.onda_intervalar.as_ref()?;let li=onda.limites(fim).ok()?;
        if self.entrada_instrumental_usada||self.uints.quantidade()!=0||id!=k.0||prefixo.mediadora!=id||
            prefixo.gatilho!=k.1||d.observado!=prefixo.corte||janela.fim_resposta!=fim||
            li.maximo>=d.teto_estrito_prazo||onda.ordem_tempos(d.observado,fim).ok()?!=OrdemProvada::Antes{return None;}
        let (_,reg)=self.regional.as_ref()?;if !reg.pendentes().is_empty(){return None;}
        let malha=self.ustrs.malha_regional()?;if malha.snapshot().centro(id)!=Some(voxel){return None;}
        let g=self.gate_ril.as_ref()?;let p=self.ustrs.plano_regional()?;
        let (_,_,ls)=super::uint_volume_regional::sondar_semente_materna_real(malha,reg,id,li,max).ok()??;
        let es=super::uint_volume_regional::sondar_envolventes_brotamento(malha,reg,id,&ls,li,max,true).ok()??;
        let bs=super::uint_volume_regional::sondar_brotos_conexos_reais(malha,reg,id,&es,li,max).ok()??;
        let xs=super::uint_volume_regional::sondar_retiradas_superficiais_reais(malha,id,&bs,max).ok()?;
        let caixa=crate::espaco::influencia::Caixa::ponto(voxel).expandir(6_000_000).ok()?;
        let mut out=vec![];
        for (c,eixo,_) in xs{
            let &(_,face,raiz,doador)=bs.iter().find(|x|x.0==c)?;
            let forma=BrotoRetiradaSuperficial::nova(voxel,4_000_000,c,500_000,raiz,face,doador,eixo)?;
            let b=RegistroBrotamentoMaterial::novo(id,broto,BrotoDependenteCandidato::novo(forma,fim)?);
            let primeiro=b.primeira()?;let lp=onda.limites(primeiro).ok()?;
            if !reg.material_estavel_em_caixa(caixa,li.minimo,lp.maximo).ok()?||
                self.agenda.proximo().is_some_and(|t|t<=lp.maximo)||reg.proxima_fronteira().is_some_and(|t|t<=lp.maximo)||
                onda.voltas_podem_preceder(primeiro).ok()?{continue;}
            let mut seguro=BTreeMap::new();
            for e in onda.efeitos_podem_preceder(primeiro).ok()?{
                if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
                    let s=e.efeito.sinal;let ind=if !g.autoriza(pr.ustr,s).ok()?{true}else{
                        let f=p.forma(pr.ustr).ok()?;let dr=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                        let(a,z)=dr.caixa_faces_exteriores().ok()?;let dc=crate::espaco::influencia::Caixa::nova(a,z).ok()?;
                        !caixas_podem_alcancar(dc,caixa,RAIO_OPERACIONAL_PM+1)};
                    seguro.entry((s,pr.ustr)).and_modify(|v|*v&=ind).or_insert(ind);
                }
            }
            if onda.concorrentes_independentes_do_fim(p,primeiro,|s,u|seguro.get(&(s,u)).copied().unwrap_or(false)).ok()?.is_none()||seguro.values().any(|v|!*v){continue;}
            let x=b.consultar(onda.relogios_para_prova(),fim,raiz,malha.material_local(raiz).ok()?).ok()?;
            let y=b.consultar(onda.relogios_para_prova(),primeiro,raiz,malha.material_local(raiz).ok()?).ok()?;
            if !matches!(x,ConsultaBrotamentoMaterial::Definida{broto:None,..})||
                !matches!(y,ConsultaBrotamentoMaterial::Definida{broto:Some(v),..}if v==broto){continue;}
            out.push(b);
        }
        Some(out)
    }

    /// S511: prepara todas as geometrias da nova demanda causal, sem adiantar o relógio.
    #[cfg(feature="certificacao-numerica")]
    fn preparar_brotamento_demanda_distinta(&self,broto:u64,max:u64)->Option<Vec<super::ustr_volume_uint::RegistroBrotamentoMaterial>>{
        use super::ustr_volume_uint::{RegistroBrotamentoMaterial,BrotoRetiradaSuperficial,BrotoDependenteCandidato,ConsultaBrotamentoMaterial};
        use crate::adam::pcrt::{grupos_locais::Localidade,intervalo_causal::OrdemProvada};
        if self.demandas_nascimento_pendentes.len()!=1 || self.brotos_em_curso.get(broto).is_some(){return None;}
        let (&k,ds)=self.demandas_nascimento_pendentes.iter().next()?;
        if ds.len()!=1{return None;}
        let d=&ds[0];let Localidade::SomaUstr{id,voxel}=d.local else{return None;};
        let &fim=self.janelas_vencidas_sem_resposta.get(&k)?;
        let janela=self.janelas_resposta_gate.get(&k)?;
        let onda=self.onda_intervalar.as_ref()?;let li=onda.limites(fim).ok()?;
        if self.entrada_instrumental_usada||id!=k.0||janela.fim_resposta!=fim||
            li.maximo>=d.teto_estrito_prazo||onda.ordem_tempos(d.observado,fim).ok()?!=OrdemProvada::Antes{return None;}
        let (_,reg)=self.regional.as_ref()?;if !reg.pendentes().is_empty(){return None;}
        let malha=self.ustrs.malha_regional()?;if malha.snapshot().centro(id)!=Some(voxel){return None;}
        let (_,_,ls)=super::uint_volume_regional::sondar_semente_materna_real(malha,reg,id,li,max).ok()??;
        let es=super::uint_volume_regional::sondar_envolventes_brotamento(malha,reg,id,&ls,li,max,true).ok()??;
        let bs=super::uint_volume_regional::sondar_brotos_conexos_reais(malha,reg,id,&es,li,max).ok()??;
        let xs=super::uint_volume_regional::sondar_retiradas_superficiais_reais(malha,id,&bs,max).ok()?;
        let caixa=crate::espaco::influencia::Caixa::ponto(voxel).expandir(6_000_000).ok()?;
        let mut out=vec![];
        for (c,eixo,_) in xs{
            let &(_,face,raiz,doador)=bs.iter().find(|x|x.0==c)?;
            let forma=BrotoRetiradaSuperficial::nova(voxel,4_000_000,c,500_000,raiz,face,doador,eixo)?;
            let b=RegistroBrotamentoMaterial::novo(id,broto,BrotoDependenteCandidato::novo(forma,fim)?);
            // Apenas crivo de geometria local da proposta. Não autoriza
            // o relógio do novo broto: todas as camadas e efeitos
            // precedentes de todos os brotos ainda devem ser ordenados.
            for (_,r,_) in self.brotos_em_curso.iter(){
                if r.envolvente()?.distancia_minima_pm(caixa)==0{return None;}
            }
            let x=b.consultar(onda.relogios_para_prova(),fim,raiz,malha.material_local(raiz).ok()?).ok()?;
            if !matches!(x,ConsultaBrotamentoMaterial::Definida{broto:None,..}){continue;}
            out.push(b);
        }
        Some(out)
    }

    /// S513: plano do próximo nascimento, incluindo TODAS as camadas
    /// imediatamente anteriores/simultâneas de brotos existentes.
    /// Nenhuma publicação se há precedência indeterminada, procura
    /// concorrente, matéria mutável ou liberação possivelmente relevante.
    #[cfg(feature="certificacao-numerica")]
    fn trilhos_maternos_preservados(&self,b:&super::ustr_volume_uint::RegistroBrotamentoMaterial,max:u64)->Option<bool>{
        let p=self.ustrs.plano_regional()?;let f=p.forma(b.mae_id()).ok()?;
        for pr in p.pontas(b.mae_id()).ok()?{
            let t=p.trilho(pr).ok()?;
            if !b.provar_trilho_preservado(&f,pr.prolongamento,t.terminal,max)?.0{return Some(false);}
        }Some(true)
    }

    #[cfg(feature="certificacao-numerica")]
    fn planejar_novo_broto_e_prefixos(&self,broto:u64,semente:u64,max:u64)->Option<(super::ustr_volume_uint::RegistroBrotamentoMaterial,Vec<(u64,u128)>)>{
        use crate::adam::pcrt::{grupos_locais::Localidade,intervalo_causal::OrdemProvada};
        use super::ustr_onda_trilhos::EfeitoOnda;
        let mut ps=self.preparar_brotamento_demanda_distinta(broto,max)?;
        let (_,ds)=self.demandas_nascimento_pendentes.iter().next()?;
        let d=&ds[0];let Localidade::SomaUstr{id,voxel}=d.local else{return None;};
        let g=self.gate_ril.as_ref()?;let p=self.ustrs.plano_regional()?;
        let mut cs=vec![];for c in &g.campos{if c.localizar(voxel).ok()?==Some(d.celula){cs.push(c.caixa_celula(d.celula).ok()??);}}
        if cs.len()!=1{return None;}let caixa=cs[0];
        let tem=ps.iter().any(|b|b.semente_inteira_em(caixa));
        if tem{ps.retain(|b|b.semente_inteira_em(caixa));}
        let mut direcoes=BTreeMap::<(i64,i64,i64),Vec<_>>::new();for p in ps{let c=p.centro();direcoes.entry((c.x,c.y,c.z)).or_default().push(p);}
        if direcoes.is_empty(){return None;}
        let chave=semente^id.rotate_left(19)^broto.rotate_left(37);
        let (k,_)=super::uint_constituicao_regional::sorteio(direcoes.len(),chave);
        let (_,mut bs)=direcoes.into_iter().nth(k)?;bs.sort_by_key(|b|b.eixo());
        let (i,_)=super::uint_constituicao_regional::sorteio(bs.len(),chave^0x62726f746f);
        let b=bs.swap_remove(i);
        // S611: não modificar sorteio ou eleger outro corpo por
        // conveniência. A mesma geometria sorteada precisa provar
        // preservação de cada cadeia dentro do soma; senão parar.
        if self.trilhos_maternos_preservados(&b,max)!=Some(true){println!("S611 trilhos maternos ainda não certificados");return None;}
        let o=self.onda_intervalar.as_ref()?;let t=b.primeira()?;let li=o.limites(t).ok()?;
        let reg=&self.regional.as_ref()?.1;
        if self.bloqueado||self.tem_dispersao_pendente()||!reg.pendentes().is_empty()||!self.terminais_pendentes.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty()||
            self.ultimo_intervalar.is_some_and(|x|x>li.maximo)||self.agenda.proximo().is_some_and(|x|x<=li.maximo)||
            reg.proxima_fronteira().is_some_and(|x|x<=li.maximo)||o.voltas_podem_preceder(t).ok()?{return None;}
        for (k,w) in &self.janelas_resposta_gate{if !self.janelas_vencidas_sem_resposta.contains_key(k)&&o.ordem_tempos(t,w.fim_resposta).ok()?!=OrdemProvada::Antes{return None;}}
        let nova=b.envolvente()?;let fim=*self.janelas_vencidas_sem_resposta.get(self.demandas_nascimento_pendentes.keys().next()?)?;
        if !reg.material_estavel_em_caixa(nova,o.limites(fim).ok()?.minimo,li.maximo).ok()?{return None;}
        let mut caixas=vec![nova];let mut prefixos=vec![];
        for (id,r,atual) in self.brotos_em_curso.iter(){
            let c=r.envolvente()?;if c.distancia_minima_pm(nova)==0{return None;}
            if !reg.material_estavel_em_caixa(c,o.limites(r.camada(atual)?).ok()?.minimo,li.maximo).ok()?{return None;}
            let mut lo=atual;let mut hi=r.quantidade_camadas().checked_sub(1)?;
            while lo<hi{let mid=lo+(hi-lo+1)/2;
                match o.ordem_tempos(r.camada(mid)?,t).ok()?{
                    OrdemProvada::Antes|OrdemProvada::MesmoQuantum=>lo=mid,
                    OrdemProvada::Depois=>hi=mid-1,OrdemProvada::Indeterminada=>return None
                }
            }
            if !matches!(o.ordem_tempos(r.camada(lo)?,t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
            // Não avançar para desprendimento ainda não implementado.
            let prox=r.camada(lo.checked_add(1)?)?;
            if o.ordem_tempos(prox,t).ok()?!=OrdemProvada::Depois{return None;}
            caixas.push(c);prefixos.push((id,lo));
        }
        let mut seguros=BTreeMap::new();for e in o.efeitos_podem_preceder(t).ok()?{if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
            let s=e.efeito.sinal;let segura=if !g.autoriza(pr.ustr,s).ok()?{true}else{
                let f=p.forma(pr.ustr).ok()?;let dr=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                let(a,z)=dr.caixa_faces_exteriores().ok()?;let dc=crate::espaco::influencia::Caixa::nova(a,z).ok()?;
                caixas.iter().all(|&c|!caixas_podem_alcancar(dc,c,RAIO_OPERACIONAL_PM+1))&&self.janelas_resposta_gate.get(&(pr.ustr,s)).is_some_and(|j|o.ordem_tempos(j.fim_resposta,t).is_ok_and(|ord|ord==OrdemProvada::Depois))
            };seguros.entry((s,pr.ustr)).and_modify(|v|*v&=segura).or_insert(segura);
        }}
        if seguros.values().any(|v|!*v)||o.concorrentes_independentes_do_fim(p,t,|s,u|seguros.get(&(s,u)).copied().unwrap_or(false)).ok()?.is_none(){return None;}
        let malha=self.ustrs.malha_regional()?;let raiz=b.raiz();
        if !matches!(b.consultar(o.relogios_para_prova(),t,raiz,malha.material_local(raiz).ok()?).ok()?,super::ustr_volume_uint::ConsultaBrotamentoMaterial::Definida{broto:Some(x),..}if x==broto){return None;}
        Some((b,prefixos))
    }

    /// S518: uma única transação de novas camadas, apenas
    /// após plano certificado da matéria original e todos brotos.
    /// A demanda local deixa de estar pendente porque já possui
    /// seu próprio broto, nunca porque alguma outra teve sucesso.
    #[cfg(feature="certificacao-numerica")]
    fn publicar_novo_broto_simultaneo(&mut self,broto:u64,semente:u64,max:u64)->Option<(crate::Voxel,crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let (b,ps)=self.planejar_novo_broto_e_prefixos(broto,semente,max)?;
        if self.demandas_brotos_ativos.len()!=self.brotos_em_curso.quantidade()||self.demandas_brotos_ativos.contains_key(&broto){return None;}
        let (&k,ds)=self.demandas_nascimento_pendentes.iter().next()?;
        if ds.len()!=1{return None;}let d=ds[0].clone();
        let raiz=b.raiz();let t=b.primeira()?;let o=self.onda_intervalar.as_ref()?;let li=o.limites(t).ok()?;
        let mut lote=vec![t];
        for &ant in &self.ultimo_lote_intervalar{
            match o.ordem_tempos(ant,t).ok()?{OrdemProvada::Antes=>{},OrdemProvada::MesmoQuantum=>{if !lote.contains(&ant){lote.push(ant);}},_=>return None}
        }
        for &(id,k) in &ps{
            let fim=self.brotos_em_curso.get(id)?.camada(k)?;
            match o.ordem_tempos(fim,t).ok()?{OrdemProvada::Antes=>{},OrdemProvada::MesmoQuantum=>{if !lote.contains(&fim){lote.push(fim);}},_=>return None}
        }
        self.brotos_em_curso.admitir_com_prefixos(b,&ps).ok()?;
        self.demandas_brotos_ativos.insert(broto,(k,d));
        self.demandas_nascimento_pendentes.remove(&k);
        self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=lote;
        println!("S518 primeira camada do novo broto efetiva: id={broto}, demanda={k:?}, prefixos anteriores={ps:?}, tempo={t:?}/{li:?}; nenhuma Uint madura");
        Some((raiz,t))
    }

    #[cfg(feature="certificacao-numerica")]
    fn brotamento_primeira(&self)->Option<&super::ustr_volume_uint::RegistroBrotamentoMaterial>{self.brotos_em_curso.get(self.primeiro_broto?)}
    #[cfg(feature="certificacao-numerica")]
    fn brotamento_camada(&self)->u128{self.primeiro_broto.and_then(|id|self.brotos_em_curso.camada(id)).unwrap_or(0)}
    /// S494: usar a regra local aprovada em 31/12 18h53. A
    /// posição de parada não é calculada nesta transação. Preferir
    /// semente dentro da região, quando houver alternativa física;
    /// empate de direções sorteado por chave reprodutível, antes de
    /// observar qualquer adesão/disparo. Uma direção tem um voto
    /// mesmo que haja vários eixos de retirada materna possíveis.
    #[cfg(feature="certificacao-numerica")]
    fn publicar_primeira_camada_broto(&mut self,broto:u64,semente:u64,max:u64)->Option<(crate::Voxel,crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        use crate::adam::pcrt::grupos_locais::Localidade;
        if !self.brotos_em_curso.vazio(){return None;}
        let mut ps=self.preparar_brotamento_primeira_janela(broto,max)?;
        let d=self.demanda_prefixo_gate.as_ref()?;let Localidade::SomaUstr{id,voxel}=d.local else{return None;};
        let g=self.gate_ril.as_ref()?;
        let mut cs=vec![];for c in &g.campos{if c.localizar(voxel).ok()?==Some(d.celula){cs.push(c.caixa_celula(d.celula).ok()??);}}
        if cs.len()!=1{return None;}let caixa=cs[0];let tem=ps.iter().any(|b|b.semente_inteira_em(caixa));
        if tem{ps.retain(|b|b.semente_inteira_em(caixa));}
        let mut direcoes=BTreeMap::<(i64,i64,i64),Vec<_>>::new();for p in ps{let c=p.centro();direcoes.entry((c.x,c.y,c.z)).or_default().push(p);}
        if direcoes.is_empty(){return None;}
        let chave=semente^id.rotate_left(19)^broto.rotate_left(37);
        let (k,amostra)=super::uint_constituicao_regional::sorteio(direcoes.len(),chave);
        let (_,mut bs)=direcoes.into_iter().nth(k)?;bs.sort_by_key(|b|b.eixo());
        let (i,amostra_debito)=super::uint_constituicao_regional::sorteio(bs.len(),chave^0x62726f746f);
        let b=bs.swap_remove(i);if self.trilhos_maternos_preservados(&b,max)!=Some(true){println!("S611 trilhos maternos ainda não certificados");return None;}let raiz=b.raiz();let primeiro=b.primeira()?;
        let onda=self.onda_intervalar.as_ref()?;let li=onda.limites(primeiro).ok()?;
        // Transação de APENAS a primeira camada. Nenhuma camada
        // futura será consultável como matéria efetiva até avançar
        // a fronteira com guardas atuais. Fila concorrente intacta.
        if self.ultimo_intervalar.is_some_and(|t|t>li.maximo){return None;}
        let p=self.prefixo_gate?;let chave_demanda=(p.mediadora,p.gatilho);
        if !self.janelas_vencidas_sem_resposta.contains_key(&chave_demanda)||!self.demandas_brotos_ativos.is_empty(){return None;}
        let d=d.clone();
        self.brotos_em_curso.admitir(b).ok()?;self.primeiro_broto=Some(broto);
        self.demandas_brotos_ativos.insert(broto,(chave_demanda,d));
        if self.ultimo_intervalar==Some(li.maximo){self.ultimo_lote_intervalar.push(primeiro);}
        else{self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=vec![primeiro];}
        println!("S494 primeira camada publicada: mae={id} broto={broto}, dentro={tem} chave={chave}, amostras={amostra:?}/{amostra_debito:?}, raiz={raiz:?}, tempo={primeiro:?}/{li:?}; nenhuma Uint madura criada");
        Some((raiz,primeiro))
    }
    #[cfg(feature="certificacao-numerica")]
    fn consultar_primeira_camada_broto(&self,p:crate::Voxel,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<super::ustr_volume_uint::ConsultaBrotamentoMaterial>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let o=self.onda_intervalar.as_ref()?;
        if self.brotos_em_curso.vazio(){return None;}
        self.brotos_em_curso.consultar(o.relogios_para_prova(),t,p,self.ustrs.malha_regional()?.material_local(p).ok()?)
    }

    /// S497: avançar somente um prefixo de camadas que tenha
    /// prova de independência de TODAS as interações concorrentes.
    /// Em particular, a segunda janela de resposta não pode ser
    /// omitida para chegar convenientemente ao fim dos 120s.
    #[cfg(feature="certificacao-numerica")]
    fn avancar_brotamento_sem_interacao(&mut self)->Option<(u128,crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        if self.brotos_em_curso.quantidade()!=1||!self.demandas_nascimento_pendentes.is_empty(){return None;}
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use super::ustr_onda_trilhos::EfeitoOnda;
        let b=self.brotamento_primeira()?;let atual=self.brotamento_camada();
        let onda=self.onda_intervalar.as_ref()?;let t0=b.camada(atual)?;let li=onda.limites(t0).ok()?;
        let reg=&self.regional.as_ref()?.1;let p=self.ustrs.plano_regional()?;let gate=self.gate_ril.as_ref()?;
        if self.bloqueado||self.tem_dispersao_pendente()||!reg.pendentes().is_empty()||!self.terminais_pendentes.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return None;}
        let caixa=crate::espaco::influencia::Caixa::ponto(b.mae_centro()).expandir(6_000_000).ok()?;
        let tempo_livre=|k:u128|->Option<bool>{
            let t=b.camada(k)?;let i=onda.limites(t).ok()?;
            if self.agenda.proximo().is_some_and(|x|x<=i.maximo)||reg.proxima_fronteira().is_some_and(|x|x<=i.maximo){return Some(false);}
            for (k,w) in &self.janelas_resposta_gate{if self.janelas_vencidas_sem_resposta.contains_key(k){continue;}
                if onda.ordem_tempos(t,w.fim_resposta).ok()?!=OrdemProvada::Antes{return Some(false);}}
            Some(true)
        };
        // Cota prévia barata: nenhum exame de matéria para passos
        // que já ultrapassariam uma janela ou efeito exato.
        let mut lo=atual;let mut hi=b.quantidade_camadas().checked_sub(1)?;
        while lo<hi{let mid=lo+(hi-lo+1)/2;if tempo_livre(mid)?{lo=mid;}else{hi=mid-1;}}
        let teto=lo;
        let prova=|k:u128|->Option<bool>{
            let t=b.camada(k)?;let i=onda.limites(t).ok()?;
            if !reg.material_estavel_em_caixa(caixa,li.minimo,i.maximo).ok()?||onda.voltas_podem_preceder(t).ok()?{return Some(false);}
            let mut seguros=BTreeMap::new();for e in onda.efeitos_podem_preceder(t).ok()?{
                if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
                    let s=e.efeito.sinal;let segura=if !gate.autoriza(pr.ustr,s).ok()?{true}else{
                        let f=p.forma(pr.ustr).ok()?;let disco=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                        let(a,z)=disco.caixa_faces_exteriores().ok()?;let dc=crate::espaco::influencia::Caixa::nova(a,z).ok()?;
                        !caixas_podem_alcancar(dc,caixa,RAIO_OPERACIONAL_PM+1)};
                    seguros.entry((s,pr.ustr)).and_modify(|v|*v&=segura).or_insert(segura);
                }
            }
            if seguros.values().any(|&v|!v){return Some(false);}
            Some(onda.concorrentes_independentes_do_fim(p,t,|s,u|seguros.get(&(s,u)).copied().unwrap_or(false)).ok()?.is_some())
        };
        let mut lo=atual;let mut hi=teto;
        while lo<hi{let mid=lo+(hi-lo+1)/2;if prova(mid)?{lo=mid;}else{hi=mid-1;}}
        if lo==atual{return None;}let fim=b.camada(lo)?;let i=onda.limites(fim).ok()?;
        if self.ultimo_intervalar.is_some_and(|t|t>i.maximo){return None;}
        self.brotos_em_curso.publicar_prefixo(self.primeiro_broto?,lo).ok()?;self.ultimo_intervalar=Some(i.maximo);self.ultimo_lote_intervalar=vec![fim];
        println!("S497 camadas efetivas {}→{} (teto por janelas/exato {}), intervalo {:?}; concorrentes preservados",atual+1,lo+1,teto+1,i);
        Some((lo,fim))
    }

    /// S519: os brotos simultâneos podem avançar prefixos
    /// somente até uma fronteira comum certificada, não um de
    /// cada vez pelo índice. Não atravessa nenhuma janela, variação
    /// material, efeito exato ou primeiro fim de formação.
    #[cfg(feature="certificacao-numerica")]
    fn avancar_prefixos_simultaneos(&mut self)->Option<(Vec<(u64,u128)>,crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use super::ustr_onda_trilhos::EfeitoOnda;
        if self.brotos_em_curso.quantidade()<2||self.demandas_brotos_ativos.len()!=self.brotos_em_curso.quantidade()||!self.demandas_nascimento_pendentes.is_empty(){return None;}
        let o=self.onda_intervalar.as_ref()?;let reg=&self.regional.as_ref()?.1;let g=self.gate_ril.as_ref()?;let p=self.ustrs.plano_regional()?;
        if self.bloqueado||self.tem_dispersao_pendente()||!reg.pendentes().is_empty()||!self.terminais_pendentes.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return None;}
        let mut fim=None;
        for (_,r,_) in self.brotos_em_curso.iter(){
            let t=r.fim_formacao()?;
            if let Some(x)=fim{match o.ordem_tempos(t,x).ok()?{OrdemProvada::Antes=>fim=Some(t),OrdemProvada::MesmoQuantum|OrdemProvada::Depois=>{},OrdemProvada::Indeterminada=>return None}}
            else{fim=Some(t);}
        }
        let fim=fim?;
        let tempo_livre=|t|{
            let i=o.limites(t).ok()?;
            if o.ordem_tempos(t,fim).ok()?!=OrdemProvada::Antes||
                self.agenda.proximo().is_some_and(|x|x<=i.maximo)||reg.proxima_fronteira().is_some_and(|x|x<=i.maximo){return Some(false);}
            for (k,w) in &self.janelas_resposta_gate{if !self.janelas_vencidas_sem_resposta.contains_key(k)&&o.ordem_tempos(t,w.fim_resposta).ok()?!=OrdemProvada::Antes{return Some(false);}}
            Some(true)
        };
        let mut cortes=vec![];let mut corte=None;
        for (id,r,atual) in self.brotos_em_curso.iter(){
            let mut lo=atual;let mut hi=r.quantidade_camadas().checked_sub(1)?;
            while lo<hi{let mid=lo+(hi-lo+1)/2;if tempo_livre(r.camada(mid)?)?{lo=mid;}else{hi=mid-1;}}
            let t=r.camada(lo)?;if !tempo_livre(t)?{return None;}
            if let Some(x)=corte{match o.ordem_tempos(t,x).ok()?{OrdemProvada::Depois=>corte=Some(t),OrdemProvada::Antes|OrdemProvada::MesmoQuantum=>{},OrdemProvada::Indeterminada=>return None}}
            else{corte=Some(t);}
            cortes.push((id,lo));
        }
        let t=corte?;let li=o.limites(t).ok()?;
        let diag=std::env::var_os("V21_DIAG_MULTIBROTO").is_some();
        if diag{println!("S525 corte candidato {t:?}/{li:?}; prefixos={cortes:?}, fim formação={fim:?}, agenda={:?}, fronteira regional={:?}",self.agenda.proximo(),reg.proxima_fronteira());}
        if self.ultimo_intervalar.is_some_and(|x|x>li.maximo)||o.voltas_podem_preceder(t).ok()?{if diag{println!("S525 corte anterior à fronteira ou volta possível");}return None;}
        for &x in &self.ultimo_lote_intervalar{if o.ordem_tempos(x,t).ok()?!=OrdemProvada::Antes{return None;}}
        let mut caixas=vec![];let mut lote=vec![];let mut mudou=false;
        for &(id,k) in &cortes{
            let r=self.brotos_em_curso.get(id)?;let atual=self.brotos_em_curso.camada(id)?;mudou|=k>atual;
            let tk=r.camada(k)?;let prox=r.camada(k.checked_add(1)?)?;
            if !matches!(o.ordem_tempos(tk,t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||o.ordem_tempos(prox,t).ok()?!=OrdemProvada::Depois{return None;}
            if o.ordem_tempos(tk,t).ok()?==OrdemProvada::MesmoQuantum&&!lote.contains(&tk){lote.push(tk);}
            let c=r.envolvente()?;if !reg.material_estavel_em_caixa(c,o.limites(r.camada(atual)?).ok()?.minimo,li.maximo).ok()?{if diag{println!("S525 matéria regional não estável para broto {id}");}return None;}
            caixas.push(c);
        }
        if !mudou||lote.is_empty(){if diag{println!("S525 sem novas camadas na fronteira");}return None;}
        let mut seguros=BTreeMap::new();for e in o.efeitos_podem_preceder(t).ok()?{if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
            let s=e.efeito.sinal;let segura=if !g.autoriza(pr.ustr,s).ok()?{true}else{
                let f=p.forma(pr.ustr).ok()?;let dr=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                let(a,z)=dr.caixa_faces_exteriores().ok()?;let dc=crate::espaco::influencia::Caixa::nova(a,z).ok()?;
                caixas.iter().all(|&c|!caixas_podem_alcancar(dc,c,RAIO_OPERACIONAL_PM+1))&&self.janelas_resposta_gate.get(&(pr.ustr,s)).is_some_and(|j|o.ordem_tempos(j.fim_resposta,t).is_ok_and(|ord|ord==OrdemProvada::Depois))
            };seguros.entry((s,pr.ustr)).and_modify(|v|*v&=segura).or_insert(segura);
        }}
        if seguros.values().any(|v|!*v){if diag{println!("S525 {} terminais possivelmente relevantes",seguros.values().filter(|v|!**v).count());}return None;}
        if o.concorrentes_independentes_do_fim(p,t,|s,u|seguros.get(&(s,u)).copied().unwrap_or(false)).ok()?.is_none(){if diag{println!("S525 concorrência não independente até corte");}return None;}
        self.brotos_em_curso.publicar_prefixos_conjuntos(&cortes).ok()?;
        self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=lote;
        println!("S519 prefixos simultâneos efetivos: {cortes:?}, fronteira {t:?}/{li:?}");
        Some((cortes,t))
    }

    /// S500: ler a próxima procura sem vencê-la. Coincidência
    /// de mediadora e célula RIL não prova, por si, identidade da
    /// relação constitutiva. Preservar as marcas e as relações.
    #[cfg(feature="certificacao-numerica")]
    fn auditar_proxima_procura_durante_broto(&self)->Option<(u64,Sinal,usize,usize)>{
        if self.brotos_em_curso.quantidade()!=1{return None;}
        use crate::adam::pcrt::{grupos_locais::{Localidade,BordaJanelaFonte},intervalo_causal::{OrdemProvada,certificar_registro_ril_dependente},busca_constitutiva::InsumosProcuraDependente};
        let broto=self.brotamento_primeira()?;let primeiro=self.demanda_prefixo_gate.as_ref()?;let onda=self.onda_intervalar.as_ref()?;let gate=self.gate_ril.as_ref()?;
        let js=self.janelas_resposta_gate.iter().filter(|(k,_)|!self.janelas_vencidas_sem_resposta.contains_key(k)).collect::<Vec<_>>();
        let (&mut_k,&mut_j)=*js.first()?;let (mut k,mut j)=(mut_k,mut_j);
        for &(&a,&v) in &js{if onda.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?==OrdemProvada::Antes{k=a;j=v;}}
        let mut empatadas=0;for &(_,v) in &js{match onda.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?{OrdemProvada::MesmoQuantum=>empatadas+=1,OrdemProvada::Depois=>{},_=>return None}}
        if empatadas!=1{return None;}
        let atual=broto.camada(self.brotamento_camada())?;if onda.ordem_tempos(atual,j.fim_resposta).ok()?!=OrdemProvada::Antes{return None;}
        let rs=self.registros_intervalares_estacao.get(&k.0)?;let x=rs.iter().find(|m|m.sinal==k.1)?;
        let ms=rs.iter().map(|r|(r.marca,r.tempo)).collect::<Vec<_>>();
        let ids0=primeiro.marcas.iter().map(|(m,_)|m.id).collect::<std::collections::BTreeSet<_>>();
        let rel0=primeiro.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
        let pares=|r:&std::collections::BTreeSet<_>|r.iter().map(|(a,b):&(crate::adam::pcrt::grupos_locais::IdentidadeMarca,crate::adam::pcrt::grupos_locais::IdentidadeMarca)|((a.origem,a.ramo),(b.origem,b.ramo))).collect::<std::collections::BTreeSet<_>>();
        let pares0=pares(&rel0);let mut grupos=0;let mut iguais=0;
        for campo in &gate.campos{
            if campo.localizar(x.centro).ok()?.is_none(){continue;}
            let r=certificar_registro_ril_dependente(Localidade::SomaUstr{id:k.0,voxel:x.centro},&ms,x.tempo,BordaJanelaFonte::AteLimite,campo,&gate.escalas,|a,b|onda.ordem_tempos(a,b),|t|onda.limites_tempos(t));
            let Ok(Some(r))=r else{continue;};
            for (i,g) in r.grupos.iter().enumerate(){
                if !g.ids.contains(&x.marca.id)||g.relacoes.is_empty(){continue;}
                let d=InsumosProcuraDependente::de_registro(&r,i).ok()?;
                let ids=d.marcas.iter().map(|(m,_)|m.id).collect::<std::collections::BTreeSet<_>>();
                let rel=d.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
                let pares_d=pares(&rel);let mesma_localidade=d.local==primeiro.local&&d.celula==primeiro.celula;
                grupos+=1;let estrita=mesma_localidade&&ids==ids0&&rel==rel0;if estrita{iguais+=1;}
                println!("S500 próxima procura {:?} mesma_localidade={mesma_localidade} ids_anteriores={} ids_novos={} marcas_compartilhadas={} relacoes_anteriores={} relacoes_novas={} relacoes_compartilhadas={} pares_constituintes_iguais={} identidade_estrita={estrita}; observação, não supressão nem SPI",k,ids0.len(),ids.len(),ids0.intersection(&ids).count(),rel0.len(),rel.len(),rel0.intersection(&rel).count(),pares0==pares_d);
            }
        }
        println!("S500 janela seguinte {:?} limites {:?}, grupos desvelados={grupos}, identidade estrita={iguais}; sem vencimento ou nascimento adicional",k,onda.limites(j.fim_resposta).ok()?);
        Some((k.0,k.1,grupos,iguais))
    }

    /// S502: mesma constituição já em curso, decisão aprovada
    /// por Paulo 31/12 19h25. Critério suficiente conservador:
    /// mesmo soma/célula, relações de marcas efetivamente
    /// compartilhadas, mesmos pares constituintes (origem/ramo)
    /// e nenhum constituinte distinto. Não fundir grupos apenas
    /// porque a célula RIL coincide. Se a identidade for incerta,
    /// não extinguir a procura nem escolher uma resposta.
    #[cfg(feature="certificacao-numerica")]
    fn resolver_repeticao_durante_brotamento(&mut self)->Option<((u64,Sinal),crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        if self.brotos_em_curso.quantidade()!=1{return None;}
        use crate::adam::pcrt::{grupos_locais::{Localidade,BordaJanelaFonte,IdentidadeMarca},intervalo_causal::{OrdemProvada,certificar_registro_ril_dependente},busca_constitutiva::InsumosProcuraDependente};
        use super::ustr_onda_trilhos::EfeitoOnda;
        let b=self.brotamento_primeira()?;let d0=self.demanda_prefixo_gate.as_ref()?;let o=self.onda_intervalar.as_ref()?;let g=self.gate_ril.as_ref()?;
        let Localidade::SomaUstr{id,..}=d0.local else{return None;};
        let js=self.janelas_resposta_gate.iter().filter(|(k,_)|!self.janelas_vencidas_sem_resposta.contains_key(k)).collect::<Vec<_>>();
        let (&aa,&bb)=*js.first()?;let(mut k,mut j)=(aa,bb);
        for &(&a,&v) in &js{if o.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?==OrdemProvada::Antes{k=a;j=v;}}
        let mut empatadas=0;for &(_,v) in &js{match o.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?{OrdemProvada::MesmoQuantum=>empatadas+=1,OrdemProvada::Depois=>{},_=>return None}}
        if empatadas!=1||k.0!=id||!g.autoriza(k.0,k.1).ok()?{return None;}
        let fim=j.fim_resposta;let li=o.limites(fim).ok()?;
        // S497 deve ter avançado até a última camada anterior
        // à janela, sem saltar sua ocorrência.
        if o.ordem_tempos(b.camada(self.brotamento_camada())?,fim).ok()?!=OrdemProvada::Antes||
            o.ordem_tempos(b.camada(self.brotamento_camada()+1)?,fim).ok()?!=OrdemProvada::Depois{return None;}
        if self.bloqueado||self.tem_dispersao_pendente()||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||
            !self.emissoes_ustr_ativas_sem_candidato.is_empty()||self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo)){return None;}
        let xs=self.limites_ida_partidas_gate()?;if !xs.get(&k)?.ida_resolvida{return None;}
        let Sinal::Ida(ida)=k.1 else{return None;};
        for m in self.registros_intervalares_estacao.get(&id).into_iter().flatten(){if let Sinal::Volta{responde_a,..}=m.sinal{
            if responde_a==ida&&o.ordem_tempos(m.tempo,fim).ok()?!=OrdemProvada::Depois{return None;}
        }}
        if o.voltas_podem_preceder(fim).ok()?{return None;}
        let rs=self.registros_intervalares_estacao.get(&id)?;let x=rs.iter().find(|m|m.sinal==k.1)?;
        let ms=rs.iter().map(|r|(r.marca,r.tempo)).collect::<Vec<_>>();
        let rel0=d0.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
        let pares=|r:&std::collections::BTreeSet<(IdentidadeMarca,IdentidadeMarca)>|r.iter().map(|(a,b)|((a.origem,a.ramo),(b.origem,b.ramo))).collect::<std::collections::BTreeSet<_>>();
        let origens=|r:&InsumosProcuraDependente|r.marcas.iter().map(|(m,_)|(m.id.origem,m.id.ramo)).collect::<std::collections::BTreeSet<_>>();
        let pares0=pares(&rel0);let origens0=origens(d0);let mut n=0;
        for campo in &g.campos{
            if campo.localizar(x.centro).ok()?.is_none(){continue;}
            let r=certificar_registro_ril_dependente(Localidade::SomaUstr{id,voxel:x.centro},&ms,x.tempo,BordaJanelaFonte::AteLimite,campo,&g.escalas,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).ok()??;
            for (i,gr) in r.grupos.iter().enumerate(){
                if !gr.ids.contains(&x.marca.id)||gr.relacoes.is_empty(){continue;}
                let d=InsumosProcuraDependente::de_registro(&r,i).ok()?;
                let rel=d.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
                if d.local!=d0.local||d.celula!=d0.celula||rel.is_disjoint(&rel0)||pares(&rel)!=pares0||origens(&d)!=origens0{return None;}
                n+=1;
            }
        }
        if n==0{return None;}
        let p=self.ustrs.plano_regional()?;
        let caixa=crate::espaco::influencia::Caixa::ponto(b.mae_centro()).expandir(6_000_000).ok()?;
        let mut seguros=BTreeMap::new();
        for e in o.efeitos_podem_preceder(fim).ok()?{
            if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
                let s=e.efeito.sinal;let segura=if !g.autoriza(pr.ustr,s).ok()?{true}else{
                    let f=p.forma(pr.ustr).ok()?;let dr=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                    let(a,z)=dr.caixa_faces_exteriores().ok()?;let dc=crate::espaco::influencia::Caixa::nova(a,z).ok()?;
                    !caixas_podem_alcancar(dc,caixa,RAIO_OPERACIONAL_PM+1)&&self.janelas_resposta_gate.get(&(pr.ustr,s)).is_some_and(|j|o.ordem_tempos(j.fim_resposta,fim).is_ok_and(|ord|ord==OrdemProvada::Depois))
                };seguros.entry((s,pr.ustr)).and_modify(|v|*v&=segura).or_insert(segura);
            }
        }
        if seguros.values().any(|v|!*v)||o.concorrentes_independentes_do_fim(p,fim,|s,u|seguros.get(&(s,u)).copied().unwrap_or(false)).ok()?.is_none(){return None;}
        if self.ultimo_intervalar.is_some_and(|t|t>li.maximo){return None;}
        // A janela terminou efetivamente sem SPI. Registro de
        // repetição é LOCAL, preserva distinta a identidade da
        // procura e a vincula ao broto já em formação.
        let broto=b.identidade_broto();
        self.janelas_vencidas_sem_resposta.insert(k,fim);self.repeticoes_brotamento.insert(k,broto);
        self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=vec![fim];
        println!("S502 janela repetida resolvida na mesma constituição {:?}, broto={broto}, grupos={n}, limites={li:?}; sem SPI e sem novo broto",k);
        Some((k,fim))
    }
    #[cfg(feature="certificacao-numerica")]
    fn processar_trilhos_durante_broto(&mut self)->Result<Option<LoteIntervalar>,ErroMotor>{
        if self.brotos_em_curso.vazio(){return Err(ErroMotor::FronteiraProcuraPendente);}
        self.processar_lote_intervalar_impl(true,true,true)
    }
    /// S509: a próxima demanda que não seja repetição NÃO
    /// fica suprimida por existir outro broto. Resolver a janela
    /// somente se ela e a matéria antecedente forem decidíveis;
    /// armazenar todas as relações locais distintas pendentes
    /// para preparação de um novo brotamento real.
    #[cfg(feature="certificacao-numerica")]
    fn vencer_demanda_distinta_durante_broto(&mut self)->Option<((u64,Sinal),usize)>{
        if self.brotos_em_curso.quantidade()!=1{return None;}
        use crate::adam::pcrt::{grupos_locais::{Localidade,BordaJanelaFonte,IdentidadeMarca},intervalo_causal::{OrdemProvada,certificar_registro_ril_dependente},busca_constitutiva::InsumosProcuraDependente};
        use super::ustr_onda_trilhos::EfeitoOnda;
        if self.brotos_em_curso.vazio()||!self.demandas_nascimento_pendentes.is_empty()||self.bloqueado||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return None;}
        let o=self.onda_intervalar.as_ref()?;let g=self.gate_ril.as_ref()?;let p=self.ustrs.plano_regional()?;let d0=self.demanda_prefixo_gate.as_ref()?;
        let js=self.janelas_resposta_gate.iter().filter(|(k,_)|!self.janelas_vencidas_sem_resposta.contains_key(k)).collect::<Vec<_>>();
        let (&aa,&bb)=*js.first()?;let(mut k,mut j)=(aa,bb);
        for &(&a,&v) in &js{if o.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?==OrdemProvada::Antes{k=a;j=v;}}
        let mut empatadas=0;for &(_,v) in &js{match o.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?{OrdemProvada::MesmoQuantum=>empatadas+=1,OrdemProvada::Depois=>{},_=>return None}}
        if empatadas!=1||!g.autoriza(k.0,k.1).ok()?||!self.limites_ida_partidas_gate()?.get(&k)?.ida_resolvida{return None;}
        let fim=j.fim_resposta;let li=o.limites(fim).ok()?;
        if self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo)){return None;}
        let mut caixas=vec![];
        for (_,b,camada) in self.brotos_em_curso.iter(){
            if o.ordem_tempos(b.camada(camada)?,fim).ok()?!=OrdemProvada::Antes||
                o.ordem_tempos(b.camada(camada+1)?,fim).ok()?!=OrdemProvada::Depois{return None;}
            caixas.push(b.envolvente()?);
        }
        let Sinal::Ida(ida)=k.1 else{return None;};
        for m in self.registros_intervalares_estacao.get(&k.0).into_iter().flatten(){if let Sinal::Volta{responde_a,..}=m.sinal{
            if responde_a==ida&&o.ordem_tempos(m.tempo,fim).ok()?!=OrdemProvada::Depois{return None;}
        }}
        if o.voltas_podem_preceder(fim).ok()?{return None;}
        let rs=self.registros_intervalares_estacao.get(&k.0)?;let x=rs.iter().find(|m|m.sinal==k.1)?;
        let ms=rs.iter().map(|r|(r.marca,r.tempo)).collect::<Vec<_>>();
        let rel0=d0.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
        let pares=|r:&std::collections::BTreeSet<(IdentidadeMarca,IdentidadeMarca)>|r.iter().map(|(a,b)|((a.origem,a.ramo),(b.origem,b.ramo))).collect::<std::collections::BTreeSet<_>>();
        let pares0=pares(&rel0);let mut demandas=vec![];
        for campo in &g.campos{
            if campo.localizar(x.centro).ok()?.is_none(){continue;}
            let r=certificar_registro_ril_dependente(Localidade::SomaUstr{id:k.0,voxel:x.centro},&ms,x.tempo,BordaJanelaFonte::AteLimite,campo,&g.escalas,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).ok()??;
            for (i,gr) in r.grupos.iter().enumerate(){
                if !gr.ids.contains(&x.marca.id)||gr.relacoes.is_empty(){continue;}
                let d=InsumosProcuraDependente::de_registro(&r,i).ok()?;
                let rel=d.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
                // Só diferença inequívoca. Grupo misto que pode
                // conter relação ainda em curso exige decompor,
                // não considerar automaticamente nova ou igual.
                if d.local==d0.local&&d.celula==d0.celula&&(!rel.is_disjoint(&rel0)||pares(&rel)==pares0){return None;}
                demandas.push(d);
            }
        }
        if demandas.is_empty(){return None;}
        let novo=crate::espaco::influencia::Caixa::ponto(x.centro).expandir(6_000_000).ok()?;caixas.push(novo);
        let mut seguros=BTreeMap::new();
        for e in o.efeitos_podem_preceder(fim).ok()?{if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
            let s=e.efeito.sinal;let segura=if !g.autoriza(pr.ustr,s).ok()?{true}else{
                let f=p.forma(pr.ustr).ok()?;let dr=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                let(a,z)=dr.caixa_faces_exteriores().ok()?;let dc=crate::espaco::influencia::Caixa::nova(a,z).ok()?;
                caixas.iter().all(|&c|!caixas_podem_alcancar(dc,c,RAIO_OPERACIONAL_PM+1))&&self.janelas_resposta_gate.get(&(pr.ustr,s)).is_some_and(|j|o.ordem_tempos(j.fim_resposta,fim).is_ok_and(|ord|ord==OrdemProvada::Depois))
            };seguros.entry((s,pr.ustr)).and_modify(|v|*v&=segura).or_insert(segura);
        }}
        if seguros.values().any(|v|!*v)||o.concorrentes_independentes_do_fim(p,fim,|s,u|seguros.get(&(s,u)).copied().unwrap_or(false)).ok()?.is_none(){return None;}
        let n=demandas.len();self.janelas_vencidas_sem_resposta.insert(k,fim);self.demandas_nascimento_pendentes.insert(k,demandas);
        self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=vec![fim];
        println!("S509 janela de demanda distinta vencida sem SPI: {:?}, grupos locais={}, outros brotos preservados; novo nascimento pendente",k,n);
        Some((k,n))
    }
    /// S520: decidir uma janela real por vez contra todos os
    /// brotos. Grupos novos e repetições locais podem coexistir.
    /// Se uma relação é mista ou ambígua, conservar a janela
    /// e todos grupos, sem suprimir nem criar arbitrariamente.
    #[cfg(feature="certificacao-numerica")]
    fn resolver_janela_varios_brotos(&mut self)->Option<((u64,Sinal),usize,usize)>{
        use crate::adam::pcrt::{grupos_locais::{Localidade,BordaJanelaFonte,IdentidadeMarca},intervalo_causal::{OrdemProvada,certificar_registro_ril_dependente},busca_constitutiva::InsumosProcuraDependente};
        use super::ustr_onda_trilhos::EfeitoOnda;
        if self.brotos_em_curso.quantidade()<2||self.demandas_brotos_ativos.len()!=self.brotos_em_curso.quantidade()||
            !self.demandas_nascimento_pendentes.is_empty()||self.bloqueado||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return None;}
        let o=self.onda_intervalar.as_ref()?;let g=self.gate_ril.as_ref()?;let p=self.ustrs.plano_regional()?;let reg=&self.regional.as_ref()?.1;
        let js=self.janelas_resposta_gate.iter().filter(|(k,_)|!self.janelas_vencidas_sem_resposta.contains_key(k)).collect::<Vec<_>>();
        let (&aa,&bb)=*js.first()?;let(mut k,mut j)=(aa,bb);
        for &(&a,&v) in &js{if o.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?==OrdemProvada::Antes{k=a;j=v;}}
        let mut empatadas=0;for &(_,v) in &js{match o.ordem_tempos(v.fim_resposta,j.fim_resposta).ok()?{OrdemProvada::MesmoQuantum=>empatadas+=1,OrdemProvada::Depois=>{},_=>return None}}
        if empatadas!=1||!g.autoriza(k.0,k.1).ok()?||!self.limites_ida_partidas_gate()?.get(&k)?.ida_resolvida{return None;}
        let fim=j.fim_resposta;let li=o.limites(fim).ok()?;
        if self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            !reg.pendentes().is_empty()||reg.proxima_fronteira().is_some_and(|t|t<=li.maximo){return None;}
        for &t in &self.ultimo_lote_intervalar{if o.ordem_tempos(t,fim).ok()?!=OrdemProvada::Antes{return None;}}
        let mut caixas=vec![];
        for (_,b,camada) in self.brotos_em_curso.iter(){
            let t=b.camada(camada)?;let c=b.envolvente()?;
            if o.ordem_tempos(t,fim).ok()?!=OrdemProvada::Antes||
                o.ordem_tempos(b.camada(camada+1)?,fim).ok()?!=OrdemProvada::Depois||
                !reg.material_estavel_em_caixa(c,o.limites(t).ok()?.minimo,li.maximo).ok()?{return None;}
            caixas.push(c);
        }
        let Sinal::Ida(ida)=k.1 else{return None;};
        for m in self.registros_intervalares_estacao.get(&k.0).into_iter().flatten(){if let Sinal::Volta{responde_a,..}=m.sinal{
            if responde_a==ida&&o.ordem_tempos(m.tempo,fim).ok()?!=OrdemProvada::Depois{return None;}
        }}
        if o.voltas_podem_preceder(fim).ok()?{return None;}
        let rs=self.registros_intervalares_estacao.get(&k.0)?;let x=rs.iter().find(|m|m.sinal==k.1)?;
        let ms=rs.iter().map(|r|(r.marca,r.tempo)).collect::<Vec<_>>();
        let pares=|r:&std::collections::BTreeSet<(IdentidadeMarca,IdentidadeMarca)>|r.iter().map(|(a,b)|((a.origem,a.ramo),(b.origem,b.ramo))).collect::<std::collections::BTreeSet<_>>();
        let origens=|r:&InsumosProcuraDependente|r.marcas.iter().map(|(m,_)|(m.id.origem,m.id.ramo)).collect::<std::collections::BTreeSet<_>>();
        let mut demandas=vec![];let mut repetidas=vec![];
        for campo in &g.campos{
            if campo.localizar(x.centro).ok()?.is_none(){continue;}
            let r=certificar_registro_ril_dependente(Localidade::SomaUstr{id:k.0,voxel:x.centro},&ms,x.tempo,BordaJanelaFonte::AteLimite,campo,&g.escalas,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).ok()??;
            for (i,gr) in r.grupos.iter().enumerate(){
                if !gr.ids.contains(&x.marca.id)||gr.relacoes.is_empty(){continue;}
                let d=InsumosProcuraDependente::de_registro(&r,i).ok()?;
                let rel=d.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
                let pd=pares(&rel);let od=origens(&d);let mut igual=None;
                for (&id,(_,d0)) in &self.demandas_brotos_ativos{
                    if d.local!=d0.local||d.celula!=d0.celula{continue;}
                    let r0=d0.relacoes.iter().copied().collect::<std::collections::BTreeSet<_>>();
                    let p0=pares(&r0);
                    if !rel.is_disjoint(&r0)&&pd==p0&&od==origens(d0){
                        if igual.replace(id).is_some(){println!("S520 grupo compatível com mais de um broto; refinar");return None;}
                    }else if !rel.is_disjoint(&r0)||pd==p0{
                        println!("S520 grupo misto ou equivalência indeterminada; janela preservada");return None;
                    }
                }
                if let Some(id)=igual{repetidas.push((id,d));}else{demandas.push(d);}
            }
        }
        if demandas.is_empty()&&repetidas.is_empty(){return None;}
        if !demandas.is_empty(){caixas.push(crate::espaco::influencia::Caixa::ponto(x.centro).expandir(6_000_000).ok()?);}
        let mut seguros=BTreeMap::new();
        for e in o.efeitos_podem_preceder(fim).ok()?{if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
            let s=e.efeito.sinal;let segura=if !g.autoriza(pr.ustr,s).ok()?{true}else{
                let f=p.forma(pr.ustr).ok()?;let dr=super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).ok()?;
                let(a,z)=dr.caixa_faces_exteriores().ok()?;let dc=crate::espaco::influencia::Caixa::nova(a,z).ok()?;
                caixas.iter().all(|&c|!caixas_podem_alcancar(dc,c,RAIO_OPERACIONAL_PM+1))&&self.janelas_resposta_gate.get(&(pr.ustr,s)).is_some_and(|j|o.ordem_tempos(j.fim_resposta,fim).is_ok_and(|ord|ord==OrdemProvada::Depois))
            };seguros.entry((s,pr.ustr)).and_modify(|v|*v&=segura).or_insert(segura);
        }}
        if seguros.values().any(|v|!*v)||o.concorrentes_independentes_do_fim(p,fim,|s,u|seguros.get(&(s,u)).copied().unwrap_or(false)).ok()?.is_none(){return None;}
        let nr=repetidas.len();let nd=demandas.len();
        self.janelas_vencidas_sem_resposta.insert(k,fim);
        if nr>0{self.repeticoes_multibrotos.insert(k,repetidas);}
        if nd>0{self.demandas_nascimento_pendentes.insert(k,demandas);}
        self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=vec![fim];
        println!("S520 janela efetiva {:?}: grupos repetidos={nr}, distintos={nd}; todas formações preservadas",k);
        Some((k,nr,nd))
    }

    /// S528: o corte material não pode ignorar filhos de
    /// visitas ainda em curso. Auditar o próximo prefixo da
    /// coorte estática inteira, no horizonte já certificado do
    /// grafo, antes de permitir novos passos de brotamento.
    /// Não publicar visitas nem formar corpos neste diagnóstico.
    #[cfg(feature="certificacao-numerica")]
    fn auditar_prefixo_trilhos_multibrotos(&mut self,publicar:bool)->Option<(usize,usize,usize,crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,MarcaIntervalar,OrdemProvada};
        let plano=self.plano_coorte_estatica.as_ref()?;let o=self.onda_intervalar.as_ref()?;
        let p=self.ustrs.plano_regional()?;let g=self.gate_ril.as_ref()?;let reg=&self.regional.as_ref()?.1;
        if self.brotos_em_curso.vazio()||self.instante()!=plano.instante||self.bloqueado||self.entrada_instrumental_usada||
            self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.demandas_nascimento_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.terminais_pendentes.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty()||
            self.janelas_resposta_gate.keys().any(|k|!self.janelas_vencidas_sem_resposta.contains_key(k))||!reg.pendentes().is_empty(){return None;}
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=plano.entradas{return None;}
        let mut corte=None;
        let fisico=|t:TempoDependente|->Option<bool>{
            let li=o.limites(t).ok()?;
            if li.maximo>=plano.horizonte||self.agenda.proximo().is_some_and(|x|x<=li.maximo)||reg.proxima_fronteira().is_some_and(|x|x<=li.maximo){return Some(false);}
            for (_,r,_) in self.brotos_em_curso.iter(){if o.ordem_tempos(t,r.fim_formacao()?).ok()?!=OrdemProvada::Antes{return Some(false);}}
            Some(true)
        };
        for (_,r,k) in self.brotos_em_curso.iter(){
            let mut lo=k;let mut hi=r.quantidade_camadas().checked_sub(1)?;
            while lo<hi{let mid=lo+(hi-lo+1)/2;if fisico(r.camada(mid)?)?{lo=mid;}else{hi=mid-1;}}
            let t=r.camada(lo)?;if !fisico(t)?{return None;}
            if let Some(x)=corte{match o.ordem_tempos(t,x).ok()?{OrdemProvada::Depois=>corte=Some(t),OrdemProvada::Antes|OrdemProvada::MesmoQuantum=>{},_=>return None}}
            else{corte=Some(t);}
        }
        let corte=corte?;let li=o.limites(corte).ok()?;
        if self.ultimo_intervalar.is_none_or(|t|t>=li.minimo)||o.voltas_podem_preceder(corte).ok()?{return None;}
        for (_,r,k) in self.brotos_em_curso.iter(){
            if !reg.material_estavel_em_caixa(r.envolvente()?,o.limites(r.camada(k)?).ok()?.minimo,li.maximo).ok()?{return None;}
        }
        println!("S528 horizonte coorte {:?}, corte físico candidato {corte:?}/{li:?}; {} raízes, {} sinais",plano.horizonte,plano.mapas.len(),entradas.len());
        let mut vistos=BTreeMap::new();let mut registros:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>=BTreeMap::new();
        for (&s,&(base,r)) in &entradas{
            if !matches!(s,Sinal::Ida(_)){return None;}
            let dados=self.sinais.dados(s)?;
            for (&u,&d) in plano.mapas.get(&r)?{
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                if o.ordem_tempos(tempo,corte).ok()?!=OrdemProvada::Antes{continue;}
                let chegou=o.limites(tempo).ok()?;
                if chegou.maximo>li.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some(){return None;}
                let centro=p.material().snapshot().centro(u)?;
                let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});
            }
        }
        let mut positivos=0usize;let mut novos=vec![];
        let mut decisoes=BTreeMap::new();
        for (&u,rs) in &registros{
            if !plano.alvos_ril.contains(&u){for m in rs{decisoes.insert((u,m.sinal),false);}continue;}
            let centro=p.material().snapshot().centro(u)?;let mut ms=vec![];
            for (&s,&(base,r)) in &entradas{
                let Some(&d)=plano.mapas.get(&r)?.get(&u)else{continue;};
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;if chegou.minimo>li.maximo{continue;}
                let dados=self.sinais.dados(s)?;
                ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},tempo));
            }
            for m in rs{
                let sim=match g.autoriza_grupo_intervalar(centro,&ms,m.tempo,m.marca.id,o).ok()?{
                    Ok(ids)=>ids.contains(&m.marca.id),
                    Err(bs)=>{println!("S528 gate prospectivo indeterminado {u} {:?} bases={bs:?}",m.sinal);return None;}
                };
                decisoes.insert((u,m.sinal),sim);if sim{positivos+=1;if !g.decisoes.get(&(u,m.sinal)).is_some_and(|v|*v){novos.push((u,m.sinal,m.tempo));}}
            }
        }
        for (&u,rs) in &self.registros_intervalares_estacao{for m in rs{
            let n=registros.get(&u)?.iter().find(|x|x.sinal==m.sinal)?;
            if m.tempo!=n.tempo||m.centro!=n.centro||(m.marca.id,m.marca.fonte,m.marca.magnitude)!=(n.marca.id,n.marca.fonte,n.marca.magnitude)||
                n.marca.chegou.minimo<m.marca.chegou.minimo||n.marca.chegou.maximo>m.marca.chegou.maximo{return None;}
        }}
        for (&k,&v) in &g.decisoes{if decisoes.get(&k)!=Some(&v){println!("S528 decisão histórica divergente {k:?}");return None;}}
        let n=vistos.len();let anteriores=self.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>();
        println!("S528 auditou {n} primeiras visitas, anteriores {anteriores}, positivos={positivos}, novos positivos={}; amostra={:?}",novos.len(),novos.iter().take(8).collect::<Vec<_>>());
        if std::env::var_os("V21_PRIMEIRO_NOVO_TERMINAL").is_some()&&!novos.is_empty(){
            let mut candidatos=vec![];for &(u,s,t) in &novos{
                for pr in p.pontas(u).ok()?{let tempo=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                    candidatos.push((s,pr,tempo,o.limites(tempo).ok()?));
                }
            }
            // Encontrar um limite superior mínimo, como testemunha
            // de candidato, não escolher por limite inferior.
            let q=candidatos.iter().min_by_key(|x|x.3.maximo)?;
            let mut mesmos=vec![];let mut refinar=std::collections::BTreeSet::new();
            let mut anterior=0usize;
            for x in &candidatos{
                match o.ordem_tempos(x.2,q.2).ok()?{
                    OrdemProvada::MesmoQuantum=>mesmos.push(*x),
                    OrdemProvada::Depois=>{},
                    OrdemProvada::Antes=>anterior+=1,
                    OrdemProvada::Indeterminada=>{refinar.insert(x.2.base);refinar.insert(q.2.base);}
                }
            }
            if anterior==0&&refinar.is_empty(){
                println!("S530 primeira fronteira de novos pedidos autorizados comprovada: {:?}; simultâneos={}, de {} pedidos; não é emissão",q,mesmos.len(),candidatos.len());
            }else{println!("S530 primeira fronteira ainda não decidível: anteriores={anterior}, bases={refinar:?}, candidato={q:?}; nenhuma emissão");}
        }
        if std::env::var_os("V21_PUBLICAR_ATE_NOVO_TERMINAL").is_some()&&!novos.is_empty(){
            use crate::adam::pcrt::dispersao::DISPONIBILIDADE;
            use super::ustr_onda_trilhos::EfeitoOnda;
            let mut candidatos=vec![];for &(u,s,t) in &novos{
                for pr in p.pontas(u).ok()?{let tempo=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                    candidatos.push((s,pr,tempo,o.limites(tempo).ok()?));
                }
            }
            let q=*candidatos.iter().min_by_key(|x|x.3.maximo)?;let ct=q.2;let lc=q.3;
            let mut primeiros=vec![];
            for x in candidatos{match o.ordem_tempos(x.2,ct).ok()?{
                OrdemProvada::MesmoQuantum=>primeiros.push((x.0,x.1,x.2)),
                OrdemProvada::Depois=>{},_=>{println!("S531 primeira ordem ainda não certificada");return None;}
            }}
            if self.ultimo_intervalar.is_none_or(|x|x>=lc.minimo)||o.voltas_podem_preceder(ct).ok()?||
                lc.maximo>=plano.horizonte{return None;}
            // Somente visitas estritamente anteriores ao primeiro
            // novo pedido. Nenhuma futura decisão pretendida é
            // publicada como se já tivesse chegado.
            let mut anteriores=BTreeMap::new();let mut ord_reg:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>=BTreeMap::new();
            for (&u,rs) in &registros{
                for &m in rs{
                    if o.ordem_tempos(m.tempo,ct).ok()?==OrdemProvada::Antes{
                        anteriores.insert((m.sinal,u),m.tempo);ord_reg.entry(u).or_default().push(m);
                    }
                }
            }
            let mut ord_gate=BTreeMap::new();for (&(s,u),_) in &anteriores{ord_gate.insert((u,s),*decisoes.get(&(u,s))?);}
            for (&k,&v) in &g.decisoes{if ord_gate.get(&k)!=Some(&v){return None;}}
            for (&u,rs) in &self.registros_intervalares_estacao{for m in rs{
                if !ord_reg.get(&u)?.iter().any(|x|x.sinal==m.sinal&&x.tempo==m.tempo){return None;}
            }}
            let mut janelas=self.janelas_resposta_gate.clone();let mut cache=self.cache_geometria_resposta.clone();let mut nov_j=0;
            for (&(u,s),&sim) in &ord_gate{
                if !sim{continue;}
                if janelas.contains_key(&(u,s)){continue;}
                let t=*anteriores.get(&(s,u))?;
                let (n,d,volta)=if let Some(&v)=cache.get(&u){v}else{let v=self.duracao_resposta_mediadora(u,30_000_000_000_000_000)?;cache.insert(u,v);v};
                let fim_ida=t.somar(d).ok()?;let fim_resposta=fim_ida.somar(volta).ok()?;let limites=o.limites(fim_resposta).ok()?;
                if o.ordem_tempos(fim_resposta,ct).ok()?!=OrdemProvada::Depois||
                    limites.maximo>=self.sinais.dados(s)?.fonte.somar(super::parametros::VIDA_MARCA)?{return None;}
                janelas.insert((u,s),CotaRespostaPartida{captadoras:n,fim_ida,retorno:volta,fim_resposta,limites});nov_j+=1;
            }
            let mut consumidos=BTreeMap::new();
            for q in &self.terminais_ustr_sem_exposicao{if consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}}
            for e in &self.emissoes_ustr_expiradas_sem_receptor{
                let q=e.pedido;if e.dados!=self.sinais.dados(q.sinal)?||e.fim_disponibilidade!=q.tempo.somar(DISPONIBILIDADE).ok()?||
                    o.ordem_tempos(e.fim_disponibilidade,ct).ok()?!=OrdemProvada::Antes||
                    consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}
            }
            let mut npos=0;
            for (&(u,s),&sim) in &ord_gate{
                if !sim{continue;}let t=*anteriores.get(&(s,u))?;
                for pr in p.pontas(u).ok()?{
                    let tempo=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                    if self.janelas_vencidas_sem_resposta.contains_key(&(u,s)){
                        if o.ordem_tempos(tempo,ct).ok()?!=OrdemProvada::Antes||consumidos.get(&(s,pr))!=Some(&tempo){return None;}npos+=1;
                    }else{
                        match o.ordem_tempos(tempo,ct).ok()?{OrdemProvada::Depois=>{},OrdemProvada::MesmoQuantum=>{if !primeiros.contains(&(s,pr,tempo)){return None;}},_=>return None}
                    }
                }
            }
            if npos!=consumidos.len(){return None;}
            let total=anteriores.len();
            let (onda,inibidos,_,preservados)=match o.preparar_prefixo_com_gate_retendo(p,&entradas,anteriores,ct,&self.terminais_gate_abreviados,&consumidos,|s,u|ord_gate.get(&(u,s)).copied()){
                Ok(v)=>v,Err(e)=>{println!("S531 reconstrução prefixo recusada: {e:?}");return None;}
            };
            let mut conf=vec![];
            for e in onda.efeitos_podem_preceder(ct).ok()?{
                if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
                    if ord_gate.get(&(pr.ustr,e.efeito.sinal))==Some(&true){
                        if o.ordem_tempos(e.tempo,ct).ok()?!=OrdemProvada::MesmoQuantum||
                            !primeiros.contains(&(e.efeito.sinal,pr,e.tempo)){return None;}
                        conf.push((e.efeito.sinal,pr,e.tempo));
                    }
                }
            }
            if conf.len()!=primeiros.len()||!primeiros.iter().all(|x|conf.contains(x))||
                onda.concorrentes_independentes_do_fim(p,ct,|s,u|ord_gate.contains_key(&(u,s))).ok()?.is_none(){return None;}
            // Últimas camadas estritamente anteriores à emissão.
            // Se a próxima coincide com o disco, fica pendente para
            // o consumidor simultâneo, sem ordem inventada.
            let mut ps=vec![];let mut ultimo=self.ultimo_intervalar?;let mut lote=self.ultimo_lote_intervalar.clone();let mut empate=false;
            for (id,r,atual) in self.brotos_em_curso.iter(){
                let mut lo=atual;let mut hi=r.quantidade_camadas().checked_sub(1)?;
                while lo<hi{let mid=lo+(hi-lo+1)/2;match o.ordem_tempos(r.camada(mid)?,ct).ok()?{
                    OrdemProvada::Antes=>lo=mid,OrdemProvada::Depois|OrdemProvada::MesmoQuantum=>hi=mid-1,_=>return None}}
                let t=r.camada(lo)?;let prox=r.camada(lo.checked_add(1)?)?;
                if o.ordem_tempos(t,ct).ok()?!=OrdemProvada::Antes{return None;}
                match o.ordem_tempos(prox,ct).ok()?{OrdemProvada::Depois=>{},OrdemProvada::MesmoQuantum=>empate=true,_=>return None}
                let h=o.limites(t).ok()?.maximo;
                if h>ultimo{ultimo=h;lote.clear();}if h==ultimo&&!lote.contains(&t){lote.push(t);}
                ps.push((id,lo));
            }
            for rs in ord_reg.values(){for m in rs{
                let h=m.marca.chegou.maximo;if h>ultimo{ultimo=h;lote.clear();}if h==ultimo&&!lote.contains(&m.tempo){lote.push(m.tempo);}
            }}
            for &t in &lote{if o.ordem_tempos(t,ct).ok()?!=OrdemProvada::Antes{return None;}}
            // Nesta fase guardar inclusive o primeiro terminal
            // autorizado na fila; publicar visitas e camadas
            // apenas após a prova completa.
            self.brotos_em_curso.publicar_prefixos_conjuntos(&ps).ok()?;
            self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=ord_reg;
            self.gate_ril.as_mut().expect("gate verificado").decisoes=ord_gate;
            self.janelas_resposta_gate=janelas;self.cache_geometria_resposta=cache;
            self.ultimo_intervalar=Some(ultimo);self.ultimo_lote_intervalar=lote;
            println!("S531 prefixo real antes novos terminais: visitas={total}, novas janelas={nov_j}, inibidos={inibidos}, preservados={preservados}, camadas={ps:?}; fronteira={ct:?}/{lc:?}, terminais simultâneos={}, camada coincide={empate}; emissão pendente",primeiros.len());
            return Some((total,positivos,novos.len(),ct));
        }
        if publicar&&novos.is_empty(){
            use crate::adam::pcrt::dispersao::DISPONIBILIDADE;
            let mut consumidos=BTreeMap::new();
            for q in &self.terminais_ustr_sem_exposicao{
                if consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}
            }
            for e in &self.emissoes_ustr_expiradas_sem_receptor{
                let q=e.pedido;
                if e.dados!=self.sinais.dados(q.sinal)?||e.fim_disponibilidade!=q.tempo.somar(DISPONIBILIDADE).ok()?||
                    o.ordem_tempos(e.fim_disponibilidade,corte).ok()?!=OrdemProvada::Antes||
                    consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}
            }
            // As partidas autorizadas já venceram suas janelas:
            // provar todos terminais físicos previamente consumidos.
            let mut npos=0;
            for (&(u,s),&sim) in &decisoes{
                if !sim{continue;}
                if !self.janelas_vencidas_sem_resposta.contains_key(&(u,s)){return None;}
                let t=*vistos.get(&(s,u))?;
                for pr in p.pontas(u).ok()?{
                    let tempo=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                    if o.ordem_tempos(tempo,corte).ok()?!=OrdemProvada::Antes||consumidos.get(&(s,pr))!=Some(&tempo){
                        println!("S529 terminal autorizado não provado consumido: {:?} {:?}",s,pr);return None;
                    }
                    npos+=1;
                }
            }
            if npos!=consumidos.len(){return None;}
            let (onda,inibidos,redundantes,preservados)=match o.preparar_prefixo_com_gate_retendo(p,&entradas,vistos,corte,&self.terminais_gate_abreviados,&consumidos,|s,u|decisoes.get(&(u,s)).copied()){
                Ok(v)=>v,Err(e)=>{println!("S529 reconstrução preservando eventos recusada: {e:?}");return None;}
            };
            if onda.voltas_podem_preceder(corte).ok()?||
                onda.concorrentes_independentes_do_fim(p,corte,|s,u|decisoes.get(&(u,s))==Some(&false)).ok()?.is_none(){
                println!("S529 nova onda ainda contém efeito não independente do corte");return None;
            }
            let mut ps=vec![];let mut lote=vec![];let mut algum=false;
            for (id,r,atual) in self.brotos_em_curso.iter(){
                let mut lo=atual;let mut hi=r.quantidade_camadas().checked_sub(1)?;
                while lo<hi{let mid=lo+(hi-lo+1)/2;match o.ordem_tempos(r.camada(mid)?,corte).ok()?{
                    OrdemProvada::Antes|OrdemProvada::MesmoQuantum=>lo=mid,OrdemProvada::Depois=>hi=mid-1,_=>return None}}
                let t=r.camada(lo)?;let prox=r.camada(lo.checked_add(1)?)?;
                if !matches!(o.ordem_tempos(t,corte).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||o.ordem_tempos(prox,corte).ok()?!=OrdemProvada::Depois{return None;}
                if o.ordem_tempos(t,corte).ok()?==OrdemProvada::MesmoQuantum&&!lote.contains(&t){lote.push(t);}
                ps.push((id,lo));algum|=lo>atual;
            }
            if !algum||lote.is_empty(){return None;}
            // Uma única publicação depois de toda prova. As marcas
            // e relógios dependentes não são convertidos a ponto.
            self.brotos_em_curso.publicar_prefixos_conjuntos(&ps).ok()?;
            self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=registros;
            self.gate_ril.as_mut().expect("gate previamente verificado").decisoes=decisoes;
            self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=lote;
            println!("S529 prefixo físico completo publicado conjuntamente: visitas={n}, terminais inibidos={inibidos}, redundantes={redundantes}, pendentes originais preservados={preservados}, terminais autorizados já consumidos={npos}, camadas={ps:?}; nenhuma nova emissão");
        }else if publicar{println!("S529 há {} novas autorizações potenciais, publicar primeiro efeito físico antes de ampliar prefixo",novos.len());}
        Some((n,positivos,novos.len(),corte))
    }

    /// S563: sondar a extensão do catálogo do grafo estático.
    /// Nenhuma visita futura é publicada, nem se infere estabilidade
    /// da matéria a partir de uma distância. Cada distância antiga
    /// tem que sobreviver exatamente, todas as novas após o teto
    /// previamente certificado, com as bases e entradas originais.
    #[cfg(feature="certificacao-numerica")]
    fn sondar_extensao_coorte(&self,ate:u128)->Option<(Instante,usize,usize,usize)>{
        use crate::adam::pcrt::intervalo_causal::TempoDependente;
        use super::ustr_onda_trilhos::atrasos_primeiras_visitas;
        let antigo=self.plano_coorte_estatica.as_ref()?;let o=self.onda_intervalar.as_ref()?;let p=self.ustrs.plano_regional()?;
        if self.instante()!=antigo.instante||self.bloqueado||self.uints.quantidade()!=0||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||self.entrada_instrumental_usada{return None;}
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=antigo.entradas{return None;}
        let mut mapas=BTreeMap::new();let mut teto=Instante::de_femtossegundos(u128::MAX);
        for &(base,r) in entradas.values(){
            if !mapas.contains_key(&r){
                let novo=atrasos_primeiras_visitas(p,r,ate).ok()?;let velho=antigo.mapas.get(&r)?;
                if velho.iter().any(|(u,d)|novo.get(u)!=Some(d)){println!("S563 distância histórica divergente, sondagem rejeitada");return None;}
                mapas.insert(r,novo);
            }
            let lo=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).ok()?.minimo;
            teto=teto.min(lo.somar(crate::Duracao::de_femtossegundos(ate))?);
        }
        if teto<=antigo.horizonte{return None;}
        let(mut novos,mut anteriores,mut alvos)=(0usize,0usize,0usize);
        for &(base,r) in entradas.values(){
            let velho=antigo.mapas.get(&r)?;let novo=mapas.get(&r)?;
            anteriores+=velho.len();
            for (&u,&d) in novo{
                if velho.contains_key(&u){continue;}
                // Base + atraso provado não antecede o teto antigo.
                if o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)}).ok()?.minimo<antigo.horizonte{
                    println!("S563 nova visita antes do teto antigo, sondagem rejeitada");return None;
                }
                novos+=1;if antigo.alvos_ril.contains(&u){alvos+=1;}
            }
        }
        for rs in self.registros_intervalares_estacao.values(){for m in rs{
            let &(base,r)=entradas.get(&m.sinal)?;let d=*mapas.get(&r)?.get(&m.ustr)?;
            if m.tempo!=(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)}){return None;}
        }}
        Some((teto,anteriores,novos,alvos))
    }
    /// S566: ampliar exclusivamente o catálogo do grafo
    /// estático depois de provar fechamento e menores atrasos.
    /// Não autoriza publicar todas as visitas de uma vez, nem
    /// dispensar registros: cada visita passiva continua física.
    /// A janela de cálculo é limitada pelo chamador; não é lei.
    #[cfg(feature="certificacao-numerica")]
    fn ampliar_coorte_passiva_completa(&mut self,ate_mapa:u128,ate_corte:u128)->Option<(Instante,usize,usize)>{
        use crate::adam::pcrt::intervalo_causal::TempoDependente;
        use super::ustr_onda_trilhos::atrasos_primeiras_visitas;
        let velho=self.plano_coorte_estatica.as_ref()?;let o=self.onda_intervalar.as_ref()?;let p=self.ustrs.plano_regional()?;
        if ate_corte<ate_mapa||self.instante()!=velho.instante||self.bloqueado||self.uints.quantidade()!=0||
           self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||self.entrada_instrumental_usada{return None;}
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=velho.entradas{return None;}
        let mut mapas=BTreeMap::new();let mut teto=Instante::de_femtossegundos(u128::MAX);let mut arestas=0usize;
        for &(base,r) in entradas.values(){
            if !mapas.contains_key(&r){
                let novo=atrasos_primeiras_visitas(p,r,ate_mapa).ok()?;let antigo=velho.mapas.get(&r)?;
                if novo.get(&r)!=Some(&0)||antigo.iter().any(|(u,d)|novo.get(u)!=Some(d)){return None;}
                let mut pre=std::collections::BTreeSet::new();
                for (&u,&d) in &novo{
                    for q in p.pontas(u).ok()?{
                        let tr=p.trilho(q).ok()?;
                        if let Some((dest,j))=tr.juncao{
                            // Fechamento (nenhuma aresta alcança
                            // soma ausente) e desigualdade triangular.
                            let b=*novo.get(&dest.ustr)?;let td=p.trilho(dest).ok()?.duracao.femtossegundos();
                            let w=tr.duracao.femtossegundos().checked_add(j.femtossegundos())?.checked_add(td)?;
                            let x=d.checked_add(w)?;if w==0||b>x{return None;}
                            if b==x{pre.insert(dest.ustr);}
                            arestas=arestas.checked_add(1)?;
                        }
                    }
                }
                // Uma testemunha predecessora estritamente menor
                // para todo nó não raiz prova o caminho realizável.
                if novo.iter().any(|(&u,&d)|u!=r&&(d==0||!pre.contains(&u))){return None;}
                mapas.insert(r,novo);
            }
            let lo=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).ok()?.minimo;
            teto=teto.min(lo.somar(crate::Duracao::de_femtossegundos(ate_corte))?);
        }
        if teto<=velho.horizonte{return None;}
        let(mut novas,mut total)=(0usize,0usize);
        for &(base,r) in entradas.values(){
            let a=velho.mapas.get(&r)?;let b=mapas.get(&r)?;total+=b.len();
            for (&u,&d) in b{if a.contains_key(&u){continue;}
                if velho.alvos_ril.contains(&u)||o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)}).ok()?.minimo<velho.horizonte{return None;}
                novas+=1;
            }
        }
        for rs in self.registros_intervalares_estacao.values(){for m in rs{
            let &(base,r)=entradas.get(&m.sinal)?;let d=*mapas.get(&r)?.get(&m.ustr)?;
            if m.tempo!=(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)}){return None;}
        }}
        let candidato=PlanoPrefixoTerminalGate{instante:velho.instante,horizonte:teto,entradas,ordenado:PlanoPrefixoTerminalGate::ordenar(&mapas),mapas,alvos_ril:velho.alvos_ril.clone(),primeiros:velho.primeiros.clone()};
        println!("S566 catálogo fechado: {arestas} arestas orientadas, {total} visitas, {novas} novas fora dos alvos RIL; horizonte {teto:?}");
        self.plano_coorte_estatica=Some(candidato);
        Some((teto,total,novas))
    }
    /// S567: validar representação derivada de visitas passivas
    /// sem criar objetos. Cada coordenada/identidade vem de
    /// somas e catálogo imutáveis; o limite contemporâneo é
    /// base+atraso exato. Não substituir limites históricos
    /// refinados e não suprimir qualquer efeito da agenda.
    #[cfg(feature="certificacao-numerica")]
    fn sondar_descritor_passivo(&self,ate_antigo:u128)->Option<(usize,usize,Instante,usize)>{
        use crate::adam::pcrt::intervalo_causal::TempoDependente;
        let plano=self.plano_coorte_estatica.as_ref()?;let o=self.onda_intervalar.as_ref()?;let p=self.ustrs.plano_regional()?;
        let mut antigas=0usize;let mut estreitas=0usize;
        for rs in self.registros_intervalares_estacao.values(){for m in rs{
            let &(base,r)=plano.entradas.get(&m.sinal)?;let d=*plano.mapas.get(&r)?.get(&m.ustr)?;
            if d>ate_antigo{return None;}
            let atual=o.limites(m.tempo).ok()?;let base0=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).ok()?;
            if atual!=base0.somar(crate::Duracao::de_femtossegundos(d)).ok()?||
                atual.minimo<m.marca.chegou.minimo||atual.maximo>m.marca.chegou.maximo{return None;}
            antigas+=1;if atual!=m.marca.chegou{estreitas+=1;}
        }}
        let mut maximo_por_raiz=BTreeMap::new();
        for (&r,mapa) in &plano.mapas{
            let mut maximo=0u128;
            for (&u,&d) in mapa{
                for pr in p.pontas(u).ok()?{
                    let tr=p.trilho(pr).ok()?;
                    let saida=d.checked_add(tr.duracao.femtossegundos())?;maximo=maximo.max(saida);
                    if let Some((q,j))=tr.juncao{
                        let k=p.trilho(q).ok()?.duracao.femtossegundos();
                        maximo=maximo.max(saida.checked_add(j.femtossegundos())?.checked_add(k)?);
                    }
                }
            }
            maximo_por_raiz.insert(r,maximo);
        }
        let(mut novas,mut historicas)=(0usize,0usize);let mut ultimo=Instante::ZERO;
        for (&s,&(base,r)) in &plano.entradas{
            let base0=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).ok()?;
            let dados=self.sinais.dados(s)?;
            ultimo=ultimo.max(base0.maximo.somar(crate::Duracao::de_femtossegundos(*maximo_por_raiz.get(&r)?))?);
            for (&u,&d) in plano.mapas.get(&r)?{
                if d<=ate_antigo{historicas+=1;continue;}
                if plano.alvos_ril.contains(&u)||p.material().snapshot().centro(u).is_none(){return None;}
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let li=o.limites(tempo).ok()?;
                if li!=base0.somar(tempo.atraso).ok()?||dados.fonte>li.minimo{return None;}
                novas+=1;
            }
        }
        println!("S567 limites históricos: {antigas} registros, {estreitas} refinados, preservados sem perda");
        Some((historicas,novas,ultimo,estreitas))
    }
    /// S589: sondagem de próxima fronteira pelo inventário de
    /// alvos relevantes, sem materializar visitas passivas.
    /// Não autoriza efeito ou salto; o motor referencial ainda
    /// prova matéria, concorrência e prefixo real.
    #[cfg(feature="certificacao-numerica")]
    fn proxima_fronteira_relevante_sonda(&self)->Option<(u8,crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        use crate::adam::pcrt::intervalo_causal::{MarcaIntervalar,TempoDependente,OrdemProvada};
        let o=self.onda_intervalar.as_ref()?;let g=self.gate_ril.as_ref()?;let p=self.ustrs.plano_regional()?;
        let plano=self.plano_coorte_estatica.as_ref()?;
        if self.uints.quantidade()!=0||self.instante()!=plano.instante||self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente(){return None;}
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=plano.entradas{return None;}
        let mut positivos=BTreeMap::new();
        for &u in &plano.alvos_ril{
            let centro=p.material().snapshot().centro(u)?;let mut ms=vec![];
            for (&s,&(base,raiz)) in &entradas{
                if let Some(&atraso)=plano.mapas.get(&raiz)?.get(&u){
                    let t=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(atraso)};
                    let dados=self.sinais.dados(s)?;let chegou=o.limites(t).ok()?;
                    ms.push((s,MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},t));
                }
            }
            let marcas=ms.iter().map(|(_,m,t)|(*m,*t)).collect::<Vec<_>>();
            for &(s,marca,t) in &ms{
                let sim=g.autoriza_grupo_intervalar(centro,&marcas,t,marca.id,o).ok()?.ok()?.contains(&marca.id);
                if g.decisoes.get(&(u,s)).is_some_and(|&ant|ant!=sim){return None;}
                if sim{positivos.insert((u,s),t);}
            }
        }
        let mut consumidos=BTreeMap::new();
        for q in &self.terminais_ustr_sem_exposicao{if consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}}
        for e in self.emissoes_ustr_expiradas_sem_receptor.iter().chain(&self.emissoes_ustr_ativas_sem_candidato){
            let q=e.pedido;if consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}
        }
        let mut fs=vec![];let mut validos=0usize;
        for (&(u,s),&t) in &positivos{
            for pr in p.pontas(u).ok()?{
                let tt=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                if let Some(&ant)=consumidos.get(&(s,pr)){if tt!=ant{return None;}validos+=1;continue;}
                if self.janelas_vencidas_sem_resposta.contains_key(&(u,s)){return None;}
                fs.push((0u8,tt,o.limites(tt).ok()?));
            }
        }
        if validos!=consumidos.len(){return None;}
        for e in &self.emissoes_ustr_ativas_sem_candidato{fs.push((1,e.fim_disponibilidade,o.limites(e.fim_disponibilidade).ok()?));}
        for (k,j) in &self.janelas_resposta_gate{if !self.janelas_vencidas_sem_resposta.contains_key(k){fs.push((2,j.fim_resposta,o.limites(j.fim_resposta).ok()?));}}
        // Uma janela ainda não publicada não pode vencer antes
        // da própria partida/terminal autorizado. O referencial
        // ainda precisa checar todas de fato.
        let &(tipo,t,li)=fs.iter().min_by_key(|x|x.2.maximo)?;
        if li.maximo>=plano.horizonte||self.agenda.proximo().is_some_and(|x|x<=li.maximo){return None;}
        for (_,r,_) in self.brotos_em_curso.iter(){if o.ordem_tempos(t,r.fim_formacao()?).ok()?!=OrdemProvada::Antes{return None;}}
        for &(k,x,_) in &fs{match o.ordem_tempos(x,t).ok()?{OrdemProvada::Depois=>{},OrdemProvada::MesmoQuantum if k==tipo=>{},_=>return None,}}
        Some((tipo,t))
    }

    #[cfg(feature="certificacao-numerica")]
    fn prefixo_proxima_fronteira_brotos(&mut self)->Option<(u8,crate::adam::pcrt::intervalo_causal::TempoDependente)>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,MarcaIntervalar,OrdemProvada};
        let plano=self.plano_coorte_estatica.as_ref()?;let o=self.onda_intervalar.as_ref()?;
        let p=self.ustrs.plano_regional()?;let g=self.gate_ril.as_ref()?;let reg=&self.regional.as_ref()?.1;
        let renovar=std::env::var_os("V21_S607_RENOVAR_COTAS").is_some();
        if (self.brotos_em_curso.cotas().is_some()&&!renovar)||self.brotos_em_curso.vazio()||self.instante()!=plano.instante||self.bloqueado||self.entrada_instrumental_usada||
            self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.demandas_nascimento_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.terminais_pendentes.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty()||!reg.pendentes().is_empty(){return None;}
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=plano.entradas{return None;}
        let admitir_fim=std::env::var_os("V21_ADMITIR_FIM_FORMACAO").is_some();
        let mut primeiro_fim=None;
        if admitir_fim{
            for (_,r,_) in self.brotos_em_curso.iter(){
                let t=r.fim_formacao()?;
                if let Some(ant)=primeiro_fim{match o.ordem_tempos(t,ant).ok()?{
                    OrdemProvada::Antes=>primeiro_fim=Some(t),OrdemProvada::Depois|OrdemProvada::MesmoQuantum=>{},_=>return None
                }}else{primeiro_fim=Some(t);}
            }
        }
        let mut corte=None;
        let fisico_base=|t:TempoDependente|->Option<bool>{
            let li=o.limites(t).ok()?;
            Some(li.maximo<plano.horizonte&&!self.agenda.proximo().is_some_and(|x|x<=li.maximo)&&!reg.proxima_fronteira().is_some_and(|x|x<=li.maximo))
        };
        let fisico=|t:TempoDependente|->Option<bool>{
            if !fisico_base(t)?{return Some(false);}
            for (_,r,_) in self.brotos_em_curso.iter(){
                match o.ordem_tempos(t,r.fim_formacao()?).ok()?{
                    OrdemProvada::Antes=>{},OrdemProvada::MesmoQuantum if admitir_fim=>{},_=>return Some(false)
                }
            }
            Some(true)
        };
        for (_,r,k) in self.brotos_em_curso.iter(){
            let mut lo=k;let mut hi=r.quantidade_camadas().checked_sub(1)?;
            while lo<hi{let mid=lo+(hi-lo+1)/2;if fisico(r.camada(mid)?)?{lo=mid;}else{hi=mid-1;}}
            let t=r.camada(lo)?;if !fisico(t)?{return None;}
            if let Some(x)=corte{match o.ordem_tempos(t,x).ok()?{OrdemProvada::Depois=>corte=Some(t),OrdemProvada::Antes|OrdemProvada::MesmoQuantum=>{},_=>return None}}
            else{corte=Some(t);}
        }
        let mut corte=corte?;
        if let Some(f)=primeiro_fim{
            // Só o limite de cálculo ultrapassa uma unidade de
            // tempo. A fronteira física permanece no fim exato.
            if o.ordem_tempos(corte,f).ok()?==OrdemProvada::MesmoQuantum{
                let c=f.somar(crate::Duracao::de_femtossegundos(1)).ok()?;
                if fisico_base(c)?{corte=c;}
            }
        }
        // S538: uma fronteira já conhecida é testemunha de um
        // limite de busca, nunca escolha de instante. Não precisamos
        // materializar toda a coorte prospectiva: cada visita que
        // ficar fora deverá ser provada posterior à testemunha.
        let mut testemunha=None;
        if std::env::var_os("V21_PREFIXO_LOCAL_CERTIFICADO").is_some(){
            let mut ks=vec![];
            for (&(u,s),&sim) in &g.decisoes{
                if sim&&!self.janelas_vencidas_sem_resposta.contains_key(&(u,s)){
                    for (_,t) in o.pedidos_de_partida(s,u){ks.push((t,o.limites(t).ok()?.maximo));}
                }
            }
            for e in &self.emissoes_ustr_ativas_sem_candidato{ks.push((e.fim_disponibilidade,o.limites(e.fim_disponibilidade).ok()?.maximo));}
            for (k,x) in &self.janelas_resposta_gate{
                if !self.janelas_vencidas_sem_resposta.contains_key(k){ks.push((x.fim_resposta,o.limites(x.fim_resposta).ok()?.maximo));}
            }
            if let Some(&(t,_))=ks.iter().min_by_key(|x|x.1){
                // Margem de cálculo de 1ms, não prazo do universo.
                let q=t.somar(crate::Duracao::de_femtossegundos(1_000_000_000_000)).ok()?;
                if fisico(q)?&&o.ordem_tempos(q,corte).ok()?==OrdemProvada::Antes{
                    println!("S538 horizonte local: testemunha={t:?}; novo limite de cálculo={q:?}, anterior={corte:?}");
                    corte=q;testemunha=Some(t);
                }
            }
        }
        // S594: a sonda S589 fornece apenas limite de cálculo.
        // Mantemos o crivo completo de visitas, concorrência e matéria.
        // Se uma futura visita não for provada posterior à testemunha,
        // o candidato deve recusar, não publicar parcialmente.
        if std::env::var_os("V21_S594_CORTE_RELEVANTE").is_some(){
            if let Some((_,t))=self.proxima_fronteira_relevante_sonda(){
                let q=t.somar(crate::Duracao::de_femtossegundos(1)).ok()?;
                if fisico(q)?&&o.ordem_tempos(q,corte).ok()?==OrdemProvada::Antes{
                    corte=q;testemunha=Some(t);
                    println!("S594 corte de cálculo na fronteira mais 1fs, testemunha={t:?}");
                }
            }
        }
        let li=o.limites(corte).ok()?;
        if self.ultimo_intervalar.is_none_or(|t|t>=li.minimo)||o.voltas_podem_preceder(corte).ok()?{return None;}
        for (_,r,k) in self.brotos_em_curso.iter(){
            if !reg.material_estavel_em_caixa(r.envolvente()?,o.limites(r.camada(k)?).ok()?.minimo,li.maximo).ok()?{return None;}
        }
        println!("S533 horizonte coorte {:?}, corte físico candidato {corte:?}/{li:?}; {} raízes, {} sinais",plano.horizonte,plano.mapas.len(),entradas.len());
        let mut vistos=BTreeMap::new();let mut registros:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>=BTreeMap::new();
        let auditar_indice=std::env::var_os("V21_AUDITAR_INDICE_COORTE").is_some();let usar_indice=std::env::var_os("V21_USAR_INDICE_COORTE").is_some();
        let auditar_limite=std::env::var_os("V21_AUDITAR_INDICE_LIMITE").is_some();let usar_limite=std::env::var_os("V21_USAR_INDICE_LIMITE").is_some();
        let mut tempo_limite=std::time::Duration::ZERO;let mut limites_verificados=0usize;
        let(mut ns,mut nr,mut ts,mut tr)=(0usize,0usize,std::time::Duration::ZERO,std::time::Duration::ZERO);
        // S612: depois de um corte de cotas confirmado, reaproveitar
        // os registros históricos SEM estreitar seus limites. Validar
        // todos registros antigos e sua cobertura exata por cardinalidade
        // da faixa ordenada; materializar apenas o novo sufixo.
        let reuso=self.brotos_em_curso.cotas().filter(|_|std::env::var_os("V21_S612_REUSAR_VISITAS").is_some()&&!auditar_indice&&!auditar_limite);
        if let Some(c)=reuso{
            let inicio=std::time::Instant::now();
            if o.ordem_tempos(c.corte,corte).ok()?!=OrdemProvada::Antes{return None;}
            let mut bases=BTreeMap::new();let mut n0=0usize;let mut n1=0usize;
            for (&s,&(base,r)) in &entradas{
                let k0=plano.quantidade_por_limite(r,base,c.corte,None,o)?;
                let k1=plano.quantidade_por_limite(r,base,corte,testemunha,o)?;
                if k1<k0{return None;}
                n0=n0.checked_add(k0)?;n1=n1.checked_add(k1)?;
                let b=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).ok()?;
                bases.insert(s,(base,r,b,k0,k1));
            }
            vistos=o.copiar_visitas_confirmadas();
            if vistos.len()!=n0{return None;}
            registros=self.registros_intervalares_estacao.clone();
            let mut n=0usize;
            for (&u,rs) in &registros{
                let mut ultimo=None;
                for x in rs{
                    if ultimo.is_some_and(|s|s>=x.sinal){return None;}ultimo=Some(x.sinal);
                    let &(base,r,b,_,_)=bases.get(&x.sinal)?;
                    let d=*plano.mapas.get(&r)?.get(&u)?;
                    let t=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                    let dados=self.sinais.dados(x.sinal)?;
                    if x.ustr!=u||x.tempo!=t||vistos.get(&(x.sinal,u))!=Some(&t)||
                        (x.marca.id,x.marca.fonte,x.marca.magnitude)!=(dados.id,dados.fonte,dados.magnitude)||
                        x.marca.chegou!=b.somar(t.atraso).ok()?||o.ordem_tempos(t,c.corte).ok()?!=OrdemProvada::Antes{return None;}
                    n+=1;
                }
            }
            if n!=n0{return None;}
            let mut mudaram=std::collections::BTreeSet::new();
            for (&s,&(base,r,b,k0,k1)) in &bases{
                let dados=self.sinais.dados(s)?;
                for &(d,u) in &plano.ordenado.get(&r)?[k0..k1]{
                    let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                    let chegou=b.somar(tempo.atraso).ok()?;
                    if chegou.maximo>li.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some(){return None;}
                    let centro=p.material().snapshot().centro(u)?;
                    let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                    registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});mudaram.insert(u);
                }
            }
            for u in mudaram{registros.get_mut(&u)?.sort_unstable_by_key(|m|m.sinal);}
            if vistos.len()!=n1{return None;}
            println!("S612 reuso de {n0} visitas, novas={}, duração {:?}",n1-n0,inicio.elapsed());
        }else{
        for (&s,&(base,r)) in &entradas{
            if !matches!(s,Sinal::Ida(_)){return None;}
            let dados=self.sinais.dados(s)?;
            if !auditar_indice&&!usar_indice&&!auditar_limite&&!usar_limite{
                // Caminho de referência original, sem alocar
                // a segunda coleção ou pagar o custo do índice.
                for (&u,&d) in plano.mapas.get(&r)?{
                    let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                    if o.ordem_tempos(tempo,corte).ok()?!=OrdemProvada::Antes{
                        if let Some(t)=testemunha{if o.ordem_tempos(tempo,t).ok()?!=OrdemProvada::Depois{
                            println!("S538 visita externa não provada posterior; preservar fronteira {u} {s:?}");return None;
                        }}continue;
                    }
                    let chegou=o.limites(tempo).ok()?;
                    if chegou.maximo>li.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some(){return None;}
                    let centro=p.material().snapshot().centro(u)?;
                    let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                    registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});
                }
                continue;
            }
            let refv=if auditar_indice||auditar_limite||(!usar_indice&&!usar_limite){let a=std::time::Instant::now();let v=plano.selecionar_visitas(r,base,corte,testemunha,o,false);tr+=a.elapsed();Some(v)}else{None};
            let idx=if auditar_indice||auditar_limite||(usar_indice&&!usar_limite){let a=std::time::Instant::now();let v=plano.selecionar_visitas(r,base,corte,testemunha,o,true);ts+=a.elapsed();Some(v)}else{None};
            if auditar_indice{assert_eq!(refv.as_ref()?.as_ref().map(|x|&x.0),idx.as_ref()?.as_ref().map(|x|&x.0),"S557 seleção de primeiras visitas divergente");}
            if let Some(Some((_,n)))=&refv{nr+=*n;}if let Some(Some((_,n)))=&idx{ns+=*n;}
            let limite=if usar_limite||auditar_limite{let t=std::time::Instant::now();let v=plano.selecionar_por_limite(r,base,corte,testemunha,o);tempo_limite+=t.elapsed();Some(v)}else{None};
            if auditar_limite{
                assert_eq!(refv.as_ref()?.as_ref().map(|x|&x.0),limite.as_ref()?.as_ref(),"S570 seleção por diferença divergiu da referência");
                assert_eq!(idx.as_ref()?.as_ref().map(|x|&x.0),limite.as_ref()?.as_ref(),"S570 seleção por diferença divergiu do índice");
            }
            let selecionadas=if usar_limite{limite??}else if usar_indice{idx??.0}else{refv??.0};
            let base0=if usar_limite{Some(o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).ok()?)}else{None};
            // BTreeMap reconstitui exatamente ordem por id, como
            // na implementação de referência, antes do gate.
            for (u,d) in selecionadas{
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=if let Some(b)=base0{b.somar(tempo.atraso).ok()?}else{o.limites(tempo).ok()?};
                if auditar_limite{assert_eq!(chegou,o.limites(tempo).ok()?,"S570 limite de visita divergente");limites_verificados+=1;}
                if chegou.maximo>li.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some(){return None;}
                let centro=p.material().snapshot().centro(u)?;
                let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});
            }
        }
        }
        if auditar_indice{println!("S557 igualdade de todas primeiras visitas: referência {nr} consultas/{tr:?}, índice {ns}/{ts:?}; relógios e identidades iguais");}
        if auditar_limite{println!("S570 seleção e limites idênticos: {limites_verificados} visitas, ref {tr:?}, índice {ts:?}, busca por diferença {tempo_limite:?}");}
        let mut positivos=0usize;let mut novos=vec![];
        let mut decisoes=BTreeMap::new();
        let gate_implicito=std::env::var_os("V21_GATE_PASSIVO_IMPLICITO").is_some();
        for (&u,rs) in &registros{
            if !plano.alvos_ril.contains(&u){if !gate_implicito{for m in rs{decisoes.insert((u,m.sinal),false);}}continue;}
            let centro=p.material().snapshot().centro(u)?;let mut ms=vec![];
            for (&s,&(base,r)) in &entradas{
                let Some(&d)=plano.mapas.get(&r)?.get(&u)else{continue;};
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;if chegou.minimo>li.maximo{continue;}
                let dados=self.sinais.dados(s)?;
                ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},tempo));
            }
            for m in rs{
                let sim=match g.autoriza_grupo_intervalar(centro,&ms,m.tempo,m.marca.id,o).ok()?{
                    Ok(ids)=>ids.contains(&m.marca.id),
                    Err(bs)=>{println!("S528 gate prospectivo indeterminado {u} {:?} bases={bs:?}",m.sinal);return None;}
                };
                decisoes.insert((u,m.sinal),sim);if sim{positivos+=1;if !g.decisoes.get(&(u,m.sinal)).is_some_and(|v|*v){novos.push((u,m.sinal,m.tempo));}}
            }
        }
        for (&u,rs) in &self.registros_intervalares_estacao{for m in rs{
            let n=registros.get(&u)?.iter().find(|x|x.sinal==m.sinal)?;
            if m.tempo!=n.tempo||m.centro!=n.centro||(m.marca.id,m.marca.fonte,m.marca.magnitude)!=(n.marca.id,n.marca.fonte,n.marca.magnitude)||
                n.marca.chegou.minimo<m.marca.chegou.minimo||n.marca.chegou.maximo>m.marca.chegou.maximo{return None;}
        }}
        for (&k,&v) in &g.decisoes{let d=if gate_implicito&&!plano.alvos_ril.contains(&k.0)&&vistos.contains_key(&(k.1,k.0)){Some(false)}else{decisoes.get(&k).copied()};if d!=Some(v){println!("S528 decisão histórica divergente {k:?}");return None;}}
        let n=vistos.len();let anteriores=self.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>();
        println!("S533 auditou {n} primeiras visitas, anteriores {anteriores}, positivos={positivos}, novos positivos={}; amostra={:?}",novos.len(),novos.iter().take(8).collect::<Vec<_>>());
        use crate::adam::pcrt::dispersao::DISPONIBILIDADE;
        use super::ustr_onda_trilhos::EfeitoOnda;
        let mut consumidos=BTreeMap::new();
        for q in &self.terminais_ustr_sem_exposicao{if consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}}
        for e in self.emissoes_ustr_expiradas_sem_receptor.iter().chain(self.emissoes_ustr_ativas_sem_candidato.iter()){
            let q=e.pedido;
            if e.dados!=self.sinais.dados(q.sinal)?||e.fim_disponibilidade!=q.tempo.somar(DISPONIBILIDADE).ok()?||
                consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}
        }
        let mut candidatos=vec![];
        for (&(u,s),&sim) in &decisoes{
            if !sim{continue;}let t=*vistos.get(&(s,u))?;
            for pr in p.pontas(u).ok()?{
                let tempo=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                if let Some(&v)=consumidos.get(&(s,pr)){if v!=tempo{return None;}continue;}
                if self.janelas_vencidas_sem_resposta.contains_key(&(u,s)){return None;}
                candidatos.push((s,pr,tempo,o.limites(tempo).ok()?));
            }
        }
        // Tipo 0: terminal; 1: fim de disponibilidade; 2: janela.
        // O menor limite superior é somente candidato à prova.
        let mut fronteiras=vec![];
        for x in &candidatos{fronteiras.push((0u8,x.2,x.3));}
        for e in &self.emissoes_ustr_ativas_sem_candidato{fronteiras.push((1,e.fim_disponibilidade,o.limites(e.fim_disponibilidade).ok()?));}
        for (k,x) in &self.janelas_resposta_gate{
            if !self.janelas_vencidas_sem_resposta.contains_key(k){fronteiras.push((2,x.fim_resposta,o.limites(x.fim_resposta).ok()?));}
        }
        if let Some(f)=primeiro_fim{
            if o.ordem_tempos(f,corte).ok()?==OrdemProvada::Antes{fronteiras.push((3,f,o.limites(f).ok()?));}
        }
        let &(tipo,ct,lc)=fronteiras.iter().min_by_key(|x|x.2.maximo)?;
        for &(k,t,_) in &fronteiras{match o.ordem_tempos(t,ct).ok()?{
            OrdemProvada::Depois=>{},OrdemProvada::MesmoQuantum if k==tipo=>{},_=>{println!("S533 fronteira concorrente ainda não decidida {tipo} {ct:?} {k} {t:?}");return None;}
        }}
        println!("S533 primeira fronteira comprovada: tipo={tipo}, tempo={ct:?}, limites={lc:?}; {} fronteiras, {} consumidos",fronteiras.len(),consumidos.len());
        if let Some(t)=testemunha{
            if !matches!(o.ordem_tempos(ct,t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
            println!("S538 fronteira preservada dentro do limite testemunhado: {ct:?}; visitas prospectivas={n}");
        }
        if tipo==2{
            // S550: a resposta só pode vencer como janela única,
            // depois de todas disponibilidades anteriores resolvidas;
            // nenhuma janela coincidente recebe ordem artificial.
            if std::env::var_os("V21_RESOLVER_JANELA_POSTERIOR").is_none()||
                !self.emissoes_ustr_ativas_sem_candidato.is_empty()||
                fronteiras.iter().filter(|x|x.0==2&&o.ordem_tempos(x.1,ct).ok()==Some(OrdemProvada::MesmoQuantum)).count()!=1{return None;}
        }
        if tipo==3&&!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return None;}
        // S539: o limite superior conservador do último lote
        // não é seu instante físico. Sobreposição dos intervalos
        // não impede avanço se a ordem DEPENDENTE estiver provada.
        // Manter o watermark não decrescente e exigir a precedência
        // de cada efeito real do último lote; não inventar instante.
        let anterior=self.ultimo_intervalar?;
        if anterior>lc.maximo||self.ultimo_lote_intervalar.is_empty()||
            o.voltas_podem_preceder(ct).ok()?||
            o.ordem_tempos(ct,corte).ok()?!=OrdemProvada::Antes||!fisico(ct)?{return None;}
        for &t in &self.ultimo_lote_intervalar{
            if o.ordem_tempos(t,ct).ok()?!=OrdemProvada::Antes{
                println!("S539 precedência do último lote ainda não provada {t:?} → {ct:?}");return None;
            }
        }
        if anterior>=lc.minimo{println!("S539 intervalos sobrepostos, precedência dependente provada: watermark={anterior:?}, novo={lc:?}, corte={ct:?}");}
        let primeiros=candidatos.iter().filter(|x|o.ordem_tempos(x.2,ct).ok()==Some(OrdemProvada::MesmoQuantum)).map(|x|(x.0,x.1,x.2)).collect::<Vec<_>>();
        // Não publicar prefixo se uma disponibilidade já teria vencido.
        for e in &self.emissoes_ustr_expiradas_sem_receptor{if o.ordem_tempos(e.fim_disponibilidade,ct).ok()?!=OrdemProvada::Antes{return None;}}
            // Somente visitas estritamente anteriores ao primeiro
            // novo pedido. Nenhuma futura decisão pretendida é
            // publicada como se já tivesse chegado.
            let reaproveitar=std::env::var_os("V21_S591_RETER_PREFIXO").is_some();
            let (anteriores,ord_reg,ord_gate)=if reaproveitar{
                // S591: mesmas chaves e vetores já calculados, apenas
                // reter o prefixo pela MESMA ordem provada. Erro de
                // comparação cancela a transação, sem mutar o motor.
                let mut erro=false;
                let mut antigos=vistos;
                antigos.retain(|_,t|match o.ordem_tempos(*t,ct){Ok(x)=>x==OrdemProvada::Antes,Err(_)=>{erro=true;false}});
                let mut rr=registros;
                rr.retain(|_,rs|{
                    rs.retain(|m|match o.ordem_tempos(m.tempo,ct){Ok(x)=>x==OrdemProvada::Antes,Err(_)=>{erro=true;false}});
                    !rs.is_empty()
                });
                if erro{return None;}
                let mut dg=decisoes;
                dg.retain(|&(u,s),_|antigos.contains_key(&(s,u)));
                if gate_implicito{
                    for (&(s,u),_) in &antigos{
                        if !plano.alvos_ril.contains(&u){dg.insert((u,s),false);}
                    }
                }
                if dg.len()!=antigos.len()||rr.values().map(Vec::len).sum::<usize>()!=antigos.len(){return None;}
                (antigos,rr,dg)
            }else{
                let mut anteriores=BTreeMap::new();let mut ord_reg:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>=BTreeMap::new();
                for (&u,rs) in &registros{
                    for &m in rs{
                        if o.ordem_tempos(m.tempo,ct).ok()?==OrdemProvada::Antes{
                            anteriores.insert((m.sinal,u),m.tempo);ord_reg.entry(u).or_default().push(m);
                        }
                    }
                }
                let mut ord_gate=BTreeMap::new();for (&(s,u),_) in &anteriores{let d=if gate_implicito&&!plano.alvos_ril.contains(&u){false}else{*decisoes.get(&(u,s))?};ord_gate.insert((u,s),d);}
                (anteriores,ord_reg,ord_gate)
            };
            for (&k,&v) in &g.decisoes{if ord_gate.get(&k)!=Some(&v){return None;}}
            for (&u,rs) in &self.registros_intervalares_estacao{for m in rs{
                if !ord_reg.get(&u)?.iter().any(|x|x.sinal==m.sinal&&x.tempo==m.tempo){return None;}
            }}
            let mut janelas=self.janelas_resposta_gate.clone();let mut cache=self.cache_geometria_resposta.clone();let mut nov_j=0;
            for (&(u,s),&sim) in &ord_gate{
                if !sim{continue;}
                if janelas.contains_key(&(u,s)){continue;}
                let t=*anteriores.get(&(s,u))?;
                let (n,d,volta)=if let Some(&v)=cache.get(&u){v}else{let v=self.duracao_resposta_mediadora(u,30_000_000_000_000_000)?;cache.insert(u,v);v};
                let fim_ida=t.somar(d).ok()?;let fim_resposta=fim_ida.somar(volta).ok()?;let limites=o.limites(fim_resposta).ok()?;
                if o.ordem_tempos(fim_resposta,ct).ok()?!=OrdemProvada::Depois||
                    limites.maximo>=self.sinais.dados(s)?.fonte.somar(super::parametros::VIDA_MARCA)?{return None;}
                janelas.insert((u,s),CotaRespostaPartida{captadoras:n,fim_ida,retorno:volta,fim_resposta,limites});nov_j+=1;
            }
            let mut npos=0;
            for (&(u,s),&sim) in &ord_gate{
                if !sim{continue;}let t=*anteriores.get(&(s,u))?;
                for pr in p.pontas(u).ok()?{
                    let tempo=t.somar(p.trilho(pr).ok()?.duracao).ok()?;
                    if let Some(&v)=consumidos.get(&(s,pr)){
                        if v!=tempo||o.ordem_tempos(tempo,ct).ok()?!=OrdemProvada::Antes{return None;}npos+=1;
                    }else{
                        match o.ordem_tempos(tempo,ct).ok()?{OrdemProvada::Depois=>{},OrdemProvada::MesmoQuantum=>{if tipo!=0||!primeiros.contains(&(s,pr,tempo)){return None;}},_=>return None}
                    }
                }
            }
            if npos!=consumidos.len(){return None;}
            let total=anteriores.len();
            // S544: usar candidato só no controle fechado, após
            // o prefixo integral S531. O chamador conserva malha,
            // entradas, relógios/gate e inventário; nenhum consumidor
            // fora deste regime usa esta escolha experimental.
            let rapido=std::env::var_os("V21_USAR_PREFIXO_INCREMENTAL").is_some();
            let candidato=if rapido||std::env::var_os("V21_AUDITAR_PREFIXO_INCREMENTAL").is_some(){
                let inicio=std::time::Instant::now();
                let v=o.preparar_prefixo_incremental_auditado(p,&entradas,anteriores.clone(),ct,&self.terminais_gate_abreviados,&consumidos,|s,u|ord_gate.get(&(u,s)).copied());
                match v{
                    Ok(x)=>{println!("S540 candidato incremental em {:?}",inicio.elapsed());Some(x)},
                    Err(e)=>{println!("S540 candidato incremental recusado: {e:?}");None}
                }
            }else{None};
            let (onda,contagens)=if rapido{
                let x=candidato?; // nunca prosseguir com candidato recusado
                (x,None)
            }else{
                let inicio_integral=std::time::Instant::now();
                let (onda,inibidos,_,preservados)=match o.preparar_prefixo_com_gate_retendo(p,&entradas,anteriores,ct,&self.terminais_gate_abreviados,&consumidos,|s,u|ord_gate.get(&(u,s)).copied()){
                    Ok(v)=>v,Err(e)=>{println!("S531 reconstrução prefixo recusada: {e:?}");return None;}
                };
                if let Some(c)=candidato{
                    assert!(onda.mesmos_eventos_e_ids(&c),"S540 divergência em visitas, eventos pendentes, relógios dependentes ou IDs");
                    println!("S540 igualdade integral de visitas, relógios dependentes, efeitos e IDs; referência {:?}",inicio_integral.elapsed());
                }
                (onda,Some((inibidos,preservados)))
            };
            let mut conf=vec![];
            for e in onda.efeitos_podem_preceder(ct).ok()?{
                if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
                    if ord_gate.get(&(pr.ustr,e.efeito.sinal))==Some(&true){
                        if o.ordem_tempos(e.tempo,ct).ok()?!=OrdemProvada::MesmoQuantum||
                            !primeiros.contains(&(e.efeito.sinal,pr,e.tempo)){println!("S596 recusa ponta concorrente {:?} {:?}",pr,e.tempo);return None;}
                        conf.push((e.efeito.sinal,pr,e.tempo));
                    }
                }
            }
            if conf.len()!=primeiros.len()||!primeiros.iter().all(|x|conf.contains(x)){println!("S596 recusa inventário: conf={} primeiros={}",conf.len(),primeiros.len());return None;}
            if onda.concorrentes_independentes_do_fim(p,ct,|s,u|ord_gate.contains_key(&(u,s))).ok()?.is_none(){println!("S596 recusa concorrentes independentes");return None;}
            // Últimas camadas estritamente anteriores à emissão.
            // Se a próxima coincide com o disco, fica pendente para
            // o consumidor simultâneo, sem ordem inventada.
            let mut ps=vec![];let mut ultimo=self.ultimo_intervalar?;let mut lote=self.ultimo_lote_intervalar.clone();let mut empate=false;
            let cotas=if tipo==0&&(std::env::var_os("V21_S605_COTAS_TERMINAL").is_some()||renovar){
                let mut separados=!primeiros.is_empty();
                for &(_,pr,_) in &primeiros{separados&=self.terminal_separado_brotos(pr)?;}
                if separados{super::ustr_volume_uint::CotasBrotosNoCorte::propor(&self.brotos_em_curso,o.relogios_para_prova(),ct)}else{None}
            }else if tipo==1&&renovar{
                let mut n=0;let mut separados=true;
                for e in &self.emissoes_ustr_ativas_sem_candidato{
                    if o.ordem_tempos(e.fim_disponibilidade,ct).ok()?==OrdemProvada::MesmoQuantum{
                        n+=1;separados&=self.terminal_separado_brotos(e.pedido.fonte)?;
                    }
                }
                if n>0&&separados{super::ustr_volume_uint::CotasBrotosNoCorte::propor(&self.brotos_em_curso,o.relogios_para_prova(),ct)}else{None}
            }else{None};
            if self.brotos_em_curso.cotas().is_some()&&cotas.is_none(){println!("S607 fronteira exige resolver cotas antes de prosseguir, tipo={tipo}");return None;}
            for (id,r,atual) in self.brotos_em_curso.iter(){
                let mut lo=atual;let mut hi=r.quantidade_camadas().checked_sub(1)?;
                if let Some(c)=&cotas{let (_,l,h)=*c.cotas.iter().find(|x|x.0==id)?;lo=l;hi=l;empate|=l!=h;}
                while lo<hi{let mid=lo+(hi-lo+1)/2;match o.ordem_tempos(r.camada(mid)?,ct).ok()?{
                    OrdemProvada::Antes=>lo=mid,OrdemProvada::Depois|OrdemProvada::MesmoQuantum=>hi=mid-1,x=>{println!("S596 camada indeterminada id={id} k={mid} ordem={x:?} t={:?} corte={ct:?} limites={:?}",r.camada(mid)?,o.limites(r.camada(mid)?).ok());return None;}}}
                let t=r.camada(lo)?;let prox=r.camada(lo.checked_add(1)?)?;
                if o.ordem_tempos(t,ct).ok()?!=OrdemProvada::Antes{println!("S596 camada anterior não provada id={id} lo={lo} t={t:?} corte={ct:?}");return None;}
                if cotas.is_none(){match o.ordem_tempos(prox,ct).ok()?{OrdemProvada::Depois=>{},OrdemProvada::MesmoQuantum=>empate=true,x=>{println!("S596 próxima camada indeterminada id={id} lo={lo} ordem={x:?} t={prox:?} corte={ct:?}");return None;}}}
                let h=o.limites(t).ok()?.maximo;
                if h>ultimo{ultimo=h;lote.clear();}if h==ultimo&&!lote.contains(&t){lote.push(t);}
                ps.push((id,lo));
            }
            for rs in ord_reg.values(){for m in rs{
                let h=m.marca.chegou.maximo;if h>ultimo{ultimo=h;lote.clear();}if h==ultimo&&!lote.contains(&m.tempo){lote.push(m.tempo);}
            }}
            for &t in &lote{if o.ordem_tempos(t,ct).ok()?!=OrdemProvada::Antes{println!("S596 watermark não provado {t:?} corte={ct:?}");return None;}}
            // Nesta fase guardar inclusive o primeiro terminal
            // autorizado na fila; publicar visitas e camadas
            // apenas após a prova completa.
            if let Some(c)=cotas{println!("S605 cotas explícitas, sem atribuir ordem: {c:?}");self.brotos_em_curso.publicar_cotas(o.relogios_para_prova(),c,|_|true)?;}else if let Err(e)=self.brotos_em_curso.publicar_prefixos_conjuntos(&ps){println!("S596 recusa publicar camadas {e:?}");return None;}
            self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=ord_reg;
            self.gate_ril.as_mut().expect("gate verificado").decisoes=ord_gate;
            self.janelas_resposta_gate=janelas;self.cache_geometria_resposta=cache;
            self.ultimo_intervalar=Some(ultimo);self.ultimo_lote_intervalar=lote;
            if let Some((inibidos,preservados))=contagens{
            println!("S533 prefixo conjunto: tipo={tipo}, visitas={total}, novas janelas={nov_j}, inibidos={inibidos}, preservados={preservados}, camadas={ps:?}, empate={empate}; nenhum novo efeito executado");
            }else{println!("S544 prefixo incremental efetivo: tipo={tipo}, visitas={total}, novas janelas={nov_j}, camadas={ps:?}, empate={empate}; contagem agregada de abreviações será auditada pela referência");}
            Some((tipo,ct))
    }

    /// S620: transação de um par comprovadamente independente:
    /// uma emissão e uma expiração de sinais distintos, nenhuma
    /// outra fronteira representacional antes do horizonte q.
    /// q é só horizonte de cálculo/demonstração, NÃO evento.
    /// Todos tempos físicos, inclusive visitas, mantêm as bases.
    #[cfg(feature="certificacao-numerica")]
    fn executar_lote_misto_independente(&mut self,a:crate::adam::pcrt::intervalo_causal::TempoDependente,b:crate::adam::pcrt::intervalo_causal::TempoDependente,rapido:bool)->Option<()>{
        use crate::adam::pcrt::{intervalo_causal::{TempoDependente,OrdemProvada,MarcaIntervalar},disco_terminal::Exposicao,dispersao::{FaceMaterial,DISPONIBILIDADE}};
        use super::{ustr_onda_trilhos::{PassoDependente,EfeitoOnda},ustr_disco_terminal::{DiscoUstr,DiscoExposto,ErroDiscoUstr,caixa_exterior_ocupada},ustr_volume_uint::CotasBrotosNoCorte};
        use crate::espaco::influencia::Caixa;
        let plano=self.plano_coorte_estatica.as_ref()?;let o=self.onda_intervalar.as_ref()?;let p=self.ustrs.plano_regional()?;let g=self.gate_ril.as_ref()?;let reg=&self.regional.as_ref()?.1;
        let antigo=self.brotos_em_curso.cotas()?;
        if self.bloqueado||self.entrada_instrumental_usada||self.uints.quantidade()!=0||self.instante()!=plano.instante||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||!reg.pendentes().is_empty()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)||!self.demandas_nascimento_pendentes.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.terminais_pendentes.is_empty()||!self.emissoes_ustr_pendentes.is_empty(){return None;}
        if !antigo.revalidar(&self.brotos_em_curso,o.relogios_para_prova())||
            o.ordem_tempos(a,b).ok()?!=OrdemProvada::Indeterminada{return None;}
        for t in self.ultimo_lote_intervalar.iter().copied().chain(std::iter::once(antigo.corte)){
            if o.ordem_tempos(t,a).ok()?!=OrdemProvada::Antes||o.ordem_tempos(t,b).ok()?!=OrdemProvada::Antes{return None;}
        }
        let (_,hi)=o.relogios_para_prova().diferenca_limites(a,b).ok()?;
        let q=a.somar(crate::Duracao::de_femtossegundos((hi.max(0)as u128).checked_add(1)?)).ok()?;
        let liq=o.limites(q).ok()?;let depois=|t|o.ordem_tempos(q,t).ok()==Some(OrdemProvada::Antes);
        if liq.maximo>=plano.horizonte||self.agenda.proximo().is_some_and(|t|t<=liq.maximo)||reg.proxima_fronteira().is_some_and(|t|t<=liq.maximo)||o.voltas_podem_preceder(q).ok()?{return None;}
        let cotas=CotasBrotosNoCorte::propor_lote(&self.brotos_em_curso,o.relogios_para_prova(),q,&[a,b])?;
        for (_,r,k) in self.brotos_em_curso.iter(){
            if !depois(r.fim_formacao()?)||!reg.material_estavel_em_caixa(r.envolvente()?,o.limites(r.camada(k)?).ok()?.minimo,liq.maximo).ok()?{return None;}
        }
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=plano.entradas{return None;}
        let mut consumidos=BTreeMap::new();
        for x in &self.terminais_ustr_sem_exposicao{if consumidos.insert((x.sinal,x.fonte),x.tempo).is_some(){return None;}}
        for e in self.emissoes_ustr_ativas_sem_candidato.iter().chain(&self.emissoes_ustr_expiradas_sem_receptor){
            let x=e.pedido;if consumidos.insert((x.sinal,x.fonte),x.tempo).is_some(){return None;}
        }
        let mut term=vec![];let mut exp=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=self.registros_intervalares_estacao.get(&u)?.iter().find(|r|r.sinal==s)?;
            for pr in p.pontas(u).ok()?{
                let t=r.tempo.somar(p.trilho(pr).ok()?.duracao).ok()?;
                if let Some(&v)=consumidos.get(&(s,pr)){if v!=t||!matches!(o.ordem_tempos(t,a).ok()?,OrdemProvada::Antes){return None;}continue;}
                if o.ordem_tempos(t,a).ok()?==OrdemProvada::MesmoQuantum{term.push((s,pr,t));}
                else if !depois(t){return None;}
            }
        }
        for (idx,e) in self.emissoes_ustr_ativas_sem_candidato.iter().enumerate(){
            if o.ordem_tempos(e.fim_disponibilidade,b).ok()?==OrdemProvada::MesmoQuantum{exp.push(idx);}
            else if !depois(e.fim_disponibilidade){return None;}
        }
        for (k,w) in &self.janelas_resposta_gate{if !self.janelas_vencidas_sem_resposta.contains_key(k)&&!depois(w.fim_resposta){return None;}}
        if term.len()!=1||exp.len()!=1{return None;}
        let (s,pr,t)=term[0];let idx=exp[0];let velho=&self.emissoes_ustr_ativas_sem_candidato[idx];
        if s==velho.pedido.sinal||self.terminal_separado_brotos(pr)!=Some(true)||self.terminal_separado_brotos(velho.pedido.fonte)!=Some(true){return None;}
        let campo=|pr:PontaRef|->Option<Caixa>{let f=p.forma(pr.ustr).ok()?;let d=DiscoUstr::novo(&f,pr.prolongamento).ok()?;let(l,h)=d.caixa_faces_exteriores().ok()?;Caixa::nova(l,h).ok()?.expandir(RAIO_OPERACIONAL_PM+1).ok()};
        if campo(pr)?.distancia_minima_pm(campo(velho.pedido.fonte)?)==0{return None;}
        if !reg.material_estavel_em_caixa(campo(velho.pedido.fonte)?,velho.pedido.limites.minimo,o.limites(b).ok()?.maximo).ok()?||
            self.preparar_expiracoes_ustr(&[b],liq.maximo).ok()?!=exp{return None;}
        // Todas novas visitas anteriores a q são passivas. Nenhum
        // alvo RIL omitido pode coincidir com q e mudar uma decisão.
        let mut vistos=o.copiar_visitas_confirmadas();let mut registros=self.registros_intervalares_estacao.clone();let mut decisoes=g.decisoes.clone();
        let mut n0=0usize;let mut n1=0usize;let mut novas=vec![];let mut mudaram=std::collections::BTreeSet::new();
        for (&s,&(base,r)) in &entradas{
            let k0=plano.quantidade_por_limite(r,base,antigo.corte,None,o)?;
            let k1=plano.quantidade_por_limite(r,base,q,None,o)?;
            if k1<k0{return None;}n0=n0.checked_add(k0)?;n1=n1.checked_add(k1)?;
            for &u in &plano.alvos_ril{if let Some(&d)=plano.mapas.get(&r)?.get(&u){
                let t=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                if !vistos.contains_key(&(s,u))&&!depois(t){return None;}
            }}
            let dados=self.sinais.dados(s)?;
            for &(d,u) in &plano.ordenado.get(&r)?[k0..k1]{
                if plano.alvos_ril.contains(&u){return None;}
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;if chegou.maximo>liq.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some()||decisoes.insert((u,s),false).is_some(){return None;}
                let centro=p.material().snapshot().centro(u)?;let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});mudaram.insert(u);novas.push(tempo);
            }
        }
        if n0!=o.chaves_visitas_confirmadas().len()||n1!=vistos.len()||n1!=registros.values().map(Vec::len).sum::<usize>()||decisoes.len()!=n1{return None;}
        for u in mudaram{registros.get_mut(&u)?.sort_unstable_by_key(|m|m.sinal);}
        // Validar toda história anterior, mesmo sem reordená-la.
        for (&u,rs) in &self.registros_intervalares_estacao{for x in rs{
            let &(base,r)=entradas.get(&x.sinal)?;let d=*plano.mapas.get(&r)?.get(&u)?;
            let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
            if x.tempo!=tempo||o.limites(tempo).ok()?!=x.marca.chegou||o.tempo_visita_confirmada(x.sinal,u)!=Some(tempo)||o.ordem_tempos(tempo,antigo.corte).ok()?!=OrdemProvada::Antes{return None;}
        }}
        let mut onda=if rapido{
            o.preparar_prefixo_incremental_auditado(p,&entradas,vistos,q,&self.terminais_gate_abreviados,&consumidos,|s,u|decisoes.get(&(u,s)).copied()).ok()?
        }else{
            o.preparar_prefixo_com_gate_retendo(p,&entradas,vistos,q,&self.terminais_gate_abreviados,&consumidos,|s,u|decisoes.get(&(u,s)).copied()).ok()?.0
        };
        let (passo,_)=onda.passo_primeiros_terminais_gate(p,a,&term,|s,u|decisoes.get(&(u,s)).copied()) .ok()??;
        let PassoDependente::Efeitos(es)=passo else{return None;};
        if es.len()!=1||es[0].efeito.efeito!=EfeitoOnda::Ponta(pr)||es[0].efeito.sinal!=s||es[0].tempo!=t{return None;}
        if onda.concorrentes_independentes_do_fim(p,q,|s,u|!plano.alvos_ril.contains(&u)||decisoes.get(&(u,s))==Some(&false)).ok()?.is_none(){return None;}
        let li=o.limites(t).ok()?;let forma=p.forma(pr.ustr).ok()?;let disco=DiscoUstr::novo(&forma,pr.prolongamento).ok()?;
        let(lo,hi)=disco.caixa_faces_exteriores().ok()?;let cx=Caixa::nova(lo,hi).ok()?;let ix=p.material();
        if !reg.material_estavel_em_caixa(cx,li.minimo,li.maximo).ok()?||!reg.caixa_material_mista_livre(cx,li.maximo).ok()?{return None;}
        let fs=ix.formas_para_caixa(lo,hi,1000).ok()?.into_iter().map(|x|x.1).collect::<Vec<_>>();
        let ext=|face:FaceMaterial|{
            let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
            let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
            if !a.indeterminados.is_empty()||!b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
            if !a.unico().is_some_and(|v|v.unidade==pr.ustr&&v.prolongamentos.contains(&pr.prolongamento)){return Ok(Exposicao::Impedida);}
            Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
        };
        let DiscoExposto::Existe(w)=disco.testar_exposicao(300000,ext,|a,b|caixa_exterior_ocupada(&fs,a,b)).ok()?else{return None;};
        if ext(w).ok()?!=Exposicao::Livre||disco.e_terminal(w).ok()?!=Exposicao::Livre{return None;}
        let dados=self.sinais.dados(s)?;if dados.fonte>li.minimo||dados.fonte.somar(super::parametros::VIDA_MARCA)?<=li.maximo{return None;}
        let novo=EmissaoDiscoUstrDependente{pedido:TerminalIntervalarPendente{fonte:pr,sinal:s,tempo:t,limites:li},dados,forma,testemunho:w,fim_disponibilidade:t.somar(DISPONIBILIDADE).ok()?};
        let mut ativos=self.emissoes_ustr_ativas_sem_candidato.clone();let mut expirados=self.emissoes_ustr_expiradas_sem_receptor.clone();
        expirados.push(ativos.remove(idx));ativos.push(novo);
        // Lote físico mantém AS DUAS referências, mais visitas e
        // camadas confirmadas; q nunca aparece como efeito.
        let mut lote=vec![a,b];for t in novas{if !lote.contains(&t){lote.push(t);}}
        for &(id,l,_) in &cotas.cotas{let t=self.brotos_em_curso.get(id)?.camada(l)?;if !lote.contains(&t){lote.push(t);}}
        let mut ultimo=self.ultimo_intervalar?;
        for &t in &lote{if o.ordem_tempos(t,q).ok()?!=OrdemProvada::Antes{return None;}ultimo=ultimo.max(o.limites(t).ok()?.maximo);}
        self.brotos_em_curso.publicar_cotas(o.relogios_para_prova(),cotas,|_|true)?;
        self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=registros;
        self.gate_ril.as_mut()?.decisoes=decisoes;self.emissoes_ustr_ativas_sem_candidato=ativos;self.emissoes_ustr_expiradas_sem_receptor=expirados;
        self.ultimo_intervalar=Some(ultimo);self.ultimo_lote_intervalar=lote;
        println!("S620 lote misto real executado: {n1} visitas, corte de cálculo={q:?}, referências físicas={a:?}/{b:?}");
        Some(())
    }

    #[cfg(feature="certificacao-numerica")]
    fn executar_lote_terminais_independentes(&mut self,a:crate::adam::pcrt::intervalo_causal::TempoDependente,b:crate::adam::pcrt::intervalo_causal::TempoDependente,rapido:bool)->Option<()>{
        use crate::adam::pcrt::{intervalo_causal::{TempoDependente,OrdemProvada,MarcaIntervalar},disco_terminal::Exposicao,dispersao::{FaceMaterial,DISPONIBILIDADE}};
        use super::{ustr_onda_trilhos::{PassoDependente,EfeitoOnda},ustr_disco_terminal::{DiscoUstr,DiscoExposto,ErroDiscoUstr,caixa_exterior_ocupada},ustr_volume_uint::CotasBrotosNoCorte};
        use crate::espaco::influencia::Caixa;
        let plano=self.plano_coorte_estatica.as_ref()?;let o=self.onda_intervalar.as_ref()?;let p=self.ustrs.plano_regional()?;let g=self.gate_ril.as_ref()?;let reg=&self.regional.as_ref()?.1;
        let antigo=self.brotos_em_curso.cotas()?;
        if self.bloqueado||self.entrada_instrumental_usada||self.uints.quantidade()!=0||self.instante()!=plano.instante||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||!reg.pendentes().is_empty()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)||!self.demandas_nascimento_pendentes.is_empty()||
            !self.terminais_intervalares.is_empty()||!self.terminais_pendentes.is_empty()||!self.emissoes_ustr_pendentes.is_empty(){return None;}
        if !antigo.revalidar(&self.brotos_em_curso,o.relogios_para_prova())||
            o.ordem_tempos(a,b).ok()?!=OrdemProvada::Indeterminada{return None;}
        for t in self.ultimo_lote_intervalar.iter().copied().chain(std::iter::once(antigo.corte)){
            if o.ordem_tempos(t,a).ok()?!=OrdemProvada::Antes||o.ordem_tempos(t,b).ok()?!=OrdemProvada::Antes{return None;}
        }
        let (_,hi)=o.relogios_para_prova().diferenca_limites(a,b).ok()?;
        let q=a.somar(crate::Duracao::de_femtossegundos((hi.max(0)as u128).checked_add(1)?)).ok()?;
        let liq=o.limites(q).ok()?;let depois=|t|o.ordem_tempos(q,t).ok()==Some(OrdemProvada::Antes);
        if liq.maximo>=plano.horizonte||self.agenda.proximo().is_some_and(|t|t<=liq.maximo)||reg.proxima_fronteira().is_some_and(|t|t<=liq.maximo)||o.voltas_podem_preceder(q).ok()?{return None;}
        let cotas=CotasBrotosNoCorte::propor_lote(&self.brotos_em_curso,o.relogios_para_prova(),q,&[a,b])?;
        for (_,r,k) in self.brotos_em_curso.iter(){
            if !depois(r.fim_formacao()?)||!reg.material_estavel_em_caixa(r.envolvente()?,o.limites(r.camada(k)?).ok()?.minimo,liq.maximo).ok()?{return None;}
        }
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=plano.entradas{return None;}
        let mut consumidos=BTreeMap::new();
        for x in &self.terminais_ustr_sem_exposicao{if consumidos.insert((x.sinal,x.fonte),x.tempo).is_some(){return None;}}
        for e in self.emissoes_ustr_ativas_sem_candidato.iter().chain(&self.emissoes_ustr_expiradas_sem_receptor){
            let x=e.pedido;if consumidos.insert((x.sinal,x.fonte),x.tempo).is_some(){return None;}
        }
        let mut term=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=self.registros_intervalares_estacao.get(&u)?.iter().find(|r|r.sinal==s)?;
            for pr in p.pontas(u).ok()?{
                let t=r.tempo.somar(p.trilho(pr).ok()?.duracao).ok()?;
                if let Some(&v)=consumidos.get(&(s,pr)){if v!=t||!matches!(o.ordem_tempos(t,a).ok()?,OrdemProvada::Antes)||!matches!(o.ordem_tempos(t,b).ok()?,OrdemProvada::Antes){return None;}continue;}
                if o.ordem_tempos(t,a).ok()?==OrdemProvada::MesmoQuantum||o.ordem_tempos(t,b).ok()?==OrdemProvada::MesmoQuantum{term.push((s,pr,t));}
                else if !depois(t){return None;}
            }
        }
        for e in &self.emissoes_ustr_ativas_sem_candidato{if !depois(e.fim_disponibilidade){return None;}}
        for (k,w) in &self.janelas_resposta_gate{if !self.janelas_vencidas_sem_resposta.contains_key(k)&&!depois(w.fim_resposta){return None;}}
        if term.len()!=2||term[0].0==term[1].0||term[0].1==term[1].1||
            ![a,b].iter().all(|&x|term.iter().any(|&(_,_,t)|o.ordem_tempos(x,t).ok()==Some(OrdemProvada::MesmoQuantum)))||
            term.iter().any(|&(_,pr,_)|self.terminal_separado_brotos(pr)!=Some(true)){return None;}
        let campo=|pr:PontaRef|->Option<Caixa>{let f=p.forma(pr.ustr).ok()?;let d=DiscoUstr::novo(&f,pr.prolongamento).ok()?;let(l,h)=d.caixa_faces_exteriores().ok()?;Caixa::nova(l,h).ok()?.expandir(RAIO_OPERACIONAL_PM+1).ok()};
        if campo(term[0].1)?.distancia_minima_pm(campo(term[1].1)?)==0{return None;}
        // Todas novas visitas anteriores a q são passivas. Nenhum
        // alvo RIL omitido pode coincidir com q e mudar uma decisão.
        let mut vistos=o.copiar_visitas_confirmadas();let mut registros=self.registros_intervalares_estacao.clone();let mut decisoes=g.decisoes.clone();
        let mut n0=0usize;let mut n1=0usize;let mut novas=vec![];let mut mudaram=std::collections::BTreeSet::new();
        for (&s,&(base,r)) in &entradas{
            let k0=plano.quantidade_por_limite(r,base,antigo.corte,None,o)?;
            let k1=plano.quantidade_por_limite(r,base,q,None,o)?;
            if k1<k0{return None;}n0=n0.checked_add(k0)?;n1=n1.checked_add(k1)?;
            for &u in &plano.alvos_ril{if let Some(&d)=plano.mapas.get(&r)?.get(&u){
                let t=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                if !vistos.contains_key(&(s,u))&&!depois(t){return None;}
            }}
            let dados=self.sinais.dados(s)?;
            for &(d,u) in &plano.ordenado.get(&r)?[k0..k1]{
                if plano.alvos_ril.contains(&u){return None;}
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;if chegou.maximo>liq.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some()||decisoes.insert((u,s),false).is_some(){return None;}
                let centro=p.material().snapshot().centro(u)?;let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});mudaram.insert(u);novas.push(tempo);
            }
        }
        if n0!=o.chaves_visitas_confirmadas().len()||n1!=vistos.len()||n1!=registros.values().map(Vec::len).sum::<usize>()||decisoes.len()!=n1{return None;}
        for u in mudaram{registros.get_mut(&u)?.sort_unstable_by_key(|m|m.sinal);}
        // Validar toda história anterior, mesmo sem reordená-la.
        for (&u,rs) in &self.registros_intervalares_estacao{for x in rs{
            let &(base,r)=entradas.get(&x.sinal)?;let d=*plano.mapas.get(&r)?.get(&u)?;
            let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
            if x.tempo!=tempo||o.limites(tempo).ok()?!=x.marca.chegou||o.tempo_visita_confirmada(x.sinal,u)!=Some(tempo)||o.ordem_tempos(tempo,antigo.corte).ok()?!=OrdemProvada::Antes{return None;}
        }}
        let mut onda=if rapido{
            o.preparar_prefixo_incremental_auditado(p,&entradas,vistos,q,&self.terminais_gate_abreviados,&consumidos,|s,u|decisoes.get(&(u,s)).copied()).ok()?
        }else{
            o.preparar_prefixo_com_gate_retendo(p,&entradas,vistos,q,&self.terminais_gate_abreviados,&consumidos,|s,u|decisoes.get(&(u,s)).copied()).ok()?.0
        };
        let (passo,_)=onda.passo_terminais_independentes_gate(p,q,&term,|s,u|decisoes.get(&(u,s)).copied()).ok()??;
        let PassoDependente::Efeitos(es)=passo else{return None;};
        if es.len()!=2||!term.iter().all(|&(s,pr,t)|es.iter().filter(|e|e.efeito.efeito==EfeitoOnda::Ponta(pr)&&e.efeito.sinal==s&&e.tempo==t).count()==1){return None;}
        if onda.concorrentes_independentes_do_fim(p,q,|s,u|!plano.alvos_ril.contains(&u)||decisoes.get(&(u,s))==Some(&false)).ok()?.is_none(){return None;}
        // Ordenação apenas de armazenamento, por identidade. Não é cronologia.
        term.sort_unstable_by_key(|&(s,pr,_)|(s,pr));
        let mut ativos=self.emissoes_ustr_ativas_sem_candidato.clone();
        for &(s,pr,t) in &term{
        let li=o.limites(t).ok()?;let forma=p.forma(pr.ustr).ok()?;let disco=DiscoUstr::novo(&forma,pr.prolongamento).ok()?;
        let(lo,hi)=disco.caixa_faces_exteriores().ok()?;let cx=Caixa::nova(lo,hi).ok()?;let ix=p.material();
        if !reg.material_estavel_em_caixa(cx,li.minimo,li.maximo).ok()?||!reg.caixa_material_mista_livre(cx,li.maximo).ok()?{return None;}
        let fs=ix.formas_para_caixa(lo,hi,1000).ok()?.into_iter().map(|x|x.1).collect::<Vec<_>>();
        let ext=|face:FaceMaterial|{
            let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
            let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
            if !a.indeterminados.is_empty()||!b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
            if !a.unico().is_some_and(|v|v.unidade==pr.ustr&&v.prolongamentos.contains(&pr.prolongamento)){return Ok(Exposicao::Impedida);}
            Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
        };
        let DiscoExposto::Existe(w)=disco.testar_exposicao(300000,ext,|a,b|caixa_exterior_ocupada(&fs,a,b)).ok()?else{return None;};
        if ext(w).ok()?!=Exposicao::Livre||disco.e_terminal(w).ok()?!=Exposicao::Livre{return None;}
        let dados=self.sinais.dados(s)?;if dados.fonte>li.minimo||dados.fonte.somar(super::parametros::VIDA_MARCA)?<=li.maximo{return None;}
        let novo=EmissaoDiscoUstrDependente{pedido:TerminalIntervalarPendente{fonte:pr,sinal:s,tempo:t,limites:li},dados,forma,testemunho:w,fim_disponibilidade:t.somar(DISPONIBILIDADE).ok()?};
            if !depois(novo.fim_disponibilidade)||ativos.iter().any(|e|(e.pedido.sinal,e.pedido.fonte)==(s,pr)){return None;}
            ativos.push(novo);
        }
        // Lote físico mantém AS DUAS referências, mais visitas e
        // camadas confirmadas; q nunca aparece como efeito.
        let mut lote=vec![a,b];for t in novas{if !lote.contains(&t){lote.push(t);}}
        for &(id,l,_) in &cotas.cotas{let t=self.brotos_em_curso.get(id)?.camada(l)?;if !lote.contains(&t){lote.push(t);}}
        let mut ultimo=self.ultimo_intervalar?;
        for &t in &lote{if o.ordem_tempos(t,q).ok()?!=OrdemProvada::Antes{return None;}ultimo=ultimo.max(o.limites(t).ok()?.maximo);}
        self.brotos_em_curso.publicar_cotas(o.relogios_para_prova(),cotas,|_|true)?;
        self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=registros;
        self.gate_ril.as_mut()?.decisoes=decisoes;self.emissoes_ustr_ativas_sem_candidato=ativos;
        self.ultimo_intervalar=Some(ultimo);self.ultimo_lote_intervalar=lote;
        println!("S624 lote de terminais real executado: {n1} visitas, corte de cálculo={q:?}, referências físicas={a:?}/{b:?}");
        Some(())
    }

    /// S569: consumidor da última camada, NÃO desprendimento.
    /// Só depois de prefixo anterior efetivo, todas chegadas
    /// e janelas anteriores resolvidas e guarda material local.
    /// A próxima semente ainda está ligada à mãe até o passo
    /// de saída ser certificado por outro consumidor.
    #[cfg(feature="certificacao-numerica")]
    fn publicar_ultima_camada_formacao(&mut self,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<usize>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.bloqueado||self.entrada_instrumental_usada||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||
            self.tem_dispersao_pendente()||!self.demandas_nascimento_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.terminais_pendentes.is_empty()||!self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return None;}
        let o=self.onda_intervalar.as_ref()?;let reg=&self.regional.as_ref()?.1;let plano=self.plano_coorte_estatica.as_ref()?;
        if self.instante()!=plano.instante||!reg.pendentes().is_empty()||!o.fila_estritamente_posterior(t).ok()?||o.voltas_podem_preceder(t).ok()?||
           self.ultimo_lote_intervalar.is_empty(){return None;}
        for &x in &self.ultimo_lote_intervalar{if o.ordem_tempos(x,t).ok()?!=OrdemProvada::Antes{return None;}}
        for (k,j) in &self.janelas_resposta_gate{if !self.janelas_vencidas_sem_resposta.contains_key(k)&&o.ordem_tempos(j.fim_resposta,t).ok()?!=OrdemProvada::Depois{return None;}}
        let ps=self.brotos_em_curso.propor_lote_ultima_camada(o.relogios_para_prova(),t)?;
        let mut lote=vec![];let mut maximo=o.limites(t).ok()?.maximo;let mut fins=0usize;
        for &(id,k) in &ps{
            let r=self.brotos_em_curso.get(id)?;let atual=self.brotos_em_curso.camada(id)?;
            if k>atual{let x=r.camada(k)?;
                if o.ordem_tempos(x,t).ok()?!=OrdemProvada::MesmoQuantum{return None;}
                maximo=maximo.max(o.limites(x).ok()?.maximo);if !lote.contains(&x){lote.push(x);}
                if k.checked_add(1)?==r.quantidade_camadas(){fins+=1;}
            }
        }
        if fins==0||self.ultimo_intervalar.is_none_or(|x|x>maximo)||maximo>=plano.horizonte||
           self.agenda.proximo().is_some_and(|x|x<=maximo)||reg.proxima_fronteira().is_some_and(|x|x<=maximo){return None;}
        for (_,r,k) in self.brotos_em_curso.iter(){if !reg.material_estavel_em_caixa(r.envolvente()?,o.limites(r.camada(k)?).ok()?.minimo,maximo).ok()?{return None;}}
        self.brotos_em_curso.publicar_lote_ultima_camada(o.relogios_para_prova(),t,|_,v|v==ps.as_slice())?;
        self.ultimo_intervalar=Some(maximo);self.ultimo_lote_intervalar=lote;
        println!("S569 última camada efetiva: {fins} formações completas, ainda sem desprendimento; prefixos={ps:?}");
        Some(fins)
    }

    /// S417: leitura de volume da primeira ausência comprovada
    /// no relógio de resposta. Não converte MarcaIntervalar em
    /// MarcaLocal, não cria Ownership, integrador, relógio ou corpo.
    /// Consulta apenas a mediadora da janela efetivamente vencida;
    /// não declara que venceu a seleção entre demandas posteriores.
    #[cfg(feature="certificacao-numerica")]
    fn consultar_volume_primeira_janela(&self,limite:u64,max_caixas_material:u64)
        ->Option<super::uint_posicao_local::ResultadoPesquisaVolume>{
        use crate::adam::{transducao::transdutor_candidato::UtrdAuditiva,pcrt::{grupos_locais::Localidade,intervalo_causal::OrdemProvada}};
        if self.bloqueado||!self.horizonte_causal_ativo||self.entrada_instrumental_usada||
            self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty()||
            self.janelas_vencidas_sem_resposta.len()!=1{return None;}
        let r=self.prefixo_gate?;let d=self.demanda_prefixo_gate.as_ref()?;
        let Localidade::SomaUstr{id,voxel}=d.local else{return None;};
        let k=(r.mediadora,r.gatilho);
        if id!=r.mediadora||d.observado!=r.corte{return None;}
        let fim=*self.janelas_vencidas_sem_resposta.get(&k)?;
        let j=self.janelas_resposta_gate.get(&k)?;
        if j.fim_resposta!=fim{return None;}
        let o=self.onda_intervalar.as_ref()?;
        let li=o.limites(fim).ok()?;
        if li.maximo>=d.teto_estrito_prazo||o.ordem_tempos(d.observado,fim).ok()?!=OrdemProvada::Antes||
            li.minimo<=self.instante()||self.ultimo_intervalar!=Some(li.maximo)||!self.ultimo_lote_intervalar.contains(&fim)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo){return None;}
        let reg=&self.regional.as_ref()?.1;
        if !reg.pendentes().is_empty()||reg.proxima_fronteira().is_some_and(|t|t<=li.maximo){return None;}
        let (xs,_)=self.inventario_primeira_procura()?;
        if xs.is_empty()||xs.iter().any(|(_,e)|!matches!(e,EstadoPedidoProcura::Expirado|EstadoPedidoProcura::Impedido)){return None;}
        let malha=self.ustrs.malha_regional()?;
        if malha.snapshot().centro(id)!=Some(voxel){return None;}
        let g=self.gate_ril.as_ref()?;
        let mut cs=vec![];
        for (lado,campo) in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()){
            if campo.localizar(voxel).ok()?.is_some(){cs.push((lado,campo));}
        }
        if cs.len()!=1||cs[0].1.localizar(voxel).ok()?!=Some(d.celula){return None;}
        let (lado,campo)=cs[0];
        match super::uint_posicao_local::pesquisar_ril_misto_intervalar(malha,reg,lado,id,campo,d.celula,li,limite,max_caixas_material){
            Ok(Some(v))=>{println!("S417 consulta material local: Ustr={id}, região={:?}, intervalo={li:?}, exato={}, caixas={}, menor pendente={:?}, centros={:?}; nenhum nascimento",d.celula,v.exato,v.caixas,v.menor_pendente,v.mais_proximos);Some(v)},
            Ok(None)=>{println!("S417 matéria da envolvente da célula ainda não provada estável, consulta pendente");None},
            Err(e)=>{println!("S417 consulta material pendente: {e:?}");None}
        }
    }
    /// S412: MINIMO PROSPECTIVO das janelas locais da coorte
    /// estática inteira, inclusive partidas ainda não processadas.
    /// Não publica chegada, gate, timer nem SPP; se uma possível
    /// autorização antes da fronteira é incerta, falha fechada.
    /// Testar precedência dependente, não ordenar pelo mínimo.
    #[cfg(feature="certificacao-numerica")]
    fn planejar_primeira_janela_estatica(&self)->Option<(Vec<((u64,Sinal),CotaRespostaPartida)>,usize,usize)>{
        use crate::adam::pcrt::{intervalo_causal::{TempoDependente,MarcaIntervalar,OrdemProvada},dispersao::DISPONIBILIDADE};
        let plano=self.plano_coorte_estatica.as_ref()?;
        if self.instante()!=plano.instante||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||
            self.tem_dispersao_pendente()||self.bloqueado||self.entrada_instrumental_usada||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return None;}
        let p=self.ustrs.plano_regional()?;
        let o=self.onda_intervalar.as_ref()?;
        let g=self.gate_ril.as_ref()?;
        let mut entradas=BTreeMap::new();
        for &(base,s,_,w) in &self.bases_intervalares{if entradas.insert(s,(base,w.ustr)).is_some(){return None;}}
        for &(base,sp,w) in &self.bases_curvas_intervalares{if entradas.insert(sp.sinal,(base,w.ustr)).is_some(){return None;}}
        if entradas!=plano.entradas{return None;}
        let mut teto=*self.primeira_janela_resposta_gate()?.first()?;
        let mut candidatos=BTreeMap::new();let mut cache=self.cache_geometria_resposta.clone();
        let(mut avaliadas,mut autorizadas)=(0usize,0usize);
        for &u in &plano.alvos_ril{
            let centro=p.material().snapshot().centro(u)?;
            let maior=p.pontas(u).ok()?.iter().map(|&pr|p.trilho(pr).ok().map(|r|r.duracao.femtossegundos())).collect::<Option<Vec<_>>>()?.into_iter().max()?;
            let ida_min=crate::Duracao::de_femtossegundos(maior.checked_add(DISPONIBILIDADE.femtossegundos())?);
            let mut ms=vec![];let mut visitas=vec![];
            for (&s,&(base,r)) in &entradas{
                let Some(&d)=plano.mapas.get(&r)?.get(&u)else{continue;};
                let t=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(t).ok()?;
                if chegou.minimo>teto.1.limites.maximo{continue;}
                let dados=self.sinais.dados(s)?;
                let m=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                ms.push((m,t));visitas.push((s,m,t));
            }
            let mut relevantes=vec![];
            for (s,m,t) in visitas{
                if o.ordem_tempos(t.somar(ida_min).ok()?,teto.1.fim_resposta).ok()?==OrdemProvada::Depois{continue;}
                relevantes.push((s,m,t));
            }
            if relevantes.is_empty(){continue;}
            let (n,d,volta)=if let Some(&v)=cache.get(&u){v}else{
                let v=self.duracao_resposta_mediadora(u,30_000_000_000_000_000)?;cache.insert(u,v);v
            };
            for (s,m,t) in relevantes{
                let fim_ida=t.somar(d).ok()?;let fim_resposta=fim_ida.somar(volta).ok()?;
                if o.ordem_tempos(fim_resposta,teto.1.fim_resposta).ok()?==OrdemProvada::Depois{continue;}
                avaliadas+=1;
                let sim=match g.autoriza_grupo_intervalar(centro,&ms,t,m.id,o).ok()?{
                    Ok(ids)=>ids.contains(&m.id),
                    Err(bs)=>{println!("S412 gate prospectivo capaz de alterar primeira janela ainda incerto: {u} {s:?} bases={bs:?}");return None;}
                };
                if let Some(&velho)=g.decisoes.get(&(u,s)){if velho!=sim{return None;}}
                if !sim{continue;}
                autorizadas+=1;
                let limites=o.limites(fim_resposta).ok()?;
                if limites.maximo>=m.fonte.somar(super::parametros::VIDA_MARCA)?{return None;}
                let v=CotaRespostaPartida{captadoras:n,fim_ida,retorno:volta,fim_resposta,limites};
                if candidatos.insert((u,s),v).is_some(){return None;}
                if o.ordem_tempos(v.fim_resposta,teto.1.fim_resposta).ok()?==OrdemProvada::Antes{teto=((u,s),v);}
            }
        }
        if teto.1.limites.maximo>=plano.horizonte||self.agenda.proximo().is_some_and(|t|t<=teto.1.limites.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=teto.1.limites.maximo)){return None;}
        let mut primeiros=vec![];
        for (&k,&v) in &candidatos{
            match o.ordem_tempos(v.fim_resposta,teto.1.fim_resposta).ok()?{
                OrdemProvada::MesmoQuantum=>primeiros.push((k,v)),
                OrdemProvada::Depois=>{},
                _=>return None,
            }
        }
        if primeiros.is_empty(){return None;}
        Some((primeiros,avaliadas,autorizadas))
    }
    /// S414: terceiro prefixo de TRILHOS até a primeira
    /// janela de resposta prospectivamente provada. Nenhum
    /// gate desconhecido é escolhido, nenhum terminal
    /// verdadeiro novo é abreviado: ficam na agenda mesmo
    /// quando precedem o corte. Os já fisicamente consumidos
    /// são aferidos pelo inventário de pedidos/pacotes.
    /// A ausência de constituição antes do corte decorre do
    /// mínimo físico de TODAS as possíveis janelas (S412),
    /// não de ausência global consultada pela Ustr.
    #[cfg(feature="certificacao-numerica")]
    fn materializar_prefixo_janela_gate(&mut self)->Option<(usize,usize,usize,usize,usize)>{
        use crate::adam::pcrt::{intervalo_causal::{TempoDependente,MarcaIntervalar,OrdemProvada},dispersao::DISPONIBILIDADE};
        use crate::espaco::influencia::Caixa;
        let (primeiros,_,_)=self.planejar_primeira_janela_estatica()?;
        let plano=self.plano_coorte_estatica.as_ref()?;
        let corte=primeiros.first()?.1.fim_resposta;
        if self.instante()!=plano.instante||self.bloqueado||self.uints.quantidade()!=0||
            !self.janelas_vencidas_sem_resposta.is_empty()||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty()||!self.registros_estacao.is_empty(){return None;}
        let o=self.onda_intervalar.as_ref()?;
        let p=self.ustrs.plano_regional()?;
        let g=self.gate_ril.as_ref()?;
        let li=o.limites(corte).ok()?;
        if self.ultimo_intervalar.is_none_or(|t|t>=li.minimo)||li.maximo>=plano.horizonte||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo)){return None;}
        let mut vistos=BTreeMap::new();let mut registros:BTreeMap<u64,Vec<MarcaEstacaoIntervalar>>=BTreeMap::new();
        let(mut limite,mut ultimos)=(Instante::ZERO,vec![]);
        for (&s,&(base,r)) in &plano.entradas{
            if !matches!(s,Sinal::Ida(_)){return None;}
            let dados=self.sinais.dados(s)?;
            for (&u,&d) in &plano.mapas[&r]{
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                if o.ordem_tempos(tempo,corte).ok()?!=OrdemProvada::Antes{continue;}
                let chegou=o.limites(tempo).ok()?;
                if chegou.maximo>li.maximo||dados.fonte>chegou.minimo||vistos.insert((s,u),tempo).is_some(){return None;}
                let centro=p.material().snapshot().centro(u)?;
                let marca=MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou};
                registros.entry(u).or_default().push(MarcaEstacaoIntervalar{ustr:u,centro,sinal:s,marca,tempo});
                if chegou.maximo>limite{limite=chegou.maximo;ultimos.clear();}
                if chegou.maximo==limite{ultimos.push(tempo);}
            }
        }
        let mut decisoes=BTreeMap::new();
        let mut janelas=BTreeMap::new();let mut cache=self.cache_geometria_resposta.clone();
        for (&u,rs) in &registros{
            if !plano.alvos_ril.contains(&u){
                for m in rs{decisoes.insert((u,m.sinal),false);}
                continue;
            }
            let centro=p.material().snapshot().centro(u)?;
            // Todas as marcas que poderiam preceder cada
            // observação, inclusive as ainda não publicadas.
            let mut ms=vec![];
            for (&s,&(base,r)) in &plano.entradas{
                let Some(&d)=plano.mapas[&r].get(&u)else{continue;};
                let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                let chegou=o.limites(tempo).ok()?;
                if chegou.minimo>li.maximo{continue;}
                let dados=self.sinais.dados(s)?;
                ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},tempo));
            }
            for m in rs{
                let sim=match g.autoriza_grupo_intervalar(centro,&ms,m.tempo,m.marca.id,o).ok()?{
                    Ok(ids)=>ids.contains(&m.marca.id),
                    Err(bs)=>{println!("S414 gate do prefixo ainda incerto: {u} {:?}, bases={bs:?}",m.sinal);return None;}
                };
                decisoes.insert((u,m.sinal),sim);
                if !sim{continue;}
                let(n,d,volta)=if let Some(&v)=cache.get(&u){v}else{let v=self.duracao_resposta_mediadora(u,30_000_000_000_000_000)?;cache.insert(u,v);v};
                let fim_ida=m.tempo.somar(d).ok()?;let fim_resposta=fim_ida.somar(volta).ok()?;
                let limites=o.limites(fim_resposta).ok()?;
                match o.ordem_tempos(fim_resposta,corte).ok()?{
                    OrdemProvada::Depois=>{},
                    OrdemProvada::MesmoQuantum=>if !primeiros.iter().any(|(k,v)|*k==(u,m.sinal)&&v.fim_resposta==fim_resposta){return None;},
                    _=>return None,
                }
                if limites.maximo>=m.marca.fonte.somar(super::parametros::VIDA_MARCA)?{return None;}
                janelas.insert((u,m.sinal),CotaRespostaPartida{captadoras:n,fim_ida,retorno:volta,fim_resposta,limites});
            }
        }
        for (&u,ms) in &self.registros_intervalares_estacao{for m in ms{
            let n=registros.get(&u)?.iter().find(|x|x.sinal==m.sinal)?;
            if m.tempo!=n.tempo||m.centro!=n.centro||(m.marca.id,m.marca.fonte,m.marca.magnitude)!=(n.marca.id,n.marca.fonte,n.marca.magnitude)||
                n.marca.chegou.minimo<m.marca.chegou.minimo||n.marca.chegou.maximo>m.marca.chegou.maximo{return None;}
        }}
        for (&k,&v) in &g.decisoes{if decisoes.get(&k)!=Some(&v){return None;}}
        for (&k,v) in &self.janelas_resposta_gate{
            let n=janelas.get(&k)?;
            if (n.captadoras,n.fim_ida,n.retorno,n.fim_resposta)!=(v.captadoras,v.fim_ida,v.retorno,v.fim_resposta)||
                n.limites.minimo<v.limites.minimo||n.limites.maximo>v.limites.maximo{return None;}
        }
        for (k,v) in &primeiros{if janelas.get(k)?.fim_resposta!=v.fim_resposta{return None;}}
        // Todos os pedidos consumidos identificados pelo
        // consumidor físico, não pela projeção de Dijkstra.
        let mut consumidos=BTreeMap::new();
        for q in &self.terminais_ustr_sem_exposicao{
            if consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}
        }
        for e in self.emissoes_ustr_ativas_sem_candidato.iter().chain(&self.emissoes_ustr_expiradas_sem_receptor){
            let q=e.pedido;
            if e.dados!=self.sinais.dados(q.sinal)?||e.fim_disponibilidade!=q.tempo.somar(DISPONIBILIDADE).ok()?||
                consumidos.insert((q.sinal,q.fonte),q.tempo).is_some(){return None;}
        }
        // Expirações de pacotes JÁ emitidos, somente se
        // fisicamente anteriores ao corte e sem possibilidade
        // de receptor antes da primeira janela; preservar
        // o próprio tempo de fim e revalidar crivo local.
        let mut expirar=vec![];
        for (i,e) in self.emissoes_ustr_ativas_sem_candidato.iter().enumerate(){
            if o.ordem_tempos(e.fim_disponibilidade,corte).ok()?!=OrdemProvada::Antes{continue;}
            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&e.forma,e.pedido.fonte.prolongamento).ok()?;
            let (a,b)=disco.caixa_faces_exteriores().ok()?;
            let cx=Caixa::nova(a,b).ok()?;
            if !self.uints.somas_possiveis_na_caixa(cx,RAIO_OPERACIONAL_PM,li.maximo).ok()?.is_empty(){return None;}
            let l=o.limites(e.fim_disponibilidade).ok()?;
            if l.maximo>li.maximo{return None;}
            if l.maximo>limite{limite=l.maximo;ultimos.clear();}
            if l.maximo==limite{ultimos.push(e.fim_disponibilidade);}
            expirar.push(i);
        }
        let n=vistos.len();let sim=janelas.len();let consumidos_n=consumidos.len();let exp_n=expirar.len();
        let (onda,inibidos,_,preservados)=match o.preparar_prefixo_com_gate_retendo(p,&plano.entradas,vistos,corte,&self.terminais_gate_abreviados,&consumidos,|s,u|decisoes.get(&(u,s)).copied()){
            Ok(v)=>v,Err(e)=>{println!("S414 reconstrução com retenção recusada: {e:?}");return None;}
        };
        if let Some(t)=self.ultimo_intervalar{if t>limite{limite=t;ultimos=self.ultimo_lote_intervalar.clone();}}
        self.onda_intervalar=Some(onda);self.registros_intervalares_estacao=registros;
        self.gate_ril.as_mut()?.decisoes=decisoes;
        self.janelas_resposta_gate=janelas;self.cache_geometria_resposta=cache;
        self.corte_prefixo_janela=Some(corte);
        self.ultimo_intervalar=Some(limite);self.ultimo_lote_intervalar=ultimos;
        for i in expirar.into_iter().rev(){
            let e=self.emissoes_ustr_ativas_sem_candidato.remove(i);
            self.emissoes_ustr_expiradas_sem_receptor.push(e);
        }
        println!("S414 TERCEIRO PREFIXO REAL DE TRILHOS MATERIALIZADO: visitas={n}, janelas={sim}, inibidos={inibidos}, pendentes preservados={preservados}, terminais já consumidos={consumidos_n}, expirações físicas={exp_n}, corte={corte:?}; nenhum novo terminal emitido nem janela vencida");
        Some((n,sim,preservados,consumidos_n,exp_n))
    }
    /// S415: processar terminais verdadeiros anteriores à
    /// primeira janela S414, sem escolher ordem entre eles.
    /// Todas primeiras visitas e decisões que os produzem
    /// já são reais; nenhuma procura pode vencer antes do
    /// corte provado, nenhum receptor está ao alcance e a
    /// matéria/relógio exato permanecem no mesmo horizonte.
    /// A emissão integral ainda é responsabilidade de S386.
    #[cfg(feature="certificacao-numerica")]
    fn processar_pontas_retidas_janela(&mut self)->Result<Option<LoteIntervalar>,ErroMotor>{
        use crate::espaco::influencia::Caixa;
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use super::ustr_onda_trilhos::{EfeitoOnda,PassoDependente};
        let Some(corte)=self.corte_prefixo_janela else{return Ok(None);};
        let plano=self.plano_coorte_estatica.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if self.instante()!=plano.instante||self.bloqueado||self.uints.quantidade()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty()||!self.janelas_vencidas_sem_resposta.is_empty()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return Ok(None);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let li=o.limites(corte).map_err(ErroMotor::OndaIntervalar)?;
        if self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo))||
            o.voltas_podem_preceder(corte).map_err(ErroMotor::OndaIntervalar)?{return Ok(None);}
        for (&k,&sim) in &g.decisoes{
            if !sim{continue;}
            let j=self.janelas_resposta_gate.get(&k).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            if matches!(o.ordem_tempos(j.fim_resposta,corte).map_err(ErroMotor::Intervalo)?,OrdemProvada::Antes|OrdemProvada::Indeterminada){return Ok(None);}
        }
        let lote=o.pontas_autorizadas_antes(corte,|s,u|g.autoriza(u,s).ok()).map_err(ErroMotor::OndaIntervalar)?;
        if lote.is_empty(){return Ok(None);}
        let mut terminais=vec![];let(mut max,mut ultimos)=(Instante::ZERO,vec![]);
        for e in &lote{
            let EfeitoOnda::Ponta(pr)=e.efeito.efeito else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
            let s=e.efeito.sinal;
            if !matches!(s,Sinal::Ida(_)){return Ok(None);}
            let dados=self.sinais.dados(s).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
            let l=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;
            if dados.fonte>l.minimo||l.minimo<=self.instante()||l.maximo>li.maximo{return Ok(None);}
            let forma=p.forma(pr.ustr).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&forma,pr.prolongamento).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let (a,b)=disco.caixa_faces_exteriores().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let cx=Caixa::nova(a,b).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            if !self.uints.somas_possiveis_na_caixa(cx,RAIO_OPERACIONAL_PM,li.maximo).map_err(ErroMotor::Uint)?.is_empty(){return Ok(None);}
            terminais.push(TerminalIntervalarPendente{fonte:pr,sinal:s,tempo:e.tempo,limites:l});
            if l.maximo>max{max=l.maximo;ultimos.clear();}
            if l.maximo==max{ultimos.push(e.tempo);}
        }
        let o=self.onda_intervalar.as_mut().unwrap();
        let PassoDependente::Efeitos(es)=o.consumir_pontas_autorizadas_antes(p,corte,&lote,|s,u|g.autoriza(u,s).ok()).map_err(ErroMotor::OndaIntervalar)?else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
        if es!=lote{return Err(ErroMotor::CaptacaoInicialInconsistente);}
        self.terminais_intervalares.extend_from_slice(&terminais);
        if self.ultimo_intervalar.is_none_or(|t|t<max){self.ultimo_intervalar=Some(max);self.ultimo_lote_intervalar=ultimos;}
        else if self.ultimo_intervalar==Some(max){self.ultimo_lote_intervalar.extend(ultimos);}
        println!("S415 {} pedidos autorizados reais consumidos antes da janela provada, sem ordenar, exposição ainda pendente",terminais.len());
        Ok(Some(LoteIntervalar{marcas:vec![],terminais,terminais_inibidos_ril:vec![]}))
    }

    /// S415: após admissão física dos discos retidos, encerrar
    /// só disponibilidades realmente anteriores à janela provada.
    /// Revalidar crivo local e horizonte, não tratar possíveis
    /// chegadas posteriores como ausência, não vencer timer.
    #[cfg(feature="certificacao-numerica")]
    fn expirar_pacotes_antes_janela(&mut self)->Result<usize,ErroMotor>{
        let Some(corte)=self.corte_prefixo_janela else{return Ok(0);};
        let plano=self.plano_coorte_estatica.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if self.instante()!=plano.instante||self.bloqueado||self.uints.quantidade()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let li=o.limites(corte).map_err(ErroMotor::OndaIntervalar)?;
        let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if !o.pontas_autorizadas_antes(corte,|s,u|g.autoriza(u,s).ok()).map_err(ErroMotor::OndaIntervalar)?.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        let ids=self.preparar_expiracoes_ustr(&[corte],li.maximo)?;
        let mut n=0;
        for i in ids.into_iter().rev(){
            if o.ordem_tempos(self.emissoes_ustr_ativas_sem_candidato[i].fim_disponibilidade,corte).map_err(ErroMotor::Intervalo)?!=crate::adam::pcrt::intervalo_causal::OrdemProvada::Antes{continue;}
            let e=self.emissoes_ustr_ativas_sem_candidato.remove(i);
            let l=o.limites(e.fim_disponibilidade).map_err(ErroMotor::OndaIntervalar)?;
            if self.ultimo_intervalar.is_none_or(|t|t<l.maximo){self.ultimo_intervalar=Some(l.maximo);self.ultimo_lote_intervalar=vec![e.fim_disponibilidade];}
            else if self.ultimo_intervalar==Some(l.maximo){self.ultimo_lote_intervalar.push(e.fim_disponibilidade);}
            self.emissoes_ustr_expiradas_sem_receptor.push(e);n+=1;
        }
        println!("S415 {n} disponibilidades físicas encerradas antes da janela, {} ainda disponíveis",self.emissoes_ustr_ativas_sem_candidato.len());
        Ok(n)
    }

    /// Consultar um terminal inibido abreviado, sem reconstruir
    /// toda a fila. Cada visita já registra relógio e identidade.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn terminal_inibido_prefixo(&self,sinal:Sinal,fonte:PontaRef)->Option<TerminalIntervalarPendente>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let resumo=self.prefixo_gate?;
        if self.gate_ril.as_ref()?.autoriza(fonte.ustr,sinal).ok()?{return None;}
        let m=self.registros_intervalares_estacao.get(&fonte.ustr)?.iter().find(|x|x.sinal==sinal)?;
        let p=self.ustrs.plano_regional()?;let o=self.onda_intervalar.as_ref()?;
        let tempo=m.tempo.somar(p.trilho(fonte).ok()?.duracao).ok()?;
        if o.ordem_tempos(tempo,self.corte_prefixo_terminal.unwrap_or(resumo.corte)).ok()?!=OrdemProvada::Antes{return None;}
        Some(TerminalIntervalarPendente{fonte,sinal,tempo,limites:o.limites(tempo).ok()?})
    }

    /// Instala componentes já preparados. Nenhuma Uint é constituída por
    /// esta operação. Se há prazo local previamente existente, exigir
    /// instalação explícita (não saltá-lo silenciosamente).
    pub fn novo(ustrs:ProcessadorUstrCandidato,uints:EstadoUintsCandidato<'a>)->Result<Self,ErroMotor>{
        if let Some(t)=uints.proximo_prazo(){return Err(ErroMotor::PrazoNaoAgendado(t));}
        Ok(Self{agenda:Agenda::nova(),ustrs,uints,bloqueado:false,
            utrd_instalada:false,utrd_amostras:None,#[cfg(feature="certificacao-numerica")] tateamento_automatico:false,cpro:None,aproximacao:None,regional:None,regional_agendada:None,sinais:CatalogoSinais::novo(),dispersoes_pendentes:vec![],#[cfg(feature="certificacao-numerica")] spp_curvos_pendentes:vec![],#[cfg(feature="certificacao-numerica")] pesquisas_curvas:BTreeMap::new(),captacoes_iniciais:vec![],terminais_pendentes:vec![],horizonte_causal_ativo:false,limites_pendentes:BTreeMap::new(),registros_estacao:BTreeMap::new(),gate_ril:None,#[cfg(feature="certificacao-numerica")] prefixo_gate:None,#[cfg(feature="certificacao-numerica")] plano_prefixo_terminal:None,#[cfg(feature="certificacao-numerica")] plano_coorte_estatica:None,#[cfg(feature="certificacao-numerica")] corte_prefixo_terminal:None,#[cfg(feature="certificacao-numerica")] corte_prefixo_janela:None,#[cfg(feature="certificacao-numerica")] primeiros_terminais_gate:vec![],#[cfg(feature="certificacao-numerica")] janelas_resposta_gate:BTreeMap::new(),#[cfg(feature="certificacao-numerica")] janelas_vencidas_sem_resposta:BTreeMap::new(),#[cfg(feature="certificacao-numerica")] cache_geometria_resposta:BTreeMap::new(),#[cfg(feature="certificacao-numerica")] instante_exato_janelas:None,#[cfg(feature="certificacao-numerica")] demanda_prefixo_gate:None,#[cfg(feature="certificacao-numerica")] brotos_em_curso:super::ustr_volume_uint::BrotosEmCurso::novo(),#[cfg(feature="certificacao-numerica")] primeiro_broto:None,#[cfg(feature="certificacao-numerica")] repeticoes_brotamento:BTreeMap::new(),#[cfg(feature="certificacao-numerica")] demandas_nascimento_pendentes:BTreeMap::new(),#[cfg(feature="certificacao-numerica")] demandas_brotos_ativos:BTreeMap::new(),#[cfg(feature="certificacao-numerica")] repeticoes_multibrotos:BTreeMap::new(),#[cfg(feature="certificacao-numerica")] terminais_gate_abreviados:BTreeMap::new(),bases_gate_refino:vec![],onda_intervalar:None,proxima_base:0,#[cfg(feature="certificacao-numerica")] bases_curvas_intervalares:vec![],bases_intervalares:vec![],terminais_intervalares:vec![],#[cfg(feature="certificacao-numerica")] emissoes_ustr_pendentes:vec![],#[cfg(feature="certificacao-numerica")] emissoes_ustr_ativas_sem_candidato:vec![],#[cfg(feature="certificacao-numerica")] emissoes_ustr_expiradas_sem_receptor:vec![],#[cfg(feature="certificacao-numerica")] terminais_ustr_sem_exposicao:vec![],ultimo_intervalar:None,ultimo_lote_intervalar:vec![],refinos_intervalares:vec![],registros_intervalares_estacao:BTreeMap::new(),fontes_sessao_fechada:None,entrada_instrumental_usada:false,escopo_dispersao_ustr:None,terminais_sem_receptor_representacional:vec![],
        })
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_primeira_curva_real(&mut self,upro:u64,sonda:super::upro_tateamento::Sonda,tat:super::upro_tateamento::Tateador,eixos:[(usize,i8);3])->Result<Instante,ErroMotor>{
        let t=self.instante();let fim=t.somar(crate::Duracao::de_femtossegundos(super::upro_crescimento_tempo::FS_PM_BASAL)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if self.bloqueado||self.uints.quantidade()!=0||!self.dispersoes_pendentes.is_empty()||!self.spp_curvos_pendentes.is_empty()||!self.horizonte_curvo_admissivel(fim){return Err(ErroMotor::CrescimentoPendente);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (_,reg)=self.regional.as_mut().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (f,es)=reg.admitir_primeira_curva(malha,upro,t,sonda,tat,eixos).map_err(ErroMotor::Crescimento)?;
        for x in es{self.agenda.agendar(x.instante,EventoMotor::EncontroPontaCurva(x)).map_err(ErroMotor::Agenda)?;}
        if !self.agenda.eventos_ate(f).any(|(t,e)|t==f&&matches!(e,EventoMotor::FronteiraRegional)){self.agenda.agendar(f,EventoMotor::FronteiraRegional).map_err(ErroMotor::Agenda)?;}self.regional_agendada=Some(f);Ok(f)
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_passo_curvo_real(&mut self)->Result<Option<Instante>,ErroMotor>{
        let t=self.instante();let fim=t.somar(crate::Duracao::de_femtossegundos(super::upro_crescimento_tempo::FS_PM_BASAL)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if self.bloqueado||self.uints.quantidade()!=0||!self.horizonte_curvo_admissivel(fim){return Ok(None);}
        if self.tem_dispersao_pendente()&&self.provar_horizonte_causal(fim).is_err(){return Ok(None);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (_,reg)=self.regional.as_mut().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let pd=reg.pendentes_detalhe();
        if pd.len()!=1||pd[0].4!=super::crescimento_regional_candidato::PendentePrimario::CurvaNecessaria{return Ok(None);}
        let u=pd[0].0;
        let Some((f,es))=reg.admitir_passo_seguinte(malha,t,u).map_err(ErroMotor::Crescimento)?else{
            for x in reg.prever_encontros_imoveis(u,t).map_err(ErroMotor::Crescimento)?{
                if x.instante<=t{return Err(ErroMotor::CrescimentoPendente);}
                self.agenda.agendar(x.instante,EventoMotor::EncontroPontaCurva(x)).map_err(ErroMotor::Agenda)?;
            }
            return Ok(None);
        };
        for x in es{self.agenda.agendar(x.instante,EventoMotor::EncontroPontaCurva(x)).map_err(ErroMotor::Agenda)?;}
        if !self.agenda.eventos_ate(f).any(|(t,e)|t==f&&matches!(e,EventoMotor::FronteiraRegional)){self.agenda.agendar(f,EventoMotor::FronteiraRegional).map_err(ErroMotor::Agenda)?;}self.regional_agendada=Some(f);Ok(Some(f))
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_lote_curvo_real(&mut self,ps:Vec<super::upro_lote_curvo::PropostaLoteCurvo>)->Result<Option<Instante>,ErroMotor>{
        let t=self.instante();let fim=t.somar(crate::Duracao::de_femtossegundos(super::upro_crescimento_tempo::FS_PM_BASAL)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if self.bloqueado||self.uints.quantidade()!=0||self.tem_dispersao_pendente()||!self.horizonte_curvo_admissivel(fim){return Ok(None);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (_,reg)=self.regional.as_mut().ok_or(ErroMotor::CrescimentoJaInstalado)?;
        let Some((f,es))=reg.admitir_lote_curvo(malha,t,ps).map_err(ErroMotor::Crescimento)?else{return Ok(None);};
        for x in es{self.agenda.agendar(x.instante,EventoMotor::EncontroPontaCurva(x)).map_err(ErroMotor::Agenda)?;}
        if !self.agenda.eventos_ate(f).any(|(t,e)|t==f&&matches!(e,EventoMotor::FronteiraRegional)){self.agenda.agendar(f,EventoMotor::FronteiraRegional).map_err(ErroMotor::Agenda)?;}self.regional_agendada=Some(f);Ok(Some(f))
    }
    /// S347: publicação conjunta da substituição no relógio
    /// comum. A fila antiga conserva testemunhos obsoletos; eles
    /// não emitem nem confirmam matéria, por identidade da peça.
    /// O horizonte inicial é restrito aos eventos comprovados
    /// deste par. Não generalizar a outros mecanismos.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_reavaliacao_dupla_real(&mut self,u:u64,b:&super::upro_peca_universo::PecaUniverso,
        na:super::upro_peca_universo::PecaFracionaria,nb:super::upro_peca_universo::PecaFracionaria)->Result<Option<Instante>,ErroMotor>{
        let t=self.instante();
        if self.bloqueado||self.uints.quantidade()!=0||self.tem_dispersao_pendente()||self.onda_intervalar.is_some()||
           !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty(){return Ok(None);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (_,reg)=self.regional.as_mut().ok_or(ErroMotor::CrescimentoJaInstalado)?;
        let Some(p)=reg.preparar_reavaliacao_dupla(malha,t,u,b,na,nb).map_err(ErroMotor::Crescimento)?else{return Ok(None);};
        let fa=p.dupla.a.fim().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;let fb=p.dupla.b.fim().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        // Escopo S347 termina as duas substitutas no mesmo quantum.
        // A fronteira anterior fica como wake sem confirmação.
        if fa!=fb||fa<=t{return Ok(None);}
        if !self.agenda.eventos_ate(fa).all(|(d,e)|d>t&&match e{
            EventoMotor::FronteiraRegional=>reg.fronteira_curva_conhecida(d),
            EventoMotor::EncontroPontaCurva(e)=>p.ids_substituidos.contains(&e.peca)&&reg.previsao_curva_atual(*e),
            _=>false
        }){return Ok(None);}
        let mut eventos=p.encontros.iter().map(|&e|(e.instante,EventoMotor::EncontroPontaCurva(e))).collect::<Vec<_>>();
        if !self.agenda.eventos_ate(fa).any(|(d,e)|d==fa&&matches!(e,EventoMotor::FronteiraRegional)){eventos.push((fa,EventoMotor::FronteiraRegional));}
        // Agenda valida todos os quanta ANTES de inserir qualquer
        // um. A publicação regional abaixo não executa provas nem
        // altera relógio, consumindo o plano da mesma transação.
        self.agenda.agendar_lote(eventos).map_err(ErroMotor::Agenda)?;
        reg.publicar_reavaliacao_dupla(p);
        self.regional_agendada=Some(fa);Ok(Some(fa))
    }
    /// S348: publicação da próxima sonda fracionária, usando a
    /// mesma agenda e horizonte causal comprovado do primeiro SPP.
    #[cfg(feature="certificacao-numerica")]
    fn admitir_continuacao_fracionaria_real(&mut self)->Result<Option<Instante>,ErroMotor>{
        let t=self.instante();
        let fim=t.somar(crate::Duracao::de_femtossegundos(super::upro_crescimento_tempo::FS_PM_BASAL)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if self.bloqueado||self.uints.quantidade()!=0||!self.horizonte_curvo_admissivel(fim){return Ok(None);}
        if self.tem_dispersao_pendente()&&self.provar_horizonte_causal(fim).is_err(){return Ok(None);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (_,reg)=self.regional.as_mut().ok_or(ErroMotor::CrescimentoJaInstalado)?;
        let Some(p)=reg.preparar_continuacao_fracionaria(malha,t).map_err(ErroMotor::Crescimento)?else{return Ok(None);};
        if p.fim!=fim{return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let mut eventos=p.encontros.iter().map(|&e|(e.instante,EventoMotor::EncontroPontaCurva(e))).collect::<Vec<_>>();
        eventos.push((fim,EventoMotor::FronteiraRegional));
        self.agenda.agendar_lote(eventos).map_err(ErroMotor::Agenda)?;
        reg.publicar_continuacao_fracionaria(p);
        self.regional_agendada=Some(fim);Ok(Some(fim))
    }
    /// Testemunho de face do MESMO SPP, não uma segunda emissão.
    /// A consulta é ao quantum do encontro, não à matéria futura.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn testemunho_curvo(&self,x:SppCurvoPendente,face:crate::adam::pcrt::dispersao::FaceMaterial)->Result<Option<crate::adam::pcrt::dispersao::PacotePlasticidade>,ErroMotor>{
        use crate::adam::pcrt::disco_terminal::Exposicao;
        if !self.spp_curvos_pendentes.contains(&x)||self.uints.quantidade()!=0||self.instante()<x.encontro.instante{return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (_,reg)=self.regional.as_ref().ok_or(ErroMotor::CrescimentoJaInstalado)?;
        let e=x.encontro;
        match reg.face_exposta_curva(malha,e,face).map_err(ErroMotor::Crescimento)?{
            Exposicao::Impedida=>Ok(None),
            Exposicao::Indeterminada=>Err(ErroMotor::RefinoIntervalarPendente),
            Exposicao::Livre=>Ok(Some(crate::adam::pcrt::dispersao::PacotePlasticidade::novo(SinalPlasticidade::from(x.sinal),e.incidencia.fonte,e.instante,e.incidencia.magnitude,face).map_err(|z|ErroMotor::Disco(ErroDisco::Face(z)))?))
        }
    }
    /// Leitura material única com horizonte causal. Nenhuma consulta
    /// futura atravessa evento comum ainda não processado.
    pub fn material_upro_em(&self,p:crate::Voxel,t:Instante)->Result<super::crescimento_regional_candidato::ConsultaMaterialUpro,ErroMotor>{
        if self.bloqueado||t>self.instante()&&self.proximo_instante().is_some_and(|d|t>=d){return Err(ErroMotor::CrescimentoPendente);}
        let (_,reg)=self.regional.as_ref().ok_or(ErroMotor::CrescimentoJaInstalado)?;
        if t>self.instante()&&!reg.pendentes().is_empty(){return Err(ErroMotor::CrescimentoPendente);}
        reg.material_historico_misto(p,t).map_err(ErroMotor::Crescimento)
    }
    pub fn instante(&self)->Instante{self.agenda.instante()}
    pub fn proximo_instante(&self)->Option<Instante>{self.agenda.proximo()}
    /// S244: preservar cada pacote de dispersão ainda não resolvido.
    /// Não há API de descarte nem autorização implícita de entrega.
    pub fn dispersoes_pendentes(&self)->&[SppRegionalObservado]{&self.dispersoes_pendentes}
    pub fn terminais_pendentes(&self)->&[TerminalPendente]{&self.terminais_pendentes}
    /// S275: registro local da estação física. Não é por si só
    /// região de conexão selecionada nem autorização de nascimento.
    /// A busca constitutiva permanece separada do registro.
    pub fn registro_estacao(&self,ustr:u64)->Option<&crate::adam::pcrt::grupos_locais::RegistroPcrtLocal>{
        self.registros_estacao.get(&ustr)
    }
    /// Decisão do responsável 30/12 17h22: habilitar só prova
    /// de avanço invariante; contrato atual estritamente inicial.
    /// Com Uint existente, terminais pendentes ou outro mecanismo
    /// que responda antes do soma, não há esta autorização.
    pub fn habilitar_horizonte_causal_inicial(&mut self)->Result<(),ErroMotor>{
        if self.bloqueado||self.regional.is_none()||self.uints.quantidade()!=0||!self.terminais_pendentes.is_empty(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        self.horizonte_causal_ativo=true;Ok(())
    }
    /// Registrar limite POTENCIAL da pesquisa real ainda pendente.
    /// Não admite receptor. Na malha fixa e sem Uint, a matéria
    /// posterior só pode impedir a trajetória, não antecipá-la.
    pub(super) fn registrar_limite_pendente(&mut self,p:&super::captacao_disco_ril::PesquisaCaptacaoInicial)->Result<(),ErroMotor>{
        if self.uints.quantidade()!=0||!self.horizonte_causal_ativo{return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let (disco,upro)=p.identidade();
        let q=self.dispersoes_pendentes.iter().find(|x|x.encontro.upro==upro&&x.disco==Some(disco)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if let Some(t)=p.limite_efeito(){let a=self.limites_pendentes.entry(q.sinal).or_insert(t);*a=(*a).max(t);}
        Ok(())
    }
    fn tem_dispersao_pendente(&self)->bool{
        #[cfg(feature="certificacao-numerica")] if !self.spp_curvos_pendentes.is_empty(){return true;}
        !self.dispersoes_pendentes.is_empty()
    }
    fn provar_horizonte_causal(&self,t:Instante)->Result<HorizonteCausalInicial,ErroMotor>{
        if !self.horizonte_causal_ativo||self.regional.is_none()||self.uints.quantidade()!=0||!self.terminais_pendentes.is_empty()||!self.tem_dispersao_pendente(){return Err(ErroMotor::DispersaoPendente);}
        // Todo corpo Ustr de superfície externa está ao menos
        // R_soma-1pm do centro: o exterior da face é adjacente e
        // não pertence à esfera do soma. O percurso até a estação
        // tem duração no mínimo a distância radial / 60µm/s.
        // A dispersão não pode anteceder a liberação. Logo, mesmo
        // ignorando a duração difusiva (limite otimista), nenhum
        // efeito na estação antecede esse limite. SPP não tem
        // receptor Uint no universo inicial; entrada de superfície
        // do processador só propõe o futuro ChegadaEstacao.
        let r=(super::parametros::USTR_DIAMETRO_PM/2-1) as u128;
        let d=super::ustr_tempo::atraso_geometrico_quadrado(r*r).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        let mut primeiro=None;
        for p in &self.dispersoes_pendentes{
            let a=p.encontro.instante.somar(d).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            let a=self.limites_pendentes.get(&p.sinal).copied().map_or(a,|b|a.max(b));
            primeiro=Some(primeiro.map_or(a,|x:Instante|x.min(a)));
        }
        #[allow(unused_mut)] let mut pendentes=self.dispersoes_pendentes.len();
        #[cfg(feature="certificacao-numerica")]
        for p in &self.spp_curvos_pendentes{
            // Mesmo substrato funcional: apenas superfície Ustr
            // e via interna até o centro. Nenhuma Uint inicial.
            let a=p.encontro.instante.somar(d).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            primeiro=Some(primeiro.map_or(a,|x:Instante|x.min(a)));pendentes+=1;
        }
        let primeiro=primeiro.ok_or(ErroMotor::DispersaoPendente)?;
        if t>=primeiro{return Err(ErroMotor::DispersaoPendente);}
        Ok(HorizonteCausalInicial{quantum:t,primeiro_efeito:primeiro,pendentes})
    }
    /// S282: horizonte de OBSERVAÇÃO de matéria, não avanço
    /// de relógio ou evento. Se o plano físico já certificado cobre
    /// t e não há outro evento anterior capaz de alterar matéria,
    /// podemos consultar o prefixo histórico até t mesmo quando
    /// o último quantum exato registrado é anterior. Nunca aplicar
    /// com Uint, terminal pendente ou fronteira física não resolvida.
    pub(super) fn horizonte_material_verificado(&self,t:Instante)->Option<Instante>{
        if t<=self.instante(){return Some(self.instante());}
        if self.bloqueado||!self.horizonte_causal_ativo||self.uints.quantidade()!=0||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty(){return None;}
        let (_,r)=self.regional.as_ref()?;
        if !r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|f|f<=t)||self.agenda.proximo().is_some_and(|e|e<=t){return None;}
        if let Some(o)=&self.onda_intervalar{
            if o.limite_minimo().ok()?.is_some_and(|x|x<=t){return None;}
        }
        if self.tem_dispersao_pendente(){self.provar_horizonte_causal(t).ok()?;}
        // O tempo t é só o limite da matéria determinável; o
        // relógio, eventos exatos e estado visto da onda não mudam.
        Some(t)
    }
    /// Avanço do relógio sem evento constituinte; só pela mesma
    /// prova de horizonte e pelo contrato normal da agenda.
    pub fn avancar_inativo_com_prova(&mut self,t:Instante)->Result<HorizonteCausalInicial,ErroMotor>{
        if self.bloqueado||self.regional.as_ref().is_some_and(|(_,r)|!r.pendentes().is_empty()){return Err(ErroMotor::Bloqueado);}
        if self.ultimo_intervalar.is_some_and(|a|t<=a){return Err(ErroMotor::RefinoIntervalarPendente);}
        if let Some(o)=&self.onda_intervalar{if o.limite_minimo().map_err(ErroMotor::OndaIntervalar)?.is_some_and(|a|t>=a){return Err(ErroMotor::EventoIntervalarPendente);}}
        let p=self.provar_horizonte_causal(t)?;
        self.agenda.avancar_sem_eventos(t).map_err(ErroMotor::Agenda)?;Ok(p)
    }
    /// S277: a marca chegou à estação por lote causal provado.
    /// Consultar presença/vigência pela correlação temporal real.
    /// A compatibilidade ou a criação ainda exige sua própria regra.
    pub fn grupos_intervalares_estacao(&self,ustr:u64,agora:crate::adam::pcrt::intervalo_causal::TempoDependente,borda:crate::adam::pcrt::grupos_locais::BordaJanelaFonte)->Result<crate::adam::pcrt::intervalo_causal::GruposCorrelacionados,ErroMotor>{
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let ms=self.registros_intervalares_estacao.get(&ustr).map(|v|v.iter().map(|m|(m.marca,m.tempo)).collect::<Vec<_>>()).unwrap_or_default();
        crate::adam::pcrt::intervalo_causal::provar_grupos_correlacionados(&ms,agora,borda,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).map_err(ErroMotor::Intervalo)
    }
    /// S353: desvelar grupo RIL recebido de fato no soma da
    /// estação. Se as bases ainda não fixam todos os quanta,
    /// conservar a representação intervalar; nenhuma invenção
    /// de MarcaLocal para iniciar procura constitutiva.
    pub(super) fn desvelar_convergencias_ril_estacao(&self,ustr:u64,agora:crate::adam::pcrt::intervalo_causal::TempoDependente,borda:crate::adam::pcrt::grupos_locais::BordaJanelaFonte,campo:&super::ril_campo::CampoRilCandidato,esc:&super::ril_campo::EscalasRil)
        ->Result<Option<Vec<crate::adam::pcrt::ril_marcas_locais::GrupoMarcaRil>>,ErroMotor>{
        use crate::adam::pcrt::{grupos_locais::Localidade,intervalo_causal::{desvelar_registro_local,projetar_grupos_de_fontes},ril_marcas_locais::projetar_grupos_locais};
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let rs=self.registros_intervalares_estacao.get(&ustr).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let centro=rs.first().ok_or(ErroMotor::CaptacaoInicialInconsistente)?.centro;
        if rs.iter().any(|m|m.centro!=centro||m.ustr!=ustr){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let loc=Localidade::SomaUstr{id:ustr,voxel:centro};
        let ms=rs.iter().map(|m|(m.marca,m.tempo)).collect::<Vec<_>>();
        let Some((r,t,g))=desvelar_registro_local(loc,&ms,agora,borda,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).map_err(ErroMotor::Intervalo)?else{return Ok(None);};
        let xs=projetar_grupos_locais(&r,t,borda,campo,esc).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        if let Some(cel)=campo.localizar(centro).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?{
            let bruto=rs.iter().map(|x|x.marca).collect::<Vec<_>>();
            let compat=projetar_grupos_de_fontes(&bruto,&g,cel,esc).map_err(ErroMotor::Intervalo)?;
            let ex=xs.iter().map(|x|x.relacoes_compativeis.iter().map(|&(a,b)|(x.medidas[a].id,x.medidas[b].id)).collect::<Vec<_>>()).collect::<Vec<_>>();
            if compat!=ex{return Err(ErroMotor::CaptacaoInicialInconsistente);}
        }
        Ok(Some(xs.into_iter().filter(|x|!x.relacoes_compativeis.is_empty()).collect()))
    }
    /// S354: consulta de volume de uma procura já efetiva, no
    /// quantum atual do universo. Nenhuma publicação de corpo,
    /// magnitude de referência ou integrador nesta operação.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn preparar_volume_constitutivo(&self,uint:u64,busca:&crate::adam::pcrt::busca_constitutiva::BuscaConstitutiva,
        lado:crate::adam::transducao::transdutor_candidato::UtrdAuditiva,campo:&super::ril_campo::CampoRilCandidato,semente:u64,limite:u64,max_caixas:u64)
        ->Result<super::uint_constituicao_regional::ResultadoConstituicaoRegional,ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        #[cfg(feature="certificacao-numerica")]
        if !self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        if !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        if self.ultimo_intervalar.is_some_and(|x|x>self.instante()){return Err(ErroMotor::RefinoIntervalarPendente);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let reg=&self.regional.as_ref().ok_or(ErroMotor::CrescimentoJaInstalado)?.1;
        self.uints.preparar_busca_regional_mista(uint,self.instante(),busca,malha,reg,lado,campo,semente,limite,max_caixas).map_err(ErroMotor::Uint)
    }
    /// S284: prova NEGATIVA exclusivamente da rede representacional
    /// no controle inicial RIL. Sessão fechada monoorigem, nenhuma
    /// Uint e nenhuma injeção instrumental. Nenhuma escolha de
    /// destino ou comparação de magnitudes. A régua RIL não possui
    /// relação interorigem se só existe uma origem; criá-la aqui
    /// seria pré-engenharia. Isso NÃO impede uma Uint preexistente
    /// de disparar por uma única origem e NÃO prova que entre Ustrs
    /// não existe difusão. Não liberar pedido terminal por este
    /// resultado sem decisão distinta da regra de dispersão.
    pub fn provar_ausencia_representacional_inicial(&self)->Option<crate::adam::transducao::transdutor_candidato::OrigemTransdutiva>{
        use crate::adam::pcrt::grupos_locais::OrigemPcrt;
        if self.entrada_instrumental_usada||self.regional.is_none()||self.uints.quantidade()!=0{return None;}
        let origens=self.fontes_sessao_fechada.as_ref()?;
        if origens.len()!=1{return None;}
        let o=*origens.iter().next()?;
        if self.registros_intervalares_estacao.values().flatten().any(|m|m.marca.id.origem!=OrigemPcrt::Utrd(o)){return None;}
        if self.terminais_intervalares.iter().any(|p|!self.sinais.dados(p.sinal).is_some_and(|d|d.id.origem==OrigemPcrt::Utrd(o))){return None;}
        Some(o)
    }
    /// Configuração funcional explícita. Sem escolha não se
    /// assume nem atalho nem ausência de dispersão Ustr→Ustr.
    /// S381: configuração explícita do caminho candidato RIL
    /// antes de qualquer evento. Os controles históricos sem
    /// carta permanecem separados; não se alterna em execução.
    pub fn configurar_gate_liberacao_ril(&mut self,c:&super::ril_configuracao::ConfiguracaoRilCandidata,esc:&super::ril_campo::EscalasRil)->Result<(),ErroMotor>{
        if self.bloqueado||self.gate_ril.is_some()||self.instante()!=Instante::ZERO||self.utrd_instalada||self.agenda.proximo().is_some()||self.onda_intervalar.is_some(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        self.gate_ril=Some(GateRilLocal::novo(c,esc));Ok(())
    }
    pub fn configurar_escopo_dispersao_ustr(&mut self,escopo:EscopoDispersaoUstr)->Result<(),ErroMotor>{
        if self.bloqueado||self.escopo_dispersao_ustr.is_some(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        self.escopo_dispersao_ustr=Some(escopo);Ok(())
    }
    /// Se a regra autorizada restringe dispersão externa à rede
    /// representacional e a sessão fechada RIL monoorigem prova
    /// que nenhum receptor representacional existe/pode nascer,
    /// o pedido não tem consequência causal nessa sessão. Não
    /// declarar face exposta, emissão, receptor nem marca fake.
    /// Guardar o pedido completo para auditoria posterior.
    pub fn resolver_terminais_sem_receptor_representacional(&mut self)->Result<usize,ErroMotor>{
        if self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return Err(ErroMotor::DispersaoPendente);}
        let o=self.provar_ausencia_representacional_inicial().ok_or(ErroMotor::DispersaoPendente)?;
        use crate::adam::pcrt::grupos_locais::OrigemPcrt;
        if self.terminais_pendentes.iter().any(|p|p.dados.id.origem!=OrigemPcrt::Utrd(o)){return Err(ErroMotor::DispersaoPendente);}
        let n=self.terminais_pendentes.len()+self.terminais_intervalares.len();
        self.terminais_sem_receptor_representacional.extend(self.terminais_pendentes.drain(..).map(TerminalSemReceptorRepresentacional::Exato));
        self.terminais_sem_receptor_representacional.extend(self.terminais_intervalares.drain(..).map(TerminalSemReceptorRepresentacional::Dependente));
        Ok(n)
    }
    /// S386: resolver a exposição APÓS uma saída de terminal
    /// autorizada e efetivamente processada na agenda. Nenhuma
    /// recepção é decidida por esta transação. Enquanto houver
    /// pacote extracelular pendente, bloquear eventos que
    /// poderiam depender dele. O estágio inicial só possui
    /// matéria Ustr/Upro (não suportar Uints não é dizer que a
    /// Ustr conhece número global de receptores).
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_emissoes_ustr_intervalares(&mut self,limite:u64)->Result<Option<(usize,usize)>,ErroMotor>{
        use super::ustr_disco_terminal::{DiscoUstr,DiscoExposto,ErroDiscoUstr,caixa_exterior_ocupada};
        use crate::adam::pcrt::{disco_terminal::Exposicao,dispersao::{FaceMaterial,DISPONIBILIDADE}};
        use crate::espaco::influencia::Caixa;
        if self.bloqueado||self.gate_ril.is_none()||self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)||
            self.uints.quantidade()!=0||!self.terminais_pendentes.is_empty()||self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty(){
            return Err(ErroMotor::DispersaoPendente);
        }
        let gate=self.gate_ril.as_ref().unwrap();let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;let ix=p.material();
        let reg=&self.regional.as_ref().ok_or(ErroMotor::CrescimentoJaInstalado)?.1;
        let mut emissoes=vec![];let mut impedidos=vec![];
        for &q in &self.terminais_intervalares{
            if !matches!(q.sinal,Sinal::Ida(_))||!gate.autoriza(q.fonte.ustr,q.sinal)?{return Err(ErroMotor::CaptacaoInicialInconsistente);}
            let li=o.limites(q.tempo).map_err(ErroMotor::OndaIntervalar)?;
            if li.minimo<q.limites.minimo||li.maximo>q.limites.maximo||self.ultimo_intervalar.is_none_or(|t|li.maximo>t){return Err(ErroMotor::CaptacaoInicialInconsistente);}
            if self.proximo_instante().is_some_and(|t|t<=li.maximo)||reg.proxima_fronteira().is_some_and(|t|t<=li.maximo){return Ok(None);}
            let dados=self.sinais.dados(q.sinal).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
            if dados.fonte>li.minimo{return Err(ErroMotor::Sinal(ErroSinal::Causalidade));}
            if dados.fonte.somar(super::parametros::VIDA_MARCA).is_none_or(|t|t<=li.maximo){return Ok(None);}
            let forma=p.forma(q.fonte.ustr).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let disco=DiscoUstr::novo(&forma,q.fonte.prolongamento).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let (lo,hi)=disco.caixa_faces_exteriores().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let caixa=Caixa::nova(lo,hi).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            // S532: a antiga consulta estática é válida apenas
            // se TODA a caixa das faces (corpo e exterior) está
            // separada da matéria possivelmente alterada por brotos.
            // Sobreposição de caixas exige refino local; não
            // significa disco impedido nem ausência de emissão.
            if !self.brotos_em_curso.vazio(){
                let disco_corpo=caixa.expandir(1).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
                for (_,b,_) in self.brotos_em_curso.iter(){
                    let c=b.envolvente().ok_or(ErroMotor::FronteiraProcuraPendente)?;
                    if disco_corpo.distancia_minima_pm(c)==0{println!("S532 exposição exige overlay de matéria do broto");return Ok(None);}
                }
            }
            if !reg.material_estavel_em_caixa(caixa,li.minimo,li.maximo).map_err(ErroMotor::Crescimento)?||
                !reg.caixa_material_mista_livre(caixa,li.maximo).map_err(ErroMotor::Crescimento)?{return Ok(None);}
            let fs=ix.formas_para_caixa(lo,hi,1000).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?.into_iter().map(|x|x.1).collect::<Vec<_>>();
            let ext=|face:FaceMaterial|{
                let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
                let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
                if !a.indeterminados.is_empty()||!b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                if !a.unico().is_some_and(|v|v.unidade==q.fonte.ustr&&v.prolongamentos.contains(&q.fonte.prolongamento)){return Ok(Exposicao::Impedida);}
                Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
            };
            match disco.testar_exposicao(limite,ext,|a,b|caixa_exterior_ocupada(&fs,a,b)).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?{
                DiscoExposto::Indeterminado=>return Ok(None),
                DiscoExposto::Ausente=>impedidos.push(TerminalIntervalarPendente{limites:li,..q}),
                DiscoExposto::Existe(w)=>{
                    if disco.e_terminal(w).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?!=Exposicao::Livre||ext(w).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?!=Exposicao::Livre{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                    let fim_disponibilidade=q.tempo.somar(DISPONIBILIDADE).map_err(ErroMotor::Intervalo)?;
                    emissoes.push(EmissaoDiscoUstrDependente{pedido:TerminalIntervalarPendente{limites:li,..q},dados,forma,testemunho:w,fim_disponibilidade});
                }
            }
        }
        let n=emissoes.len();let m=impedidos.len();
        // Lote atômico: nenhum disco parcial se algum deles
        // ainda exige refino. Conservar geometria e identidade.
        self.emissoes_ustr_pendentes.extend(emissoes);self.terminais_ustr_sem_exposicao.extend(impedidos);
        self.terminais_intervalares.clear();Ok(Some((n,m)))
    }

    /// S387: crivo material local de cada disco efetivamente
    /// admitido. Não resolve recepção, não encerra procura nem
    /// compara posição de Uint com endereço RIL. Caixa de todas
    /// possíveis faces exteriores, raio operacional e soma.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn receptores_possiveis_emissoes_ustr(&self)->Result<Vec<(PontaRef,Sinal,Vec<super::uint_material_candidato::SomaUintCandidata>)>,ErroMotor>{
        use crate::espaco::influencia::Caixa;
        let mut out=vec![];
        for e in &self.emissoes_ustr_pendentes{
            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&e.forma,e.pedido.fonte.prolongamento).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let (a,b)=disco.caixa_faces_exteriores().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let c=Caixa::nova(a,b).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            // Estado material no horizonte já guardado da emissão.
            // Nascimento futuro exige nova consulta, não se afirma
            // ausência de recepção durante toda disponibilidade.
            let xs=self.uints.somas_possiveis_na_caixa(c,RAIO_OPERACIONAL_PM,e.pedido.limites.maximo).map_err(ErroMotor::Uint)?;
            out.push((e.pedido.fonte,e.pedido.sinal,xs));
        }
        Ok(out)
    }

    /// S391: a emissão cujo crivo material local está vazio
    /// ainda existe e fica disponível. Não equivale a resultado
    /// de procura, não informa à Ustr ausência de Uint. O
    /// consumidor terá de revalidar antes de qualquer efeito
    /// material que possa produzir um receptor.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn ativar_emissoes_ustr_sem_candidato(&mut self)->Result<Option<usize>,ErroMotor>{
        if self.emissoes_ustr_pendentes.is_empty(){return Ok(None);}
        let xs=self.receptores_possiveis_emissoes_ustr()?;
        if xs.len()!=self.emissoes_ustr_pendentes.len()||xs.iter().any(|(_,_,v)|!v.is_empty()){return Ok(None);}
        let n=self.emissoes_ustr_pendentes.len();
        self.emissoes_ustr_ativas_sem_candidato.append(&mut self.emissoes_ustr_pendentes);
        Ok(Some(n))
    }
    /// S405: resolver o primeiro fim de IDA de uma procura,
    /// mesmo com trilhos concorrentes, SOMENTE se a ida de
    /// todas as outras partidas não pode completar antes do
    /// teto e nenhum filho de soma concorrente surge antes
    /// do teto. O pacote alvo é real, já emitido, e cada um
    /// de seus irmãos expirou/foi impedido ou tem fim anterior
    /// ou simultâneo provado. Revalidar os crivos locais dos
    /// pacotes e a matéria; não publicar ausência de retorno,
    /// não criar Uint, não consumir eventos de trilho.
    #[cfg(feature="certificacao-numerica")]
    fn expirar_primeira_ida_com_concorrentes(&mut self)->Result<Option<((u64,Sinal),usize)>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.bloqueado||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||
            !self.horizonte_causal_ativo||self.entrada_instrumental_usada||self.fontes_sessao_fechada.is_none()||
            self.tem_dispersao_pendente()||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.emissoes_ustr_pendentes.is_empty()||self.emissoes_ustr_ativas_sem_candidato.is_empty()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return Ok(None);}
        let xs=self.limites_ida_partidas_gate().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if xs.values().any(|x|x.ida_resolvida){return Ok(None);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let mut candidatas=vec![];
        for (&k,x) in &xs{
            if !x.estados.iter().all(|(_,e)|matches!(e,EstadoPedidoProcura::Disponivel|EstadoPedidoProcura::Expirado|EstadoPedidoProcura::Impedido)){continue;}
            let mut fins=self.emissoes_ustr_ativas_sem_candidato.iter().filter(|e|(e.pedido.fonte.ustr,e.pedido.sinal)==k).map(|e|e.fim_disponibilidade);
            let Some(mut fim)=fins.next()else{continue;};let mut certo=true;
            for t in fins{
                match o.ordem_tempos(t,fim).map_err(ErroMotor::Intervalo)?{
                    OrdemProvada::Antes|OrdemProvada::MesmoQuantum=>{},
                    OrdemProvada::Depois=>fim=t,
                    OrdemProvada::Indeterminada=>{certo=false;break;}
                }
            }
            if !certo{continue;}
            let li=o.limites(fim).map_err(ErroMotor::OndaIntervalar)?;
            // Limite estrito de todas as OUTRAS partidas; nenhuma
            // delas pode concluir sem resposta antes deste fim.
            if li.minimo!=x.limite_inferior_ausencia||li.maximo!=x.cota_superior_ida||
                xs.iter().any(|(a,v)|*a!=k&&v.limite_inferior_ausencia<=li.maximo){continue;}
            candidatas.push((k,fim,li));
        }
        if candidatas.len()!=1{return Ok(None);}
        let (k,fim,li)=candidatas[0];
        if li.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo)){return Ok(None);}
        let conc=o.concorrentes_independentes_do_fim(p,fim,|s,u|{
            match g.autoriza(u,s){
                Ok(false)=>true,
                Ok(true)=>xs.get(&(u,s)).is_some_and(|v|(u,s)!=k&&v.limite_inferior_ausencia>li.maximo),
                Err(_)=>false
            }
        }).map_err(ErroMotor::OndaIntervalar)?;
        let Some((somas,terminais))=conc else{
            println!("S405 fim de ida ainda disputa efeito causal antes do teto {li:?}");return Ok(None);
        };
        let indices=self.preparar_expiracoes_ustr(&[fim],li.maximo)?;
        if indices.is_empty()||self.emissoes_ustr_ativas_sem_candidato.iter().enumerate().any(|(i,e)|(e.pedido.fonte.ustr,e.pedido.sinal)==k&&!indices.contains(&i)){return Ok(None);}
        let n=indices.len();
        let mut ultimos=vec![];
        for i in indices.into_iter().rev(){
            let e=self.emissoes_ustr_ativas_sem_candidato.remove(i);
            ultimos.push(e.fim_disponibilidade);
            self.emissoes_ustr_expiradas_sem_receptor.push(e);
        }
        if self.ultimo_intervalar.is_none_or(|t|t<li.maximo){self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=ultimos;}
        else if self.ultimo_intervalar==Some(li.maximo){self.ultimo_lote_intervalar.extend(ultimos);}
        println!("S405 PRIMEIRA IDA FISICAMENTE RESOLVIDA: partida={k:?}, fim={fim:?}, limites={li:?}, {n} pacotes expirados, {somas} somas/{terminais} terminais concorrentes preservados; retorno ainda NÃO concluído");
        Ok(Some((k,n)))
    }

    /// S401: expiração como fronteira física autônoma.
    /// Selecionar apenas o primeiro fim provado (empates no
    /// mesmo quantum preservados), antes de TODA a fila e do
    /// próximo evento material/exato. O crivo local continua
    /// obrigatório. A marca expirada permanece no inventário
    /// com seu próprio tempo dependente; não é fechamento de
    /// busca nem escolha de prazo ou quantum.
    #[cfg(feature="certificacao-numerica")]
    fn expirar_ustr_antes_fronteira(&mut self)->Result<Option<usize>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.emissoes_ustr_ativas_sem_candidato.is_empty()||self.bloqueado||self.uints.quantidade()!=0||
            !self.emissoes_ustr_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||
            !self.terminais_pendentes.is_empty()||self.tem_dispersao_pendente()||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional){return Ok(None);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let mut fim=self.emissoes_ustr_ativas_sem_candidato[0].fim_disponibilidade;
        for e in &self.emissoes_ustr_ativas_sem_candidato{
            match o.ordem_tempos(e.fim_disponibilidade,fim).map_err(ErroMotor::Intervalo)?{
                OrdemProvada::Antes=>fim=e.fim_disponibilidade,
                OrdemProvada::Depois|OrdemProvada::MesmoQuantum=>{},
                OrdemProvada::Indeterminada=>return Ok(None),
            }
        }
        let li=o.limites(fim).map_err(ErroMotor::OndaIntervalar)?;
        if li.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|t|t>li.maximo)||
            self.agenda.proximo().is_some_and(|t|t<=li.maximo)||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty()||r.proxima_fronteira().is_some_and(|t|t<=li.maximo))||
            !o.fila_estritamente_posterior(fim).map_err(ErroMotor::OndaIntervalar)?{return Ok(None);}
        if std::env::var_os("V21_AVANCAR_JANELA_GATE").is_some()&&
            self.janelas_resposta_gate.values().any(|j|o.ordem_tempos(fim,j.fim_resposta).map_or(true,|v|v!=OrdemProvada::Antes)){return Ok(None);}
        let indices=self.preparar_expiracoes_ustr(&[fim],li.maximo)?;
        if indices.is_empty(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let n=indices.len();let mut ultimos=vec![];
        for i in indices.into_iter().rev(){
            let e=self.emissoes_ustr_ativas_sem_candidato.remove(i);
            ultimos.push(e.fim_disponibilidade);
            self.emissoes_ustr_expiradas_sem_receptor.push(e);
        }
        if self.ultimo_intervalar.is_none_or(|t|t<li.maximo){self.ultimo_intervalar=Some(li.maximo);self.ultimo_lote_intervalar=ultimos;}
        else if self.ultimo_intervalar==Some(li.maximo){self.ultimo_lote_intervalar.extend(ultimos);}
        println!("S401 EXPIRAÇÃO FÍSICA EFETIVA: {n} pacotes, fim={fim:?}, limites={li:?}; nenhuma conclusão da procura");
        Ok(Some(n))
    }

    /// Antes de processar lote dependente neste estágio sem
    /// crescimento de corpos Uint, comprovar que os pacotes
    /// ativos não encontram soma material no estado corrente.
    /// Se nenhuma candidata, só expirar quando o fim físico
    /// é demonstravelmente anterior/simultâneo a TODO o lote.
    /// Não avança o relógio nem encerra procura; a expiração
    /// retém seu próprio TempoDependente no inventário.
    #[cfg(feature="certificacao-numerica")]
    fn preparar_expiracoes_ustr(&self,tempos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],max:Instante)->Result<Vec<usize>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use crate::espaco::influencia::Caixa;
        let mut out=vec![];
        if self.emissoes_ustr_ativas_sem_candidato.is_empty(){return Ok(out);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        // Este estágio não contém eventos de publicação de
        // Uint. O motor exato e a constituição permanecem
        // bloqueados enquanto pacote ativo; não pressupor
        // estabilidade através de fronteira material.
        if self.proximo_instante().is_some_and(|t|t<=max)||self.regional.as_ref().ok_or(ErroMotor::CrescimentoJaInstalado)?.1.proxima_fronteira().is_some_and(|t|t<=max){return Err(ErroMotor::DispersaoPendente);}
        for (i,e) in self.emissoes_ustr_ativas_sem_candidato.iter().enumerate(){
            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&e.forma,e.pedido.fonte.prolongamento).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let (a,b)=disco.caixa_faces_exteriores().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            let c=Caixa::nova(a,b).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            if !self.uints.somas_possiveis_na_caixa(c,RAIO_OPERACIONAL_PM,max).map_err(ErroMotor::Uint)?.is_empty(){return Err(ErroMotor::DispersaoPendente);}
            let mut expira=!tempos.is_empty();
            for &t in tempos{
                let ordem=o.ordem_tempos(e.fim_disponibilidade,t).map_err(ErroMotor::Intervalo)?;
                if !matches!(ordem,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){expira=false;}
            }
            if expira{out.push(i);}
        }
        Ok(out)
    }

    /// S276: admitir apenas base de captação comprovada em toda
    /// região de receptores, não transformar o testemunho superior
    /// em instante real. Não misturar estados de trilhos exatos
    /// e dependentes para o mesmo Motor inicial.
    pub(super) fn admitir_captacao_com_limites(&mut self,c:super::captacao_disco_ril::CaptacaoInicialComLimites)->Result<(),ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::BaseTemporal;
        if self.bloqueado||!self.horizonte_causal_ativo||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||!self.captacoes_iniciais.is_empty()||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let p=self.dispersoes_pendentes.iter().find(|p|p.encontro.upro==c.upro&&p.disco==Some(c.emissao)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let sinal=p.sinal;
        for x in &c.recepcoes{if x.soma.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|a|x.soma.minimo<=a){return Err(ErroMotor::CaptacaoInicialInconsistente);}}
        let mut n=self.proxima_base;
        let onda=self.onda_intervalar.get_or_insert_with(super::ustr_onda_trilhos::OndaDependenteCandidata::nova);
        for w in c.recepcoes{
            let base=BaseTemporal(n);n=n.checked_add(1).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            onda.entrada(base,w.soma,w.ustr,sinal).map_err(ErroMotor::OndaIntervalar)?;
            self.bases_intervalares.push((base,sinal,c.emissao,w));
        }
        self.proxima_base=n;self.dispersoes_pendentes.retain(|p|p.sinal!=sinal);self.limites_pendentes.remove(&sinal);Ok(())
    }
    /// S335: admitir estação dependente de cap analítico por prova
    /// de conjunto de receptores e testemunho de acesso temporal.
    /// A base intervalar retém a identidade da emissão curva.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn admitir_captacao_curva_com_limites(&mut self,sp:SppCurvoPendente,max_caixas:u64,max_fonte:u64,sementes:&[(u64,Vec<crate::adam::pcrt::dispersao::FaceMaterial>)])->Result<bool,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::BaseTemporal;
        if self.bloqueado||!self.horizonte_causal_ativo||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||!self.captacoes_iniciais.is_empty()||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.spp_curvos_pendentes.contains(&sp){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let reg=&self.regional.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?.1;
        if !self.pesquisas_curvas.get(&sp.sinal).is_some_and(|p|p.mesma(sp,max_caixas,max_fonte,sementes)){
            let p=super::captacao_disco_ril::PesquisaCaptacaoCurva::pesquisar(malha,reg,sp,max_caixas,max_fonte,sementes).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
            self.pesquisas_curvas.insert(sp.sinal,p);
        }
        let Some(rs)=self.pesquisas_curvas.get(&sp.sinal).ok_or(ErroMotor::CaptacaoInicialInconsistente)?.confirmar(malha,reg,self.instante()).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?else{return Ok(false);};
        for x in &rs{if x.soma.minimo<=self.instante()||self.ultimo_intervalar.is_some_and(|a|x.soma.minimo<=a){return Err(ErroMotor::CaptacaoInicialInconsistente);}}
        let mut n=self.proxima_base;
        let onda=self.onda_intervalar.get_or_insert_with(super::ustr_onda_trilhos::OndaDependenteCandidata::nova);
        for w in rs{
            let base=BaseTemporal(n);n=n.checked_add(1).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            onda.entrada(base,w.soma,w.ustr,sp.sinal).map_err(ErroMotor::OndaIntervalar)?;
            self.bases_curvas_intervalares.push((base,sp,w));
        }
        self.proxima_base=n;self.spp_curvos_pendentes.retain(|x|*x!=sp);self.pesquisas_curvas.remove(&sp.sinal);Ok(true)
    }
    /// S357: igualdade de atraso só se a mesma geometria emissora,
    /// a mesma estação, a janela útil inteira e TODO o meio
    /// extracelular forem os mesmos. A janela tem limite físico
    /// derivado do raio operacional; não do melhor testemunho.
    #[cfg(feature="certificacao-numerica")]
    fn janela_estavel_captacao(&self,c:crate::espaco::influencia::Caixa,a:Instante,b:Instante,fa:Instante,fb:Instante)->Result<bool,ErroMotor>{
        use crate::adam::pcrt::dispersao::{RAIO_OPERACIONAL_PM,atraso_caracteristico};
        let d=atraso_caracteristico(RAIO_OPERACIONAL_PM*RAIO_OPERACIONAL_PM).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?.ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let aa=a.somar(d).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let bb=b.somar(d).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if aa>=fa.somar(super::parametros::VIDA_MARCA).ok_or(ErroMotor::CaptacaoInicialInconsistente)?||bb>=fb.somar(super::parametros::VIDA_MARCA).ok_or(ErroMotor::CaptacaoInicialInconsistente)?{return Ok(false);}
        let ate=aa.max(bb);
        if self.horizonte_material_verificado(ate).is_none(){return Ok(false);}
        let reg=&self.regional.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?.1;
        let c=c.expandir(RAIO_OPERACIONAL_PM+2).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        reg.material_estavel_em_caixa(c,a.min(b),ate).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn correlacionar_captacoes_estaticas(&mut self)->Result<usize,ErroMotor>{
        if self.bloqueado||!self.horizonte_causal_ativo||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||!self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty(){return Ok(0);}
        let reg=&self.regional.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?.1;
        let mut provas=vec![];let mut candidatos=0;let mut recusados=0;
        for (i,&(x,s,a,ra)) in self.bases_intervalares.iter().enumerate(){
            for &(y,sb,b,rb) in &self.bases_intervalares[i+1..]{
                let (Sinal::Ida(sa),Sinal::Ida(sb))=(s,sb)else{continue;};
                if sa.upro!=sb.upro||sa.ramo!=sb.ramo||a.disco!=b.disco||ra.ustr!=rb.ustr||a.magnitude!=b.magnitude||a.liberado>b.liberado{continue;}
                candidatos+=1;
                let c=a.disco.caixa_exterior().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
                if self.janela_estavel_captacao(c,a.liberado,b.liberado,a.marca_fonte,b.marca_fonte)?{
                    provas.push((x,y,crate::Duracao::de_femtossegundos(b.liberado.femtossegundos()-a.liberado.femtossegundos())));
                }else{recusados+=1;}
            }
        }
        for (i,&(x,a,ra)) in self.bases_curvas_intervalares.iter().enumerate(){
            for &(y,b,rb) in &self.bases_curvas_intervalares[i+1..]{
                let(e,f)=(a.encontro,b.encontro);
                if e.upro!=f.upro||e.peca!=f.peca||e.pose_em!=f.pose_em||e.elapsed!=f.elapsed||e.incidencia.magnitude!=f.incidencia.magnitude||ra.ustr!=rb.ustr||e.instante>f.instante{continue;}
                candidatos+=1;
                let c=reg.caixa_face_curva(e).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
                if self.janela_estavel_captacao(c,e.instante,f.instante,e.incidencia.fonte,f.incidencia.fonte)?{
                    provas.push((x,y,crate::Duracao::de_femtossegundos(f.instante.femtossegundos()-e.instante.femtossegundos())));
                }else{recusados+=1;}
            }
        }
        let o=self.onda_intervalar.as_mut().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let mut n=0;
        for(a,b,d)in provas{if o.correlacionar(a,b,d).map_err(ErroMotor::OndaIntervalar)?{
            println!("S357 igualdade física de atraso: {:?} -> {:?}, deslocamento {}fs",a,b,d.femtossegundos());n+=1;
        }}
        if !self.ultimo_lote_intervalar.is_empty(){
            let mut max=None;for &t in &self.ultimo_lote_intervalar{
                let v=o.limites(t).map_err(ErroMotor::OndaIntervalar)?.maximo;
                max=Some(max.map_or(v,|a:Instante|a.max(v)));
            }self.ultimo_intervalar=max;
        }
        println!("S357 pares de mesma fonte/pose/estação: {candidatos}, estabilidade não provada: {recusados}, novas correlações: {n}");
        Ok(n)
    }
    /// S279: refinar apenas a base cujo efeito ficou indeterminado.
    /// A prova integral usa a matéria histórica real da MESMA
    /// emissão. Todos descendentes retêm a mesma base, portanto
    /// recebem o refino sem fabricar timestamps ou repetir ondas.
    pub(super) fn refinar_bases_exatas(&mut self,ids:&[crate::adam::pcrt::intervalo_causal::BaseTemporal])->Result<usize,ErroMotor>{
        self.refinar_bases_com_orcamento(ids,None)
    }
    /// Um estágio incompleto é apenas uma prova de novos limites.
    /// O chamador volta à agenda antes de exigir precisão adicional.
    pub(super) fn refinar_bases_com_orcamento(&mut self,ids:&[crate::adam::pcrt::intervalo_causal::BaseTemporal],orcamento:Option<u64>)->Result<usize,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,IntervaloInstante};
        use super::captacao_disco_ril::PesquisaCaptacaoInicial;
        if self.bloqueado||self.uints.quantidade()!=0||self.regional.is_none(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let mut sinais=std::collections::BTreeSet::new();let mut n=0;
        for &id in ids{
            if orcamento.is_some()&&n>0{break;}
            if orcamento.is_some(){
                let t=TempoDependente{base:id,atraso:crate::Duracao::de_femtossegundos(0)};
                let i=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?.limites(t).map_err(ErroMotor::OndaIntervalar)?;
                println!("S357 refinar base {:?}, orçamento {:?}, intervalo {:?}",id,orcamento,i);
            }
            #[cfg(feature="certificacao-numerica")]
            if let Some(&(_,sp,_))=self.bases_curvas_intervalares.iter().find(|x|x.0==id){
                if !sinais.insert(sp.sinal){continue;}
                let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                let reg=&self.regional.as_ref().unwrap().1;
                let sementes=self.bases_curvas_intervalares.iter().filter(|x|x.1==sp).map(|x|(x.2.ustr,vec![x.2.testemunho.recepcao.receptor])).collect::<Vec<_>>();
                let Some(rs)=super::captacao_disco_ril::confirmar_curvos_com_limites(malha,reg,sp,self.instante(),orcamento.unwrap_or(100_000),if orcamento.is_some(){3000}else{100_000},&sementes).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?else{continue;};
                let o=self.onda_intervalar.as_mut().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                for &(base,sp0,w) in &self.bases_curvas_intervalares{
                    if sp0!=sp{continue;}
                    let novo=rs.iter().find(|x|x.ustr==w.ustr).ok_or(ErroMotor::CaptacaoInicialInconsistente)?.soma;
                    let atual=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).map_err(ErroMotor::OndaIntervalar)?;
                    let lo=atual.minimo.max(novo.minimo);let hi=atual.maximo.min(novo.maximo);
                    if lo>hi{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                    if lo>atual.minimo||hi<atual.maximo{
                        o.refinar(base,IntervaloInstante::novo(lo,hi).map_err(ErroMotor::Intervalo)?).map_err(ErroMotor::OndaIntervalar)?;
                        if lo==hi{self.refinos_intervalares.push((base,atual,lo));}n+=1;
                    }
                }
                continue;
            }
            let &(_,s,disco,_)=self.bases_intervalares.iter().find(|x|x.0==id).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            let i=o.limites(TempoDependente{base:id,atraso:crate::Duracao::de_femtossegundos(0)}).map_err(ErroMotor::OndaIntervalar)?;
            if i.minimo==i.maximo||!sinais.insert(s){continue;}
            let Sinal::Ida(ida)=s else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
            let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            let mapa=self.regional.as_ref().unwrap().1.mapa();
            let p=match orcamento{
                Some(q)=>PesquisaCaptacaoInicial::pesquisar_orcamento(malha,mapa,disco,ida.upro,q),
                None=>PesquisaCaptacaoInicial::pesquisar(malha,mapa,disco,ida.upro,(5_000_000,5_000_000)),
            }.map_err(ErroMotor::CertificarCaptacao)?;
            // S353: o refinamento também não pode esquecer a
            // matéria mista. Revalidar a trajetória temporal
            // pelo mesmo mapa antes de estreitar a base.
            #[cfg(feature="certificacao-numerica")]
            let rs={
                let Some(c)=p.confirmar_limites_misto(malha,&self.regional.as_ref().unwrap().1,self.instante()).map_err(ErroMotor::CertificarCaptacao)?else{continue;};
                if c.emissao!=disco||c.upro!=ida.upro{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                c.recepcoes.into_iter().map(|x|(x.ustr,x.soma)).collect::<Vec<_>>()
            };
            #[cfg(not(feature="certificacao-numerica"))]
            let rs={
                let Some(c)=p.confirmar(malha,mapa,self.instante()).map_err(ErroMotor::CertificarCaptacao)?else{continue;};
                if c.emissao()!=disco||c.upro()!=ida.upro{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                c.recepcoes().iter().map(|x|(x.ustr,IntervaloInstante{minimo:x.soma_em,maximo:x.soma_em})).collect::<Vec<_>>()
            };
            let o=self.onda_intervalar.as_mut().unwrap();
            for &(base,s0,d,w) in &self.bases_intervalares{
                if s0!=s||d!=disco{continue;}
                let novo=rs.iter().find(|x|x.0==w.ustr).ok_or(ErroMotor::CaptacaoInicialInconsistente)?.1;
                let atual=o.limites(TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)}).map_err(ErroMotor::OndaIntervalar)?;
                let lo=atual.minimo.max(novo.minimo);let hi=atual.maximo.min(novo.maximo);
                if lo>hi{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                if lo>atual.minimo||hi<atual.maximo{
                    o.refinar(base,IntervaloInstante::novo(lo,hi).map_err(ErroMotor::Intervalo)?).map_err(ErroMotor::OndaIntervalar)?;
                    if lo==hi{self.refinos_intervalares.push((base,atual,lo));}n+=1;
                }
            }
        }
        if !self.ultimo_lote_intervalar.is_empty(){
            let o=self.onda_intervalar.as_ref().unwrap();let mut max=None;
            for &t in &self.ultimo_lote_intervalar{
                let v=o.limites(t).map_err(ErroMotor::OndaIntervalar)?.maximo;
                max=Some(max.map_or(v,|a:Instante|a.max(v)));
            }self.ultimo_intervalar=max;
        }
        Ok(n)
    }
    pub(super) fn bases_para_refinar(&self)->Result<Vec<crate::adam::pcrt::intervalo_causal::BaseTemporal>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::ProximoDependente;
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let mut b=self.bases_gate_refino.iter().copied().collect::<std::collections::BTreeSet<_>>();
        if self.ultimo_intervalar.is_some_and(|a|self.agenda.proximo().is_some_and(|t|t<=a)){
            for &t in &self.ultimo_lote_intervalar{let i=o.limites(t).map_err(ErroMotor::OndaIntervalar)?;if i.minimo<i.maximo{b.insert(t.base);}}
        }else{
            match o.proximo().map_err(ErroMotor::OndaIntervalar)?{
                ProximoDependente::Refinar(ids)=>b.extend(ids),
                ProximoDependente::LoteProvado(es)=>for e in es{let i=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;if i.minimo<i.maximo{b.insert(e.tempo.base);}},
                ProximoDependente::Vazia=>{}
            }
        }
        Ok(b.into_iter().collect())
    }
    /// Oferecer o próximo lote de efeitos físicos dependentes só
    /// quando ele antecede TODOS eventos exatos e efeitos pendentes.
    /// Se qualquer terminal surgir, preservar e parar: dispersão
    /// extrarrede e matéria móvel precisam de prova própria.
    pub(super) fn processar_lote_intervalar(&mut self)->Result<Option<LoteIntervalar>,ErroMotor>{
        self.processar_lote_intervalar_impl(false,false,false)
    }
    /// S390: retirar da fila os pedidos de terminais cuja
    /// partida já foi inibida, sob horizonte material/exato
    /// estrito. Guardar máscara das pontas por sinal/estação
    /// com tempo reconstruível da primeira visita. Não dizer
    /// que esses eventos futuros já ocorreram, não mover o relógio.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn compactar_terminais_gate(&mut self)->Result<(usize,usize),ErroMotor>{
        if self.bloqueado||self.gate_ril.is_none()||self.prefixo_gate.is_none()||self.uints.quantidade()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty()||!self.emissoes_ustr_pendentes.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        let reg=&self.regional.as_ref().ok_or(ErroMotor::CrescimentoJaInstalado)?.1;
        let limite=self.proximo_instante().into_iter().chain(reg.proxima_fronteira()).min().ok_or(ErroMotor::RefinoIntervalarPendente)?;
        let g=self.gate_ril.as_ref().unwrap();let o=self.onda_intervalar.as_mut().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let (ms,r)=o.compactar_inibidos(limite,&self.terminais_gate_abreviados,|s,u|g.autoriza(u,s).map(|v|!v)
            .map_err(|_|super::ustr_onda_trilhos::ErroOndaDependente::Agenda(crate::adam::pcrt::intervalo_causal::ErroIntervalo::Causalidade))).map_err(ErroMotor::OndaIntervalar)?;
        let n=ms.values().map(|v|v.count_ones() as usize).sum::<usize>();
        for (k,v) in ms{*self.terminais_gate_abreviados.entry(k).or_default()|=v;}
        Ok((n,r))
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn terminal_inibido_abreviado(&self,sinal:Sinal,fonte:PontaRef)->Option<TerminalIntervalarPendente>{
        if fonte.prolongamento>=14||self.terminais_gate_abreviados.get(&(sinal,fonte.ustr)).is_none_or(|m|m&(1<<fonte.prolongamento)==0){return None;}
        if self.gate_ril.as_ref()?.autoriza(fonte.ustr,sinal).ok()?{return None;}
        let m=self.registros_intervalares_estacao.get(&fonte.ustr)?.iter().find(|x|x.sinal==sinal)?;
        let p=self.ustrs.plano_regional()?;let o=self.onda_intervalar.as_ref()?;
        let tempo=m.tempo.somar(p.trilho(fonte).ok()?.duracao).ok()?;
        Some(TerminalIntervalarPendente{fonte,sinal,tempo,limites:o.limites(tempo).ok()?})
    }

    /// S383: caminho do gate dependente. Um prefixo sem ordem
    /// total só pode ser consumido quando TODAS as partidas e
    /// saídas nele forem comprovadamente não liberadoras.
    pub(super) fn processar_lote_intervalar_gate(&mut self)->Result<Option<LoteIntervalar>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::ProximoDependente;
        #[cfg(feature="certificacao-numerica")]
        if !self.emissoes_ustr_pendentes.is_empty(){return Err(ErroMotor::DispersaoPendente);}

        if self.gate_ril.is_none()||!self.terminais_intervalares.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        #[cfg(feature="certificacao-numerica")]
        if self.corte_prefixo_terminal.is_some()&&std::env::var_os("V21_AVANCAR_JANELA_GATE").is_some(){
            self.atualizar_janelas_resposta_gate()?;
        }
        let Some(o)=self.onda_intervalar.as_ref()else{return Ok(None);};
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if matches!(o.proximo().map_err(ErroMotor::OndaIntervalar)?,ProximoDependente::Refinar(_)){
            if o.prefixo_chaves_separadas(p,true).map_err(ErroMotor::OndaIntervalar)?.is_some(){
                return self.processar_lote_intervalar_impl(true,true,false);
            }
            return self.processar_lote_intervalar_impl(true,false,false);
        }
        self.processar_lote_intervalar_impl(false,false,false)
    }
    /// S362: prefixo dos trilhos com pedidos extracelulares preservados.
    /// Sem Uint, nenhum pedido pode afetar uma estação pela dispersão
    /// (escopo autorizado). Não resolver a dispersão, não avançar
    /// relógio exato e não admitir outra constituição enquanto houver
    /// pedido pendente. Parar no primeiro ponto em que uma estação
    /// possa ter relações interorigem, mesmo antes de verificar RIL.
    pub(super) fn observar_trilhos_com_terminais_retidos(&mut self)->Result<Option<LoteIntervalar>,ErroMotor>{
        if self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)
            ||self.entrada_instrumental_usada||self.fontes_sessao_fechada.is_none()
            ||self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()
            ||!self.terminais_pendentes.is_empty()||self.terminais_intervalares.is_empty(){
            return Err(ErroMotor::DispersaoPendente);
        }
        for ms in self.registros_intervalares_estacao.values(){
            if let Some(m)=ms.first(){if ms.iter().any(|x|x.marca.id.origem!=m.marca.id.origem){
                return Err(ErroMotor::DispersaoPendente);
            }}
        }
        if self.registros_estacao.values().next().is_some(){return Err(ErroMotor::DispersaoPendente);}
        self.processar_lote_intervalar_impl(true,false,false)
    }
    /// S364: consulta causal sem publicação de um possível grupo
    /// interorigem antes de escolher a ordem global irrelevante.
    /// O outro soma só recebe uma origem, nenhum filho ou evento
    /// material pode chegar antes do teto, nenhum terminal tem
    /// receptor atual. A chegada local é inevitável nesse prefixo,
    /// mas a constituição e os pedidos continuam suspensos.
    pub(super) fn testemunhar_prefixo_interorigem(&self)->Result<Option<(MarcaEstacaoIntervalar,Vec<crate::adam::pcrt::intervalo_causal::MarcaIntervalar>,crate::adam::pcrt::intervalo_causal::GruposCorrelacionados)>,ErroMotor>{
        use crate::adam::pcrt::{grupos_locais::BordaJanelaFonte,intervalo_causal::{MarcaIntervalar,provar_grupos_correlacionados}};
        use super::ustr_onda_trilhos::EfeitoOnda;
        if self.bloqueado||!self.horizonte_causal_ativo||self.uints.quantidade()!=0||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)||
            self.entrada_instrumental_usada||self.fontes_sessao_fechada.is_none()||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||self.terminais_intervalares.is_empty()||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty())||!self.registros_estacao.is_empty(){return Ok(None);}
        for ms in self.registros_intervalares_estacao.values(){
            if let Some(m)=ms.first(){if ms.iter().any(|x|x.marca.id.origem!=m.marca.id.origem){return Ok(None);}}
        }
        let Some(o)=self.onda_intervalar.as_ref()else{return Ok(None);};
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let Some((l,teto))=o.prefixo_somas_separadas(p).map_err(ErroMotor::OndaIntervalar)?else{return Ok(None);};
        if self.agenda.proximo().is_some_and(|x|x<=teto){return Ok(None);}
        let mut candidato=None;
        for e in l{
            let EfeitoOnda::Soma(ustr)=e.efeito.efeito else{return Ok(None);};
            let sinal=e.efeito.sinal;
            let d=self.sinais.dados(sinal).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
            let chegou=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;
            if chegou.minimo<=self.instante()||d.fonte>chegou.minimo{return Ok(None);}
            let ms=self.registros_intervalares_estacao.get(&ustr).map(|v|v.iter().map(|x|(x.marca,x.tempo)).collect::<Vec<_>>()).unwrap_or_default();
            if ms.iter().any(|(x,_)|x.id==d.id){return Ok(None);}
            if !ms.iter().any(|(x,_)|x.id.origem!=d.id.origem){continue;}
            // Mais de uma estação com potencial constitutivo no
            // prefixo não satisfaz a hipótese deste testemunho.
            if candidato.is_some(){return Ok(None);}
            let centro=p.material().snapshot().centro(ustr).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            let marca=MarcaIntervalar{id:d.id,fonte:d.fonte,magnitude:d.magnitude,chegou};
            let m=MarcaEstacaoIntervalar{ustr,centro,sinal,marca,tempo:e.tempo};
            let mut ms=ms;ms.push((marca,e.tempo));
            let g=provar_grupos_correlacionados(&ms,e.tempo,BordaJanelaFonte::AteLimite,
                |a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).map_err(ErroMotor::Intervalo)?;
            candidato=Some((m,ms.into_iter().map(|x|x.0).collect(),g));
        }
        Ok(candidato)
    }
    /// S365: verificar a ausência de relação constitutivamente
    /// elegível no lugar e instante de CADA chegada anterior.
    /// A presença de duas origens não implica célula RIL. Fora
    /// dos dois campos inscritos não há célula para constituir.
    fn grupo_ril_inelegivel(&self,centro:crate::Voxel,ms:&[(crate::adam::pcrt::intervalo_causal::MarcaIntervalar,crate::adam::pcrt::intervalo_causal::TempoDependente)],agora:crate::adam::pcrt::intervalo_causal::TempoDependente,
        c:&super::ril_configuracao::ConfiguracaoRilCandidata,esc:&super::ril_campo::EscalasRil)->Result<bool,ErroMotor>{
        use crate::adam::{transducao::transdutor_candidato::UtrdAuditiva,pcrt::{grupos_locais::BordaJanelaFonte,intervalo_causal::{provar_grupos_correlacionados,GruposCorrelacionados,projetar_grupos_de_fontes}}};
        if ms.first().is_none_or(|(a,_)|ms.iter().all(|(m,_)|m.id.origem==a.id.origem)){return Ok(true);}
        let mut celulas=vec![];
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            if let Some(cel)=c.campo(lado).localizar(centro).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?{celulas.push(cel);}
        }
        if celulas.is_empty(){return Ok(true);}
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let g=provar_grupos_correlacionados(ms,agora,BordaJanelaFonte::AteLimite,|a,b|o.ordem_tempos(a,b),|t|o.limites_tempos(t)).map_err(ErroMotor::Intervalo)?;
        let GruposCorrelacionados::Provados(gs)=g else{return Ok(false);};
        let bruto=ms.iter().map(|x|x.0).collect::<Vec<_>>();
        for cel in celulas{
            let compat=projetar_grupos_de_fontes(&bruto,&gs,cel,esc).map_err(ErroMotor::Intervalo)?;
            if compat.iter().any(|g|!g.is_empty()){println!("S365 grupo elegível não consumido no prefixo: centro={:?}, cel={:?}, tempo={:?}, relações={:?}",centro,cel,agora,compat);return Ok(false);}
        }
        Ok(true)
    }
    pub(super) fn observar_trilhos_ril_inelegiveis(&mut self,c:&super::ril_configuracao::ConfiguracaoRilCandidata,esc:&super::ril_campo::EscalasRil)->Result<Option<LoteIntervalar>,ErroMotor>{
        use crate::adam::pcrt::intervalo_causal::{ProximoDependente,MarcaIntervalar};
        use super::ustr_onda_trilhos::EfeitoOnda;
        if self.bloqueado||!self.horizonte_causal_ativo||self.uints.quantidade()!=0||
            self.escopo_dispersao_ustr!=Some(EscopoDispersaoUstr::RedeRepresentacional)||
            self.entrada_instrumental_usada||self.fontes_sessao_fechada.is_none()||
            self.ustrs.quantidade_estados_ativos()!=0||self.tem_dispersao_pendente()||
            !self.terminais_pendentes.is_empty()||self.terminais_intervalares.is_empty()||
            self.regional.as_ref().is_none_or(|(_,r)|!r.pendentes().is_empty())||!self.registros_estacao.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        for ms in self.registros_intervalares_estacao.values(){
            if ms.first().is_none_or(|a|ms.iter().all(|m|m.marca.id.origem==a.marca.id.origem)){continue;}
            let bruto=ms.iter().map(|x|(x.marca,x.tempo)).collect::<Vec<_>>();
            for m in ms{if !self.grupo_ril_inelegivel(m.centro,&bruto,m.tempo,c,esc)?{return Err(ErroMotor::DispersaoPendente);}}
        }
        let o=self.onda_intervalar.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if matches!(o.proximo().map_err(ErroMotor::OndaIntervalar)?,ProximoDependente::Refinar(_)){
            if let Some((l,teto))=o.prefixo_chaves_separadas(p,true).map_err(ErroMotor::OndaIntervalar)?{
                if self.agenda.proximo().is_some_and(|t|t<=teto){return Err(ErroMotor::RefinoIntervalarPendente);}
                // Reunir TODAS as visitas novas da mesma estação,
                // não provar cada uma isolada das demais.
                let mut novas=BTreeMap::<u64,Vec<_>>::new();let mut duplicatas=0;
                for e in &l{
                    let EfeitoOnda::Soma(ustr)=e.efeito.efeito else{continue;};
                    if o.visita_confirmada(e.efeito.sinal,ustr){duplicatas+=1;continue;}
                    let d=self.sinais.dados(e.efeito.sinal).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
                    let chegou=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;
                    novas.entry(ustr).or_default().push((MarcaIntervalar{id:d.id,fonte:d.fonte,magnitude:d.magnitude,chegou},e.tempo));
                }
                for (ustr,ns) in &novas{
                    let centro=p.material().snapshot().centro(*ustr).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                    let mut ms=self.registros_intervalares_estacao.get(ustr).map(|v|v.iter().map(|x|(x.marca,x.tempo)).collect::<Vec<_>>()).unwrap_or_default();
                    ms.extend_from_slice(ns);
                    for (_,t) in ns{if !self.grupo_ril_inelegivel(centro,&ms,*t,c,esc)?{return Err(ErroMotor::DispersaoPendente);}}
                    if ns.len()>1{println!("S366 {} sinais novos no mesmo soma {}, inelegíveis mesmo sem ordem global",ns.len(),ustr);}
                }
                if duplicatas>0{println!("S366 {duplicatas} visitas redundantes com precedência já provada");}
                println!("S365 componente demonstrado inelegível: {} efeitos, teto={:?}",l.len(),teto);
                return self.processar_lote_intervalar_impl(true,true,false);
            }
        }
        self.processar_lote_intervalar_impl(true,false,false)
    }
    fn processar_lote_intervalar_impl(&mut self,reter_terminais:bool,somas_inelegiveis:bool,prova_broto:bool)->Result<Option<LoteIntervalar>,ErroMotor>{
        #[cfg(feature="certificacao-numerica")] if !self.brotos_em_curso.vazio()&&!prova_broto{return Err(ErroMotor::FronteiraProcuraPendente);}
        use crate::adam::pcrt::intervalo_causal::{ProximoDependente,MarcaIntervalar};
        use super::ustr_onda_trilhos::{EfeitoOnda,PassoDependente};
        #[cfg(feature="certificacao-numerica")]
        if !self.emissoes_ustr_pendentes.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        // S383: não avançar após um terminal AUTORIZADO não
        // resolvido, nem no modo de observação de prefixo.
        if self.gate_ril.is_some()&&!self.terminais_intervalares.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        if self.bloqueado||self.uints.quantidade()!=0||!self.terminais_pendentes.is_empty()||(!reter_terminais&&!self.terminais_intervalares.is_empty())||self.regional.as_ref().is_some_and(|(_,r)|!r.pendentes().is_empty()){return Err(ErroMotor::DispersaoPendente);}
        let Some(o)=self.onda_intervalar.as_ref()else{return Ok(None);};
        use crate::adam::pcrt::intervalo_causal::{EventoDependente,TempoDependente};
        use super::ustr_onda_trilhos::EfeitoDependente;
        let certificado:Option<(u64,Sinal,TempoDependente,Vec<EventoDependente<EfeitoDependente>>)>={
            #[cfg(feature="certificacao-numerica")]
            {
                if let (Some(r),Some(g))=(self.prefixo_gate,self.gate_ril.as_ref()){
                    if !g.decisoes.values().any(|&v|v)&&!self.tem_dispersao_pendente(){
                        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                        if let Some((l,conc))=o.lote_gatilho_certificado(p,r.mediadora,r.gatilho,r.corte).map_err(ErroMotor::OndaIntervalar)?{
                            let mut ok=true;
                            for e in &conc{
                                if let EfeitoOnda::Ponta(pr)=e.efeito.efeito{
                                    if g.autoriza(pr.ustr,e.efeito.sinal)?{ok=false;break;}
                                }
                            }
                            if ok{println!("S389 fronteira selecionável: {} gatilhos equivalentes, {} efeitos concorrentes preservados",l.len(),conc.len());Some((r.mediadora,r.gatilho,r.corte,l))}else{None}
                        }else{println!("S389 fronteira não certificada como sublote isolável");None}
                    }else{None}
                }else{None}
            }
            #[cfg(not(feature="certificacao-numerica"))]
            {None}
        };
        let (lote,independentes)=if let Some((_,_,_,l))=&certificado{(l.clone(),false)}else{match o.proximo().map_err(ErroMotor::OndaIntervalar)?{
            ProximoDependente::Vazia=>return Ok(None),
            ProximoDependente::Refinar(_) if somas_inelegiveis=>{
                let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                let Some((l,_))=o.prefixo_chaves_separadas(p,true).map_err(ErroMotor::OndaIntervalar)?else{return Err(ErroMotor::RefinoIntervalarPendente);};
                (l,true)
            },
            ProximoDependente::Refinar(_) if reter_terminais=>{
                let Some(l)=o.prefixo_terminais_independentes().map_err(ErroMotor::OndaIntervalar)?else{return Err(ErroMotor::RefinoIntervalarPendente);};
                (l,true)
            },
            ProximoDependente::Refinar(_)=>return Err(ErroMotor::RefinoIntervalarPendente),
            ProximoDependente::LoteProvado(l)=>(l,false),
        }};
        #[cfg(feature="certificacao-numerica")]
        if prova_broto{
            // S507: exclusivamente efeitos de trilho cuja
            // precedência já foi certificada até a matéria
            // efetivamente publicada. Nunca emitir por uma
            // ponta autorizada usando a geometria antiga.
            use crate::adam::pcrt::intervalo_causal::OrdemProvada;
            let gate=self.gate_ril.as_ref().ok_or(ErroMotor::FronteiraProcuraPendente)?;
            if self.ultimo_lote_intervalar.is_empty()||self.brotos_em_curso.vazio(){return Err(ErroMotor::FronteiraProcuraPendente);}
            for e in &lote{
                // O lote diferido não pode antecipar nova ação;
                // comparar a fronteira comum, não índice do broto0.
                for &t in &self.ultimo_lote_intervalar{
                    if !matches!(o.ordem_tempos(e.tempo,t).map_err(ErroMotor::Intervalo)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return Err(ErroMotor::FronteiraProcuraPendente);}
                }
                for (_,b,k) in self.brotos_em_curso.iter(){
                    let t=b.camada(k).ok_or(ErroMotor::FronteiraProcuraPendente)?;
                    let prox=b.camada(k.checked_add(1).ok_or(ErroMotor::FronteiraProcuraPendente)?).ok_or(ErroMotor::FronteiraProcuraPendente)?;
                    if o.ordem_tempos(e.tempo,prox).map_err(ErroMotor::Intervalo)?!=OrdemProvada::Antes{return Err(ErroMotor::FronteiraProcuraPendente);}
                    // Any material-dependent step still has to
                    // prove current shape; only soma/disabled tips.
                    let _=t;
                }
                match e.efeito.efeito{
                    EfeitoOnda::Soma(_)=>{}, // trilhos preservados, centro do soma permanece
                    EfeitoOnda::Ponta(p)=>{if gate.autoriza(p.ustr,e.efeito.sinal)?{return Err(ErroMotor::FronteiraProcuraPendente);}}
                }
            }
        }
        let mut max=None;
        for e in &lote{
            let t=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;
            if t.minimo<=self.instante(){return Err(ErroMotor::RefinoIntervalarPendente);}
            max=Some(max.map_or(t.maximo,|x:Instante|x.max(t.maximo)));
        }
        let max=max.ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        if self.agenda.proximo().is_some_and(|t|t<=max){return Err(ErroMotor::RefinoIntervalarPendente);}
        if self.tem_dispersao_pendente(){self.provar_horizonte_causal(max)?;}
        // S403: não ultrapassar a PRIMEIRA fronteira em que
        // uma demanda poderia concluir sua ida sem resposta.
        // Guardar TODAS as partidas, inclusive as de outras
        // mediadoras. Se falta um terminal do próprio lote
        // de ordem/simultaneidade provada, ele pode ocorrer
        // naquele quantum, mas não um componente incerto
        // capaz de atravessar o fim de disponibilidade.
        #[cfg(feature="certificacao-numerica")]
        if self.corte_prefixo_terminal.is_some()&&std::env::var_os("V21_AVANCAR_JANELA_GATE").is_some(){
            // S410: decisão aprovada. Nenhuma ida isolada
            // autoriza constituição; preservar a primeira
            // fronteira local de resposta de TODAS as
            // partidas efetivas, inclusive novas janelas.
            let mut bloqueios=vec![];
            let g=self.gate_ril.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            for (&k,&sim) in &g.decisoes{
                if !sim||self.janelas_vencidas_sem_resposta.contains_key(&k){continue;}
                let j=self.janelas_resposta_gate.get(&k).ok_or(ErroMotor::FronteiraProcuraPendente)?;
                let li=o.limites(j.fim_resposta).map_err(ErroMotor::OndaIntervalar)?;
                if li.minimo<=max&&lote.iter().any(|e|o.ordem_tempos(e.tempo,j.fim_resposta).map_or(true,|ord|ord!=crate::adam::pcrt::intervalo_causal::OrdemProvada::Antes)){bloqueios.push((k,j.fim_resposta,li));}
            }
            if !bloqueios.is_empty(){
                println!("S410 FRONTEIRA REAL DE RESPOSTA ALCANÇÁVEL: teto={max:?}, janelas={bloqueios:?}; sem consumi-las ou avançar");
                return Err(ErroMotor::FronteiraProcuraPendente);
            }
        }
        #[cfg(feature="certificacao-numerica")]
        if self.corte_prefixo_terminal.is_some()&&std::env::var_os("V21_GUARDAR_FRONTEIRA_PROCURA").is_some()&&
            std::env::var_os("V21_AVANCAR_JANELA_GATE").is_none(){
            if let Some(g)=&self.gate_ril{
                let ks=g.decisoes.iter().filter_map(|(&k,&v)|v.then_some(k)).collect::<std::collections::BTreeSet<_>>();
                let posteriores=o.partidas_com_pedido_posterior(max,&ks).map_err(ErroMotor::OndaIntervalar)?;
                if posteriores!=ks{
                    let xs=self.limites_ida_partidas_gate().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                    if xs.len()!=ks.len(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
                    let mut bloqueios=vec![];
                    for (k,x) in &xs{
                        if posteriores.contains(k){continue;}
                        if x.ida_resolvida||x.limite_inferior_ausencia<=max{
                            let terminal_neste_quantum=!independentes&&!x.ida_resolvida&&lote.iter().any(|e|{
                                let EfeitoOnda::Ponta(pr)=e.efeito.efeito else{return false;};
                                (pr.ustr,e.efeito.sinal)==*k&&x.estados.contains(&(pr.prolongamento,EstadoPedidoProcura::Agendado))
                            });
                            if !terminal_neste_quantum{
                                bloqueios.push((*k,x.limite_inferior_ausencia,x.ida_resolvida));
                            }
                        }
                    }
                    if !bloqueios.is_empty(){
                        println!("S403 FRONTEIRA FÍSICA DE PROCURA PRESERVADA: teto={max:?}, partidas={bloqueios:?}; resolver ida/retorno antes de avançar");
                        return Err(ErroMotor::FronteiraProcuraPendente);
                    }
                }
            }
        }
        #[cfg(feature="certificacao-numerica")]
        let expiracoes_ustr=self.preparar_expiracoes_ustr(&lote.iter().map(|e|e.tempo).collect::<Vec<_>>(),max)?;
        let p=self.ustrs.plano_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        // S383: preparar decisão de cada primeira visita ANTES
        // de consumir lote ou agendar seus filhos. Se a regra
        // depende da ordenação/refino, nenhum efeito é publicado.
        self.bases_gate_refino.clear();
        let mut delta_gate=BTreeMap::new();
        if let Some(g)=&self.gate_ril{
            use crate::adam::pcrt::intervalo_causal::OrdemProvada;
            let mut novas=BTreeMap::<u64,BTreeMap<Sinal,(MarcaIntervalar,crate::adam::pcrt::intervalo_causal::TempoDependente)>>::new();
            let mut refinar=std::collections::BTreeSet::new();let mut terminais_concorrentes=vec![];
            for e in &lote{
                match e.efeito.efeito{
                    EfeitoOnda::Ponta(pr)=>{
                        if independentes&&g.autoriza(pr.ustr,e.efeito.sinal)?{terminais_concorrentes.push(*e);}
                    },
                    EfeitoOnda::Soma(u)=>{
                        if o.visita_confirmada(e.efeito.sinal,u){continue;}
                        let d=self.sinais.dados(e.efeito.sinal).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
                        let chegou=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;
                        let m=MarcaIntervalar{id:d.id,fonte:d.fonte,magnitude:d.magnitude,chegou};
                        let ns=novas.entry(u).or_default();
                        if let Some(old)=ns.get(&e.efeito.sinal){
                            if !matches!(o.ordem_tempos(old.1,e.tempo).map_err(ErroMotor::Intervalo)?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return Err(ErroMotor::RefinoIntervalarPendente);}
                        }else{ns.insert(e.efeito.sinal,(m,e.tempo));}
                    }
                }
            }
            for (u,ns) in novas{
                let centro=p.material().snapshot().centro(u).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                let mut ms=self.registros_intervalares_estacao.get(&u).map(|v|v.iter().map(|x|(x.marca,x.tempo)).collect::<Vec<_>>()).unwrap_or_default();
                ms.extend(ns.values().copied());
                for (s,(m,t)) in ns{
                    if !matches!(s,Sinal::Ida(_)){continue;}
                    let permitidos=match g.autoriza_grupo_intervalar(centro,&ms,t,m.id,o)?{
                        Ok(v)=>v,Err(bs)=>{refinar.extend(bs);continue;}
                    };
                    let sim=permitidos.contains(&m.id);
                    // O consumidor de trilhos diferidos não autoriza
                    // uma nova dispersão após a fronteira publicada.
                    // Deixar a visita original pendente para exame.
                    if prova_broto&&sim{return Err(ErroMotor::FronteiraProcuraPendente);}
                    #[cfg(feature="certificacao-numerica")]
                    if let Some((cu,cs,ct,_))=&certificado{
                        use crate::adam::pcrt::{grupos_locais::{Localidade,BordaJanelaFonte},intervalo_causal::certificar_registro_ril_dependente,busca_constitutiva::InsumosProcuraDependente};
                        if !sim||u!=*cu||s!=*cs||o.ordem_tempos(t,*ct).map_err(ErroMotor::Intervalo)?!=OrdemProvada::MesmoQuantum{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                        let refi=self.demanda_prefixo_gate.as_ref().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                        let mut confere=false;
                        for campo in &g.campos{
                            if campo.localizar(centro).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?!=Some(refi.celula){continue;}
                            let r=certificar_registro_ril_dependente(Localidade::SomaUstr{id:u,voxel:centro},&ms,t,BordaJanelaFonte::AteLimite,campo,&g.escalas,|a,b|o.ordem_tempos(a,b),|a|o.limites_tempos(a)).map_err(ErroMotor::Intervalo)?;
                            let Some(r)=r else{continue;};
                            for idx in 0..r.grupos.len(){
                                let Ok(i)=InsumosProcuraDependente::de_registro(&r,idx)else{continue;};
                                if i.relacoes!=refi.relacoes||i.local!=refi.local||i.marcas.len()!=refi.marcas.len(){continue;}
                                if i.marcas.iter().zip(&refi.marcas).all(|((a,at),(b,bt))|
                                    (a.id,a.fonte,a.magnitude,at)==(b.id,b.fonte,b.magnitude,bt)&&a.chegou.minimo>=b.chegou.minimo&&a.chegou.maximo<=b.chegou.maximo){
                                    confere=true;
                                }
                            }
                        }
                        if !confere{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                    }
                    if sim&&independentes{
                        // S390: a instrução local é invariante
                        // no lote, e a prova de prefixo fechado
                        // exige todos filhos posteriores ao teto.
                        // Nenhum terminal autorizado concorrente
                        // é consumido (ver guarda acima).
                        // Autorizar partida não cria Uint nem
                        // emite no soma. Decisões independentes
                        // podem coexistir sem desempatar clocks.
                        if !somas_inelegiveis{refinar.insert(t.base);continue;}
                    }
                    if g.decisoes.contains_key(&(u,s))||delta_gate.insert((u,s),sim).is_some(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
                }
            }
            if !terminais_concorrentes.is_empty(){
                // S399: a ordem de terminais concorrentes só
                // é irrelevante quando todo efeito representacional
                // é fisicamente impossibilitado neste horizonte:
                // todas partidas anteriores ainda têm pelo menos
                // um filho REAL depois do teto, as novas partidas
                // só têm filhos depois do teto (S366), e nenhum
                // disco tem receptor material possível. Assim não
                // há procura completa capaz de constituir antes
                // do componente; nem escolhemos ordem ou ignoramos
                // os terminais verdadeiros. O consumidor S386
                // continua obrigatório para exposição e emissão.
                let mut independente=false;
                #[cfg(feature="certificacao-numerica")]
                if std::env::var_os("V21_TERMINAIS_GATE_CONCORRENTES").is_some()&&
                    self.prefixo_gate.is_some()&&self.corte_prefixo_terminal.is_some()&&
                    self.horizonte_causal_ativo&&!self.entrada_instrumental_usada&&
                    self.fontes_sessao_fechada.is_some()&&!self.tem_dispersao_pendente()&&
                    self.escopo_dispersao_ustr==Some(EscopoDispersaoUstr::RedeRepresentacional)&&
                    self.ustrs.quantidade_estados_ativos()==0&&self.uints.quantidade()==0&&
                    self.regional.as_ref().is_some_and(|(_,r)|r.pendentes().is_empty()&&r.proxima_fronteira().is_none_or(|t|t>max)){
                    use crate::espaco::influencia::Caixa;
                    let partidas=g.decisoes.iter().filter_map(|(&k,&v)|v.then_some(k)).collect::<std::collections::BTreeSet<_>>();
                    let posteriores=o.partidas_com_pedido_posterior(max,&partidas).map_err(ErroMotor::OndaIntervalar)?;
                    let novas_ok=delta_gate.iter().all(|(&(u,_),&sim)|!sim||(somas_inelegiveis&&p.pontas(u).ok().is_some_and(|v|!v.is_empty())));
                    // S402: a ausência também não pode
                    // concluir enquanto um pacote já emitido
                    // ainda tem disponibilidade física restante.
                    // Usar limites inferiores de TODOS os filhos,
                    // jamais declarar um terminal imaginário.
                    let mut por_disponibilidade=false;
                    if !partidas.is_empty()&&posteriores!=partidas&&novas_ok&&
                        std::env::var_os("V21_LIMITE_IDA_CONCORRENTE").is_some()&&std::env::var_os("V21_AVANCAR_JANELA_GATE").is_none(){
                        if let Some(xs)=self.limites_ida_partidas_gate(){
                            por_disponibilidade=xs.len()==partidas.len()&&partidas.iter().all(|k|xs.get(k).is_some_and(|x|!x.ida_resolvida&&x.limite_inferior_ausencia>max));
                            if por_disponibilidade{
                                println!("S402 todas {} procuras ainda incompletas por limite físico inferior > {max:?}; {} partidas sem outro terminal após o teto",xs.len(),partidas.len()-posteriores.len());
                            }else{
                                println!("S402 limite de ida exige preservar fronteira: {:?}",xs.iter().filter(|(_,x)|x.ida_resolvida||x.limite_inferior_ausencia<=max).map(|(k,x)|(*k,x.limite_inferior_ausencia,x.ida_resolvida)).collect::<Vec<_>>());
                            }
                        }
                    }
                    let mut por_janela=false;
                    if !partidas.is_empty()&&novas_ok&&std::env::var_os("V21_AVANCAR_JANELA_GATE").is_some(){
                        por_janela=partidas.iter().all(|k|self.janelas_resposta_gate.get(k).is_some_and(|j|
                            o.limites(j.fim_resposta).is_ok_and(|li|li.minimo>max||lote.iter().all(|e|o.ordem_tempos(e.tempo,j.fim_resposta).is_ok_and(|ord|ord==OrdemProvada::Antes)))));
                        if por_janela&&posteriores!=partidas&&!por_disponibilidade{
                            println!("S410 {} janelas de resposta ainda abertas depois de {max:?}; idas isoladas não fecham procura",partidas.len());
                        }
                    }
                    independente=!partidas.is_empty()&&(posteriores==partidas||por_disponibilidade||por_janela)&&novas_ok;
                    if independente{
                        for e in &terminais_concorrentes{
                            let EfeitoOnda::Ponta(pr)=e.efeito.efeito else{return Err(ErroMotor::CaptacaoInicialInconsistente);};
                            let forma=p.forma(pr.ustr).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
                            let disco=super::ustr_disco_terminal::DiscoUstr::novo(&forma,pr.prolongamento).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
                            let (a,b)=disco.caixa_faces_exteriores().map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
                            let cx=Caixa::nova(a,b).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
                            if !self.uints.somas_possiveis_na_caixa(cx,RAIO_OPERACIONAL_PM,max).map_err(ErroMotor::Uint)?.is_empty(){independente=false;break;}
                        }
                    }
                    if independente{println!("S399 componente físico independente: {} terminais autorizados, {} partidas ainda com filho posterior, teto={max:?}; não resolver ordem",terminais_concorrentes.len(),partidas.len());}
                    else{println!("S399 terminal concorrente BLOQUEADO: {} partidas com filho posterior de {}; novas_ok={novas_ok}; teto={max:?}",posteriores.len(),partidas.len());}
                }
                if !independente{refinar.extend(terminais_concorrentes.iter().map(|e|e.tempo.base));}
            }
            if !refinar.is_empty(){
                self.bases_gate_refino.extend(refinar);
                return Err(ErroMotor::RefinoIntervalarPendente);
            }
        }
        let o=self.onda_intervalar.as_mut().unwrap();
        let es=if let Some((u,s,t,_))=certificado{
            let PassoDependente::Efeitos(es)=o.passo_gatilho_certificado(p,u,s,t,&lote).map_err(ErroMotor::OndaIntervalar)?else{return Err(ErroMotor::RefinoIntervalarPendente);};es
        }else if independentes&&somas_inelegiveis{
            let PassoDependente::Efeitos(es)=o.passo_prefixo_separado(p,&lote).map_err(ErroMotor::OndaIntervalar)?else{return Err(ErroMotor::RefinoIntervalarPendente);};
            es
        }else if independentes{
            let es=o.consumir_terminais_independentes(&lote).map_err(ErroMotor::OndaIntervalar)?;
            println!("S363 {} terminais independentes retidos até {:?}; sem ordenar entre si",es.len(),max);
            es
        }else{
            let PassoDependente::Efeitos(es)=o.passo(p).map_err(ErroMotor::OndaIntervalar)?else{return Err(ErroMotor::RefinoIntervalarPendente);};es
        };
        let(mut marcas,mut terminais)=(vec![],vec![]);
        for e in es{
            let sinal=e.efeito.sinal;let dados=self.sinais.dados(sinal).ok_or(ErroMotor::Sinal(ErroSinal::Ausente))?;
            let limites=o.limites(e.tempo).map_err(ErroMotor::OndaIntervalar)?;
            if dados.fonte>limites.minimo{return Err(ErroMotor::Sinal(ErroSinal::Causalidade));}
            match e.efeito.efeito{
                EfeitoOnda::Soma(ustr)=>{
                    let centro=p.material().snapshot().centro(ustr).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
                    marcas.push(MarcaEstacaoIntervalar{ustr,centro,sinal,marca:MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou:limites},tempo:e.tempo});
                },
                EfeitoOnda::Ponta(fonte)=>terminais.push(TerminalIntervalarPendente{fonte,sinal,tempo:e.tempo,limites}),
            }
        }
        for &m in &marcas{
            let r=self.registros_intervalares_estacao.entry(m.ustr).or_default();
            if r.iter().any(|x|x.marca.id==m.marca.id){return Err(ErroMotor::Intervalo(crate::adam::pcrt::intervalo_causal::ErroIntervalo::Identidade));}
            r.push(m);
        }
        let mut terminais_inibidos_ril=vec![];
        if let Some(g)=self.gate_ril.as_mut(){
            g.decisoes.extend(delta_gate);
            let mut autorizados=vec![];
            for q in terminais{
                if g.autoriza(q.fonte.ustr,q.sinal)?{autorizados.push(q);}else{terminais_inibidos_ril.push(q);}
            }
            terminais=autorizados;
        }
        self.terminais_intervalares.extend_from_slice(&terminais);
        #[cfg(feature="certificacao-numerica")]
        for i in expiracoes_ustr.into_iter().rev(){
            let e=self.emissoes_ustr_ativas_sem_candidato.remove(i);
            self.emissoes_ustr_expiradas_sem_receptor.push(e);
        }
        if self.ultimo_intervalar.is_none_or(|t|t<max){self.ultimo_intervalar=Some(max);self.ultimo_lote_intervalar=lote.iter().map(|e|e.tempo).collect();}
        else if self.ultimo_intervalar==Some(max){self.ultimo_lote_intervalar.extend(lote.iter().map(|e|e.tempo));}
        Ok(Some(LoteIntervalar{marcas,terminais,terminais_inibidos_ril}))
    }
    /// S257: admissão somente da captação inicial integralmente
    /// certificada, sem Uint/estação antes desse primeiro lote.
    /// EntradaSuperficie possui efeito único: futuro ChegadaEstacao.
    /// Conservar o evento de superfície no registro com o quantum
    /// real; agendar o efeito causante futuro, jamais retroagir o
    /// relógio. Todos os pacotes pendentes são resolvidos juntos.
    pub(super) fn confirmar_captacoes_iniciais(&mut self,certificados:Vec<super::captacao_disco_ril::CaptacaoInicialCertificada>)->Result<(),ErroMotor>{
        if self.bloqueado||self.onda_intervalar.is_some()||self.uints.quantidade()!=0||self.ustrs.quantidade_estados_ativos()!=0||(!self.horizonte_causal_ativo&&certificados.len()!=self.dispersoes_pendentes.len())||certificados.is_empty(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let mut futuros=vec![];let mut registros=vec![];let mut vistos=std::collections::BTreeSet::new();
        for c in certificados{
            let p=self.dispersoes_pendentes.iter().find(|p|p.encontro.upro==c.upro()&&p.disco==Some(c.emissao())).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            if !vistos.insert(p.sinal){return Err(ErroMotor::CaptacaoInicialInconsistente);}
            for &w in c.recepcoes(){
                let t=w.recepcao.quantum_caracteristico;let q=w.recepcao.receptor.corpo;
                if t>self.instante()||w.soma_em<=self.instante(){return Err(ErroMotor::CaptacaoInicialInconsistente);}
                let e=EventoUstr::EntradaSuperficie{ustr:w.ustr,x:q.x,y:q.y,z:q.z,parte:w.caminho.parte,s:p.sinal};
                let prep=self.ustrs.preparar(t,vec![e]).map_err(ErroMotor::Ustr)?;
                let esperado=EventoUstr::ChegadaEstacao{ustr:w.ustr,s:p.sinal};
                if prep.futuros()!= &[(w.soma_em,esperado)]{return Err(ErroMotor::CaptacaoInicialInconsistente);}
                futuros.push((w.soma_em,EventoMotor::Ustr(esperado)));registros.push((p.sinal,w));
            }
        }
        self.agenda.agendar_lote(futuros).map_err(ErroMotor::Agenda)?;
        self.captacoes_iniciais.extend(registros);self.dispersoes_pendentes.retain(|p|!vistos.contains(&p.sinal));self.limites_pendentes.retain(|s,_|!vistos.contains(s));Ok(())
    }
    /// Carregar apenas perfis estáticos de hardware, ainda sem Upros.
    /// Não instalar depois de iniciar sessão, nem admitir Utrd sem raiz.
    pub fn instalar_cpro_candidata(&mut self,cpro:EstadoCproCandidato)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        if self.cpro.is_some()||self.utrd_instalada||self.agenda.proximo().is_some()||self.instante()!=Instante::ZERO||cpro.quantidade()!=0{return Err(ErroMotor::CproJaInstalada);}
        self.cpro=Some(cpro);Ok(())
    }
    /// Controle S182: somente Sdom sem Ustr/Uint. A versão com
    /// matéria glial exige detecção causal de obstáculos/destino.
    pub fn instalar_aproximacao_vazia(&mut self,p:PlanoAproximacaoVaziaCandidato)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        if self.aproximacao.is_some()||self.regional.is_some()||self.cpro.is_none()||self.utrd_instalada||self.agenda.proximo().is_some()||self.ustrs.quantidade_estacoes()!=0||self.uints.quantidade()!=0{return Err(ErroMotor::AproximacaoNaoVazia);}
        self.aproximacao=Some(p);Ok(())
    }
    /// S229: crescimento primário na malha regional, distinto do
    /// controle anterior de aproximação vazia. Nenhuma raiz ativa
    /// até o instante causal de saída da própria Cpro.
    pub fn instalar_crescimento_regional(&mut self,p:PlanoCrescimentoRegional,semente:u64)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        if self.regional.is_some()||self.aproximacao.is_some()||self.cpro.is_none()||self.utrd_instalada||self.instante()!=Instante::ZERO||self.agenda.proximo().is_some()||self.ustrs.malha_regional().is_none(){return Err(ErroMotor::CrescimentoJaInstalado);}
        self.regional=Some((p,CrescimentoRegionalCandidato::novo(semente).map_err(ErroMotor::Crescimento)?));Ok(())
    }
    pub fn entrada_ustr_candidata(&mut self,p:PontaRef,s:Sinal,t:Instante)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        self.entrada_instrumental_usada=true;
        if self.ustrs.trilho(p).is_none(){return Err(ErroMotor::Ustr(ErroTransporte::NoAusente));}
        self.agenda.agendar(t,EventoMotor::Ustr(EventoUstr::EntradaPonta{p,s})).map_err(ErroMotor::Agenda)
    }
    /// Entrada de superfície instrumental S194. O chamador deve ter
    /// um testemunho de recepção extracelular; esta função NÃO
    /// seleciona um receptor e NÃO comprova um pacote efetivo.
    pub fn entrada_superficie_instrumental(&mut self,ustr:u64,p:crate::Voxel,parte:super::ustr_captacao_material::SuperficieUstr,s:Sinal,t:Instante)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        self.entrada_instrumental_usada=true;
        self.agenda.agendar(t,EventoMotor::Ustr(EventoUstr::EntradaSuperficie{ustr,x:p.x,y:p.y,z:p.z,parte,s})).map_err(ErroMotor::Agenda)
    }
    /// Sessão transdutiva OFFLINE já certificada, a partir do repouso.
    /// Uma única admissão; o relógio do Sdom passa a ordenar seus eventos.
    /// Não é chegada Uint, nem repasse Upro; faltam ligação e material.
    #[cfg(feature="certificacao-numerica")]
    pub fn entrada_utrd_certificada(&mut self,lote:LoteUtrdCertificado)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        if self.utrd_instalada{return Err(ErroMotor::UtrdJaInstalada);}
        if self.cpro.is_some(){return Err(ErroMotor::CproSemRaiz);}
        let amostras=u64::try_from(lote.n_amostras).map_err(|_|ErroMotor::LoteUtrdInvalido)?;
        self.agenda.agendar_lote(lote.tomar_emissoes().into_iter().map(|e|(e.instante(),EventoMotor::Utrd(e))).collect()).map_err(ErroMotor::Agenda)?;
        self.utrd_instalada=true;self.utrd_amostras=Some(amostras);Ok(())
    }
    /// S143: entrada com raiz física conhecida pela identidade da Utrd.
    /// Cada emissão entra uma única vez, na sua raiz local à cabeça.
    /// Não duplica o evento na fronteira bruta, não cria material Upro
    /// nem agendar chegada Uint. A posição de mundo dinâmica dependerá
    /// da pose real de Adam no instante; aqui a raiz é local.
    #[cfg(feature="certificacao-numerica")]
    pub fn entrada_utrd_com_raizes(&mut self,lote:LoteUtrdCertificado,catalogo:&CatalogoRaizesCandidato)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        if self.utrd_instalada{return Err(ErroMotor::UtrdJaInstalada);}
        let amostras=u64::try_from(lote.n_amostras).map_err(|_|ErroMotor::LoteUtrdInvalido)?;
        let eventos=lote.tomar_emissoes().into_iter().map(|e|{
            let localizado=catalogo.localizar(e).map_err(ErroMotor::OrigemFisica)?;
            Ok((e.instante(),EventoMotor::UtrdNaRaiz(localizado)))
        }).collect::<Result<Vec<_>,ErroMotor>>()?;
        self.agenda.agendar_lote(eventos).map_err(ErroMotor::Agenda)?;
        self.utrd_instalada=true;self.utrd_amostras=Some(amostras);Ok(())
    }
    /// S163: caminho de EXECUÇÃO provisória, separado da referência
    /// certificada. Uma sessão de estímulo fixo, blocos contíguos
    /// disponíveis antes de avançar o Sdom; transmissão ao vivo
    /// exigirá marcador causal de disponibilidade, não esta API.
    /// Preserva bits de origem e quantum sem executar GMP/MPFR.
    /// Nenhuma emissão aqui é representativa nem valida rodada.
    pub fn entrada_utrd_execucao(&mut self,lotes:Vec<LoteUtrdCandidato>,catalogo:&CatalogoRaizesCandidato)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        if self.utrd_instalada{return Err(ErroMotor::UtrdJaInstalada);}
        if lotes.is_empty(){return Err(ErroMotor::LoteUtrdInvalido);}
        let mut prox=0u64;let mut eventos=vec![];let mut origens=std::collections::BTreeSet::new();
        for l in lotes{
            if l.inicio_amostras!=prox||l.fim_amostras<=prox{return Err(ErroMotor::LoteUtrdInvalido);}
            prox=l.fim_amostras;
            for e in l.emissoes{
                let t=if let Some((ig,fr))=e.cruzamento_amostral{
                    let i=u64::try_from(ig).map_err(|_|ErroMotor::LoteUtrdInvalido)?;
                    if i<l.inicio_amostras||i>=l.fim_amostras{return Err(ErroMotor::LoteUtrdInvalido);}
                    teto_amostra_fs(ig,fr)
                }else{teto_fs(e.instante_bits_v18)}.map_err(|_|ErroMotor::LoteUtrdInvalido)?;
                if t.instante!=e.instante_candidato||t.arredondado!=e.quantizacao_necessaria||e.magnitude_bruta!=1{return Err(ErroMotor::LoteUtrdInvalido);}
                let r=catalogo.localizar_execucao(e).map_err(ErroMotor::OrigemFisica)?;
                origens.insert(e.origem);
                eventos.push((e.instante_candidato,EventoMotor::UtrdExecucao(r)));
            }
        }
        self.agenda.agendar_lote(eventos).map_err(ErroMotor::Agenda)?;
        self.fontes_sessao_fechada=Some(origens);self.utrd_instalada=true;self.utrd_amostras=Some(prox);Ok(())
    }
    /// APENAS bancada: a origem/destino de incidência não é deduzida
    /// da agenda nem do território. A versão oficial deve entregar
    /// chegadas verificadas pelo percurso e contato material da Upro.
    pub fn chegada_uint_instrumental(&mut self,uint:u64,entrada:Arrival)->Result<(),ErroMotor>{
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        self.entrada_instrumental_usada=true;
        self.uints.prazo_de(uint).map_err(ErroMotor::Uint)?;
        self.agenda.agendar(Instante::de_femtossegundos(entrada.at),EventoMotor::ChegadaUintInstrumental{uint,entrada}).map_err(ErroMotor::Agenda)
    }
    fn processar(&mut self)->Result<Option<LoteMotor>,ErroMotor>{
        #[cfg(feature="certificacao-numerica")]
        if !self.emissoes_ustr_pendentes.is_empty()||!self.emissoes_ustr_ativas_sem_candidato.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        if !self.terminais_pendentes.is_empty()||!self.terminais_intervalares.is_empty(){return Err(ErroMotor::DispersaoPendente);}
        if self.ultimo_intervalar.is_some_and(|a|self.agenda.proximo().is_some_and(|t|t<=a)){return Err(ErroMotor::RefinoIntervalarPendente);}
        let horizonte_intervalar=if let Some(o)=&self.onda_intervalar{
            if self.uints.quantidade()!=0{return Err(ErroMotor::RefinoIntervalarPendente);}
            if let Some(t)=o.limite_minimo().map_err(ErroMotor::OndaIntervalar)?{
                if self.agenda.proximo().is_none_or(|a|a>=t){return Err(ErroMotor::EventoIntervalarPendente);}
                Some(t)
            }else{None}
        }else{None};
        let horizonte_causal=if !self.tem_dispersao_pendente(){None}else{
            let t=self.agenda.proximo().ok_or(ErroMotor::DispersaoPendente)?;
            Some(self.provar_horizonte_causal(t)?)
        };
        if self.regional.as_ref().is_some_and(|(_,r)|!r.pendentes().is_empty()){return Err(ErroMotor::CrescimentoPendente);}
        if let Some(p)=self.uints.proximo_prazo(){
            if self.agenda.proximo().is_none_or(|t|t>p){return Err(ErroMotor::PrazoNaoAgendado(p));}
        }
        let Some(lote)=self.agenda.abrir_proximo().map_err(ErroMotor::Agenda)?else{return Ok(None);};
        let t=lote.instante;
        let mut ue=Vec::new();let mut entradas=BTreeMap::<u64,Vec<Arrival>>::new();
        let mut utrd_execucao=Vec::new();let mut cpro_encontros=Vec::new();let mut aproximacao_marcos=vec![];let mut aproximacao_encontros=vec![];
        let(mut inicio_regional,mut fronteira_regional,mut encontro_regional)=(vec![],false,vec![]);
        let(mut nascimentos_regionais,mut fronteiras_regionais,mut encontros_regionais,mut pendencias_regionais,mut detalhes_pendencias_regionais)=(vec![],vec![],vec![],vec![],vec![]);
        let mut spp_regionais=vec![];
        #[cfg(feature="certificacao-numerica")] let(mut encontros_curvos,mut spp_curvos)=(vec![],vec![]);
        #[cfg(feature="certificacao-numerica")]
        let mut utrd_na_fronteira=Vec::new();
        #[cfg(feature="certificacao-numerica")]
        let mut utrd_nas_raizes=Vec::new();
        // Localidades com expiração/refratariedade neste instante entram
        // no mesmo lote das chegadas; wakes obsoletos não forçam integração.
        for id in self.uints.prazos_no(t){entradas.entry(id).or_default();}
        for e in lote.eventos{
            match e{
                EventoMotor::Ustr(e)=>ue.push(e),
                #[cfg(feature="certificacao-numerica")]
                EventoMotor::Utrd(e)=>utrd_na_fronteira.push(e),
                #[cfg(feature="certificacao-numerica")]
                EventoMotor::UtrdNaRaiz(e)=>utrd_nas_raizes.push(e),
                EventoMotor::UtrdExecucao(e)=>utrd_execucao.push(e),
                EventoMotor::EncontroCpro(e)=>{if e.instante!=t{return Err(ErroMotor::Cpro(ErroCpro::ForaDeOrdem));}cpro_encontros.push(e);},
                EventoMotor::MarcoAproximacao(m)=>{if m.instante!=t{return Err(ErroMotor::AproximacaoNaoVazia);}aproximacao_marcos.push(m);},
                EventoMotor::EncontroAproximacao(e)=>{if e.encontro.instante!=t{return Err(ErroMotor::AproximacaoNaoVazia);}aproximacao_encontros.push(e);},
                EventoMotor::InicioRegional(o)=>inicio_regional.push(o),
                EventoMotor::FronteiraRegional=>fronteira_regional=true,
                EventoMotor::EncontroPontaRegional(e)=>encontro_regional.push(e),
                #[cfg(feature="certificacao-numerica")] EventoMotor::EncontroPontaCurva(e)=>encontros_curvos.push(e),
                EventoMotor::ChegadaUintInstrumental{uint,entrada}=>entradas.entry(uint).or_default().push(entrada),
                EventoMotor::PrazoUint{uint}=>{
                    if self.uints.prazo_de(uint).map_err(ErroMotor::Uint)?==Some(t){entradas.entry(uint).or_default();}
                }
            }
        }
        // Nenhuma consequência de um mecanismo é publicada antes que o
        // outro possa preparar o lote. A agenda e estado são congelados
        // em erro; não há recomposição silenciosa de um percurso.
        let pc=if let Some(c)=self.cpro.as_ref(){
            let mut es=utrd_execucao.iter().map(|e|(e.evento().origem,u64::from(e.evento().magnitude_bruta))).collect::<Vec<_>>();
            #[cfg(feature="certificacao-numerica")]
            es.extend(utrd_nas_raizes.iter().map(|e|(e.evento().origem(),u64::from(e.evento().magnitude_bruta()))));
            if es.is_empty(){None}else{Some(c.preparar_lote(t,&es).map_err(ErroMotor::Cpro)?)}
        }else{None};
        if let Some(p)=pc.as_ref(){for &e in &p.encontros{
            if e.instante<t{return Err(ErroMotor::Cpro(ErroCpro::ForaDeOrdem));}
            if e.instante>t{self.agenda.agendar(e.instante,EventoMotor::EncontroCpro(e)).map_err(ErroMotor::Agenda)?;}
        }}
        if let Some(p)=self.aproximacao.as_ref(){
            if self.ustrs.quantidade_estacoes()!=0||self.uints.quantidade()!=0{return Err(ErroMotor::AproximacaoNaoVazia);}
            if let Some(c)=pc.as_ref(){for n in &c.inicios{
                for m in p.marcos(n.origem,n.instante).map_err(ErroMotor::Aproximacao)?{
                    self.agenda.agendar(m.instante,EventoMotor::MarcoAproximacao(m)).map_err(ErroMotor::Agenda)?;
                }
            }}
            for &e in &cpro_encontros{
                if e.lugar==LugarPonta::DentroCpro{continue;}
                let u=self.cpro.as_ref().and_then(|c|c.estado(e.incidencia.origem)).ok_or(ErroMotor::Cpro(ErroCpro::Ausente))?;
                let a=p.encontro(e,u.nascimento).map_err(ErroMotor::Aproximacao)?;
                if a.encontro.instante==t{aproximacao_encontros.push(a);}
                else{self.agenda.agendar(a.encontro.instante,EventoMotor::EncontroAproximacao(a)).map_err(ErroMotor::Agenda)?;}
            }
        }
        let pu=if ue.is_empty(){None}else{Some(self.ustrs.preparar(t,ue).map_err(ErroMotor::Ustr)?)};
        let lu:Vec<_>=entradas.into_iter().collect();
        let pi=if lu.is_empty(){None}else{Some(self.uints.preparar_lotes(t,&lu).map_err(ErroMotor::Uint)?)};
        if let Some(p)=pu.as_ref(){for &(d,e) in p.futuros(){self.agenda.agendar(d,EventoMotor::Ustr(e)).map_err(ErroMotor::Agenda)?;}}
        if let Some(p)=pi.as_ref(){for(id,e)in p.efeitos(){if let Some(d)=e.next_wake{self.agenda.agendar(Instante::de_femtossegundos(d),EventoMotor::PrazoUint{uint:*id}).map_err(ErroMotor::Agenda)?;}}}
        // S229: crescimento e incidências em voo na MESMA agenda.
        // Sem publicação de lote se a fase regional falhar; motor
        // fica bloqueado. A promoção oficial exige transação conjunta
        // dos efeitos de plasticidade ainda não ligados aqui.
        if let Some((plano,reg))=self.regional.as_mut(){
            let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CrescimentoJaInstalado)?;
            if let Some(c)=pc.as_ref(){for n in &c.inicios{
                self.agenda.agendar(n.prazo_saida,EventoMotor::InicioRegional(n.origem)).map_err(ErroMotor::Agenda)?;
            }}
            let mut afetados=std::collections::BTreeSet::new();
            if fronteira_regional&&reg.proxima_fronteira()==Some(t){
                fronteiras_regionais=reg.resolver_fronteira(malha,t).map_err(ErroMotor::Crescimento)?;
                afetados.extend(fronteiras_regionais.iter().map(|f|f.upro));
            }
            if !inicio_regional.is_empty(){
                inicio_regional.sort_unstable();
                let ns=inicio_regional.into_iter().map(|o|plano.nascimento(o,t).map_err(ErroMotor::Crescimento)).collect::<Result<Vec<_>,_>>()?;
                nascimentos_regionais=ns.iter().map(|(n,_)|*n).collect();
                afetados.extend(nascimentos_regionais.iter().map(|n|n.upro));
                reg.admitir_nascimentos(malha,t,ns).map_err(ErroMotor::Crescimento)?;
            }
            for e in cpro_encontros.iter().copied().chain(pc.as_ref().into_iter().flat_map(|c|c.encontros.iter().copied()).filter(|e|e.instante==t)){
                if e.lugar==LugarPonta::NaSaidaCpro{
                    let u=plano.upro(e.incidencia.origem).map_err(ErroMotor::Crescimento)?;
                    reg.admitir_incidencia(u,e,t).map_err(ErroMotor::Crescimento)?;afetados.insert(u);
                }
            }
            for e in encontro_regional{
                if let Some(x)=reg.confirmar_encontro(e,t).map_err(ErroMotor::Crescimento)?{encontros_regionais.push(x);}
            }
            #[cfg(feature="certificacao-numerica")]
            for e in encontros_curvos{
                if reg.confirmar_encontro_curvo(e,t).map_err(ErroMotor::Crescimento)?{
                    let sinal=self.sinais.registrar_incidencia(e.upro,0,e.incidencia,RegiaoFuncional(1)).map_err(ErroMotor::Sinal)?;
                    let pacote=SppCurvoPendente{encontro:e,sinal};spp_curvos.push(pacote);self.spp_curvos_pendentes.push(pacote);
                }
            }
            for u in afetados{
                #[cfg(feature="certificacao-numerica")]
                for e in reg.prever_encontros_imoveis(u,t).map_err(ErroMotor::Crescimento)?.into_iter()
                    .chain(reg.prever_encontros_curvos_ativos(u,t).map_err(ErroMotor::Crescimento)?){
                    if e.instante==t{
                        if reg.confirmar_encontro_curvo(e,t).map_err(ErroMotor::Crescimento)?{
                            let sinal=self.sinais.registrar_incidencia(e.upro,0,e.incidencia,RegiaoFuncional(1)).map_err(ErroMotor::Sinal)?;
                            let pacote=SppCurvoPendente{encontro:e,sinal};spp_curvos.push(pacote);self.spp_curvos_pendentes.push(pacote);
                        }
                    }else{self.agenda.agendar(e.instante,EventoMotor::EncontroPontaCurva(e)).map_err(ErroMotor::Agenda)?;}
                }
                for e in reg.prever_encontros(u,t).map_err(ErroMotor::Crescimento)?{
                    if e.instante==t{
                        if let Some(x)=reg.confirmar_encontro(e,t).map_err(ErroMotor::Crescimento)?{encontros_regionais.push(x);}
                    }else{self.agenda.agendar(e.instante,EventoMotor::EncontroPontaRegional(e)).map_err(ErroMotor::Agenda)?;}
                }
            }
            if let Some(d)=reg.proxima_fronteira(){
                if self.regional_agendada!=Some(d){if !self.agenda.eventos_ate(d).any(|(t,e)|t==d&&matches!(e,EventoMotor::FronteiraRegional)){self.agenda.agendar(d,EventoMotor::FronteiraRegional).map_err(ErroMotor::Agenda)?;}self.regional_agendada=Some(d);}
            }
            // S234: cada encontro efetivo origina um SPP, não um
            // pacote por voxel. Não desperdiçar pesquisa de superfícies
            // quando a prova geométrica exclui todos os receptores
            // possíveis na região inicial, sem Uints existentes.
            for &e in &encontros_regionais{
                let sinal=self.sinais.registrar_incidencia(e.upro,0,e.incidencia,RegiaoFuncional(1)).map_err(ErroMotor::Sinal)?;
                let disco=if e.disco_regional{
                    let fisica=reg.mapa().material_em(e.voxel,t).map_err(|x|ErroMotor::Crescimento(ErroPrimario::Ativos(x)))?;
                    if !fisica.iter().any(|s|s.upro==e.upro&&s.trecho.fim()==e.voxel){
                        return Err(ErroMotor::Crescimento(ErroPrimario::Causalidade));
                    }
                    let d=DiscoTerminal{centro:e.voxel,normal:e.direcao_material,raio2_pm2:super::upro_geometria::Espessura::inicial().raio2_pm2()};
                    Some(PacoteDiscoUpro::novo(SinalPlasticidade::from(sinal),e.incidencia.fonte,t,e.incidencia.magnitude,d).map_err(ErroMotor::Disco)?)
                }else{None};
                let alcance=RAIO_OPERACIONAL_PM as i64+super::parametros::UPRO_DIAMETRO_INICIAL_PM/2+2;
                let sem_receptor=malha.centros_para_esfera(e.voxel,alcance).map_err(|_|ErroMotor::Crescimento(ErroPrimario::Capacidade))?.is_empty()&&self.uints.quantidade()==0;
                let observado=SppRegionalObservado{encontro:e,sinal,disco,sem_receptor_potencial:sem_receptor};
                if !sem_receptor{self.dispersoes_pendentes.push(observado);}
                spp_regionais.push(observado);
            }
            pendencias_regionais=reg.pendentes();detalhes_pendencias_regionais=reg.pendentes_detalhe();
        }else if fronteira_regional||!inicio_regional.is_empty()||!encontro_regional.is_empty(){return Err(ErroMotor::CrescimentoJaInstalado);}
        self.agenda.fechar().map_err(ErroMotor::Agenda)?;
        let ustr=match pu{Some(p)=>self.ustrs.confirmar(p).map_err(ErroMotor::Ustr)?,None=>Vec::new()};
        let mut terminais_pendentes=vec![];let mut marcas_estacoes=vec![];
        for e in &ustr{
            if let EventoUstr::ChegadaEstacao{ustr,s}=e.evento{
                if e.encaminhar==Some(super::ustr_encaminhamento::Recepcao::Encaminhar){
                    if let Some(d)=self.sinais.dados(s){
                        let centro=self.ustrs.centro_estacao(ustr).map_err(ErroMotor::Ustr)?;
                        let marca=self.sinais.marca_local(s,d.regiao,e.tempo).map_err(ErroMotor::Sinal)?;
                        marcas_estacoes.push(MarcaEstacaoObservada{ustr,centro,sinal:s,marca});
                    }else if self.regional.is_some()&&self.utrd_instalada{return Err(ErroMotor::Sinal(ErroSinal::Ausente));}
                }
            }
            if let Some(req)=e.dispersao{
            // Entradas instrumentais S130 sem catálogo não são eventos
            // constitutivos. No caminho real, origem ausente é erro.
            if let Some(dados)=self.sinais.dados(req.sinal){
                if dados.fonte>req.instante||req.instante!=t{return Err(ErroMotor::Sinal(ErroSinal::Causalidade));}
                terminais_pendentes.push(TerminalPendente{requisicao:req,dados});
            }else if self.regional.is_some()&&self.utrd_instalada{return Err(ErroMotor::Sinal(ErroSinal::Ausente));}
        }}
        {
            use crate::adam::pcrt::grupos_locais::{Localidade,RegistroPcrtLocal,MarcaLocal,ErroGrupoLocal};
            let mut locais=BTreeMap::<u64,(crate::Voxel,Vec<(Sinal,MarcaLocal)>)>::new();
            for x in &marcas_estacoes{
                let e=locais.entry(x.ustr).or_insert_with(||(x.centro,vec![]));
                if e.0!=x.centro{return Err(ErroMotor::GrupoLocal(ErroGrupoLocal::Localidade));}
                e.1.push((x.sinal,x.marca));
            }
            for (id,(voxel,marcas)) in locais{
                let local=Localidade::SomaUstr{id,voxel};
                let r=self.registros_estacao.entry(id).or_insert_with(||RegistroPcrtLocal::novo(local));
                let ms=marcas.iter().map(|x|x.1).collect::<Vec<_>>();
                let ds=r.receber_lote(local,t,&ms).map_err(ErroMotor::GrupoLocal)?;
                if let Some(g)=self.gate_ril.as_mut(){
                    let lote=marcas.into_iter().zip(ds).map(|((s,m),d)|(s,m,d)).collect::<Vec<_>>();
                    g.avaliar_exato(id,r,t,&lote)?;
                }
            }
        }
        // A saída de ponta ainda está registrada em ustr; só a
        // decisão causal no soma autoriza pedido de dispersão.
        // Não bloquear trilhos, não reemitar uma marca antiga.
        let mut terminais_inibidos_ril=vec![];
        if let Some(g)=&self.gate_ril{
            let mut autorizados=vec![];
            for q in terminais_pendentes{
                if g.autoriza(q.requisicao.fonte.ustr,q.requisicao.sinal)?{autorizados.push(q);}else{terminais_inibidos_ril.push(q);}
            }
            terminais_pendentes=autorizados;
        }
        self.terminais_pendentes.extend_from_slice(&terminais_pendentes);
        let uints=match pi{Some(p)=>self.uints.confirmar_lotes(p).map_err(ErroMotor::Uint)?,None=>Vec::new()};
        let cpro_inicios=if let Some(p)=pc{
            let (i,es)=self.cpro.as_mut().unwrap().confirmar_lote(p).map_err(ErroMotor::Cpro)?;
            cpro_encontros.extend(es.into_iter().filter(|e|e.instante==t));i
        }else{vec![]};
        Ok(Some(LoteMotor{instante:t,ustr,uints,utrd_execucao,cpro_inicios,cpro_encontros,aproximacao_marcos,aproximacao_encontros,nascimentos_regionais,fronteiras_regionais,encontros_regionais,pendencias_regionais,detalhes_pendencias_regionais,spp_regionais,#[cfg(feature="certificacao-numerica")] spp_curvos,terminais_pendentes,terminais_inibidos_ril,marcas_estacoes,horizonte_causal,horizonte_intervalar,
            #[cfg(feature="certificacao-numerica")]
            utrd_na_fronteira,
            #[cfg(feature="certificacao-numerica")]
            utrd_nas_raizes,
        }))
    }
    /// S338: prova negativa de alteração regional. Simular apenas
    /// o contrato causal de Cpro, sem confirmar nenhum evento.
    /// Em raiz inédita, o primeiro (mais cedo) evento estabelece
    /// o menor prazo de nascimento; eventos posteriores não o
    /// antecipam. Se esse prazo cruza fim, não admitir o arco.
    /// Para ramo existente, chegada à saída só muda incidência em
    /// voo (a agenda normal ainda calcula contato no próprio fs).
    /// Não confiar em classes de eventos não analisadas.
    #[cfg(feature="certificacao-numerica")]
    fn horizonte_curvo_admissivel(&self,fim:Instante)->bool{
        let Some((plano,reg))=&self.regional else{return false;};
        let existente=|o|plano.upro(o).ok().and_then(|u|reg.origem_da_upro(u))==Some(o);
        let sem_nascimento=|t,o,m|{
            let Some(c)=&self.cpro else{return false;};
            let Ok(p)=c.preparar_lote(t,&[(o,m)])else{return false;};
            p.inicios.iter().all(|n|n.prazo_saida>fim)&&
                p.encontros.iter().all(|e|e.instante>fim||e.lugar==LugarPonta::DentroCpro||(e.instante<fim&&existente(e.incidencia.origem)))
        };
        self.agenda.eventos_ate(fim).all(|(t,e)|match e{
            EventoMotor::EncontroCpro(e) if e.lugar==LugarPonta::DentroCpro=>true,
            EventoMotor::EncontroCpro(e) if e.lugar==LugarPonta::NaSaidaCpro=>t<fim&&existente(e.incidencia.origem),
            EventoMotor::UtrdExecucao(e)=>sem_nascimento(t,e.evento().origem,u64::from(e.evento().magnitude_bruta)),
            EventoMotor::UtrdNaRaiz(e)=>sem_nascimento(t,e.evento().origem(),u64::from(e.evento().magnitude_bruta())),
            EventoMotor::FronteiraRegional=>reg.fronteira_curva_conhecida(t),
            // S350: nascimento no próprio fim da peça fracionária
            // pode ser planejado APÓS confirmar a matéria de ambos
            // os corpos nesse quantum. Nascimento no interior da
            // peça (competição assíncrona) continua fora do escopo.
            EventoMotor::InicioRegional(_) if t==fim&&reg.tem_estado_fracionario()=>true,
            _=>false
        })
    }
    /// S325: primeira sonda derivada da pendência física observada
    /// pelo motor, não de coordenadas escolhidas na bancada. Caso
    /// restrito a uma Upro pendente, preferência axial e barreira
    /// Ustr certificada. Concorrentes não ganham por ordem de ID.
    #[cfg(feature="certificacao-numerica")]
    fn tentar_tateamento_automatico(&mut self)->Result<bool,ErroMotor>{
        use super::{crescimento_regional_candidato::PendentePrimario,upro_tateamento::{EscalaAngular,Tateador,ResultadoSonda},
            upro_arco_certificado::{ArcoMaterialCert,teto_curvatura},upro_guarda_curva::{PlanoEixos,GuardaCurva,curva_contra_ustr,curva_contra_cilindro},
            upro_crescimento_local_ril::{guardar_passo_primitivo_2d,GuardaTrecho},upro_direcao_local::{Permissao,ChaveEmpate,sorteio_reprodutivel},
            upro_geometria::Espessura,upro_crescimento_tempo::FS_PM_BASAL};
        use crate::espaco::influencia::Caixa;
        let t=self.instante();let fim=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let Some((_,reg))=&self.regional else{return Ok(false);};
        // A competição futura com uma peça que já tem incidência
        // prevista exige o horizonte específico de substituição:
        // o antigo evento será invalidado, não tratado como causa.
        if !reg.tem_estado_fracionario(){
            let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            if let Some((u,b,na,nb))=reg.descobrir_reavaliacao_dupla(malha,t).map_err(ErroMotor::Crescimento)?{
                return Ok(self.admitir_reavaliacao_dupla_real(u,&b,na,nb)?.is_some());
            }
        }
        if !self.horizonte_curvo_admissivel(fim){return Ok(false);}
        let pd=reg.pendentes_detalhe();
        if pd.is_empty()||pd.iter().any(|p|p.4!=PendentePrimario::CurvaNecessaria){return Ok(false);}
        if reg.tem_estado_fracionario(){return Ok(self.admitir_continuacao_fracionaria_real()?.is_some());}
        if pd.len()>1||reg.grau_curvo(pd[0].0)==Some(0){
            let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
            let Some(ps)=reg.preparar_lote_pendentes_curvos(malha,t).map_err(ErroMotor::Crescimento)?else{return Ok(false);};
            return Ok(self.admitir_lote_curvo_real(ps)?.is_some());
        }
        let(upro,p,preferencia,_,_)=pd[0];
        if reg.tem_curva(upro){return Ok(self.admitir_passo_curvo_real()?.is_some());}
        // As duas orelhas são fonte, não máscara de ocupação.
        // Plano original mantém identidade da raiz para consulta.
        let origem=reg.origem_da_upro(upro).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let sg=preferencia[1];if preferencia!=[0,sg,0]||sg.abs()!=1{return Ok(false);}
        let malha=self.ustrs.malha_regional().ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let q=p.deslocar(0,sg,0).ok_or(ErroMotor::CaptacaoInicialInconsistente)?;
        let mut g=GuardaTrecho::Indeterminado{ustr:0};
        for max in [100_000,1_000_000,5_000_000]{
            g=guardar_passo_primitivo_2d(malha,origem.utrd,p,q,max).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?.0;
            if !matches!(g,GuardaTrecho::Indeterminado{..}){break;}
        }
        let GuardaTrecho::ColisaoCertificada{ustr:_,voxel}=g else{return Ok(false);};
        let dx=i128::from(voxel.x)-i128::from(p.x);let dz=i128::from(voxel.z)-i128::from(p.z);
        let x=if dx>0{0}else{1};let z=if dz>0{2}else{3};
        let candidatos=if dx==0&&dz==0{vec![0,1,2,3]}
            else if dx.abs()>dz.abs(){vec![x]}else if dz.abs()>dx.abs(){vec![z]}else{vec![x,z]};
        let lado=if candidatos.len()==1{candidatos[0]}else{
            let(k,_)=sorteio_reprodutivel(ChaveEmpate{semente:0x53444f4d,upro,ramo:0,decisao:1},candidatos.len()).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;candidatos[k]};
        let sg=sg as i8;
        let planos=[[(1,sg),(0,1),(2,1)],[(1,sg),(0,-1),(2,1)],[(1,sg),(2,1),(0,1)],[(1,sg),(2,-1),(0,1)]];
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        let teto=teto_curvatura(esc,0,e).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        let raio=i64::try_from(crate::medidas::raiz_inteira_teto(e.raio2_pm2())).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?+1;
        let cx=Caixa::nova(p.deslocar(-raio,-raio,-raio).ok_or(ErroMotor::CaptacaoInicialInconsistente)?,p.deslocar(raio,raio,raio).ok_or(ErroMotor::CaptacaoInicialInconsistente)?).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        if reg.mapa().proxima_fronteira().is_some_and(|x|x<=fim){return Ok(false);}
        let material=reg.mapa().segmentos_historicos_em_caixa(cx,fim).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        let mut tat=Tateador::novo(esc);let mut erro=false;
        let busca=tat.propor_ate(teto,||lado as u64,|s|{
            if s.grau==0{return Permissao::Impedida;} // testemunho da reta acima
            let consultar=||->Option<GuardaCurva>{
                let arco=ArcoMaterialCert::novo(esc,0,s.grau,e,FS_PM_BASAL,FS_PM_BASAL,128).ok()?;
                let plano=PlanoEixos::novo(p,planos[lado]).ok()?;
                let g=curva_contra_ustr(&arco,&plano,e,malha,origem.utrd,1_000_000).ok()?.0;
                if g!=GuardaCurva::Livre{return Some(g);}
                for b in &material{
                    let g=curva_contra_cilindro(&arco,&plano,e,b.trecho,1_000_000).ok()?.0;
                    if g!=GuardaCurva::Livre{return Some(g);}
                }Some(GuardaCurva::Livre)
            };
            match consultar(){
                Some(GuardaCurva::Livre)=>Permissao::Livre,
                Some(GuardaCurva::Colisao{..})=>Permissao::Impedida,
                Some(GuardaCurva::Indeterminada)=>Permissao::Indeterminada,
                None=>{erro=true;Permissao::Indeterminada}
            }
        }).map_err(|_|ErroMotor::CaptacaoInicialInconsistente)?;
        if erro{return Err(ErroMotor::CaptacaoInicialInconsistente);}
        let ResultadoSonda::Proposta(sonda)=busca else{return Ok(false);};
        #[cfg(test)] println!("S325 tateamento automático Upro={} contato {:?}, proposta {:?}, quantum {:?}",upro,voxel,sonda,t);
        self.admitir_primeira_curva_real(upro,sonda,tat,planos[lado])?;Ok(true)
    }
    pub fn proximo(&mut self)->Result<Option<LoteMotor>,ErroMotor>{
        #[cfg(feature="certificacao-numerica")] if !self.brotos_em_curso.vazio(){return Err(ErroMotor::FronteiraProcuraPendente);}
        #[cfg(feature="certificacao-numerica")]
        if self.tateamento_automatico&&!self.bloqueado&&self.regional.as_ref().is_some_and(|(_,r)|!r.pendentes().is_empty()){
            match self.tentar_tateamento_automatico(){Ok(_)=>{},Err(ErroMotor::CrescimentoPendente)=>{},Err(e)=>return Err(e)}
        }
        if self.bloqueado{return Err(ErroMotor::Bloqueado);}
        match self.processar(){Ok(r)=>Ok(r),Err(e @ (ErroMotor::DispersaoPendente|ErroMotor::CrescimentoPendente|ErroMotor::EventoIntervalarPendente|ErroMotor::RefinoIntervalarPendente))=>Err(e),Err(e)=>{self.bloqueado=true;Err(e)}}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::Voxel;
    use super::super::{ustr_material_rede::RedeMaterialCandidata,ustr_mapa_formas::MapaFormasCandidato,ustr_enlaces_candidatos::{EnlacesCandidatos,Constituicao},
        ustr_morfologia::{FormaUstr,Prolongamento,Extremidade},ustr_prolongamentos::certificar_interior,
        ustr_transporte_candidato::{PlanoCandidato,RegraTempo,TransporteCandidato},
        ustr_territorio_inicial::TerritorioInicialCandidato,ustr_lacuna::UstrPresente,
        ustr_ownership::RegraOwnership,uint_estado_candidato::{PropostaConstitutiva,ResultadoEstado},
        ustr_encaminhamento::Ida,integracao::Uint,parametros::*};
    #[cfg(feature="certificacao-numerica")]
    fn identidade_s512()->super::checkpoint_motor_composto::IdentidadeSessao{
        fn hex<const N:usize>(key:&str)->[u8;N]{
            let s=std::env::var(key).unwrap();assert_eq!(s.len(),2*N);
            std::array::from_fn(|i|u8::from_str_radix(&s[i*2..i*2+2],16).unwrap())
        }
        super::checkpoint_motor_composto::IdentidadeSessao{rodada:hex("V21_SESSAO_RODADA"),versao:hex("GITHUB_SHA"),cfg:hex("V21_SESSAO_CFG"),estimulo:hex("V21_SESSAO_ESTIMULO"),trecho:0,anterior:[0;32]}
    }
    #[cfg(feature="certificacao-numerica")]
    fn continuar_s512(m:&mut MotorCandidato<'_>){
        let (k,_)=m.avancar_brotamento_sem_interacao().expect("S512 camada seguinte");assert!(k>0);
        let (janela,_)=m.resolver_repeticao_durante_brotamento().expect("S512 primeira repetição");
        assert_eq!(m.repeticoes_brotamento.get(&janela),Some(&0));
        let (k2,_)=m.avancar_brotamento_sem_interacao().expect("S512 prefixo após repetição");
        assert!(k2>k);assert_eq!(m.uints.quantidade(),0);
        println!("S512 continuidade física: camada={}, próxima camada={}, uma repetição, zero Uint",k+1,k2+1);
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s512_retomar_coorte_real_de_sessao(){
        if std::env::var_os("V21_RESTAURAR_SESSAO_REAL").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("agenda.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        continuar_s512(&mut m);
        let x=m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado.bin"),&x).unwrap();
        println!("S512 sessão restaurada e continuada; comparar SHA e bytes fora do processo");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s545_retomar_fronteira_real(){
        if std::env::var_os("V21_RESTAURAR_FRONTEIRA_REAL").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("agenda.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),3);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),1);
        let (tipo,corte)=m.prefixo_proxima_fronteira_brotos().expect("S545 prefixo até expiração");assert_eq!(tipo,1);
        assert_eq!(m.expirar_fronteira_brotos(corte).unwrap(),Some(1));
        assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),0);assert_eq!(m.uints.quantidade(),0);
        let x=m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado.bin"),&x).unwrap();
        println!("S545 restaurado pacote ativo, três brotos e próxima expiração real; comparar SHA e bytes fora do processo");
    }

    #[cfg(feature="certificacao-numerica")]
    fn s571_hex<const N:usize>(k:&str)->[u8;N]{
        let v=std::env::var(k).unwrap();assert_eq!(v.len(),2*N);
        std::array::from_fn(|i|u8::from_str_radix(&v[2*i..2*i+2],16).unwrap())
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s571_retomar_versao_previa(){
        if std::env::var_os("V21_RESTAURAR_VERSAO_PREVIA").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("agenda.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),3);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),1);
        let (tipo,corte)=m.prefixo_proxima_fronteira_brotos().expect("S545 prefixo até expiração");assert_eq!(tipo,1);
        assert_eq!(m.expirar_fronteira_brotos(corte).unwrap(),Some(1));
        assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),0);assert_eq!(m.uints.quantidade(),0);
        let x=m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado.bin"),&x).unwrap();
        println!("S571 checkpoint de versão anterior reconstituído bytewise, próxima expiração reproduzida");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s571_comparar_continuacao(){
        if std::env::var_os("V21_COMPARAR_CONTINUACAO_PREVIA").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("retomado.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),3);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),0);
        let mut cont=[0usize;2];
        for _ in 0..12{let e=continuar_s556_um_efeito(&mut m).expect("S571 efeito físico adicional");assert!(e<2);cont[e as usize]+=1;}
        assert_eq!(cont,[7,5]);assert_eq!(m.uints.quantidade(),0);
        // Apenas comparador no arquivo temporário: reencodificar
        // com identidade de referência S562 para retirar diferença
        // de versão/rodada dos bytes. NUNCA persistir como rodada.
        let cmp=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_COMPARADOR_RODADA"),versao:s571_hex("V21_COMPARADOR_VERSAO"),
            cfg:s571_hex("V21_COMPARADOR_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let x=m.checkpoint_sessao(&tr,cmp,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("comparador.bin"),&x).unwrap();
        println!("S571 12 efeitos desde a retomada: {cont:?}; bytes reencodificados somente para comparação S562");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s576_continuar_em_trecho(){
        if std::env::var_os("V21_CONTINUAR_TRECHO_PRIVADO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("retomado.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),3);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),0);
        let mut cont=[0usize;3];let limite=192usize;
        for _ in 0..limite{
            let Some(e)=continuar_s556_um_efeito(&mut m)else{println!("S576 guarda posterior pendente, conservar estado");break;};
            assert!(e<3);cont[e as usize]+=1;
        }
        assert_eq!(m.uints.quantidade(),0);
        println!("S576 trecho efetivo: efeitos={cont:?}, visitas={}, brotos={:?}, ativos={}, demandas={}",m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),m.emissoes_ustr_ativas_sem_candidato.len(),m.demandas_nascimento_pendentes.len());
        // Nova identidade experimental, não rebatizar o estado
        // como se a versão anterior tivesse executado este trecho.
        let novo=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_NOVA_RODADA"),versao:s571_hex("GITHUB_SHA"),
            cfg:s571_hex("V21_NOVA_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let max=768usize<<20;
        let raw=m.checkpoint_sessao(&tr,novo,max,10_000_000).expect("S576 legado diagnóstico, limite bruto operacional");
        let c=m.checkpoint_sessao_formato(&tr,novo,max,10_000_000,true).expect("S576 trecho compacto");
        std::fs::write(dir.join("nova.bin"),&c).unwrap();std::fs::write(dir.join("nova_legado.bin"),&raw).unwrap();
        println!("S576 estado salvo localmente: legado {} bytes, compacto {} bytes; novo teste deriva de âncora S549",raw.len(),c.len());
        let e=continuar_s556_um_efeito(&mut m);let x=m.checkpoint_sessao(&tr,novo,max,10_000_000).unwrap();
        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
        println!("S576 referência após fronteira seguinte={e:?}, nenhuma publicação bruta");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s583_continuar_em_trecho(){
        if std::env::var_os("V21_CONTINUAR_TRECHO_S583").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_formato(&tr,id,1024usize<<20,10_000_000,true).unwrap(),d);
        let e=continuar_s556_um_efeito(&mut m);assert!(e.is_some(),"S583 nenhuma fronteira física na âncora");
        println!("S583 efeito de âncora {e:?}");
        std::fs::write(dir.join("verificar_ancora.bin"),m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap()).unwrap();
        println!("S583 primeira fronteira da âncora restaurada");
        let mut cont=[0usize;3];let limite=96usize;
        for _ in 0..limite{
            let Some(e)=continuar_s556_um_efeito(&mut m)else{println!("S583 guarda posterior pendente, conservar estado");break;};
            assert!(e<3);cont[e as usize]+=1;
        }
        assert_eq!(m.uints.quantidade(),0);
        println!("S583 trecho efetivo: efeitos={cont:?}, visitas={}, brotos={:?}, ativos={}, demandas={}",m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),m.emissoes_ustr_ativas_sem_candidato.len(),m.demandas_nascimento_pendentes.len());
        // Nova identidade experimental, não rebatizar o estado
        // como se a versão anterior tivesse executado este trecho.
        let novo=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_NOVA_RODADA"),versao:s571_hex("GITHUB_SHA"),
            cfg:s571_hex("V21_NOVA_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let max=1024usize<<20;
        let raw=m.checkpoint_sessao(&tr,novo,max,10_000_000).expect("S583 legado diagnóstico, limite bruto operacional");
        let c=m.checkpoint_sessao_codec(&tr,novo,max,10_000_000,12).expect("S583 trecho compacto");
        std::fs::write(dir.join("nova.bin"),&c).unwrap();std::fs::write(dir.join("nova_legado.bin"),&raw).unwrap();
        println!("S583 estado salvo localmente: legado {} bytes, compacto {} bytes; novo teste deriva de âncora S578",raw.len(),c.len());
        let e=continuar_s556_um_efeito(&mut m);let x=m.checkpoint_sessao(&tr,novo,max,10_000_000).unwrap();
        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
        println!("S583 referência após fronteira seguinte={e:?}, nenhuma publicação bruta");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s583_retomar_trecho(){
        if std::env::var_os("V21_RESTAURAR_TRECHO_PRIVADO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("nova.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        if let Ok(legado)=std::fs::read(dir.join("nova_legado.bin")){
            assert_eq!(legado,m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap());
        }
        let e=continuar_s556_um_efeito(&mut m);
        let x=m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado_novo.bin"),&x).unwrap();
        println!("S583 trecho compacto retomado: efeito seguinte={e:?}, formações={}",m.brotos_em_curso.quantidade());
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s592_continuar_em_trecho(){
        if std::env::var_os("V21_CONTINUAR_TRECHO_S592").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let e=continuar_s556_um_efeito(&mut m);assert!(e.is_some(),"S592 nenhuma fronteira física na âncora");
        println!("S592 efeito de âncora {e:?}");
        std::fs::write(dir.join("verificar_ancora.bin"),m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap()).unwrap();
        println!("S592 primeira fronteira da âncora restaurada");
        if std::env::var_os("V21_VERIFICAR_ANCORA_S592").is_some(){return;}
        let mut cont=[0usize;3];let limite=256usize;
        for _ in 0..limite{
            let Some(e)=continuar_s556_um_efeito(&mut m)else{println!("S592 guarda posterior pendente, conservar estado");break;};
            assert!(e<3);cont[e as usize]+=1;
        }
        assert_eq!(m.uints.quantidade(),0);
        println!("S592 trecho efetivo: efeitos={cont:?}, visitas={}, brotos={:?}, ativos={}, demandas={}",m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),m.emissoes_ustr_ativas_sem_candidato.len(),m.demandas_nascimento_pendentes.len());
        // Nova identidade experimental, não rebatizar o estado
        // como se a versão anterior tivesse executado este trecho.
        let novo=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_NOVA_RODADA"),versao:s571_hex("GITHUB_SHA"),
            cfg:s571_hex("V21_NOVA_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let max=1024usize<<20;
        let raw=m.checkpoint_sessao(&tr,novo,max,10_000_000).expect("S592 legado diagnóstico, limite bruto operacional");
        let c=m.checkpoint_sessao_codec(&tr,novo,max,10_000_000,12).expect("S592 trecho compacto");
        std::fs::write(dir.join("nova.bin"),&c).unwrap();std::fs::write(dir.join("nova_legado.bin"),&raw).unwrap();
        println!("S592 estado salvo localmente: legado {} bytes, compacto {} bytes; novo teste deriva de âncora S583",raw.len(),c.len());
        let e=continuar_s556_um_efeito(&mut m);let x=m.checkpoint_sessao(&tr,novo,max,10_000_000).unwrap();
        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
        println!("S592 referência após fronteira seguinte={e:?}, nenhuma publicação bruta");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s592_retomar_trecho(){
        if std::env::var_os("V21_RESTAURAR_TRECHO_PRIVADO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("nova.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        if let Ok(legado)=std::fs::read(dir.join("nova_legado.bin")){
            assert_eq!(legado,m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap());
        }
        let e=continuar_s556_um_efeito(&mut m);
        let x=m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado_novo.bin"),&x).unwrap();
        println!("S592 trecho compacto retomado: efeito seguinte={e:?}, formações={}",m.brotos_em_curso.quantidade());
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s610_continuar_em_trecho(){
        if std::env::var_os("V21_CONTINUAR_TRECHO_S610").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let p=m.ustrs.plano_regional().unwrap();
        for (_,b,_) in m.brotos_em_curso.iter(){let forma=p.forma(b.mae_id()).unwrap();for pr in p.pontas(b.mae_id()).unwrap(){let trilho=p.trilho(pr).unwrap();assert!(b.provar_trilho_preservado(&forma,pr.prolongamento,trilho.terminal,300000).unwrap().0);}}
        println!("S610 84 trilhos maternos preservados");
        for _ in 0..12{assert!(matches!(continuar_s556_um_efeito(&mut m),Some(0|1)));}
        std::fs::write(dir.join("verificar_ancora.bin"),m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap()).unwrap();
        println!("S610 12 fronteiras da âncora restauradas");
        if std::env::var_os("V21_VERIFICAR_ANCORA_S610").is_some(){return;}
        let mut cont=[0usize;3];let limite=96usize;
        for _ in 0..limite{
            let Some(e)=continuar_s556_um_efeito(&mut m)else{println!("S610 guarda posterior pendente, conservar estado");break;};
            assert!(e<2);cont[e as usize]+=1;
        }
        assert_eq!(m.uints.quantidade(),0);
        println!("S610 trecho efetivo: efeitos={cont:?}, visitas={}, brotos={:?}, ativos={}, demandas={}",m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),m.emissoes_ustr_ativas_sem_candidato.len(),m.demandas_nascimento_pendentes.len());
        // Nova identidade experimental, não rebatizar o estado
        // como se a versão anterior tivesse executado este trecho.
        let novo=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_NOVA_RODADA"),versao:s571_hex("GITHUB_SHA"),
            cfg:s571_hex("V21_NOVA_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let max=1024usize<<20;
        let raw=m.checkpoint_sessao(&tr,novo,max,10_000_000).expect("S610 legado diagnóstico, limite bruto operacional");
        let c=m.checkpoint_sessao_codec(&tr,novo,max,10_000_000,12).expect("S610 trecho compacto");
        std::fs::write(dir.join("nova.bin"),&c).unwrap();std::fs::write(dir.join("nova_legado.bin"),&raw).unwrap();
        println!("S610 estado salvo localmente: legado {} bytes, compacto {} bytes; novo teste deriva de âncora S592",raw.len(),c.len());
        let e=continuar_s556_um_efeito(&mut m);let x=m.checkpoint_sessao(&tr,novo,max,10_000_000).unwrap();
        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
        println!("S610 referência após fronteira seguinte={e:?}, nenhuma publicação bruta");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s610_retomar_trecho(){
        if std::env::var_os("V21_RESTAURAR_TRECHO_PRIVADO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("nova.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        if let Ok(legado)=std::fs::read(dir.join("nova_legado.bin")){
            assert_eq!(legado,m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap());
        }
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let p=m.ustrs.plano_regional().unwrap();
        for (_,b,_) in m.brotos_em_curso.iter(){let forma=p.forma(b.mae_id()).unwrap();for pr in p.pontas(b.mae_id()).unwrap(){let trilho=p.trilho(pr).unwrap();assert!(b.provar_trilho_preservado(&forma,pr.prolongamento,trilho.terminal,300000).unwrap().0);}}
        println!("S610 84 trilhos maternos preservados");
        let e=continuar_s556_um_efeito(&mut m);
        let x=m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado_novo.bin"),&x).unwrap();
        println!("S610 trecho compacto retomado: efeito seguinte={e:?}, formações={}",m.brotos_em_curso.quantidade());
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s622_continuar_em_trecho(){
        if std::env::var_os("V21_CONTINUAR_TRECHO_S622").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let p=m.ustrs.plano_regional().unwrap();
        for (_,b,_) in m.brotos_em_curso.iter(){let forma=p.forma(b.mae_id()).unwrap();for pr in p.pontas(b.mae_id()).unwrap(){let trilho=p.trilho(pr).unwrap();assert!(b.provar_trilho_preservado(&forma,pr.prolongamento,trilho.terminal,300000).unwrap().0);}}
        println!("S622 84 trilhos maternos preservados");
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal};
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22820687010698407)};
        let b=TempoDependente{base:BaseTemporal(5),atraso:crate::Duracao::de_femtossegundos(22820886418341022)};
        m.executar_lote_misto_independente(a,b,true).expect("S622 lote misto certificado");
        std::fs::write(dir.join("verificar_ancora.bin"),m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap()).unwrap();
        println!("S622 lote misto da âncora restaurado");
        if std::env::var_os("V21_VERIFICAR_ANCORA_S622").is_some(){return;}
        let mut cont=[0usize;3];let limite=48usize;
        for _ in 0..limite{
            let Some(e)=continuar_s556_um_efeito(&mut m)else{println!("S622 guarda posterior pendente, conservar estado");break;};
            assert!(e<2);cont[e as usize]+=1;
        }
        assert_eq!(m.uints.quantidade(),0);
        println!("S622 trecho efetivo: efeitos={cont:?}, visitas={}, brotos={:?}, ativos={}, demandas={}",m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),m.emissoes_ustr_ativas_sem_candidato.len(),m.demandas_nascimento_pendentes.len());
        // Nova identidade experimental, não rebatizar o estado
        // como se a versão anterior tivesse executado este trecho.
        let novo=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_NOVA_RODADA"),versao:s571_hex("GITHUB_SHA"),
            cfg:s571_hex("V21_NOVA_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let max=1024usize<<20;
        let raw=m.checkpoint_sessao(&tr,novo,max,10_000_000).expect("S622 legado diagnóstico, limite bruto operacional");
        let c=m.checkpoint_sessao_codec(&tr,novo,max,10_000_000,12).expect("S622 trecho compacto");
        std::fs::write(dir.join("nova.bin"),&c).unwrap();std::fs::write(dir.join("nova_legado.bin"),&raw).unwrap();
        println!("S622 estado salvo localmente: legado {} bytes, compacto {} bytes; novo teste deriva de âncora S610",raw.len(),c.len());
        let e=continuar_s556_um_efeito(&mut m);let x=m.checkpoint_sessao(&tr,novo,max,10_000_000).unwrap();
        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
        println!("S622 referência após fronteira seguinte={e:?}, nenhuma publicação bruta");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s622_retomar_trecho(){
        if std::env::var_os("V21_RESTAURAR_TRECHO_PRIVADO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("nova.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        if let Ok(legado)=std::fs::read(dir.join("nova_legado.bin")){
            assert_eq!(legado,m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap());
        }
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let p=m.ustrs.plano_regional().unwrap();
        for (_,b,_) in m.brotos_em_curso.iter(){let forma=p.forma(b.mae_id()).unwrap();for pr in p.pontas(b.mae_id()).unwrap(){let trilho=p.trilho(pr).unwrap();assert!(b.provar_trilho_preservado(&forma,pr.prolongamento,trilho.terminal,300000).unwrap().0);}}
        println!("S622 84 trilhos maternos preservados");
        let e=continuar_s556_um_efeito(&mut m);
        let x=m.checkpoint_sessao(&tr,id,1024usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado_novo.bin"),&x).unwrap();
        println!("S622 trecho compacto retomado: efeito seguinte={e:?}, formações={}",m.brotos_em_curso.quantidade());
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s578_continuar_em_trecho(){
        if std::env::var_os("V21_CONTINUAR_TRECHO_S578").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_formato(&tr,id,768usize<<20,10_000_000,true).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),4);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),6);
        assert_eq!(continuar_s556_um_efeito(&mut m),Some(1));
        std::fs::write(dir.join("verificar_ancora.bin"),m.checkpoint_sessao(&tr,id,768usize<<20,10_000_000).unwrap()).unwrap();
        println!("S578 primeira fronteira da âncora restaurada");
        let mut cont=[0usize;3];let limite=192usize;
        for _ in 0..limite{
            let Some(e)=continuar_s556_um_efeito(&mut m)else{println!("S578 guarda posterior pendente, conservar estado");break;};
            assert!(e<3);cont[e as usize]+=1;
        }
        assert_eq!(m.uints.quantidade(),0);
        println!("S578 trecho efetivo: efeitos={cont:?}, visitas={}, brotos={:?}, ativos={}, demandas={}",m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),m.emissoes_ustr_ativas_sem_candidato.len(),m.demandas_nascimento_pendentes.len());
        // Nova identidade experimental, não rebatizar o estado
        // como se a versão anterior tivesse executado este trecho.
        let novo=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_NOVA_RODADA"),versao:s571_hex("GITHUB_SHA"),
            cfg:s571_hex("V21_NOVA_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let max=768usize<<20;
        let raw=m.checkpoint_sessao(&tr,novo,max,10_000_000).expect("S578 legado diagnóstico, limite bruto operacional");
        let c=m.checkpoint_sessao_formato(&tr,novo,max,10_000_000,true).expect("S578 trecho compacto");
        std::fs::write(dir.join("nova.bin"),&c).unwrap();std::fs::write(dir.join("nova_legado.bin"),&raw).unwrap();
        println!("S578 estado salvo localmente: legado {} bytes, compacto {} bytes; novo teste deriva de âncora S576",raw.len(),c.len());
        let e=continuar_s556_um_efeito(&mut m);let x=m.checkpoint_sessao(&tr,novo,max,10_000_000).unwrap();
        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
        println!("S578 referência após fronteira seguinte={e:?}, nenhuma publicação bruta");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s579_codec_referencias(){
        if std::env::var_os("V21_TESTAR_CODEC_REFERENCIAS").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let modo=std::env::var("V21_TESTAR_CODEC_REFERENCIAS").unwrap();let d=std::fs::read(dir.join(if modo=="produzir"{"ancora.bin"}else{"ref.bin"})).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,if modo=="produzir"{10}else{11}).unwrap(),d);
        let max=768usize<<20;
        assert_eq!(m.brotos_em_curso.quantidade(),4);
        let raw=m.checkpoint_sessao(&tr,id,max,10_000_000).unwrap();
        if modo=="produzir"{
            let c=m.checkpoint_sessao_codec(&tr,id,max,10_000_000,11).unwrap();
            assert!(c.len()<d.len());
            let o=m.onda_intervalar.as_ref().unwrap();let(mut trf,mut lrf,mut total)=(0usize,0usize,0usize);
            for (&u,rs) in &m.registros_intervalares_estacao{for r in rs{
                total+=1;if o.tempo_visita_confirmada(r.sinal,u)==Some(r.tempo){trf+=1;}
                if o.limites(r.tempo).unwrap()==r.marca.chegou{lrf+=1;}
            }}
            std::fs::write(dir.join("ref.bin"),&c).unwrap();std::fs::write(dir.join("legado.bin"),&raw).unwrap();
            println!("S579 estado real: {total} marcas, {trf} referências de tempo, {lrf} referências de limite; codec10 {} bytes, codec11 {} bytes, legado {} bytes",d.len(),c.len(),raw.len());
        }else{
            assert_eq!(raw,std::fs::read(dir.join("legado.bin")).unwrap());
        }
        assert_eq!(continuar_s556_um_efeito(&mut m),Some(1));
        let x=m.checkpoint_sessao(&tr,id,max,10_000_000).unwrap();
        std::fs::write(dir.join(if modo=="produzir"{"continuo.bin"}else{"retomado_novo.bin"}),&x).unwrap();
        println!("S579 referência histórica e expiração reproduzidas: {modo}");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s585_codec_gate(){
        if std::env::var_os("V21_TESTAR_CODEC_GATE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let modo=std::env::var("V21_TESTAR_CODEC_GATE").unwrap();let d=std::fs::read(dir.join(if modo=="produzir"{"ancora.bin"}else{"ref.bin"})).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,if modo=="produzir"{10}else{12}).unwrap(),d);
        let max=768usize<<20;
        assert_eq!(m.brotos_em_curso.quantidade(),4);
        let raw=m.checkpoint_sessao(&tr,id,max,10_000_000).unwrap();
        if modo=="produzir"{
            let c=m.checkpoint_sessao_codec(&tr,id,max,10_000_000,12).unwrap();
            assert!(c.len()<d.len());
            let o=m.onda_intervalar.as_ref().unwrap();let(mut trf,mut lrf,mut total)=(0usize,0usize,0usize);
            for (&u,rs) in &m.registros_intervalares_estacao{for r in rs{
                total+=1;if o.tempo_visita_confirmada(r.sinal,u)==Some(r.tempo){trf+=1;}
                if o.limites(r.tempo).unwrap()==r.marca.chegou{lrf+=1;}
            }}
            std::fs::write(dir.join("ref.bin"),&c).unwrap();std::fs::write(dir.join("legado.bin"),&raw).unwrap();
            println!("S585 gate: {} decisões, {} bytes original, {} bytes candidato",m.gate_ril.as_ref().unwrap().decisoes.len(),m.checkpoint_gate_intervalar(max).unwrap().len(),m.checkpoint_gate_formato(max,true).unwrap().len());
            println!("S585 estado real: {total} marcas, {trf} referências de tempo, {lrf} referências de limite; codec10 {} bytes, codec12 {} bytes, legado {} bytes",d.len(),c.len(),raw.len());
        }else{
            assert_eq!(raw,std::fs::read(dir.join("legado.bin")).unwrap());
        }
        assert_eq!(continuar_s556_um_efeito(&mut m),Some(1));
        let x=m.checkpoint_sessao(&tr,id,max,10_000_000).unwrap();
        std::fs::write(dir.join(if modo=="produzir"{"continuo.bin"}else{"retomado_novo.bin"}),&x).unwrap();
        println!("S585 referência histórica e expiração reproduzidas: {modo}");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s588_inventario_prospectivo_gate(){
        if std::env::var_os("V21_TESTAR_INVENTARIO_GATE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        // S588: inventário de elegibilidade no catálogo estático,
        // não emitido, não autorizado a saltar agenda. Entradas e
        // geometria futuras podem exigir nova prova.
        use crate::adam::pcrt::intervalo_causal::{MarcaIntervalar,TempoDependente};
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let plano=m.plano_coorte_estatica.as_ref().unwrap();
        let mut positivos=BTreeMap::new();let mut inc=0usize;let mut vistos=0usize;
        for &u in &plano.alvos_ril{
            let centro=p.material().snapshot().centro(u).unwrap();let mut ms=vec![];
            for (&s,&(base,raiz)) in &plano.entradas{
                if let Some(&atraso)=plano.mapas[&raiz].get(&u){
                    let t=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(atraso)};
                    let dados=m.sinais.dados(s).unwrap();let chegou=o.limites(t).unwrap();
                    ms.push((s,MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou},t));
                }
            }
            let marcas=ms.iter().map(|(_,m,t)|(*m,*t)).collect::<Vec<_>>();
            for &(s,marca,t) in &ms{
                vistos+=1;
                match g.autoriza_grupo_intervalar(centro,&marcas,t,marca.id,o).unwrap(){
                    Ok(ids)=>{let sim=ids.contains(&marca.id);
                        if let Some(&ant)=g.decisoes.get(&(u,s)){assert_eq!(sim,ant);}
                        if sim{positivos.insert((u,s),t);}
                    },
                    Err(_)=>{inc+=1;}
                }
            }
        }
        for (&k,&v) in &g.decisoes{if v{assert!(positivos.contains_key(&k)||inc>0);}}
        let mut consumidos=BTreeMap::new();
        for q in &m.terminais_ustr_sem_exposicao{assert!(consumidos.insert((q.sinal,q.fonte),q.tempo).is_none());}
        for e in m.emissoes_ustr_expiradas_sem_receptor.iter().chain(&m.emissoes_ustr_ativas_sem_candidato){
            let q=e.pedido;assert!(consumidos.insert((q.sinal,q.fonte),q.tempo).is_none());
        }
        let mut restantes=0usize;let mut primeiro=None;let mut ultimo=None;let mut validos=0usize;
        for (&(u,s),&t) in &positivos{
            for pr in p.pontas(u).unwrap(){
                let t=t.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if let Some(&ant)=consumidos.get(&(s,pr)){assert_eq!(t,ant);validos+=1;continue;}
                restantes+=1;let li=o.limites(t).unwrap();
                primeiro=Some(primeiro.map_or(li.minimo,|x:Instante|x.min(li.minimo)));
                ultimo=Some(ultimo.map_or(li.maximo,|x:Instante|x.max(li.maximo)));
            }
        }
        if inc==0{assert_eq!(validos,consumidos.len());}
        println!("S588 inventário estático: alvos {}, visitas relevantes {vistos}, decisões positivas {}, indeterminadas {inc}, terminais consumidos verificados {validos}/{}, potenciais restantes {restantes}, primeira/última cotas {primeiro:?}/{ultimo:?}, janelas abertas {}",plano.alvos_ril.len(),positivos.len(),consumidos.len(),m.janelas_resposta_gate.keys().filter(|k|!m.janelas_vencidas_sem_resposta.contains_key(k)).count());
        assert_eq!(m.checkpoint_sessao_formato(&tr,id,768usize<<20,10_000_000,true).unwrap(),d);
        println!("S588 estado íntegro, nenhuma visita ou terminal publicado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s589_proxima_fronteira_relevante(){
        if std::env::var_os("V21_SONDA_FRONTEIRA_RELEVANTE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let mut tempo_sonda=std::time::Duration::ZERO;let mut tempo_ref=std::time::Duration::ZERO;
        for _ in 0..12{
            let a=std::time::Instant::now();let (tipo,t)=m.proxima_fronteira_relevante_sonda().expect("S589 sonda resolvida");tempo_sonda+=a.elapsed();
            let a=std::time::Instant::now();let x=continuar_s556_um_efeito(&mut m).expect("S589 referência");tempo_ref+=a.elapsed();
            assert_eq!(x,tipo);
            let o=m.onda_intervalar.as_ref().unwrap();
            assert!(m.ultimo_lote_intervalar.iter().any(|&v|o.ordem_tempos(v,t).ok()==Some(OrdemProvada::MesmoQuantum)));
        }
        println!("S589 12 fronteiras relevantes iguais: seleção estática {tempo_sonda:?}, referência com execução {tempo_ref:?}; não motor alternativo");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s580_radial_segmentos(){
        if std::env::var_os("V21_TESTAR_RADIAL_SEGMENTOS").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        let o=m.onda_intervalar.as_ref().unwrap();let t=*m.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;let g=m.gate_ril.as_ref().unwrap();
        for (id,b,_) in m.brotos_em_curso.iter().take(2){
            let (_,d)=m.demandas_brotos_ativos.get(&id).unwrap();
            let (lado,campo)=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()).find(|(_,c)|c.localizar(b.mae_centro()).unwrap()==Some(d.celula)).unwrap();
            let outras=m.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,b,_)|b.envolvente().unwrap()).collect::<Vec<_>>();
            let r=super::super::uint_posicao_local::sondar_primeiro_radial_maduro(malha,reg,b,&outras,lado,campo,d.celula,li.minimo,20_000_000,256,300000).unwrap();
            println!("S580 direção real broto {id}: {r:?}; nenhum destino publicado");
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        println!("S580 estado íntegro após sondas");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s582_radial_orcamento(){
        if std::env::var_os("V21_TESTAR_RADIAL_ORCAMENTO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        let o=m.onda_intervalar.as_ref().unwrap();let t=*m.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;let g=m.gate_ril.as_ref().unwrap();
        for (id,b,_) in m.brotos_em_curso.iter().take(2){
            let (_,d)=m.demandas_brotos_ativos.get(&id).unwrap();
            let (lado,campo)=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()).find(|(_,c)|c.localizar(b.mae_centro()).unwrap()==Some(d.celula)).unwrap();
            let outras=m.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,b,_)|b.envolvente().unwrap()).collect::<Vec<_>>();
            let r=super::super::uint_posicao_local::sondar_primeiro_radial_maduro(malha,reg,b,&outras,lado,campo,d.celula,li.minimo,20_000_000,1_000_000,300000).unwrap();
            println!("S582 direção real broto {id}: {r:?}; nenhum destino publicado");
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        println!("S582 estado íntegro após sondas");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s595_radial_cinco(){
        if std::env::var_os("V21_S595_RADIAL_CINCO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        let o=m.onda_intervalar.as_ref().unwrap();let t=*m.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;let g=m.gate_ril.as_ref().unwrap();
        for (id,b,_) in m.brotos_em_curso.iter(){
            let (_,d)=m.demandas_brotos_ativos.get(&id).unwrap();
            let (lado,campo)=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()).find(|(_,c)|c.localizar(b.mae_centro()).unwrap()==Some(d.celula)).unwrap();
            let outras=m.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,b,_)|b.envolvente().unwrap()).collect::<Vec<_>>();
            let r=super::super::uint_posicao_local::sondar_primeiro_radial_maduro(malha,reg,b,&outras,lado,campo,d.celula,li.minimo,20_000_000,1_000_000,300000).unwrap();
            println!("S595 direção real broto {id}: {r:?}; nenhum destino publicado");
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S595 estado íntegro após sondas");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s597_sonda_saida_seis(){
        if std::env::var_os("V21_S597_SONDA_SAIDA").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use super::super::{ustr_volume_uint::{RegistroBrotamentoMaterial,PosBrotoMaterial},uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal,uint_volume_regional::{varredura_primeiro_passo_broto,varredura_frente_pos_broto}};
        let o=m.onda_intervalar.as_ref().unwrap();let t=*m.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let a=o.relogios_para_prova();let mut npos=0;let mut frentes=0;
        for (id,b,_) in m.brotos_em_curso.iter(){
            let q=b.centro();let c=b.mae_centro();let dir=DirecaoLocal::nova([(q.x-c.x).signum()as i8,(q.y-c.y).signum()as i8,(q.z-c.z).signum()as i8]).unwrap();
            let outras=m.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,r,_)|r.envolvente().unwrap()).collect::<Vec<_>>();
            let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),q,dir,100).unwrap();
            let d=mig.centro_no_passo(1).unwrap();let t=mig.tempo_passo(1).unwrap();
            let saida=varredura_primeiro_passo_broto(malha,reg,b,d,&outras,li,300000).unwrap();
            println!("S597 primeira saída prospectiva id={id}: {saida:?}");
            if !saida.is_some_and(|(l,_)|l){continue;}
            let raw=b.checkpoint();
            let mut pos=PosBrotoMaterial::novo(RegistroBrotamentoMaterial::restaurar_checkpoint(&raw).unwrap(),b.quantidade_camadas()-1,mig,a,t,300000,|x,y,r|x==q&&y==d&&r==b.raio_semente()).unwrap();
            npos+=1;let mut count=0;let(mut pausas,mut retomadas)=(0usize,0usize);
            for _ in 0..256 {
                if let Some(f)=pos.sonda_expansao_pausada(){
                    if varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true){
                        assert!(pos.retomar_relogios(a,pos.tempo_publicado(),false,true,|_,_,_|true));retomadas+=1;
                    }
                }
                let f=pos.proxima_frente(a).unwrap();let raw=pos.checkpoint();
                let mut bloq=outras.clone();bloq.push(crate::espaco::influencia::Caixa::ponto(f.centro));
                assert!(varredura_frente_pos_broto(malha,reg,&pos,f,&bloq,li,300000).unwrap().is_none());
                assert_eq!(raw,pos.checkpoint());
                let livre=varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true);
                if !livre{
                    let (c,r,n)=pos.estado_fisico().unwrap();
                    if f.centro==c&&f.raio==r+1&&f.recuperadas==n{
                        if let Some(voxel)=pos.testemunha_materna(f,300000){
                            assert!(pos.pausar_frente_unica(a,f,|p,x|p.testemunha_materna(x,300000)==Some(voxel)));
                            pausas+=1;continue;
                        }
                    }
                    println!("S597 fronteira não certificada id={id}: {f:?}");break;
                }
                assert!(pos.confirmar_frente(a,f,|_,_|livre));count+=1;
            }
            frentes+=count;println!("S597 broto {id}: {count} fronteiras, pausas={pausas}, retomadas={retomadas}, estado prospectivo={:?}",pos.estado_fisico());
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S597 {npos}/6 saídas, {frentes} fronteiras de matéria; estado integral intacto; sem desprendimento publicado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s599_migracao_radial_real(){
        if std::env::var_os("V21_S599_MIGRACAO_RADIAL").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use super::super::{ustr_volume_uint::{RegistroBrotamentoMaterial,PosBrotoMaterial},uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal,uint_volume_regional::{varredura_primeiro_passo_broto,varredura_frente_pos_broto}};
        let o=m.onda_intervalar.as_ref().unwrap();let t=*m.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let g=m.gate_ril.as_ref().unwrap();
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        let a=o.relogios_para_prova();let mut npos=0;let mut frentes=0;
        for (id,b,_) in m.brotos_em_curso.iter(){
            let q=b.centro();let c=b.mae_centro();let dir=DirecaoLocal::nova([(q.x-c.x).signum()as i8,(q.y-c.y).signum()as i8,(q.z-c.z).signum()as i8]).unwrap();
            let outras=m.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,r,_)|r.envolvente().unwrap()).collect::<Vec<_>>();
            let (_,demanda)=m.demandas_brotos_ativos.get(&id).unwrap();
            let (lado,campo)=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()).find(|(_,c)|c.localizar(b.mae_centro()).unwrap()==Some(demanda.celula)).unwrap();
            let radial=super::super::uint_posicao_local::sondar_primeiro_radial_maduro(malha,reg,b,&outras,lado,campo,demanda.celula,li.minimo,20_000_000,1_000_000,300000).unwrap();
            println!("S599 destino radial prospectivo id={id}: {radial:?}");
            let Some((destino,passos,true))=radial.0 else{continue;};
            let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),q,dir,passos).unwrap();
            assert_eq!(mig.centro_no_passo(passos),Some(destino.centro));
            println!("S599 trajeto integral parametrizado id={id}, passos={passos}, fim={:?}",mig.tempo_passo(passos));
            let d=mig.centro_no_passo(1).unwrap();let t=mig.tempo_passo(1).unwrap();
            let saida=varredura_primeiro_passo_broto(malha,reg,b,d,&outras,li,300000).unwrap();
            println!("S599 primeira saída prospectiva id={id}: {saida:?}");
            if !saida.is_some_and(|(l,_)|l){continue;}
            let raw=b.checkpoint();
            let mut pos=PosBrotoMaterial::novo(RegistroBrotamentoMaterial::restaurar_checkpoint(&raw).unwrap(),b.quantidade_camadas()-1,mig,a,t,300000,|x,y,r|x==q&&y==d&&r==b.raio_semente()).unwrap();
            npos+=1;let mut count=0;let(mut pausas,mut retomadas)=(0usize,0usize);
            for _ in 0..512 {
                if let Some(f)=pos.sonda_expansao_pausada(){
                    if varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true){
                        assert!(pos.retomar_relogios(a,pos.tempo_publicado(),false,true,|_,_,_|true));retomadas+=1;
                    }
                }
                let f=pos.proxima_frente(a).unwrap();let raw=pos.checkpoint();
                let mut bloq=outras.clone();bloq.push(crate::espaco::influencia::Caixa::ponto(f.centro));
                assert!(varredura_frente_pos_broto(malha,reg,&pos,f,&bloq,li,300000).unwrap().is_none());
                assert_eq!(raw,pos.checkpoint());
                let livre=varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true);
                if !livre{
                    let (c,r,n)=pos.estado_fisico().unwrap();
                    if f.centro==c&&f.raio==r+1&&f.recuperadas==n{
                        if let Some(voxel)=pos.testemunha_materna(f,300000){
                            assert!(pos.pausar_frente_unica(a,f,|p,x|p.testemunha_materna(x,300000)==Some(voxel)));
                            pausas+=1;continue;
                        }
                    }
                    println!("S599 fronteira não certificada id={id}: {f:?}");break;
                }
                assert!(pos.confirmar_frente(a,f,|_,_|livre));count+=1;
            }
            frentes+=count;println!("S599 broto {id}: {count} fronteiras, pausas={pausas}, retomadas={retomadas}, estado prospectivo={:?}",pos.estado_fisico());
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S599 {npos}/6 saídas, {frentes} fronteiras de matéria; estado integral intacto; sem desprendimento publicado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s603_lote_recuperacao_extenso(){
        if std::env::var_os("V21_S603_LOTE_EXTENSO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use super::super::{ustr_volume_uint::{RegistroBrotamentoMaterial,PosBrotoMaterial},uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal,uint_volume_regional::{varredura_primeiro_passo_broto,varredura_frente_pos_broto}};
        let o=m.onda_intervalar.as_ref().unwrap();let t=*m.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let g=m.gate_ril.as_ref().unwrap();
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        let a=o.relogios_para_prova();let mut npos=0;let mut frentes=0;
        for (id,b,_) in m.brotos_em_curso.iter(){
            let q=b.centro();let c=b.mae_centro();let dir=DirecaoLocal::nova([(q.x-c.x).signum()as i8,(q.y-c.y).signum()as i8,(q.z-c.z).signum()as i8]).unwrap();
            let outras=m.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,r,_)|r.envolvente().unwrap()).collect::<Vec<_>>();
            let (_,demanda)=m.demandas_brotos_ativos.get(&id).unwrap();
            let (lado,campo)=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()).find(|(_,c)|c.localizar(b.mae_centro()).unwrap()==Some(demanda.celula)).unwrap();
            let radial=super::super::uint_posicao_local::sondar_primeiro_radial_maduro(malha,reg,b,&outras,lado,campo,demanda.celula,li.minimo,20_000_000,1_000_000,300000).unwrap();
            println!("S603 destino radial prospectivo id={id}: {radial:?}");
            let Some((destino,passos,true))=radial.0 else{continue;};
            let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),q,dir,passos).unwrap();
            assert_eq!(mig.centro_no_passo(passos),Some(destino.centro));
            println!("S603 trajeto integral parametrizado id={id}, passos={passos}, fim={:?}",mig.tempo_passo(passos));
            let d=mig.centro_no_passo(1).unwrap();let t=mig.tempo_passo(1).unwrap();
            let saida=varredura_primeiro_passo_broto(malha,reg,b,d,&outras,li,300000).unwrap();
            println!("S603 primeira saída prospectiva id={id}: {saida:?}");
            if !saida.is_some_and(|(l,_)|l){continue;}
            let raw=b.checkpoint();
            let mut pos=PosBrotoMaterial::novo(RegistroBrotamentoMaterial::restaurar_checkpoint(&raw).unwrap(),b.quantidade_camadas()-1,mig,a,t,300000,|x,y,r|x==q&&y==d&&r==b.raio_semente()).unwrap();
            npos+=1;let mut count=0;let(mut pausas,mut retomadas)=(0usize,0usize);
            let limite=pos.tempo_publicado().somar(super::super::parametros::USTR_RECUPERACAO_VOLUME).unwrap();
            let mut lotes=0;let mut camadas_lote=0u128;
            for _ in 0..512 {
                if let Some(f)=pos.sonda_expansao_pausada(){
                    if varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true){
                        assert!(pos.retomar_relogios(a,pos.tempo_publicado(),false,true,|_,_,_|true));retomadas+=1;
                    }
                }
                if let Some(f)=pos.propor_lote_recuperacao(a,limite){
                    let antes=pos.estado_fisico().unwrap().2;let antigo=pos.checkpoint();
                    if f.recuperadas>antes+1{
                        let livre=varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true);
                        if pos.confirmar_lote_recuperacao(a,f,|_,_|livre){lotes+=1;camadas_lote+=f.recuperadas-antes;continue;}
                        assert_eq!(antigo,pos.checkpoint());
                    }
                }
                let f=pos.proxima_frente(a).unwrap();let raw=pos.checkpoint();
                let mut bloq=outras.clone();bloq.push(crate::espaco::influencia::Caixa::ponto(f.centro));
                assert!(varredura_frente_pos_broto(malha,reg,&pos,f,&bloq,li,300000).unwrap().is_none());
                assert_eq!(raw,pos.checkpoint());
                let livre=varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true);
                if !livre{
                    let (c,r,n)=pos.estado_fisico().unwrap();
                    if f.centro==c&&f.raio==r+1&&f.recuperadas==n{
                        if let Some(voxel)=pos.testemunha_materna(f,300000){
                            assert!(pos.pausar_frente_unica(a,f,|p,x|p.testemunha_materna(x,300000)==Some(voxel)));
                            pausas+=1;continue;
                        }
                    }
                    println!("S603 fronteira não certificada id={id}: {f:?}");break;
                }
                assert!(pos.confirmar_frente(a,f,|_,_|livre));count+=1;
            }
            frentes+=count;println!("S603 broto {id}: {count} fronteiras, pausas={pausas}, retomadas={retomadas}, estado prospectivo={:?}, lotes={lotes}, camadas_lote={camadas_lote}",pos.estado_fisico());
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S603 {npos}/6 saídas, {frentes} fronteiras de matéria; estado integral intacto; sem desprendimento publicado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s601_lote_recuperacao_real(){
        if std::env::var_os("V21_S601_LOTE_RECUPERACAO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use super::super::{ustr_volume_uint::{RegistroBrotamentoMaterial,PosBrotoMaterial},uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal,uint_volume_regional::{varredura_primeiro_passo_broto,varredura_frente_pos_broto}};
        let o=m.onda_intervalar.as_ref().unwrap();let t=*m.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;
        assert_eq!(m.brotos_em_curso.quantidade(),6);
        let g=m.gate_ril.as_ref().unwrap();
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        let a=o.relogios_para_prova();let mut npos=0;let mut frentes=0;
        for (id,b,_) in m.brotos_em_curso.iter(){
            let q=b.centro();let c=b.mae_centro();let dir=DirecaoLocal::nova([(q.x-c.x).signum()as i8,(q.y-c.y).signum()as i8,(q.z-c.z).signum()as i8]).unwrap();
            let outras=m.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,r,_)|r.envolvente().unwrap()).collect::<Vec<_>>();
            let (_,demanda)=m.demandas_brotos_ativos.get(&id).unwrap();
            let (lado,campo)=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()).find(|(_,c)|c.localizar(b.mae_centro()).unwrap()==Some(demanda.celula)).unwrap();
            let radial=super::super::uint_posicao_local::sondar_primeiro_radial_maduro(malha,reg,b,&outras,lado,campo,demanda.celula,li.minimo,20_000_000,1_000_000,300000).unwrap();
            println!("S601 destino radial prospectivo id={id}: {radial:?}");
            let Some((destino,passos,true))=radial.0 else{continue;};
            let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),q,dir,passos).unwrap();
            assert_eq!(mig.centro_no_passo(passos),Some(destino.centro));
            println!("S601 trajeto integral parametrizado id={id}, passos={passos}, fim={:?}",mig.tempo_passo(passos));
            let d=mig.centro_no_passo(1).unwrap();let t=mig.tempo_passo(1).unwrap();
            let saida=varredura_primeiro_passo_broto(malha,reg,b,d,&outras,li,300000).unwrap();
            println!("S601 primeira saída prospectiva id={id}: {saida:?}");
            if !saida.is_some_and(|(l,_)|l){continue;}
            let raw=b.checkpoint();
            let mut pos=PosBrotoMaterial::novo(RegistroBrotamentoMaterial::restaurar_checkpoint(&raw).unwrap(),b.quantidade_camadas()-1,mig,a,t,300000,|x,y,r|x==q&&y==d&&r==b.raio_semente()).unwrap();
            npos+=1;let mut count=0;let(mut pausas,mut retomadas)=(0usize,0usize);
            let mut comparados=0;
            for _ in 0..512 {
                if let Some(f)=pos.sonda_expansao_pausada(){
                    if varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true){
                        assert!(pos.retomar_relogios(a,pos.tempo_publicado(),false,true,|_,_,_|true));retomadas+=1;
                    }
                }
                let f=pos.proxima_frente(a).unwrap();let raw=pos.checkpoint();
                let mut bloq=outras.clone();bloq.push(crate::espaco::influencia::Caixa::ponto(f.centro));
                assert!(varredura_frente_pos_broto(malha,reg,&pos,f,&bloq,li,300000).unwrap().is_none());
                assert_eq!(raw,pos.checkpoint());
                let livre=varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true);
                if !livre{
                    let (c,r,n)=pos.estado_fisico().unwrap();
                    if f.centro==c&&f.raio==r+1&&f.recuperadas==n{
                        if let Some(voxel)=pos.testemunha_materna(f,300000){
                            assert!(pos.pausar_frente_unica(a,f,|p,x|p.testemunha_materna(x,300000)==Some(voxel)));
                            pausas+=1;
                            if comparados==0{
                                let bytes=pos.checkpoint();let mut micro=PosBrotoMaterial::restaurar_checkpoint(&bytes,a).unwrap();
                                let mut ultima=None;let mut n=0;
                                for _ in 0..256{
                                    let f1=micro.proxima_frente(a).unwrap();
                                    let (c1,r1,n1)=micro.estado_fisico().unwrap();
                                    if f1.centro!=c1||f1.raio!=r1||f1.recuperadas!=n1+1{break;}
                                    if varredura_frente_pos_broto(malha,reg,&micro,f1,&outras,li,300000).unwrap()!=Some(true){break;}
                                    if !micro.confirmar_frente(a,f1,|_,_|true){break;}
                                    ultima=Some(f1);n+=1;
                                }
                                if let Some(f1)=ultima{
                                    let mut lote=PosBrotoMaterial::restaurar_checkpoint(&bytes,a).unwrap();
                                    assert!(!lote.confirmar_lote_recuperacao(a,f1,|_,_|false));assert_eq!(lote.checkpoint(),bytes);
                                    let livre=varredura_frente_pos_broto(malha,reg,&lote,f1,&outras,li,300000).unwrap()==Some(true);
                                    let ok=lote.confirmar_lote_recuperacao(a,f1,|_,_|livre);
                                    if ok{assert_eq!(lote.checkpoint(),micro.checkpoint());comparados+=n;println!("S601 lote {} camadas id={id}, bytes idênticos e guarda negativa preservada",n);}
                                    else{println!("S601 lote recusado id={id}, n={n}");}
                                }
                            }
                            continue;
                        }
                    }
                    println!("S601 fronteira não certificada id={id}: {f:?}");break;
                }
                assert!(pos.confirmar_frente(a,f,|_,_|livre));count+=1;
            }
            frentes+=count;println!("S601 broto {id}: {count} fronteiras, pausas={pausas}, retomadas={retomadas}, estado prospectivo={:?}, comparados={comparados}",pos.estado_fisico());
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S601 {npos}/6 saídas, {frentes} fronteiras de matéria; estado integral intacto; sem desprendimento publicado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s596_guarda_temporal(){
        if std::env::var_os("V21_S596_GUARDA_TEMPORAL").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let antes=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        let modo=std::env::var("V21_S596_GUARDA_TEMPORAL").unwrap();
        let q=m.prefixo_proxima_fronteira_brotos();
        println!("S596 {modo} prefixo={q:?}");
        if q.is_none(){assert_eq!(antes,m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap());println!("S596 recusa preservou estado integral");}
        assert_eq!(m.uints.quantidade(),0);
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s602_sonda_independencia(){
        if std::env::var_os("V21_S602_INDEPENDENCIA").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use crate::espaco::influencia::Caixa;
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let (tipo,corte)=m.proxima_fronteira_relevante_sonda().unwrap();assert_eq!(tipo,0);
        let mut candidatos=0;let mut livres=0;
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let Some(r)=m.registros_intervalares_estacao.get(&u).and_then(|v|v.iter().find(|r|r.sinal==s))else{continue;};
            for pr in p.pontas(u).unwrap(){
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if o.ordem_tempos(t,corte).unwrap()!=OrdemProvada::MesmoQuantum{continue;}
                candidatos+=1;
                let forma=p.forma(u).unwrap();let disco=super::super::ustr_disco_terminal::DiscoUstr::novo(&forma,pr.prolongamento).unwrap();
                let (lo,hi)=disco.caixa_faces_exteriores().unwrap();let cx=Caixa::nova(lo,hi).unwrap().expandir(super::RAIO_OPERACIONAL_PM+1).unwrap();
                let mut sep=true;
                for (id,b,_) in m.brotos_em_curso.iter(){
                    let d=cx.distancia_minima_pm(b.envolvente().unwrap());sep&=d>0;
                    println!("S602 terminal={pr:?} sinal={s:?} broto={id}, distância mínima entre envolventes={d}pm");
                }
                if sep{livres+=1;}
            }
        }
        let mut camadas=vec![];
        for (id,b,k) in m.brotos_em_curso.iter(){
            let mut limite=k;while limite+1<b.quantidade_camadas()&&o.ordem_tempos(b.camada(limite+1).unwrap(),corte).unwrap()==OrdemProvada::Antes{limite+=1;}
            let mut superior=limite;
            while superior+1<b.quantidade_camadas()&&o.ordem_tempos(b.camada(superior+1).unwrap(),corte).unwrap()!=OrdemProvada::Depois{superior+=1;}
            camadas.push((id,limite,superior));
        }
        println!("S602 candidatos={candidatos}, separados de todos brotos={livres}; cotas de camadas no terminal={camadas:?}; nenhum avanço");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S602 estado íntegro");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s604_cotas_brotos(){
        if std::env::var_os("V21_S604_COTAS").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use crate::espaco::influencia::Caixa;
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let (tipo,corte)=m.proxima_fronteira_relevante_sonda().unwrap();assert_eq!(tipo,0);
        let mut candidatos=0;let mut livres=0;
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let Some(r)=m.registros_intervalares_estacao.get(&u).and_then(|v|v.iter().find(|r|r.sinal==s))else{continue;};
            for pr in p.pontas(u).unwrap(){
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if o.ordem_tempos(t,corte).unwrap()!=OrdemProvada::MesmoQuantum{continue;}
                candidatos+=1;
                let forma=p.forma(u).unwrap();let disco=super::super::ustr_disco_terminal::DiscoUstr::novo(&forma,pr.prolongamento).unwrap();
                let (lo,hi)=disco.caixa_faces_exteriores().unwrap();let cx=Caixa::nova(lo,hi).unwrap().expandir(super::RAIO_OPERACIONAL_PM+1).unwrap();
                let mut sep=true;
                for (id,b,_) in m.brotos_em_curso.iter(){
                    let d=cx.distancia_minima_pm(b.envolvente().unwrap());sep&=d>0;
                    println!("S604 terminal={pr:?} sinal={s:?} broto={id}, distância mínima entre envolventes={d}pm");
                }
                if sep{livres+=1;}
            }
        }
        assert!(candidatos>0&&livres==candidatos);
        use super::super::ustr_volume_uint::CotasBrotosNoCorte;
        let a=o.relogios_para_prova();let x=CotasBrotosNoCorte::propor(&m.brotos_em_curso,a,corte).unwrap();
        let d0=x.checkpoint();assert_eq!(CotasBrotosNoCorte::restaurar(&d0,&m.brotos_em_curso,a),Some(x.clone()));
        let mut errado=d0.clone();let n=errado.len()-1;errado[n]^=1;assert!(CotasBrotosNoCorte::restaurar(&errado,&m.brotos_em_curso,a).is_none());
        for &(id,inf,sup) in &x.cotas{
            let r=m.brotos_em_curso.get(id).unwrap();
            assert_eq!(o.ordem_tempos(r.camada(inf).unwrap(),corte).unwrap(),OrdemProvada::Antes);
            for k in inf+1..=sup{assert!(matches!(o.ordem_tempos(r.camada(k).unwrap(),corte).unwrap(),OrdemProvada::MesmoQuantum|OrdemProvada::Indeterminada));}
            assert_eq!(o.ordem_tempos(r.camada(sup+1).unwrap(),corte).unwrap(),OrdemProvada::Depois);
        }
        println!("S604 descrição dependente certificada: {:?}, {} bytes; todas camadas ambíguas retidas, nenhuma ordem publicada",x,d0.len());
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S604 estado íntegro");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s609_trilhos_maternos(){
        if std::env::var_os("V21_S609_TRILHOS").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let p=m.ustrs.plano_regional().unwrap();let(mut provados,mut indeterminados,mut blocos)=(0usize,0usize,0u64);
        for (id,b,_) in m.brotos_em_curso.iter(){
            let forma=p.forma(b.mae_id()).unwrap();
            for pr in p.pontas(b.mae_id()).unwrap(){
                let trilho=p.trilho(pr).unwrap();let (ok,n)=b.provar_trilho_preservado(&forma,pr.prolongamento,trilho.terminal,300000).unwrap();
                if ok{provados+=1;}else{indeterminados+=1;println!("S609 trilho indeterminado broto={id}, ponta={pr:?}, blocos={n}");}blocos+=n;
            }
        }
        assert_eq!(provados+indeterminados,84);assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S609 {provados}/84 cadeias soma-terminal separadas do débito completo, {indeterminados} indeterminadas, {blocos} blocos, estado íntegro");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s605_terminal_cotas(){
        if std::env::var_os("V21_S605_COMPARAR").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let modo=std::env::var("V21_S605_COMPARAR").unwrap();
        let e=continuar_s556_um_efeito(&mut m);
        println!("S605 {modo}: efeito={e:?}, cotas={:?}, ativos={}, visitas={}",m.brotos_em_curso.cotas(),m.emissoes_ustr_ativas_sem_candidato.len(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>());
        assert_eq!(e,Some(0));assert!(m.brotos_em_curso.cotas().is_some());assert_eq!(m.uints.quantidade(),0);
        let x=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        std::fs::write(dir.join(format!("{modo}.bin")),&x).unwrap();
        // O motor não retorna uma segunda fronteira sem consumir ou
        // renovar as cotas: nenhum trecho fica livre para saltar.
        assert_eq!(m.prefixo_proxima_fronteira_brotos(),None);
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s607_renovar_cotas(){
        if std::env::var_os("V21_S607_COMPARAR").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let modo=std::env::var("V21_S607_COMPARAR").unwrap();
        let mut trace=vec![];
        for _ in 0..12{
            let e=continuar_s556_um_efeito(&mut m);
            let Some(e)=e else{println!("S607 guarda seguinte, preservar estado");break;};
            assert!(e<=1);let c=m.brotos_em_curso.cotas().unwrap().clone();
            trace.push((e,c,m.emissoes_ustr_ativas_sem_candidato.len(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>()));
        }
        println!("S607 {modo}: efeitos={}, trace={trace:?}",trace.len());
        assert!(trace.len()>1);assert_eq!(m.uints.quantidade(),0);
        let x=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        std::fs::write(dir.join(format!("{modo}.bin")),&x).unwrap();
        std::fs::write(dir.join(format!("{modo}.trace")),format!("{trace:?}")).unwrap();
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s612_reusar_visitas(){
        if std::env::var_os("V21_S612_COMPARAR").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let modo=std::env::var("V21_S612_COMPARAR").unwrap();
        let mut trace=vec![];
        for _ in 0..12{
            let e=continuar_s556_um_efeito(&mut m);
            let Some(e)=e else{println!("S612 guarda seguinte, preservar estado");break;};
            assert!(e<=1);let c=m.brotos_em_curso.cotas().unwrap().clone();
            trace.push((e,c,m.emissoes_ustr_ativas_sem_candidato.len(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>()));
        }
        println!("S612 {modo}: efeitos={}, trace={trace:?}",trace.len());
        assert!(trace.len()>1);assert_eq!(m.uints.quantidade(),0);
        let x=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        std::fs::write(dir.join(format!("{modo}.bin")),&x).unwrap();
        std::fs::write(dir.join(format!("{modo}.trace")),format!("{trace:?}")).unwrap();
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s606_retomar_cotas(){
        if std::env::var_os("V21_S606_RETOMAR").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("incremental.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        assert_eq!(m.uints.quantidade(),0);assert_eq!(m.brotos_em_curso.quantidade(),6);
        assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),5);assert_eq!(m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),1940655);
        let c=m.brotos_em_curso.cotas().unwrap();let o=m.onda_intervalar.as_ref().unwrap();
        let d0=c.checkpoint();assert_eq!(super::super::ustr_volume_uint::CotasBrotosNoCorte::restaurar(&d0,&m.brotos_em_curso,o.relogios_para_prova()).as_ref(),Some(c));
        println!("S606 cotas retomadas integralmente: {c:?}");
        assert_eq!(m.prefixo_proxima_fronteira_brotos(),None);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S606 PASS retomada das cotas e guarda da fronteira seguinte");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s613_emissao_expiracao_independentes(){
        if std::env::var_os("V21_S613_INDEPENDENCIA").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal,OrdemProvada};
        use crate::espaco::influencia::Caixa;
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22820687010698407)};
        let b=TempoDependente{base:BaseTemporal(5),atraso:crate::Duracao::de_femtossegundos(22820886418341022)};
        assert_eq!(o.ordem_tempos(a,b).unwrap(),OrdemProvada::Indeterminada);
        let mut consumidos=std::collections::BTreeSet::new();
        for q in &m.terminais_ustr_sem_exposicao{consumidos.insert((q.sinal,q.fonte));}
        for e in m.emissoes_ustr_ativas_sem_candidato.iter().chain(&m.emissoes_ustr_expiradas_sem_receptor){consumidos.insert((e.pedido.sinal,e.pedido.fonte));}
        let depois=|t|o.ordem_tempos(a,t).unwrap()==OrdemProvada::Antes&&o.ordem_tempos(b,t).unwrap()==OrdemProvada::Antes;
        let mut term=vec![];let mut exp=vec![];let mut concorrentes=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=m.registros_intervalares_estacao.get(&u).unwrap().iter().find(|r|r.sinal==s).unwrap();
            for pr in p.pontas(u).unwrap(){
                if consumidos.contains(&(s,pr)){continue;}
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if o.ordem_tempos(t,a).unwrap()==OrdemProvada::MesmoQuantum{term.push((s,pr,t));}
                else if !depois(t){concorrentes.push((0,t));}
            }
        }
        for e in &m.emissoes_ustr_ativas_sem_candidato{
            if o.ordem_tempos(e.fim_disponibilidade,b).unwrap()==OrdemProvada::MesmoQuantum{exp.push((e.pedido.sinal,e.pedido.fonte,e.fim_disponibilidade));}
            else if !depois(e.fim_disponibilidade){concorrentes.push((1,e.fim_disponibilidade));}
        }
        for (k,w) in &m.janelas_resposta_gate{if !m.janelas_vencidas_sem_resposta.contains_key(k)&&!depois(w.fim_resposta){concorrentes.push((2,w.fim_resposta));}}
        for (_,r,_) in m.brotos_em_curso.iter(){assert!(depois(r.fim_formacao().unwrap()));}
        println!("S613 fronteiras terminal={term:?}, expiração={exp:?}, outras concorrentes={concorrentes:?}, limites={:?}/{:?}",o.limites(a).unwrap(),o.limites(b).unwrap());
        for &(s,pr,_) in term.iter().chain(&exp){println!("S613 fonte={pr:?} sinal={s:?}, separada dos brotos={:?}",m.terminal_separado_brotos(pr));}
        let caixa=|pr:PontaRef|{let f=p.forma(pr.ustr).unwrap();let d=super::super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).unwrap();let(l,h)=d.caixa_faces_exteriores().unwrap();Caixa::nova(l,h).unwrap().expandir(super::RAIO_OPERACIONAL_PM+1).unwrap()};
        for &(s,pr,_) in &term{for &(v,qr,_) in &exp{
            println!("S613 par distinto={}, distância campos={}pm",s!=v,caixa(pr).distancia_minima_pm(caixa(qr)));
        }}
        assert_eq!(m.uints.quantidade(),0);assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S613 estado íntegro; nenhum efeito publicado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s617_horizonte_lote(){
        if std::env::var_os("V21_S617_HORIZONTE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal,OrdemProvada};
        use crate::espaco::influencia::Caixa;
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22820687010698407)};
        let b=TempoDependente{base:BaseTemporal(5),atraso:crate::Duracao::de_femtossegundos(22820886418341022)};
        assert_eq!(o.ordem_tempos(a,b).unwrap(),OrdemProvada::Indeterminada);
        let mut consumidos=std::collections::BTreeSet::new();
        for q in &m.terminais_ustr_sem_exposicao{consumidos.insert((q.sinal,q.fonte));}
        for e in m.emissoes_ustr_ativas_sem_candidato.iter().chain(&m.emissoes_ustr_expiradas_sem_receptor){consumidos.insert((e.pedido.sinal,e.pedido.fonte));}
        let (_,hi)=o.relogios_para_prova().diferenca_limites(a,b).unwrap();
        let q=a.somar(crate::Duracao::de_femtossegundos(hi.max(0)as u128+1)).unwrap();
        assert_eq!(o.ordem_tempos(a,q).unwrap(),OrdemProvada::Antes);assert_eq!(o.ordem_tempos(b,q).unwrap(),OrdemProvada::Antes);
        println!("S617 horizonte de cálculo={q:?}, limites={:?}, não é evento",o.limites(q).unwrap());
        let depois=|t|o.ordem_tempos(q,t).unwrap()==OrdemProvada::Antes;
        let mut term=vec![];let mut exp=vec![];let mut concorrentes=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=m.registros_intervalares_estacao.get(&u).unwrap().iter().find(|r|r.sinal==s).unwrap();
            for pr in p.pontas(u).unwrap(){
                if consumidos.contains(&(s,pr)){continue;}
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if o.ordem_tempos(t,a).unwrap()==OrdemProvada::MesmoQuantum{term.push((s,pr,t));}
                else if !depois(t){concorrentes.push((0,t));}
            }
        }
        for e in &m.emissoes_ustr_ativas_sem_candidato{
            if o.ordem_tempos(e.fim_disponibilidade,b).unwrap()==OrdemProvada::MesmoQuantum{exp.push((e.pedido.sinal,e.pedido.fonte,e.fim_disponibilidade));}
            else if !depois(e.fim_disponibilidade){concorrentes.push((1,e.fim_disponibilidade));}
        }
        for (k,w) in &m.janelas_resposta_gate{if !m.janelas_vencidas_sem_resposta.contains_key(k)&&!depois(w.fim_resposta){concorrentes.push((2,w.fim_resposta));}}
        for (_,r,_) in m.brotos_em_curso.iter(){assert!(depois(r.fim_formacao().unwrap()));}
        println!("S617 fronteiras terminal={term:?}, expiração={exp:?}, outras concorrentes={concorrentes:?}, limites={:?}/{:?}",o.limites(a).unwrap(),o.limites(b).unwrap());
        for &(s,pr,_) in term.iter().chain(&exp){println!("S617 fonte={pr:?} sinal={s:?}, separada dos brotos={:?}",m.terminal_separado_brotos(pr));}
        let caixa=|pr:PontaRef|{let f=p.forma(pr.ustr).unwrap();let d=super::super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).unwrap();let(l,h)=d.caixa_faces_exteriores().unwrap();Caixa::nova(l,h).unwrap().expandir(super::RAIO_OPERACIONAL_PM+1).unwrap()};
        for &(s,pr,_) in &term{for &(v,qr,_) in &exp{
            println!("S617 par distinto={}, distância campos={}pm",s!=v,caixa(pr).distancia_minima_pm(caixa(qr)));
        }}
        use crate::adam::pcrt::intervalo_causal::MarcaIntervalar;
        let plano=m.plano_coorte_estatica.as_ref().unwrap();
        let mut visitas=0usize;let mut relevantes=0usize;let mut gate_ambiguo=0;let mut novos_positivos=0;
        let anterior=m.brotos_em_curso.cotas().unwrap().corte;
        for (&s,&(base,r)) in &plano.entradas{
            let x=plano.quantidade_por_limite(r,base,anterior,None,o).unwrap();
            let y=plano.quantidade_por_limite(r,base,q,None,o).unwrap();assert!(y>=x);
            visitas+=y-x;
            for &(atraso,u) in &plano.ordenado.get(&r).unwrap()[x..y]{
                if !plano.alvos_ril.contains(&u){continue;}
                relevantes+=1;let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(atraso)};
                let centro=p.material().snapshot().centro(u).unwrap();let mut ms=vec![];
                for (&z,&(base,r)) in &plano.entradas{if let Some(&d)=plano.mapas.get(&r).unwrap().get(&u){
                    let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                    let dados=m.sinais.dados(z).unwrap();ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou:o.limites(tempo).unwrap()},tempo));
                }}
                let dados=m.sinais.dados(s).unwrap();
                match g.autoriza_grupo_intervalar(centro,&ms,tempo,dados.id,o).unwrap(){
                    Ok(ids)=>{if ids.contains(&dados.id){novos_positivos+=1;}},
                    Err(_)=>gate_ambiguo+=1,
                }
            }
        }
        let cotas=super::super::ustr_volume_uint::CotasBrotosNoCorte::propor(&m.brotos_em_curso,o.relogios_para_prova(),q);
        println!("S617 outras fronteiras até horizonte={}, novas visitas={visitas}, alvos RIL={relevantes}, gate ambíguo={gate_ambiguo}, novos positivos={novos_positivos}, cotas={cotas:?}",concorrentes.len());
        assert_eq!(m.uints.quantidade(),0);assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S617 estado íntegro, horizonte de cálculo apenas");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s623_dois_terminais(){
        if std::env::var_os("V21_S623_HORIZONTE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("candidato-seguinte.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal,OrdemProvada};
        use crate::espaco::influencia::Caixa;
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22821227123357679)};
        let b=TempoDependente{base:BaseTemporal(9),atraso:crate::Duracao::de_femtossegundos(22815886418341022)};
        assert_eq!(o.ordem_tempos(a,b).unwrap(),OrdemProvada::Indeterminada);
        let mut consumidos=std::collections::BTreeSet::new();
        for q in &m.terminais_ustr_sem_exposicao{consumidos.insert((q.sinal,q.fonte));}
        for e in m.emissoes_ustr_ativas_sem_candidato.iter().chain(&m.emissoes_ustr_expiradas_sem_receptor){consumidos.insert((e.pedido.sinal,e.pedido.fonte));}
        let (_,hi)=o.relogios_para_prova().diferenca_limites(a,b).unwrap();
        let q=a.somar(crate::Duracao::de_femtossegundos(hi.max(0)as u128+1)).unwrap();
        assert_eq!(o.ordem_tempos(a,q).unwrap(),OrdemProvada::Antes);assert_eq!(o.ordem_tempos(b,q).unwrap(),OrdemProvada::Antes);
        println!("S623 horizonte de cálculo={q:?}, limites={:?}, não é evento",o.limites(q).unwrap());
        let depois=|t|o.ordem_tempos(q,t).unwrap()==OrdemProvada::Antes;
        let mut term=vec![];let exp:Vec<(Sinal,PontaRef,TempoDependente)>=vec![];let mut concorrentes=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=m.registros_intervalares_estacao.get(&u).unwrap().iter().find(|r|r.sinal==s).unwrap();
            for pr in p.pontas(u).unwrap(){
                if consumidos.contains(&(s,pr)){continue;}
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if [a,b].iter().any(|&x|o.ordem_tempos(t,x).unwrap()==OrdemProvada::MesmoQuantum){term.push((s,pr,t));}
                else if !depois(t){concorrentes.push((0,t));}
            }
        }
        for e in &m.emissoes_ustr_ativas_sem_candidato{
            if !depois(e.fim_disponibilidade){concorrentes.push((1,e.fim_disponibilidade));}
        }
        for (k,w) in &m.janelas_resposta_gate{if !m.janelas_vencidas_sem_resposta.contains_key(k)&&!depois(w.fim_resposta){concorrentes.push((2,w.fim_resposta));}}
        for (_,r,_) in m.brotos_em_curso.iter(){assert!(depois(r.fim_formacao().unwrap()));}
        println!("S623 fronteiras terminal={term:?}, expiração={exp:?}, outras concorrentes={concorrentes:?}, limites={:?}/{:?}",o.limites(a).unwrap(),o.limites(b).unwrap());
        for &(s,pr,_) in term.iter().chain(&exp){println!("S623 fonte={pr:?} sinal={s:?}, separada dos brotos={:?}",m.terminal_separado_brotos(pr));}
        let caixa=|pr:PontaRef|{let f=p.forma(pr.ustr).unwrap();let d=super::super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).unwrap();let(l,h)=d.caixa_faces_exteriores().unwrap();Caixa::nova(l,h).unwrap().expandir(super::RAIO_OPERACIONAL_PM+1).unwrap()};
        for (i,&(s,pr,_)) in term.iter().enumerate(){for &(v,qr,_) in &term[i+1..]{
            println!("S623 par distinto={}, distância campos={}pm",s!=v,caixa(pr).distancia_minima_pm(caixa(qr)));
        }}
        use super::super::ustr_disco_terminal::{DiscoUstr,DiscoExposto,ErroDiscoUstr,caixa_exterior_ocupada};
        use crate::adam::pcrt::{disco_terminal::Exposicao,dispersao::{FaceMaterial,DISPONIBILIDADE}};
        let reg=&m.regional.as_ref().unwrap().1;
        for &(s,pr,t) in &term{
            let li=o.limites(t).unwrap();let f=p.forma(pr.ustr).unwrap();let disco=DiscoUstr::novo(&f,pr.prolongamento).unwrap();
            let (lo,hi)=disco.caixa_faces_exteriores().unwrap();let cx=Caixa::nova(lo,hi).unwrap();let ix=p.material();
            let estavel=reg.material_estavel_em_caixa(cx,li.minimo,li.maximo).unwrap();
            let livre=reg.caixa_material_mista_livre(cx,li.maximo).unwrap();
            let fs=ix.formas_para_caixa(lo,hi,1000).unwrap().into_iter().map(|x|x.1).collect::<Vec<_>>();
            let ext=|face:FaceMaterial|{
                let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
                let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
                if !a.indeterminados.is_empty()||!b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                if !a.unico().is_some_and(|v|v.unidade==pr.ustr&&v.prolongamentos.contains(&pr.prolongamento)){return Ok(Exposicao::Impedida);}
                Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
            };
            let exp=disco.testar_exposicao(300000,ext,|a,b|caixa_exterior_ocupada(&fs,a,b)).unwrap();
            let testemunho=if let DiscoExposto::Existe(w)=exp{ext(w).unwrap()==Exposicao::Livre&&disco.e_terminal(w).unwrap()==Exposicao::Livre}else{false};
            println!("S623 terminal {pr:?} {s:?}, material estável={estavel}, caixa mista livre={livre}, exposição comprovada={testemunho}, expiração posterior={}",depois(t.somar(DISPONIBILIDADE).unwrap()));
        }
        println!("S623 agenda e crescimento posteriores={}, retornos anteriores possíveis={}",m.proximo_instante().is_none_or(|t|t>o.limites(q).unwrap().maximo)&&reg.proxima_fronteira().is_none_or(|t|t>o.limites(q).unwrap().maximo),o.voltas_podem_preceder(q).unwrap());
        use crate::adam::pcrt::intervalo_causal::MarcaIntervalar;
        let plano=m.plano_coorte_estatica.as_ref().unwrap();
        let mut visitas=0usize;let mut relevantes=0usize;let mut gate_ambiguo=0;let mut novos_positivos=0;
        let anterior=m.brotos_em_curso.cotas().unwrap().corte;
        for (&s,&(base,r)) in &plano.entradas{
            let x=plano.quantidade_por_limite(r,base,anterior,None,o).unwrap();
            let y=plano.quantidade_por_limite(r,base,q,None,o).unwrap();assert!(y>=x);
            visitas+=y-x;
            for &(atraso,u) in &plano.ordenado.get(&r).unwrap()[x..y]{
                if !plano.alvos_ril.contains(&u){continue;}
                relevantes+=1;let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(atraso)};
                let centro=p.material().snapshot().centro(u).unwrap();let mut ms=vec![];
                for (&z,&(base,r)) in &plano.entradas{if let Some(&d)=plano.mapas.get(&r).unwrap().get(&u){
                    let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                    let dados=m.sinais.dados(z).unwrap();ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou:o.limites(tempo).unwrap()},tempo));
                }}
                let dados=m.sinais.dados(s).unwrap();
                match g.autoriza_grupo_intervalar(centro,&ms,tempo,dados.id,o).unwrap(){
                    Ok(ids)=>{if ids.contains(&dados.id){novos_positivos+=1;}},
                    Err(_)=>gate_ambiguo+=1,
                }
            }
        }
        let cotas=super::super::ustr_volume_uint::CotasBrotosNoCorte::propor(&m.brotos_em_curso,o.relogios_para_prova(),q);
        println!("S623 outras fronteiras até horizonte={}, novas visitas={visitas}, alvos RIL={relevantes}, gate ambíguo={gate_ambiguo}, novos positivos={novos_positivos}, cotas={cotas:?}",concorrentes.len());
        assert_eq!(m.uints.quantidade(),0);assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S623 estado íntegro, horizonte de cálculo apenas");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s619_cotas_lote(){
        if std::env::var_os("V21_S619_COTAS_LOTE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal,OrdemProvada};
        use crate::espaco::influencia::Caixa;
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22820687010698407)};
        let b=TempoDependente{base:BaseTemporal(5),atraso:crate::Duracao::de_femtossegundos(22820886418341022)};
        assert_eq!(o.ordem_tempos(a,b).unwrap(),OrdemProvada::Indeterminada);
        let mut consumidos=std::collections::BTreeSet::new();
        for q in &m.terminais_ustr_sem_exposicao{consumidos.insert((q.sinal,q.fonte));}
        for e in m.emissoes_ustr_ativas_sem_candidato.iter().chain(&m.emissoes_ustr_expiradas_sem_receptor){consumidos.insert((e.pedido.sinal,e.pedido.fonte));}
        let (_,hi)=o.relogios_para_prova().diferenca_limites(a,b).unwrap();
        let q=a.somar(crate::Duracao::de_femtossegundos(hi.max(0)as u128+1)).unwrap();
        assert_eq!(o.ordem_tempos(a,q).unwrap(),OrdemProvada::Antes);assert_eq!(o.ordem_tempos(b,q).unwrap(),OrdemProvada::Antes);
        println!("S619 horizonte de cálculo={q:?}, limites={:?}, não é evento",o.limites(q).unwrap());
        let depois=|t|o.ordem_tempos(q,t).unwrap()==OrdemProvada::Antes;
        let mut term=vec![];let mut exp=vec![];let mut concorrentes=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=m.registros_intervalares_estacao.get(&u).unwrap().iter().find(|r|r.sinal==s).unwrap();
            for pr in p.pontas(u).unwrap(){
                if consumidos.contains(&(s,pr)){continue;}
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if o.ordem_tempos(t,a).unwrap()==OrdemProvada::MesmoQuantum{term.push((s,pr,t));}
                else if !depois(t){concorrentes.push((0,t));}
            }
        }
        for e in &m.emissoes_ustr_ativas_sem_candidato{
            if o.ordem_tempos(e.fim_disponibilidade,b).unwrap()==OrdemProvada::MesmoQuantum{exp.push((e.pedido.sinal,e.pedido.fonte,e.fim_disponibilidade));}
            else if !depois(e.fim_disponibilidade){concorrentes.push((1,e.fim_disponibilidade));}
        }
        for (k,w) in &m.janelas_resposta_gate{if !m.janelas_vencidas_sem_resposta.contains_key(k)&&!depois(w.fim_resposta){concorrentes.push((2,w.fim_resposta));}}
        for (_,r,_) in m.brotos_em_curso.iter(){assert!(depois(r.fim_formacao().unwrap()));}
        println!("S619 fronteiras terminal={term:?}, expiração={exp:?}, outras concorrentes={concorrentes:?}, limites={:?}/{:?}",o.limites(a).unwrap(),o.limites(b).unwrap());
        for &(s,pr,_) in term.iter().chain(&exp){println!("S619 fonte={pr:?} sinal={s:?}, separada dos brotos={:?}",m.terminal_separado_brotos(pr));}
        let caixa=|pr:PontaRef|{let f=p.forma(pr.ustr).unwrap();let d=super::super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).unwrap();let(l,h)=d.caixa_faces_exteriores().unwrap();Caixa::nova(l,h).unwrap().expandir(super::RAIO_OPERACIONAL_PM+1).unwrap()};
        for &(s,pr,_) in &term{for &(v,qr,_) in &exp{
            println!("S619 par distinto={}, distância campos={}pm",s!=v,caixa(pr).distancia_minima_pm(caixa(qr)));
        }}
        use crate::adam::pcrt::intervalo_causal::MarcaIntervalar;
        let plano=m.plano_coorte_estatica.as_ref().unwrap();
        let mut visitas=0usize;let mut relevantes=0usize;let mut gate_ambiguo=0;let mut novos_positivos=0;
        let anterior=m.brotos_em_curso.cotas().unwrap().corte;
        for (&s,&(base,r)) in &plano.entradas{
            let x=plano.quantidade_por_limite(r,base,anterior,None,o).unwrap();
            let y=plano.quantidade_por_limite(r,base,q,None,o).unwrap();assert!(y>=x);
            visitas+=y-x;
            for &(atraso,u) in &plano.ordenado.get(&r).unwrap()[x..y]{
                if !plano.alvos_ril.contains(&u){continue;}
                relevantes+=1;let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(atraso)};
                let centro=p.material().snapshot().centro(u).unwrap();let mut ms=vec![];
                for (&z,&(base,r)) in &plano.entradas{if let Some(&d)=plano.mapas.get(&r).unwrap().get(&u){
                    let tempo=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(d)};
                    let dados=m.sinais.dados(z).unwrap();ms.push((MarcaIntervalar{id:dados.id,fonte:dados.fonte,magnitude:dados.magnitude,chegou:o.limites(tempo).unwrap()},tempo));
                }}
                let dados=m.sinais.dados(s).unwrap();
                match g.autoriza_grupo_intervalar(centro,&ms,tempo,dados.id,o).unwrap(){
                    Ok(ids)=>{if ids.contains(&dados.id){novos_positivos+=1;}},
                    Err(_)=>gate_ambiguo+=1,
                }
            }
        }
        let cotas=super::super::ustr_volume_uint::CotasBrotosNoCorte::propor_lote(&m.brotos_em_curso,o.relogios_para_prova(),q,&[a,b]).unwrap();
        let raw=cotas.checkpoint();assert_eq!(super::super::ustr_volume_uint::CotasBrotosNoCorte::restaurar(&raw,&m.brotos_em_curso,o.relogios_para_prova()),Some(cotas.clone()));
        let mut ruim=raw.clone();ruim.truncate(ruim.len()-1);assert!(super::super::ustr_volume_uint::CotasBrotosNoCorte::restaurar(&ruim,&m.brotos_em_curso,o.relogios_para_prova()).is_none());
        println!("S619 descritor conjunto {} bytes, preserva as duas referências",raw.len());
        println!("S619 outras fronteiras até horizonte={}, novas visitas={visitas}, alvos RIL={relevantes}, gate ambíguo={gate_ambiguo}, novos positivos={novos_positivos}, cotas={cotas:?}",concorrentes.len());
        assert_eq!(m.uints.quantidade(),0);assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S619 estado íntegro, horizonte de cálculo apenas");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s620_lote_misto_real(){
        if std::env::var_os("V21_S620_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal};
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22820687010698407)};
        let b=TempoDependente{base:BaseTemporal(5),atraso:crate::Duracao::de_femtossegundos(22820886418341022)};
        let modo=std::env::var("V21_S620_MODO").unwrap();let anteriores=m.emissoes_ustr_expiradas_sem_receptor.len();
        m.executar_lote_misto_independente(a,b,modo=="incremental").expect("S620 lote físico completo");
        assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),17);assert_eq!(m.emissoes_ustr_expiradas_sem_receptor.len(),anteriores+1);
        assert_eq!(m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),1941726);
        assert_eq!(m.brotos_em_curso.cotas().unwrap().referencias,[a,b]);assert_eq!(m.uints.quantidade(),0);
        let bytes=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        std::fs::write(dir.join(format!("{modo}.bin")),&bytes).unwrap();
        println!("S620 {modo} estado completo preservado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s624_lote_terminais_real(){
        if std::env::var_os("V21_S624_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("candidato-seguinte.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal};
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22821227123357679)};
        let b=TempoDependente{base:BaseTemporal(9),atraso:crate::Duracao::de_femtossegundos(22815886418341022)};
        let modo=std::env::var("V21_S624_MODO").unwrap();let anteriores=m.emissoes_ustr_expiradas_sem_receptor.len();
        m.executar_lote_terminais_independentes(a,b,modo=="incremental").expect("S624 lote físico completo");
        assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),20);assert_eq!(m.emissoes_ustr_expiradas_sem_receptor.len(),anteriores);
        assert_eq!(m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),1941858);
        assert_eq!(m.brotos_em_curso.cotas().unwrap().referencias,[a,b]);assert_eq!(m.uints.quantidade(),0);
        let bytes=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        std::fs::write(dir.join(format!("s624-{modo}.bin")),&bytes).unwrap();
        println!("S624 {modo} estado completo preservado");
    }

    // S625: escolhe apenas um *candidato a prova*. A escolha do
    // menor limite superior não significa escolher o primeiro evento.
    // Ambos consumidores exigem todas as outras fronteiras, matéria e gate.
    #[cfg(feature="certificacao-numerica")]
    fn tentar_lote_s625(m:&mut MotorCandidato<'_>,rapido:bool)->Option<u8>{
        use crate::adam::pcrt::intervalo_causal::{OrdemProvada,TempoDependente};
        let o=m.onda_intervalar.as_ref()?;let g=m.gate_ril.as_ref()?;let p=m.ustrs.plano_regional()?;
        let mut consumidos=std::collections::BTreeSet::new();
        for q in &m.terminais_ustr_sem_exposicao{if !consumidos.insert((q.sinal,q.fonte)){return None;}}
        for e in m.emissoes_ustr_ativas_sem_candidato.iter().chain(&m.emissoes_ustr_expiradas_sem_receptor){if !consumidos.insert((e.pedido.sinal,e.pedido.fonte)){return None;}}
        let mut fs:Vec<(u8,TempoDependente)>=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=m.registros_intervalares_estacao.get(&u)?.iter().find(|r|r.sinal==s)?;
            for pr in p.pontas(u).ok()?{
                if consumidos.contains(&(s,pr)){continue;}
                fs.push((0,r.tempo.somar(p.trilho(pr).ok()?.duracao).ok()?));
            }
        }
        for e in &m.emissoes_ustr_ativas_sem_candidato{fs.push((1,e.fim_disponibilidade));}
        for (k,w) in &m.janelas_resposta_gate{if !m.janelas_vencidas_sem_resposta.contains_key(k){fs.push((2,w.fim_resposta));}}
        for (_,r,_) in m.brotos_em_curso.iter(){fs.push((3,r.fim_formacao()?));}
        let ix=fs.iter().enumerate().map(|(i,&(_,t))|Some((i,o.limites(t).ok()?.maximo))).collect::<Option<Vec<_>>>()?.into_iter().min_by_key(|x|x.1)?.0;
        let primeira=fs[ix];let mut outro=None;
        for (j,&x) in fs.iter().enumerate(){
            if j==ix{continue;}
            match o.ordem_tempos(x.1,primeira.1).ok()?{
                OrdemProvada::Depois=>{},
                OrdemProvada::Indeterminada if outro.is_none()=>outro=Some(x),
                _=>return None,
            }
        }
        let segunda=outro?;
        println!("S625 candidato a lote, não ordem física: {primeira:?}/{segunda:?}");
        match (primeira.0,segunda.0){
            (0,0)=>m.executar_lote_terminais_independentes(primeira.1,segunda.1,rapido).map(|_|4),
            (0,1)=>m.executar_lote_misto_independente(primeira.1,segunda.1,rapido).map(|_|5),
            (1,0)=>m.executar_lote_misto_independente(segunda.1,primeira.1,rapido).map(|_|5),
            _=>None,
        }
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s625_retomar_delta_e_continuar(){
        if std::env::var_os("V21_S625_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("nova.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let modo=std::env::var("V21_S625_MODO").unwrap();let rapido=modo=="incremental";
        assert_eq!(m.brotos_em_curso.quantidade(),6);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),18);
        assert_eq!(m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),1941763);
        let mut trace=vec![];
        for _ in 0..20{
            let antes=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
            let e=tentar_lote_s625(&mut m,rapido).or_else(||continuar_s556_um_efeito(&mut m));
            let Some(e)=e else{
                assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),antes,"S625 guarda não pode alterar estado");
                println!("S625 guarda seguinte não resolvida");break;
            };
            assert!(e<=1||e==4||e==5);
            let c=m.brotos_em_curso.cotas().unwrap().clone();
            trace.push((e,c,m.emissoes_ustr_ativas_sem_candidato.len(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>()));
        }
        assert!(trace.first().is_some_and(|x|x.0==4));assert_eq!(m.uints.quantidade(),0);
        println!("S625 {modo}: {} lotes/efeitos após delta S622, trace={trace:?}",trace.len());
        let bytes=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        std::fs::write(dir.join(format!("s625-{modo}.bin")),&bytes).unwrap();
        std::fs::write(dir.join(format!("s625-{modo}.trace")),format!("{trace:?}")).unwrap();
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s627_checkpoint_delta(){
        if std::env::var_os("V21_S627_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();if std::env::var("V21_S627_MODO").unwrap()=="salvar"{id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");}let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join(if std::env::var("V21_S627_MODO").unwrap()=="salvar"{"s625-incremental.bin"}else{"nova627.bin"})).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        let salvar=std::env::var("V21_S627_MODO").unwrap()=="salvar";
        assert_eq!(m.brotos_em_curso.quantidade(),6);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),16);
        assert_eq!(m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),1942641);
        let p=m.ustrs.plano_regional().unwrap();
        for (_,b,_) in m.brotos_em_curso.iter(){let forma=p.forma(b.mae_id()).unwrap();for pr in p.pontas(b.mae_id()).unwrap(){let trilho=p.trilho(pr).unwrap();assert!(b.provar_trilho_preservado(&forma,pr.prolongamento,trilho.terminal,300000).unwrap().0);}}
        println!("S627 84 trilhos maternos preservados");
        let novo=if salvar{super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_NOVA_RODADA"),versao:s571_hex("GITHUB_SHA"),cfg:s571_hex("V21_NOVA_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        }}else{id};
        let max=1024usize<<20;
        if salvar{
            let c=m.checkpoint_sessao_codec(&tr,novo,max,10_000_000,12).unwrap();
            std::fs::write(dir.join("nova627.bin"),&c).unwrap();
            println!("S627 novo checkpoint de trecho verificado, {} bytes",c.len());
        }
        let antes=m.checkpoint_sessao_codec(&tr,novo,max,10_000_000,12).unwrap();
        let e=tentar_lote_s625(&mut m,true).or_else(||continuar_s556_um_efeito(&mut m));
        let x=m.checkpoint_sessao_codec(&tr,novo,max,10_000_000,12).unwrap();
        if e.is_none(){assert_eq!(x,antes);}
        assert_eq!(m.uints.quantidade(),0);
        std::fs::write(dir.join(if salvar{"continuo627.bin"}else{"retomado627.bin"}),&x).unwrap();
        println!("S627 {} fronteira seguinte={e:?}, visitas={}, ativos={}",if salvar{"referência"}else{"retomada"},m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.emissoes_ustr_ativas_sem_candidato.len());
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s626_inventario_fronteiras(){
        if std::env::var_os("V21_S626_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("nova.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{OrdemProvada,TempoDependente};
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();let plano=m.plano_coorte_estatica.as_ref().unwrap();
        let mut consumidos=std::collections::BTreeSet::new();let mut pontos=std::collections::BTreeSet::new();
        for q in &m.terminais_ustr_sem_exposicao{assert!(consumidos.insert((q.sinal,q.fonte)));}
        for e in m.emissoes_ustr_ativas_sem_candidato.iter().chain(&m.emissoes_ustr_expiradas_sem_receptor){assert!(consumidos.insert((e.pedido.sinal,e.pedido.fonte)));}
        let mut termos=vec![];let mut ativos=vec![];let mut janelas=vec![];let mut fins=vec![];
        for (&(u,s),&sim) in &g.decisoes{if sim{
            let r=m.registros_intervalares_estacao.get(&u).unwrap().iter().find(|r|r.sinal==s).unwrap();
            for pr in p.pontas(u).unwrap(){
                if consumidos.contains(&(s,pr)){continue;}
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();termos.push((s,pr,t));pontos.insert(pr);
            }
        }}
        for e in &m.emissoes_ustr_ativas_sem_candidato{ativos.push((e.pedido.sinal,e.pedido.fonte,e.fim_disponibilidade));pontos.insert(e.pedido.fonte);}
        for (&k,w) in &m.janelas_resposta_gate{if !m.janelas_vencidas_sem_resposta.contains_key(&k){janelas.push((k,w.fim_resposta));}}
        for (id,r,_) in m.brotos_em_curso.iter(){fins.push((id,r.fim_formacao().unwrap()));}
        let jw=janelas.iter().min_by_key(|x|o.limites(x.1).unwrap().maximo).map(|x|x.1);
        let fw=fins.iter().min_by_key(|x|o.limites(x.1).unwrap().maximo).map(|x|x.1).unwrap();
        let contar=|v:&Vec<(Sinal,PontaRef,TempoDependente)>,h:TempoDependente|{
            let mut n=[0usize;4];for &(_,_,t) in v{n[match o.ordem_tempos(t,h).unwrap(){OrdemProvada::Antes=>0,OrdemProvada::MesmoQuantum=>1,OrdemProvada::Indeterminada=>2,OrdemProvada::Depois=>3}]+=1;}n
        };
        println!("S626 inventário conhecidos: terminais={}, ativos={}, janelas={}, brotos={}, discos distintos={}; horizonte coorte={:?}, agenda real={:?}, regional={:?}",termos.len(),ativos.len(),janelas.len(),fins.len(),pontos.len(),plano.horizonte,m.proximo_instante(),m.regional.as_ref().unwrap().1.proxima_fronteira());
        println!("S626 primeira testemunha fim formação={fw:?}/{:?}; terminais antes/igual/incerto/depois={:?}; expirações={:?}",o.limites(fw).unwrap(),contar(&termos,fw),contar(&ativos,fw));
        if let Some(jw)=jw{println!("S626 primeira testemunha janela={jw:?}/{:?}; terminais antes/igual/incerto/depois={:?}; expirações={:?}; relação com formação={:?}",o.limites(jw).unwrap(),contar(&termos,jw),contar(&ativos,jw),o.ordem_tempos(jw,fw).unwrap());}
        let mut separados=0;let mut incertos=0;for pr in pontos{match m.terminal_separado_brotos(pr){Some(true)=>separados+=1,_=>incertos+=1}}
        println!("S626 discos separados dos brotos={separados}, não comprovados={incertos}");
        // Limites de um possível trecho de visitas, não publicação.
        // Usar testemunha e conferir relação individual, sem escolher quantum.
        let antigo=m.brotos_em_curso.cotas().unwrap().corte;
        for q in [jw,Some(fw)].into_iter().flatten(){
            let mut novas=0;let mut relevantes=0;let mut incompletos=0;
            for (_,&(base,r)) in &plano.entradas{
                let a=plano.quantidade_por_limite(r,base,antigo,None,o).unwrap();
                let Some(b)=plano.quantidade_por_limite(r,base,q,None,o)else{incompletos+=1;continue;};
                if b<a{incompletos+=1;continue;}
                novas+=b-a;for &(_,u) in &plano.ordenado.get(&r).unwrap()[a..b]{if plano.alvos_ril.contains(&u){relevantes+=1;}}
            }
            println!("S626 horizonte testemunha={q:?}, visitas provadas novas={novas}, possíveis alvos RIL={relevantes}, faixas não resolvidas={incompletos}");
        }
        assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S626 inventário e contagens apenas; estado integral preservado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s621_retomar_lote(){
        if std::env::var_os("V21_S621_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("incremental.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        assert_eq!(m.brotos_em_curso.cotas().unwrap().referencias.len(),2);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),17);
        assert_eq!(m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),1941726);
        let modo=std::env::var("V21_S621_MODO").unwrap();let mut trace=vec![];
        for _ in 0..12{
            let e=continuar_s556_um_efeito(&mut m);
            let Some(e)=e else{println!("S621 guarda seguinte pendente");break;};assert!(e<=1);
            let c=m.brotos_em_curso.cotas().unwrap().clone();
            trace.push((e,c,m.emissoes_ustr_ativas_sem_candidato.len(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>()));
        }
        assert_eq!(m.uints.quantidade(),0);
        println!("S621 {modo}: {} efeitos após retomada do lote misto, trace={trace:?}",trace.len());
        let x=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        if trace.is_empty(){assert_eq!(x,d);}
        std::fs::write(dir.join(format!("{modo}-seguinte.bin")),&x).unwrap();
        std::fs::write(dir.join(format!("{modo}-seguinte.trace")),format!("{trace:?}")).unwrap();
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s616_comutar_emissao_expiracao(){
        if std::env::var_os("V21_S616_COMUTAR").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal,OrdemProvada};
        use crate::espaco::influencia::Caixa;
        let o=m.onda_intervalar.as_ref().unwrap();let g=m.gate_ril.as_ref().unwrap();let p=m.ustrs.plano_regional().unwrap();
        let a=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22820687010698407)};
        let b=TempoDependente{base:BaseTemporal(5),atraso:crate::Duracao::de_femtossegundos(22820886418341022)};
        assert_eq!(o.ordem_tempos(a,b).unwrap(),OrdemProvada::Indeterminada);
        let mut consumidos=std::collections::BTreeSet::new();
        for q in &m.terminais_ustr_sem_exposicao{consumidos.insert((q.sinal,q.fonte));}
        for e in m.emissoes_ustr_ativas_sem_candidato.iter().chain(&m.emissoes_ustr_expiradas_sem_receptor){consumidos.insert((e.pedido.sinal,e.pedido.fonte));}
        let depois=|t|o.ordem_tempos(a,t).unwrap()==OrdemProvada::Antes&&o.ordem_tempos(b,t).unwrap()==OrdemProvada::Antes;
        let mut term=vec![];let mut exp=vec![];let mut concorrentes=vec![];
        for (&(u,s),&sim) in &g.decisoes{
            if !sim{continue;}
            let r=m.registros_intervalares_estacao.get(&u).unwrap().iter().find(|r|r.sinal==s).unwrap();
            for pr in p.pontas(u).unwrap(){
                if consumidos.contains(&(s,pr)){continue;}
                let t=r.tempo.somar(p.trilho(pr).unwrap().duracao).unwrap();
                if o.ordem_tempos(t,a).unwrap()==OrdemProvada::MesmoQuantum{term.push((s,pr,t));}
                else if !depois(t){concorrentes.push((0,t));}
            }
        }
        for e in &m.emissoes_ustr_ativas_sem_candidato{
            if o.ordem_tempos(e.fim_disponibilidade,b).unwrap()==OrdemProvada::MesmoQuantum{exp.push((e.pedido.sinal,e.pedido.fonte,e.fim_disponibilidade));}
            else if !depois(e.fim_disponibilidade){concorrentes.push((1,e.fim_disponibilidade));}
        }
        for (k,w) in &m.janelas_resposta_gate{if !m.janelas_vencidas_sem_resposta.contains_key(k)&&!depois(w.fim_resposta){concorrentes.push((2,w.fim_resposta));}}
        for (_,r,_) in m.brotos_em_curso.iter(){assert!(depois(r.fim_formacao().unwrap()));}
        println!("S616 fronteiras terminal={term:?}, expiração={exp:?}, outras concorrentes={concorrentes:?}, limites={:?}/{:?}",o.limites(a).unwrap(),o.limites(b).unwrap());
        for &(s,pr,_) in term.iter().chain(&exp){println!("S616 fonte={pr:?} sinal={s:?}, separada dos brotos={:?}",m.terminal_separado_brotos(pr));}
        let caixa=|pr:PontaRef|{let f=p.forma(pr.ustr).unwrap();let d=super::super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).unwrap();let(l,h)=d.caixa_faces_exteriores().unwrap();Caixa::nova(l,h).unwrap().expandir(super::RAIO_OPERACIONAL_PM+1).unwrap()};
        for &(s,pr,_) in &term{for &(v,qr,_) in &exp{
            println!("S616 par distinto={}, distância campos={}pm",s!=v,caixa(pr).distancia_minima_pm(caixa(qr)));
        }}
        assert_eq!(term.len(),1);assert_eq!(exp.len(),1);assert!(concorrentes.is_empty());assert_eq!(m.uints.quantidade(),0);
        let (s,pr,t)=term[0];let (s0,pr0,fim0)=exp[0];assert_ne!(s,s0);
        assert_eq!(m.terminal_separado_brotos(pr),Some(true));assert_eq!(m.terminal_separado_brotos(pr0),Some(true));
        assert!(caixa(pr).distancia_minima_pm(caixa(pr0))>0);
        let reg=&m.regional.as_ref().unwrap().1;let li=o.limites(t).unwrap();let fim=o.limites(fim0).unwrap();let teto=li.maximo.max(fim.maximo);
        assert!(m.proximo_instante().is_none_or(|q|q>teto));assert!(reg.proxima_fronteira().is_none_or(|q|q>teto));assert!(!o.voltas_podem_preceder(t).unwrap()&&!o.voltas_podem_preceder(fim0).unwrap());
        let idx=m.emissoes_ustr_ativas_sem_candidato.iter().position(|e|e.pedido.sinal==s0&&e.pedido.fonte==pr0&&e.fim_disponibilidade==fim0).unwrap();
        let anterior=&m.emissoes_ustr_ativas_sem_candidato[idx];
        assert!(reg.material_estavel_em_caixa(caixa(pr0),anterior.pedido.limites.minimo,fim.maximo).unwrap());
        assert_eq!(m.preparar_expiracoes_ustr(&[fim0],teto).unwrap(),vec![idx]);
        use super::super::ustr_disco_terminal::{DiscoUstr,DiscoExposto,ErroDiscoUstr,caixa_exterior_ocupada};
        use crate::adam::pcrt::{disco_terminal::Exposicao,dispersao::{FaceMaterial,DISPONIBILIDADE}};
        let f=p.forma(pr.ustr).unwrap();let disco=DiscoUstr::novo(&f,pr.prolongamento).unwrap();
        let (lo,hi)=disco.caixa_faces_exteriores().unwrap();let cx=Caixa::nova(lo,hi).unwrap();let ix=p.material();
        assert!(reg.material_estavel_em_caixa(cx,li.minimo,li.maximo).unwrap());
        assert!(reg.caixa_material_mista_livre(cx,li.maximo).unwrap());
        let fs=ix.formas_para_caixa(lo,hi,1000).unwrap().into_iter().map(|x|x.1).collect::<Vec<_>>();
        let ext=|face:FaceMaterial|{
            let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
            let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
            if !a.indeterminados.is_empty()||!b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
            if !a.unico().is_some_and(|v|v.unidade==pr.ustr&&v.prolongamentos.contains(&pr.prolongamento)){return Ok(Exposicao::Impedida);}
            Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
        };
        let DiscoExposto::Existe(w)=disco.testar_exposicao(300000,ext,|a,b|caixa_exterior_ocupada(&fs,a,b)).unwrap()else{panic!("S616 exposição terminal não comprovada")};
        assert_eq!(ext(w).unwrap(),Exposicao::Livre);assert_eq!(disco.e_terminal(w).unwrap(),Exposicao::Livre);
        let novo=EmissaoDiscoUstrDependente{pedido:TerminalIntervalarPendente{fonte:pr,sinal:s,tempo:t,limites:li},dados:m.sinais.dados(s).unwrap(),forma:f,testemunho:w,fim_disponibilidade:t.somar(DISPONIBILIDADE).unwrap()};
        assert!(m.emissoes_ustr_ativas_sem_candidato.iter().all(|e|(e.pedido.sinal,e.pedido.fonte)!=(s,pr)));
        let mut ativos1=m.emissoes_ustr_ativas_sem_candidato.clone();let mut exp1=m.emissoes_ustr_expiradas_sem_receptor.clone();
        let mut ativos2=ativos1.clone();let mut exp2=exp1.clone();
        ativos1.push(novo.clone());exp1.push(ativos1.remove(idx));
        exp2.push(ativos2.remove(idx));ativos2.push(novo.clone());
        assert_eq!(ativos1,ativos2);assert_eq!(exp1,exp2);
        assert_eq!(ativos1.len(),m.emissoes_ustr_ativas_sem_candidato.len());assert_eq!(exp1.len(),m.emissoes_ustr_expiradas_sem_receptor.len()+1);
        println!("S616 PASS comutação no inventário de sinais: emissão {:?}, expiração {:?}; identidade e tempo dependente preservados",novo.pedido,anterior.pedido);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S616 estado íntegro; não executou agenda nem escolheu ordem");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s608_consultar_cotas(){
        if std::env::var_os("V21_S608_CONSULTAR").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("incremental.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use super::super::ustr_volume_uint::ConsultaBrotamentoMaterial;
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let x=m.brotos_em_curso.cotas().unwrap();let o=m.onda_intervalar.as_ref().unwrap();let malha=m.ustrs.malha_regional().unwrap();
        let mut ambiguos=0;let mut certos=0;
        for &(id,l,h) in &x.cotas{
            let b=m.brotos_em_curso.get(id).unwrap();
            let raiz=b.raiz();let centro=b.centro();
            let consulta=m.brotos_em_curso.consultar(o.relogios_para_prova(),x.corte,raiz,malha.material_local(raiz).unwrap());
            assert!(matches!(consulta,Some(ConsultaBrotamentoMaterial::Definida{broto:Some(j),..}) if j==id));certos+=1;
            for k in l+1..=h{
                if o.ordem_tempos(b.camada(k).unwrap(),x.corte).unwrap()!=OrdemProvada::Indeterminada{continue;}
                let mut falta=u64::try_from(k).unwrap();let mut d=[0i64;3];
                let qa=[raiz.x,raiz.y,raiz.z];let ca=[centro.x,centro.y,centro.z];
                for i in 0..3{let n=falta.min(qa[i].abs_diff(ca[i]));d[i]=i64::try_from(n).unwrap()*(ca[i]-qa[i]).signum();falta-=n;}
                assert_eq!(falta,0);let p=raiz.deslocar(d[0],d[1],d[2]).unwrap();
                assert_eq!(crate::medidas::DistanciaEntreVoxels::medir(raiz,p).unwrap().ortogonal_pm(),k);
                let q=m.brotos_em_curso.consultar(o.relogios_para_prova(),x.corte,p,malha.material_local(p).unwrap());
                assert!(matches!(q,Some(ConsultaBrotamentoMaterial::Refinar)),"S608 consulta ambígua não pode escolher matéria: {q:?}");
                ambiguos+=1;
            }
        }
        assert_eq!(certos,6);assert!(ambiguos>0);assert_eq!(m.uints.quantidade(),0);
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S608 PASS {certos} voxels certos, {ambiguos} voxels fisicamente ambíguos exigem refino; nenhum estado alterado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s598_refino_base_seis(){
        if std::env::var_os("V21_S598_REFINO_BASE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::{BaseTemporal,TempoDependente,OrdemProvada};
        let chegada=TempoDependente{base:BaseTemporal(11),atraso:crate::Duracao::de_femtossegundos(22815575436138727)};
        let camada=TempoDependente{base:BaseTemporal(6),atraso:crate::Duracao::de_femtossegundos(22811422434602420)};
        let antes=(m.brotos_em_curso.checkpoint(1<<24).unwrap(),m.gate_ril.as_ref().unwrap().decisoes.clone(),m.registros_intervalares_estacao.clone());
        let o=m.onda_intervalar.as_ref().unwrap();assert_eq!(o.ordem_tempos(camada,chegada).unwrap(),OrdemProvada::Indeterminada);
        let alvo=m.bases_curvas_intervalares.iter().find(|x|x.0==BaseTemporal(6));println!("S598 origem base6: {:?}",alvo.map(|x|(x.1.sinal,x.2.ustr,x.2.soma)));
        for q in [5000u64,20000,100000]{
            let r=m.refinar_bases_com_orcamento(&[BaseTemporal(6)],Some(q));
            let o=m.onda_intervalar.as_ref().unwrap();
            let ordem=o.ordem_tempos(camada,chegada).unwrap();
            println!("S598 orçamento={q}, refino={r:?}, camada={:?}, chegada={:?}, ordem={ordem:?}",o.limites(camada).unwrap(),o.limites(chegada).unwrap());
            if r.is_err()||ordem!=OrdemProvada::Indeterminada{break;}
        }
        assert_eq!(antes.0,m.brotos_em_curso.checkpoint(1<<24).unwrap());assert_eq!(antes.1,m.gate_ril.as_ref().unwrap().decisoes);assert_eq!(antes.2,m.registros_intervalares_estacao);
        assert_eq!(m.uints.quantidade(),0);
        println!("S598 estados constitutivos preservados, nenhum evento publicado");
        let x=m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap();
        std::fs::write(dir.join("refinado.bin"),&x).unwrap();
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s600_busca_base_seis(){
        if std::env::var_os("V21_S600_BUSCA_BASE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),1024usize<<20,10_000_000,120000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        use crate::adam::pcrt::intervalo_causal::BaseTemporal;
        let (_,sp,w)=*m.bases_curvas_intervalares.iter().find(|x|x.0==BaseTemporal(6)).unwrap();
        let malha=m.ustrs.malha_regional().unwrap();let reg=&m.regional.as_ref().unwrap().1;
        let sementes=m.bases_curvas_intervalares.iter().filter(|x|x.1==sp).map(|x|(x.2.ustr,vec![x.2.testemunho.recepcao.receptor])).collect::<Vec<_>>();
        for (caixas,fonte) in [(20_000u64,3000u64),(100_000,3000),(100_000,20_000)]{
            let rs=super::super::captacao_disco_ril::receptores_curvos(malha,reg,sp,caixas,fonte,&sementes).unwrap();
            for (u,b) in &rs{println!("S600 caixas={caixas}, fonte={fonte}, ustr={u}, provada={}, caixas_usadas={}, pendente={:?}, melhor={:?}",b.provada,b.caixas,b.menor_pendente,b.melhor.map(|x|(x.soma_em,x.recepcao.distancia2_pm,x.recepcao.receptor,x.fonte_minima_provada)));}
            println!("S600 base6 Ustr={}, testemunho original={:?}",w.ustr,w.testemunho.soma_em);
            let rs=super::super::captacao_disco_ril::confirmar_curvos_com_limites(malha,reg,sp,m.instante(),caixas,fonte,&sementes).unwrap();
            println!("S600 confirmação conjunta={:?}",rs.as_ref().map(|v|v.iter().map(|x|(x.ustr,x.soma)).collect::<Vec<_>>()));
        }
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,1024usize<<20,10_000_000,12).unwrap(),d);
        println!("S600 estado íntegro, nenhuma publicação");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s581_gate_passivo_implicito(){
        if std::env::var_os("V21_COMPARAR_GATE_PASSIVO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        let modo=std::env::var("V21_COMPARAR_GATE_PASSIVO").unwrap();
        let inicio=std::time::Instant::now();let mut trace=vec![];
        for _ in 0..12{
            let e=continuar_s556_um_efeito(&mut m).expect("S581 efeito da fronteira física");
            let t=m.ultimo_intervalar.unwrap();
            trace.push((e,t,m.ultimo_lote_intervalar.clone(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>()));
        }
        println!("S581 {modo} 12 efeitos em {:?}",inicio.elapsed());
        let x=m.checkpoint_sessao(&tr,id,768usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join(format!("{modo}.bin")),&x).unwrap();
        std::fs::write(dir.join(format!("{modo}.trace")),format!("{trace:?}")).unwrap();
        assert_eq!(m.uints.quantidade(),0);
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s591_reter_prefixo(){
        if std::env::var_os("V21_S591_COMPARAR_PREFIXO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        let modo=std::env::var("V21_S591_COMPARAR_PREFIXO").unwrap();
        let inicio=std::time::Instant::now();let mut trace=vec![];
        for _ in 0..12{
            let e=continuar_s556_um_efeito(&mut m).expect("S591 efeito da fronteira física");
            let t=m.ultimo_intervalar.unwrap();
            trace.push((e,t,m.ultimo_lote_intervalar.clone(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>()));
        }
        println!("S591 {modo} 12 efeitos em {:?}",inicio.elapsed());
        let x=m.checkpoint_sessao(&tr,id,768usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join(format!("{modo}.bin")),&x).unwrap();
        std::fs::write(dir.join(format!("{modo}.trace")),format!("{trace:?}")).unwrap();
        assert_eq!(m.uints.quantidade(),0);
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s594_corte_relevante(){
        if std::env::var_os("V21_S594_COMPARAR_CORTE").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("ancora.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_codec(&tr,id,768usize<<20,10_000_000,10).unwrap(),d);
        let modo=std::env::var("V21_S594_COMPARAR_CORTE").unwrap();
        let inicio=std::time::Instant::now();let mut trace=vec![];
        for _ in 0..12{
            let e=continuar_s556_um_efeito(&mut m).expect("S594 efeito da fronteira física");
            let t=m.ultimo_intervalar.unwrap();
            trace.push((e,t,m.ultimo_lote_intervalar.clone(),m.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),m.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>()));
        }
        println!("S594 {modo} 12 efeitos em {:?}",inicio.elapsed());
        let x=m.checkpoint_sessao(&tr,id,768usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join(format!("{modo}.bin")),&x).unwrap();
        std::fs::write(dir.join(format!("{modo}.trace")),format!("{trace:?}")).unwrap();
        assert_eq!(m.uints.quantidade(),0);
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s576_retomar_trecho(){
        if std::env::var_os("V21_RESTAURAR_TRECHO_PRIVADO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("nova.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),768usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_formato(&tr,id,768usize<<20,10_000_000,true).unwrap(),d);
        if let Ok(legado)=std::fs::read(dir.join("nova_legado.bin")){
            assert_eq!(legado,m.checkpoint_sessao(&tr,id,768usize<<20,10_000_000).unwrap());
        }
        let e=continuar_s556_um_efeito(&mut m);
        let x=m.checkpoint_sessao(&tr,id,768usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado_novo.bin"),&x).unwrap();
        println!("S576 trecho compacto retomado: efeito seguinte={e:?}, formações={}",m.brotos_em_curso.quantidade());
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s573_comparar_desde_ancora(){
        if std::env::var_os("V21_COMPARAR_DIRETO_ANCORA").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let mut id=identidade_s512();id.versao=s571_hex("V21_SESSAO_VERSAO_ANTIGA");let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("agenda.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),3);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),1);
        assert_eq!(continuar_s556_um_efeito(&mut m),Some(1));assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),0);
        let mut cont=[0usize;2];
        for _ in 0..12{let e=continuar_s556_um_efeito(&mut m).expect("S571 efeito físico adicional");assert!(e<2);cont[e as usize]+=1;}
        assert_eq!(cont,[7,5]);assert_eq!(m.uints.quantidade(),0);
        // Apenas comparador no arquivo temporário: reencodificar
        // com identidade de referência S562 para retirar diferença
        // de versão/rodada dos bytes. NUNCA persistir como rodada.
        let cmp=super::checkpoint_motor_composto::IdentidadeSessao{
            rodada:s571_hex("V21_COMPARADOR_RODADA"),versao:s571_hex("V21_COMPARADOR_VERSAO"),
            cfg:s571_hex("V21_COMPARADOR_CFG"),estimulo:id.estimulo,trecho:0,anterior:[0;32],
        };
        let x=m.checkpoint_sessao(&tr,cmp,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("comparador.bin"),&x).unwrap();
        println!("S573 primeira expiração e 12 efeitos sob os mesmos flags da referência: {cont:?}; bytes reencodificados somente para comparação S562");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s564_retomar_codec_compacto(){
        if std::env::var_os("V21_RESTAURAR_CODEC_COMPACTO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("compacto.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao_formato(&tr,id,512usize<<20,10_000_000,true).unwrap(),d);
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),std::fs::read(dir.join("agenda.bin")).unwrap());
        println!("S564 codec novo restaurou cada byte do formato de referência e sua própria forma canônica");
        assert_eq!(m.brotos_em_curso.quantidade(),3);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),1);
        let (tipo,corte)=m.prefixo_proxima_fronteira_brotos().expect("S545 prefixo até expiração");assert_eq!(tipo,1);
        assert_eq!(m.expirar_fronteira_brotos(corte).unwrap(),Some(1));
        assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),0);assert_eq!(m.uints.quantidade(),0);
        let x=m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado.bin"),&x).unwrap();
        println!("S564 próxima expiração física reproduzida; comparar bytes do estado final");
    }

    #[cfg(feature="certificacao-numerica")]
    fn continuar_s556_um_efeito(m:&mut MotorCandidato<'_>)->Option<u8>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let (tipo,corte)=m.prefixo_proxima_fronteira_brotos()?;
        if tipo==0{
            let l=m.processar_novos_terminais_brotos().ok()??;
            if !l.terminais.iter().all(|q|m.onda_intervalar.as_ref().unwrap().ordem_tempos(q.tempo,corte).ok()==Some(OrdemProvada::MesmoQuantum)){return None;}
            let(n,b)=m.admitir_emissoes_ustr_intervalares(300000).ok()??;
            if n+b!=l.terminais.len(){return None;}
            if n>0&&m.ativar_emissoes_ustr_sem_candidato().ok()?!=Some(n){return None;}
        }else if tipo==1{
            m.expirar_fronteira_brotos(corte).ok()??;
        }else if tipo==2{
            let (_,_,nd)=m.resolver_janela_varios_brotos()?;
            if nd>0{
                let id=m.brotos_em_curso.iter().map(|(id,_,_)|id).max()?.checked_add(1)?;
                // Se não houver prova seguinte, demanda permanece
                // pendente. A janela anterior já foi executada.
                let _=m.publicar_novo_broto_simultaneo(id,0x53444f4d,300000);
            }
        }else{return None;}
        Some(tipo)
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s556_retomar_quatro_brotos(){
        if std::env::var_os("V21_RESTAURAR_CONTINUACAO_REAL").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("agenda.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        assert!(m.brotos_em_curso.quantidade()>=4);
        let efeito=continuar_s556_um_efeito(&mut m);
        let x=m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("retomado.bin"),&x).unwrap();
        println!("S556 restaurado estado de quatro ou mais formações: efeito seguinte={efeito:?}; comparar SHA e bytes fora do processo");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s560_retomar_ancora_real(){
        if std::env::var_os("V21_RESTAURAR_ANCORA_DELTA").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::hardware_v18::{HardwareAuditivoV18,HardwareBordaV18};
        let id=identidade_s512();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let d=std::fs::read(dir.join("agenda.bin")).unwrap();
        let(tr,mut m)=MotorCandidato::restaurar_sessao(&d,id,hw,bd,ustr,&c,&esc,Some(tempos),Some(plano),512usize<<20,10_000_000,100000).expect("S512 restaurar cóclea e motor reais");
        assert_eq!(m.checkpoint_sessao(&tr,id,512usize<<20,10_000_000).unwrap(),d);
        assert_eq!(m.brotos_em_curso.quantidade(),3);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),1);
        let mut cont=[0usize;2];
        for _ in 0..64{
            let t=continuar_s556_um_efeito(&mut m).expect("S560 próxima fronteira física");
            assert!(t<2);cont[t as usize]+=1;
        }
        assert_eq!(cont,[41,23]);assert_eq!(m.emissoes_ustr_ativas_sem_candidato.len(),18);assert_eq!(m.uints.quantidade(),0);
        let hash=std::fs::read_to_string(dir.join("base.sha")).unwrap();let s=hash.trim();assert_eq!(s.len(),64);
        let prev=std::array::from_fn(|i|u8::from_str_radix(&s[i*2..i*2+2],16).unwrap());
        let next=id.seguinte(prev).expect("S560 identidade seguinte");
        let x=m.checkpoint_sessao(&tr,next,512usize<<20,10_000_000).unwrap();
        std::fs::write(dir.join("target.bin"),&x).unwrap();
        println!("S560 retomada da âncora: 64 fronteiras físicas, terminais/expirações {cont:?}, 18 sinais ativos, comparar SHA alvo");
    }

    /// Controle de entrada no soma (não é uma execução física
    /// da cóclea). A malha e a célula são reais, os instantes
    /// abaixo são escolhidos para exercitar a agenda exata.
    #[test]
    fn s381_gate_ril_em_agenda_exata_nao_bloqueia_trilhos(){
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,ril_configuracao::carregar_fixture,ril_campo::EscalasRil};
        use crate::adam::{transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva},sdom::cpro_estado_candidato::IncidenciaCpro};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs);let u=240057u64;
        assert_eq!(c.campo(UtrdAuditiva::Esquerda).localizar(p.material().snapshot().centro(u).unwrap()).unwrap(),Some(super::super::ril_campo::CelulaRil{r:7,i:38,l:34}));
        let dt=p.pontas(u).unwrap().iter().map(|&x|p.trilho(x).unwrap().duracao).min().unwrap();
        let mut m=MotorCandidato::novo(ProcessadorUstrCandidato::novo_regional(p),EstadoUintsCandidato::novo_regional()).unwrap();
        m.configurar_gate_liberacao_ril(&c,&esc).unwrap();
        let t=Instante::de_femtossegundos;let inicio=t(28811347604313378784);let grupo=t(inicio.femtossegundos()+1);
        let mut ss=vec![];
        for (ponto,e,fonte,chegada) in [(0,13,28800165869862637861,inicio),(0,14,28800166186404492297,grupo),(0,15,28800170842256579096,grupo),(1,14,28800170927822967480,grupo)]{
            let s=m.sinais.registrar_incidencia(ponto as u64+500,0,IncidenciaCpro{origem:OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:7,ponto},ordinal:e,fonte:t(fonte),magnitude:1},RegiaoFuncional(1)).unwrap();
            m.agenda.agendar(chegada,EventoMotor::Ustr(EventoUstr::ChegadaEstacao{ustr:u,s})).unwrap();ss.push(s);
        }
        m.entrada_instrumental_usada=true;
        let l=m.proximo().unwrap().unwrap();assert_eq!(l.instante,inicio);assert_eq!(l.marcas_estacoes.len(),1);
        assert_eq!(m.gate_ril.as_ref().unwrap().autoriza(u,ss[0]),Ok(false));
        let l=m.proximo().unwrap().unwrap();assert_eq!(l.instante,grupo);assert_eq!(l.marcas_estacoes.len(),3);
        for &s in &ss[1..]{assert_eq!(m.gate_ril.as_ref().unwrap().autoriza(u,s),Ok(true));}
        assert_eq!(m.gate_ril.as_ref().unwrap().autoriza(u,ss[0]),Ok(false));
        assert!(m.configurar_gate_liberacao_ril(&c,&esc).is_err());
        // Primeiro terminal do sinal anterior continua como
        // evento de trilho mas não vira pedido extracelular.
        let l=m.proximo().unwrap().unwrap();assert_eq!(l.instante,inicio.somar(dt).unwrap());
        assert!(l.ustr.iter().any(|x|x.dispersao.is_some_and(|q|q.sinal==ss[0]&&q.fonte.ustr==u)));
        assert!(l.terminais_pendentes.is_empty());
        let l=m.proximo().unwrap().unwrap();assert_eq!(l.instante,grupo.somar(dt).unwrap());
        assert!(!l.terminais_pendentes.is_empty());
        assert!(l.terminais_pendentes.iter().all(|q|q.requisicao.fonte.ustr==u&&ss[1..].contains(&q.requisicao.sinal)));
        assert_eq!(m.uints.quantidade(),0);assert!(l.uints.is_empty());
        println!("S381 controle exato: primeira partida sem liberação, lote simultâneo elegível, ponta anterior preservada no trilho, pedidos físicos dos três sinais novos, zero Uint");
    }
    #[test]
    fn s383_gate_intervalar_preserva_lote_e_refina_antes_de_decidir(){
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,ril_configuracao::carregar_fixture,ril_campo::EscalasRil,ustr_onda_trilhos::OndaDependenteCandidata};
        use crate::adam::{transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva},sdom::cpro_estado_candidato::IncidenciaCpro,pcrt::intervalo_causal::{BaseTemporal,IntervaloInstante}};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(z,RegraTempo::TetoGeometricoDiretoFs);let u=240057u64;
        let mut m=MotorCandidato::novo(ProcessadorUstrCandidato::novo_regional(p),EstadoUintsCandidato::novo_regional()).unwrap();
        m.configurar_gate_liberacao_ril(&c,&esc).unwrap();
        let t=Instante::de_femtossegundos;let inicio=28811347604313378784u128;
        let mut ss=vec![];let mut onda=OndaDependenteCandidata::nova();
        for (i,(ponto,e,fonte,lo,hi)) in [(0,13,28800165869862637861,inicio,inicio+100),(0,14,28800166186404492297,inicio+200,inicio+300),(0,15,28800170842256579096,inicio+200,inicio+300),(1,14,28800170927822967480,inicio+200,inicio+300)].into_iter().enumerate(){
            let s=m.sinais.registrar_incidencia(ponto as u64+500,0,IncidenciaCpro{origem:OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:7,ponto},ordinal:e,fonte:t(fonte),magnitude:1},RegiaoFuncional(1)).unwrap();
            onda.entrada(BaseTemporal(i as u64),IntervaloInstante::novo(t(lo),t(hi)).unwrap(),u,s).unwrap();ss.push(s);
        }
        m.entrada_instrumental_usada=true;m.onda_intervalar=Some(onda);
        let l=m.processar_lote_intervalar_gate().unwrap().unwrap();assert_eq!(l.marcas.len(),1);
        assert_eq!(m.gate_ril.as_ref().unwrap().autoriza(u,ss[0]),Ok(false));
        let n=m.registros_intervalares_estacao[&u].len();
        // A convergência potencial não permite escolher a
        // ordem de três relógios sobrepostos independentes.
        assert!(matches!(m.processar_lote_intervalar_gate(),Err(ErroMotor::RefinoIntervalarPendente)));
        assert_eq!(m.registros_intervalares_estacao[&u].len(),n);
        assert_eq!(m.gate_ril.as_ref().unwrap().decisoes.len(),1);
        let bs=m.bases_para_refinar().unwrap();assert!(bs.contains(&BaseTemporal(1))&&bs.contains(&BaseTemporal(2))&&bs.contains(&BaseTemporal(3)));
        // Controle escolhido: as três chegadas têm relação de
        // simultaneidade, não precisamos desvelar seus instantes.
        let o=m.onda_intervalar.as_mut().unwrap();
        for i in [2,3]{o.correlacionar(BaseTemporal(1),BaseTemporal(i),crate::Duracao::de_femtossegundos(0)).unwrap();}
        let l=m.processar_lote_intervalar_gate().unwrap().unwrap();assert_eq!(l.marcas.len(),3);
        for &s in &ss[1..]{assert_eq!(m.gate_ril.as_ref().unwrap().autoriza(u,s),Ok(true));}
        assert!(l.marcas.iter().all(|x|x.marca.chegou.minimo<x.marca.chegou.maximo));
        let l=m.processar_lote_intervalar_gate().unwrap().unwrap();assert!(l.terminais.is_empty());
        assert!(l.terminais_inibidos_ril.iter().any(|q|q.fonte.ustr==u&&q.sinal==ss[0]));
        let l=m.processar_lote_intervalar_gate().unwrap().unwrap();assert!(!l.terminais.is_empty());
        assert!(l.terminais.iter().all(|q|q.fonte.ustr==u&&ss[1..].contains(&q.sinal)));
        assert!(matches!(m.processar_lote_intervalar_gate(),Err(ErroMotor::DispersaoPendente)));
        assert_eq!(m.instante(),Instante::ZERO);assert_eq!(m.uints.quantidade(),0);
        println!("S383 controle dependente: ordem indeterminada não publicou; correlação simultânea preservou intervalo; mesmo gate do S381; terminal inibido registrado; autorizado bloqueia próximo lote até resolução real");
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s437_distancia_entre_caixas_cotejada_por_voxels(){
        use crate::{Voxel,espaco::influencia::Caixa};
        let a=Caixa::nova(Voxel::novo(-1,-2,-1),Voxel::novo(1,0,1)).unwrap();
        let mut n=0;
        for x in -5..=5{for y in -5..=5{for z in -5..=5{
            let b=Caixa::nova(Voxel::novo(x,y,z),Voxel::novo(x+1,y+1,z+1)).unwrap();
            for r in [0u128,1,2,4]{
                let mut existe=false;
                for ax in -1i64..=1{for ay in -2i64..=0{for az in -1i64..=1{
                    for bx in x..=x+1{for by in y..=y+1{for bz in z..=z+1{
                        let d=u128::from(ax.abs_diff(bx)).pow(2)+u128::from(ay.abs_diff(by)).pow(2)+u128::from(az.abs_diff(bz)).pow(2);
                        existe|=d<=r*r;
                    }}}
                }}}
                assert_eq!(caixas_podem_alcancar(a,b,r),existe);
                assert_eq!(caixas_podem_alcancar(b,a,r),existe);n+=1;
            }
        }}}
        let x=Caixa::ponto(Voxel::novo(i64::MIN,i64::MIN,i64::MIN));
        let y=Caixa::ponto(Voxel::novo(i64::MAX,i64::MAX,i64::MAX));
        assert!(!caixas_podem_alcancar(x,y,10_000_000));
        println!("S437 {n} relações de alcance cotejadas com varredura discreta, incluindo fronteiras e extremos");
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s373_limite_material_externo_soma_sem_overflow(){
        use crate::espaco::influencia::Caixa;
        let r=super::super::parametros::USTR_CREATION_RADIUS_PM+super::super::parametros::UINT_DIAMETRO_PM/2+RAIO_OPERACIONAL_PM as i64+2;
        let c=Caixa::nova(Voxel::novo(0,0,0),Voxel::novo(10,10,10)).unwrap();
        assert!(pode_alcancar_soma_em_caixa(Voxel::novo(-r,0,0),c));
        assert!(!pode_alcancar_soma_em_caixa(Voxel::novo(-r-1,0,0),c));
        assert!(!pode_alcancar_soma_em_caixa(Voxel::novo(-r,11,10),c));
        assert!(pode_alcancar_soma_em_caixa(Voxel::novo(r+10,2,5),c));
        assert!(!pode_alcancar_soma_em_caixa(Voxel::novo(i64::MIN,i64::MAX,i64::MAX),c));
        assert!(pode_alcancar_soma_em_caixa(Voxel::novo(0,0,0),c));
        // Oráculo independente: distância mínima até cada ponto inteiro
        // de uma caixa pequena, incluindo a faixa de fronteira de 1pm.
        let mut n=0;
        for i in [-r-1,-r,-r+1,0,r+9,r+10,r+11]{
            for j in [-r-1,-r,0,10,r+10,r+11]{
                for k in [-1,0,10,11]{
                    let q=Voxel::novo(i,j,k);
                    let mut existe=false;
                    for x in 0..=10{for y in 0..=10{for z in 0..=10{
                        let d=(i128::from(i)-x).pow(2)+(i128::from(j)-y).pow(2)+(i128::from(k)-z).pow(2);
                        existe|=d<=i128::from(r).pow(2);
                    }}}
                    assert_eq!(pode_alcancar_soma_em_caixa(q,c),existe);n+=1;
                }
            }
        }
        println!("S373 {n} caixas/centros contra enumeração integral, igualdade e 1pm preservados");
    }
    // S537: somente bancada de codec, índices de blocos definidos
    // pelo conteúdo. Nenhuma alteração ao formato do motor ou à
    // dinâmica. Arquivos exclusivamente transitórios do runner.
    #[cfg(feature="certificacao-numerica")]
    fn s537_exportar_blocos_transitorios(nome:&str,d:&[u8]){
        use std::io::Write;
        let dir=std::path::PathBuf::from(std::env::var("RUNNER_TEMP").unwrap()).join("s537-blocos");
        std::fs::create_dir_all(&dir).unwrap();
        let mut raw=std::fs::File::create(dir.join(format!("{nome}.bin"))).unwrap();raw.write_all(d).unwrap();
        let mut ix=std::fs::File::create(dir.join(format!("{nome}.ix"))).unwrap();
        let gear:[u64;256]=std::array::from_fn(|i|{
            let mut z=(i as u64).wrapping_add(0x9e3779b97f4a7c15);
            z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)
        });
        let(mut h,mut inicio)=(0u64,0usize);
        for (i,&v) in d.iter().enumerate(){
            h=(h<<1).wrapping_add(gear[v as usize]);
            let n=i+1-inicio;
            if n>=4*(1<<20)||(n>=1<<18&&h&((1<<20)-1)==0){
                writeln!(ix,"{inicio} {n}").unwrap();inicio=i+1;h=0;
            }
        }
        if inicio<d.len(){writeln!(ix,"{inicio} {}",d.len()-inicio).unwrap();}
    }
    #[test]
    fn s229_motor_regional_real_cpro_crescimento_incidencia_mesma_agenda(){
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,ril_configuracao::carregar_fixture,
            cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
        use crate::adam::transducao::{hardware_v18::{HardwareAuditivoV18,HardwareBordaV18,Leitor},transdutor_candidato::{TransdutorAuditivoCandidato,UtrdAuditiva,OrigemTransdutiva}};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let pp=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&pp);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let mut tr=TransdutorAuditivoCandidato::novo_relogio_amostral(hw,b).unwrap();
        let a=tr.processar(&p,&p,500000).unwrap();
        let b=tr.silencio_com_salto_exato(8*3600*48000,4096,30*48000,500000).unwrap();assert!(b.saltadas>0);
        let c1=tr.processar(&p,&p,500000).unwrap();
        // Controle S234 reproduz a origem do testemunho S221; não
        // seleciona uma população oficial pelo sucesso da captação.
        let orgs=if std::env::var_os("V21_COORTE_CONTIGUA").is_some(){
            // Coorte adversarial pequena definida pela atividade
            // transdutiva bruta ANTES de qualquer crescimento:
            // dois primeiros pontos ativos da mesma faixa 7 E.
            let mut ativos=a.emissoes.iter().map(|e|e.origem).filter(|o|o.utrd==UtrdAuditiva::Esquerda&&o.faixa==7).collect::<Vec<_>>();
            ativos.sort_by_key(|o|o.ponto);ativos.dedup();assert!(ativos.len()>=2);
            let orgs=ativos.into_iter().take(2).collect::<Vec<_>>();println!("S280 coorte predeterminada pela fonte bruta: {:?}",orgs);orgs
        }else if std::env::var_os("V21_ORIGEM_EVIDENCIA").is_some(){vec![c.raizes().iter().nth(1494).unwrap().origem]}else{[9,11].into_iter().map(|faixa|OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa,ponto:0}).collect::<Vec<_>>()};
        let mut lotes=vec![a,b.lote,c1];
        for l in &mut lotes{l.emissoes.retain(|e|orgs.contains(&e.origem));}
        let total=lotes.iter().map(|l|l.emissoes.len()).sum::<usize>();
        #[cfg(feature="certificacao-numerica")] let fontes_brutas=lotes.iter().flat_map(|l|l.emissoes.iter().map(|e|(e.origem,e.instante_candidato,u64::from(e.magnitude_bruta)))).collect::<std::collections::BTreeSet<_>>();
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
        let mut motor=MotorCandidato::novo(ustr,EstadoUintsCandidato::novo_regional()).unwrap();
        if std::env::var_os("V21_GATE_RIL_REAL").is_some(){
            let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
            motor.configurar_gate_liberacao_ril(&c,&esc).unwrap();
        }
        motor.instalar_cpro_candidata(EstadoCproCandidato::novo(tempos).unwrap()).unwrap();
        motor.instalar_crescimento_regional(plano,0x53444f4d).unwrap();
        #[cfg(feature="certificacao-numerica")]
        if std::env::var_os("V21_CURVA_REAL_ADMITIR").is_some(){motor.regional.as_mut().unwrap().1.habilitar_curva_real().unwrap();}
        #[cfg(feature="certificacao-numerica")]
        if std::env::var_os("V21_CURVA_AUTOMATICA").is_some(){motor.regional.as_mut().unwrap().1.habilitar_curva_real().unwrap();motor.tateamento_automatico=true;if std::env::var_os("V21_CURVA_IMOVEL").is_some(){motor.regional.as_mut().unwrap().1.habilitar_imobilidade_curva();}}
        #[cfg(feature="certificacao-numerica")]
        if std::env::var_os("V21_CURVA_LOTE_CONTROLE").is_some(){
            use super::super::upro_crescimento_tempo::FS_PM_BASAL;
            let mut nascimento_real=None;
            let t=if std::env::var_os("V21_CURVA_LOTE_NASCIMENTO_REAL").is_some(){
                // Uma emissão real da fixture, sem remapear
                // instante/magnitude. Colocar os dois controles
                // instrumentais de forma que a segunda nova
                // fronteira coincida com a saída física da Cpro.
                let real=lotes[0].emissoes.first().unwrap().clone();
                assert_ne!(real.origem.faixa,7);
                lotes.truncate(1);lotes[0].emissoes=vec![real.clone()];
                motor.entrada_utrd_execucao(lotes,c.raizes()).unwrap();
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.utrd_execucao.len(),1);
                assert!(fontes_brutas.contains(&(real.origem,real.instante_candidato,u64::from(real.magnitude_bruta))));
                assert_eq!(l.cpro_inicios.len(),1);
                let n=l.cpro_inicios[0];assert_eq!(n.origem,real.origem);
                let inicio=Instante::de_femtossegundos(n.prazo_saida.femtossegundos().checked_sub(7*FS_PM_BASAL/2).unwrap());
                assert!(inicio>motor.instante());
                while motor.proximo_instante().is_some_and(|x|x<inicio){
                    let l=motor.proximo().unwrap().unwrap();assert!(l.nascimentos_regionais.is_empty());
                }
                nascimento_real=Some(n);inicio
            }else{Instante::de_femtossegundos(10*FS_PM_BASAL)};
            motor.agenda.avancar_sem_eventos(t).unwrap();
            let malha=motor.ustrs.malha_regional().unwrap();
            let reg=&mut motor.regional.as_mut().unwrap().1;reg.habilitar_curva_real().unwrap();
            let ps=reg.preparar_controle_lote_curvo(malha,Voxel::novo(-5576482585,6770000000,-68535427),t).unwrap();
            let fim=t.somar(crate::Duracao::de_femtossegundos(super::super::upro_crescimento_tempo::FS_PM_BASAL)).unwrap();
            if std::env::var_os("V21_CURVA_LOTE_REAVALIACAO").is_some(){
                use super::super::{upro_peca_universo::{PecaUniverso,PecaFracionaria},upro_pose_curva::PassoAngular,
                    upro_arco_certificado::{AnguloAnalitico,MateriaArco},upro_crescimento_tempo::FS_PM_BASAL,
                    upro_tateamento::{Tateador,ResultadoSonda},upro_direcao_local::Permissao};
                let p=Voxel::novo(-5576482585,6770000000,-68535427);
                let mut ps=ps;ps.sort_by_key(|p|p.upro);let b0=ps.pop().unwrap();let mut a0=ps.pop().unwrap();
                let automatico=std::env::var_os("V21_CURVA_LOTE_ASYNC_AUTO").is_some();
                let afull=a0.peca.trajeto_ao_fim().unwrap();let mut ap=afull.passos().last().unwrap().clone();ap.k1=0;
                if automatico{
                    // A reta de grau zero não escolheu lado. Usar
                    // quadro lateral oposto para exigir verdadeira
                    // mudança de quadro na reavaliação automática.
                    ap.quadro=super::super::upro_pose_curva::QuadroCurvo::de_eixos([[0,-1,0],[1,0,0],[0,0,1]]).unwrap();
                }
                let(aid,u,ramo,_)=a0.peca.identidade();
                a0.peca=PecaUniverso::nova(aid,u,ramo,t,a0.peca.prefixo().clone(),ap.clone()).unwrap();
                let mut tat=Tateador::novo(afull.escala());let ResultadoSonda::Proposta(sonda)=tat.propor(||panic!("reta não sorteia"),|_|Permissao::Livre).unwrap()else{panic!()};
                a0.tat=tat;a0.sonda=sonda;
                let af=PecaFracionaria::de_inteira(&a0.peca).unwrap();
                motor.regional.as_mut().unwrap().1.controle_pendencia_curva(b0.upro,false).unwrap();
                motor.regional.as_mut().unwrap().1.inserir_controle_incidencia_curva(u,t).unwrap();
                assert_eq!(motor.admitir_lote_curvo_real(vec![a0]).unwrap(),Some(fim));
                let previsto=motor.proximo_instante().unwrap();
                let agora=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
                assert!(previsto>agora&&previsto<fim);
                motor.agenda.avancar_sem_eventos(agora).unwrap();
                let bfull=b0.peca.trajeto_ao_fim().unwrap();let mut bp=bfull.passos().last().unwrap().clone();bp.k1=0;
                let(bid,v,ramo,_)=b0.peca.identidade();
                let b=PecaUniverso::nova(bid,v,ramo,agora,b0.peca.prefixo().clone(),bp.clone()).unwrap();
                let bf=PecaFracionaria::de_inteira(&b).unwrap();let corte=af.interromper(agora).unwrap();
                motor.regional.as_mut().unwrap().1.controle_pendencia_curva(v,true).unwrap();
                let zero=AnguloAnalitico::grade(0);let um=AnguloAnalitico::grade(1);
                let f2=agora.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).unwrap();
                if automatico{
                    // O motorista não recebe a proposta B nem as
                    // substitutas; encontra a competição do estado.
                    drop(b);drop(bf);
                    assert!(motor.tentar_tateamento_automatico().unwrap());
                    println!("S349 duas decisões automáticas a partir da pendência, sem passar propostas");
                }else{
                    let na=PecaFracionaria::nova(bid,u,0,t,corte.trajeto_ao_fim().unwrap(),PassoAngular{quadro:ap.quadro,inicio:zero.clone(),fim:um.clone(),fs:FS_PM_BASAL}).unwrap();
                    let nb=PecaFracionaria::nova(bid+1,v,0,agora,bf.prefixo().clone(),PassoAngular{quadro:bp.quadro,inicio:zero,fim:um,fs:FS_PM_BASAL}).unwrap();
                    assert_eq!(motor.admitir_reavaliacao_dupla_real(u,&b,na,nb).unwrap(),Some(f2));
                }
                assert_eq!(motor.instante(),agora);
                let reg=&motor.regional.as_ref().unwrap().1;
                assert_eq!(reg.quantidade_pecas_fracionarias(),(1,2,0));
                let futuro=p.deslocar(0,-1,0).unwrap();
                assert!(reg.material_historico_misto(futuro,agora).unwrap().certos.is_empty());
                assert_eq!(corte.certificar(f2,192).unwrap().unwrap().material_novo(futuro).unwrap(),MateriaArco::Fora);
                assert_eq!(motor.agenda.eventos_ate(previsto).filter(|(_,e)|matches!(e,EventoMotor::EncontroPontaCurva(_))).count(),2);
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,previsto);
                assert_eq!(l.spp_curvos.len(),1);assert!(l.uints.is_empty()&&l.spp_regionais.is_empty());
                let sp=l.spp_curvos[0];assert_eq!(sp.encontro.peca,bid);assert_eq!(sp.encontro.upro,u);assert_eq!(sp.encontro.incidencia.ordinal,1_000_000_000);
                let reg=&motor.regional.as_ref().unwrap().1;assert!(reg.caixa_face_curva(sp.encontro).is_ok());
                motor.habilitar_horizonte_causal_inicial().unwrap();
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,fim);assert!(l.spp_curvos.is_empty()&&l.uints.is_empty());
                assert_eq!(motor.regional.as_ref().unwrap().1.quantidade_pecas_fracionarias(),(1,2,0));
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,f2);assert!(l.spp_curvos.is_empty()&&l.uints.is_empty());
                let reg=&motor.regional.as_ref().unwrap().1;assert_eq!(reg.quantidade_pecas_fracionarias(),(1,0,2));
                let x=reg.material_historico_misto(futuro,f2).unwrap();assert!(x.certos.iter().any(|r|r.id==bid&&r.upro==u));
                assert!(!x.certos.iter().any(|r|r.id==aid));
                assert!(reg.material_historico_misto(futuro,agora).unwrap().certos.is_empty());
                if std::env::var_os("V21_PCRT_VOLUME_MISTO").is_some(){
                    use super::super::uint_volume_regional::{volume_upros_misto,VolumeUpro};
                    // Centro instrumental: esfera tangente ao
                    // primeiro voxel futuro, que só pertence à
                    // substituta após o avanço. Não escolher este
                    // endereço para constituir uma Uint.
                    let centro=p.deslocar(0,-(UINT_DIAMETRO_PM/2+1),0).unwrap();
                    assert_eq!(volume_upros_misto(reg,centro,agora,100_000).unwrap(),VolumeUpro::LivreQuantoUpros);
                    let res=volume_upros_misto(reg,centro,f2,100_000).unwrap();
                    let VolumeUpro::Colisao{segmento,voxel}=res else{panic!("S351 volume histórico ainda sem testemunho: {res:?}");};
                    assert_eq!(segmento,bid);assert_eq!(voxel,futuro);
                    assert!(reg.material_historico_misto(voxel,f2).unwrap().certos.iter().any(|x|x.id==segmento));
                    assert!(matches!(volume_upros_misto(reg,centro,f2,0).unwrap(),VolumeUpro::Indeterminado{..}));
                    println!("S351 esfera Uint instrumental livre quanto Upros em {:?}, colisão com peça {} no voxel {:?} em {:?}; orçamento zero não libera",agora,segmento,voxel,f2);
                }
                assert_eq!(motor.spp_curvos_pendentes,vec![sp]);assert_eq!(reg.pendentes().len(),2);
                println!("S347 corte {:?}, incidente único {:?} peça {}, fronteira antiga {:?} inócua, duas novas peças confirmadas {:?}, histórico original sem matéria futura",agora,previsto,bid,fim,f2);
                if std::env::var_os("V21_CURVA_LOTE_FRACIONARIO_AUTO").is_some(){
                    motor.tateamento_automatico=true;
                    let mut f=f2;for idx in 1..=2{
                        f=f.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).unwrap();
                        let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,f);
                        assert!(l.uints.is_empty()&&l.spp_curvos.is_empty());
                        let reg=&motor.regional.as_ref().unwrap().1;
                        assert_eq!(reg.quantidade_pecas_fracionarias(),(1,0,2+2*idx));
                        assert_eq!(reg.grau_curvo(u),Some(0));assert_eq!(reg.grau_curvo(v),Some(0));
                        assert_eq!(reg.crescimento_fracionario_confirmado(u),Some(FS_PM_BASAL/2+(1+idx as u128)*FS_PM_BASAL));
                        assert_eq!(reg.crescimento_fracionario_confirmado(v),Some((1+idx as u128)*FS_PM_BASAL));
                        assert!(reg.material_historico_misto(futuro,agora).unwrap().certos.is_empty());
                        assert_eq!(motor.spp_curvos_pendentes,vec![sp]);
                        if let Some(n)=nascimento_real.as_ref(){
                            if idx==2{
                                assert_eq!(f,n.prazo_saida);assert_eq!(l.nascimentos_regionais.len(),1);
                                let novo=l.nascimentos_regionais[0];assert_eq!(novo.origem,n.origem);assert_eq!(novo.instante,n.prazo_saida);
                                assert_ne!(novo.upro,u);assert_ne!(novo.upro,v);assert_eq!(reg.quantidade(),3);
                                assert!(reg.mapa().proxima_fronteira().is_some_and(|x|x>f)||reg.pendentes().iter().any(|(id,_)|*id==novo.upro));
                                assert_eq!(reg.guarda_cilindro_misto_controle(p.deslocar(0,-1,0).unwrap(),p.deslocar(0,-2,0).unwrap(),f).unwrap(),Permissao::Impedida);
                                println!("S350 nascimento real {:?} no quantum {:?}, terceira Upro admitida após confirmar duas fronteiras fracionárias; guarda de cilindro histórico misto colide",novo.origem,f);
                            }else{assert!(l.nascimentos_regionais.is_empty());}
                        }
                        println!("S348 retorno/continuação automática fracionária em {:?}, extensões {:?}/{:?} fs; grau 0, histórico preservado",f,reg.crescimento_fracionario_confirmado(u),reg.crescimento_fracionario_confirmado(v));
                    }
                }
                return;
            }
            if std::env::var_os("V21_CURVA_LOTE_DEFASADO").is_some(){
                use super::super::{upro_peca_universo::PecaUniverso,upro_crescimento_tempo::FS_PM_BASAL};
                let mut ps=ps;ps.sort_by_key(|p|p.upro);let mut segunda=ps.pop().unwrap();assert_eq!(ps.len(),1);
                let id=segunda.upro;
                motor.regional.as_mut().unwrap().1.controle_pendencia_curva(id,false).unwrap();
                assert_eq!(motor.admitir_lote_curvo_real(ps).unwrap(),Some(fim));
                let t2=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
                motor.agenda.avancar_sem_eventos(t2).unwrap();
                let (pid,u,r,_)=segunda.peca.identidade();
                let full=segunda.peca.trajeto_ao_fim().unwrap();let passo=full.passos().last().unwrap().clone();
                segunda.peca=PecaUniverso::nova(pid,u,r,t2,segunda.peca.prefixo().clone(),passo).unwrap();
                motor.regional.as_mut().unwrap().1.controle_pendencia_curva(id,true).unwrap();
                let f2=t2.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).unwrap();
                assert!(fim<f2);
                assert_eq!(motor.admitir_lote_curvo_real(vec![segunda]).unwrap(),Some(f2));
                assert_eq!(motor.proximo_instante(),Some(fim));
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,fim);assert_eq!(motor.regional.as_ref().unwrap().1.curvas_confirmadas().len(),1);
                motor.tateamento_automatico=true;
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,f2);assert_eq!(motor.regional.as_ref().unwrap().1.curvas_confirmadas().len(),2);
                assert!(l.uints.is_empty()&&l.spp_curvos.is_empty());
                let f3=fim.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).unwrap();
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,f3);
                assert_eq!(motor.regional.as_ref().unwrap().1.curvas_confirmadas().len(),3);
                println!("S340 duas peças com início defasado {:?} {:?}; fronteiras {:?} {:?} e continuação automática independente {:?}, sem congelar o outro corpo",t,t2,fim,f2,f3);
                return;
            }
            if std::env::var_os("V21_CURVA_LOTE_AUTO_INICIO").is_some(){
                motor.tateamento_automatico=true;
                // ps foi só controle da prova anterior, não usado
                // para decidir as sondas do caminho automático.
                drop(ps);
            }else{assert_eq!(motor.admitir_lote_curvo_real(ps).unwrap(),Some(fim));}
            assert_eq!(motor.instante(),t);let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,fim);
            let reg=&motor.regional.as_ref().unwrap().1;assert_eq!(reg.curvas_confirmadas().len(),2);
            assert_eq!(reg.curvas_confirmadas().iter().map(|a|a.identidade().1).collect::<std::collections::BTreeSet<_>>(),[10,11].into_iter().collect());
            assert!(l.uints.is_empty()&&l.spp_curvos.is_empty());assert_eq!(l.pendencias_regionais.len(),2);
            println!("S330 duas curvas substitutas confirmadas no mesmo quantum {:?}, sem prioridade, sem estímulo real fabricado",fim);
            if std::env::var_os("V21_CURVA_LOTE_RETORNO").is_some(){
                motor.tateamento_automatico=true;
                for grau in [0,0]{
                    let l=motor.proximo().unwrap().unwrap();assert!(l.uints.is_empty());
                    let reg=&motor.regional.as_ref().unwrap().1;assert_eq!(reg.grau_curvo(10),Some(grau));assert_eq!(reg.grau_curvo(11),Some(grau));
                    println!("S333 retorno/continuação das duas pontas no mesmo quantum {:?}, grau {}",l.instante,grau);
                }
                assert_eq!(motor.regional.as_ref().unwrap().1.curvas_confirmadas().len(),6);
            }
            return;
        }
        #[cfg(feature="certificacao-numerica")]
        if std::env::var_os("V21_CURVA_UTRD_HORIZONTE").is_some(){
            // Ensaiar duas pontas materiais instrumentais com as
            // emissões ORIGINAIS da cóclea, em seus quanta reais,
            // sem deslocar a emissão para coincidir com os arcos.
            use super::super::upro_crescimento_tempo::FS_PM_BASAL;
            motor.entrada_utrd_execucao(lotes,c.raizes()).unwrap();
            while motor.proximo_instante().is_some_and(|x|x.femtossegundos()<=11*FS_PM_BASAL){
                let l=motor.proximo().unwrap().unwrap();assert!(l.nascimentos_regionais.is_empty());
            }
            let primeiro=motor.proximo_instante().unwrap();
            let t=Instante::de_femtossegundos(primeiro.femtossegundos().checked_sub(FS_PM_BASAL/2).unwrap()).max(motor.instante());
            assert!(t.femtossegundos()>=10*FS_PM_BASAL&&t<primeiro);
            if t>motor.instante(){motor.agenda.avancar_sem_eventos(t).unwrap();}
            let fim=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).unwrap();
            assert!(t<primeiro&&primeiro<fim);
            let e=motor.agenda.eventos_ate(fim).find_map(|(_,e)|match e{EventoMotor::UtrdExecucao(e)=>Some(*e),_=>None}).unwrap();
            let cpr=motor.cpro.as_ref().unwrap();
            let prep=cpr.preparar_lote(primeiro,&[(e.evento().origem,u64::from(e.evento().magnitude_bruta))]).unwrap();
            let nascimento=prep.inicios.first().map(|n|n.prazo_saida).or_else(||cpr.estado(e.evento().origem).map(|s|s.prazo_saida)).unwrap();
            let anteriores=cpr.quantidade();
            assert!(nascimento>fim);
            assert!(motor.horizonte_curvo_admissivel(fim));
            assert!(!motor.horizonte_curvo_admissivel(nascimento));
            assert_eq!(motor.cpro.as_ref().unwrap().quantidade(),anteriores);
            let malha=motor.ustrs.malha_regional().unwrap();
            let reg=&mut motor.regional.as_mut().unwrap().1;reg.habilitar_curva_real().unwrap();
            let ps=reg.preparar_controle_lote_curvo(malha,Voxel::novo(-5576482585,6770000000,-68535427),t).unwrap();
            assert_eq!(motor.admitir_lote_curvo_real(ps).unwrap(),Some(fim));
            assert_eq!(motor.instante(),t);
            let mut n=0;
            while motor.proximo_instante().is_some_and(|x|x<fim){
                let l=motor.proximo().unwrap().unwrap();
                assert!(l.nascimentos_regionais.is_empty()&&l.uints.is_empty());
                for x in l.utrd_execucao{
                    let e=x.evento();assert!(fontes_brutas.contains(&(e.origem,e.instante_candidato,u64::from(e.magnitude_bruta))));
                    n+=1;
                }
            }
            assert!(n>0);
            assert_eq!(motor.proximo_instante(),Some(fim));
            let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,fim);assert!(l.uints.is_empty()&&l.nascimentos_regionais.is_empty());
            assert_eq!(motor.regional.as_ref().unwrap().1.curvas_confirmadas().len(),2);
            assert!(motor.cpro.as_ref().unwrap().estado(e.evento().origem).is_some());
            println!("S338 {} emissões reais intercaladas em dois arcos instrumentais; t={:?} fim={:?} nascimento real futuro={:?} não admitido dentro do horizonte",n,t,fim,nascimento);
            return;
        }
        motor.entrada_utrd_execucao(lotes,c.raizes()).unwrap();
        #[cfg(feature="certificacao-numerica")]
        if std::env::var_os("V21_COORTE_CONVERGENCIA_MISTA").is_some(){
            motor.habilitar_horizonte_causal_inicial().unwrap();
            continuar_malha_intervalar(&mut motor,false,false,Some(&tr));return;
        }
        let limite=Instante::de_femtossegundos(28_801_000_000_000_000_000);
        let limite_observacao=std::env::var("V21_LIMITE_FRONTEIRAS").ok().and_then(|v|v.parse::<usize>().ok());
        let mut testemunho_spp=None;
        let(mut brutas,mut nascimentos,mut dentro,mut saidas,mut pontas,mut fronteiras,mut pendentes)=(0,0,0,0,0,0,vec![]);let(mut spp,mut spp_pendentes)=(0,0);
        let mut ids=std::collections::BTreeSet::new();
        while motor.proximo_instante().is_some_and(|t|t<=limite){
            let l=motor.proximo().unwrap().unwrap();brutas+=l.utrd_execucao.len();nascimentos+=l.nascimentos_regionais.len();fronteiras+=l.fronteiras_regionais.len();
            for e in l.cpro_encontros{match e.lugar{LugarPonta::DentroCpro=>dentro+=1,LugarPonta::NaSaidaCpro=>saidas+=1};}
            for e in l.encontros_regionais{assert_eq!(e.instante,l.instante);assert!(ids.insert((e.upro,e.incidencia.ordinal)));pontas+=1;}
            spp+=l.spp_regionais.len();for v in l.spp_regionais{if !v.sem_receptor_potencial{spp_pendentes+=1;testemunho_spp=Some(v);println!("S234 SPP real de controle: {:?}",v);}}
            assert!(l.uints.is_empty());assert!(l.ustr.is_empty());
            if spp_pendentes>0{break;}
            #[cfg(feature="certificacao-numerica")]
            if std::env::var_os("V21_TATEAMENTO_PONTO_REAL").is_some(){
                let alvo=Voxel::novo(-5576482585,6483410815,-68535427);
                if l.fronteiras_regionais.iter().any(|x|x.upro==1495&&x.ponto==alvo)
                    || (std::env::var_os("V21_CURVA_REAL_ADMITIR").is_some()&&l.detalhes_pendencias_regionais.iter().any(|x|x.0==1495&&x.1==alvo&&x.4==super::super::crescimento_regional_candidato::PendentePrimario::CurvaNecessaria)){
                    observar_tateamento_real(&mut motor,alvo,l.instante);return;
                }
            }
            #[cfg(feature="certificacao-numerica")]
            if motor.tateamento_automatico&&!l.pendencias_regionais.is_empty(){
                let n=motor.regional.as_ref().unwrap().1.curvas_confirmadas().len();
                println!("S325 fronteira automática agora={:?} peças confirmadas={}",motor.instante(),n);
                if n>=3{
                    if std::env::var_os("V21_CURVA_IMOVEL").is_some(){
                        let t=motor.instante();
                        let l2=motor.proximo().unwrap().unwrap();assert!(l2.instante>t);
                        let reg=&motor.regional.as_ref().unwrap().1;assert!(reg.imovel_curvo(1495));assert_eq!(reg.curvas_confirmadas().len(),3);
                        assert!(l2.uints.is_empty());
                        // Incidências em voo podem chegar ao disco
                        // estacionário; o crescimento alheio não é
                        // obrigado a parar pelo bloqueio local.
                        println!("S329 relógio continuou de {:?} para {:?}; Upro1495 imóvel e três peças preservadas; lote spp_curvos={:?}",t,l2.instante,l2.spp_curvos);
                        if std::env::var_os("V21_CURVA_INCIDENCIA_REAL").is_some(){
                            motor.habilitar_horizonte_causal_inicial().unwrap();
                            let mut lote=l2;
                            for _ in 0..10000{
                                for x in &lote.spp_curvos{
                                    let inc=x.encontro.incidencia;
                                    assert!(fontes_brutas.contains(&(inc.origem,inc.fonte,inc.magnitude)));
                                    assert_ne!(inc.ordinal,1_000_000_000);
                                    if x.encontro.upro==1495{
                                        assert!(x.encontro.pose_em<x.encontro.instante);
                                        assert_eq!(x.encontro.pose_em,t);
                                        assert_eq!(x.encontro.instante,lote.instante);
                                        let malha=motor.ustrs.malha_regional().unwrap();let reg=&motor.regional.as_ref().unwrap().1;
                                        let alvo=Voxel::novo(-5576482585,6483410805,-68535427);
                                        let b=reg.buscar_face_curva(malha,x.encontro,alvo,100000).unwrap();
                                        assert!(b.provada);let face=b.melhor.expect("fonte do SPP real").face;
                                        assert!(motor.testemunho_curvo(*x,face).unwrap().is_some());
                                        println!("S331 SPP CURVO DE TRANSDUÇÃO REAL: {:?}, face {:?}, matéria estacionária consultada no instante da passagem",x,face);
                                        if std::env::var_os("V21_ACESSO_TEMPORAL_MISTO").is_some(){
                                            use crate::adam::pcrt::dispersao::{PacotePlasticidade,FaceMaterial,SinalPlasticidade};
                                            use crate::espaco::influencia::Caixa;
                                            use super::super::acesso_extracelular_temporal::{certificar_temporal_misto,AcessoTemporal};
                                            let ocupado=Voxel::novo(-5576482585,6483410814,-68435427);
                                            assert!(!reg.material_historico_misto(ocupado,x.encontro.instante).unwrap().certos.is_empty());
                                            assert!(reg.mapa().material_historico(ocupado,x.encontro.instante).unwrap().is_empty(),"controle exige matéria exclusivamente curvada");
                                            assert!(!reg.caixa_material_mista_livre(Caixa::nova(ocupado,ocupado).unwrap(),x.encontro.instante).unwrap());
                                            let fase=Instante::de_femtossegundos(x.encontro.instante.femtossegundos()-1_000_000_000_000);
                                            // Controle instrumental de PERCURSO, não receptor real.
                                            // Durante pose estacionária, ambos os extremos e o
                                            // quantum de recepção ficam no histórico observado.
                                            assert!(fase>x.encontro.pose_em);
                                            let pkt=PacotePlasticidade::novo(SinalPlasticidade::Propagacao(super::super::ustr_encaminhamento::Ida{upro:1495,ramo:0,emissao:1_000_000_337}),fase,fase,1,face).unwrap();
                                            let mut livre=None;
                                            for dir in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
                                                let q=face.exterior.deslocar(dir[0],dir[1],dir[2]).unwrap();
                                                let rec=FaceMaterial::nova(face.exterior,q).unwrap();
                                                let r=pkt.propor_recepcao(rec).unwrap().unwrap();
                                                if let AcessoTemporal::DiretoCertificado{chegada,caixas}=certificar_temporal_misto(malha,reg,pkt,rec,x.encontro.instante,1000).unwrap(){
                                                    assert_eq!(chegada,r.quantum_caracteristico);
                                                    assert!(chegada>fase&&chegada<x.encontro.instante);
                                                    assert_eq!(certificar_temporal_misto(malha,reg,pkt,rec,fase,1000).unwrap(),AcessoTemporal::TempoPendente);
                                                    livre=Some((rec,chegada,caixas));break;
                                                }
                                            }
                                            let livre=livre.expect("ao menos um vizinho extracelular na face física real");
                                            let rec=FaceMaterial::nova(ocupado.deslocar(1,0,0).unwrap(),ocupado).unwrap();
                                            let r=pkt.propor_recepcao(rec).unwrap().unwrap();
                                            assert!(r.quantum_caracteristico<x.encontro.instante);
                                            assert_eq!(certificar_temporal_misto(malha,reg,pkt,rec,x.encontro.instante,1000).unwrap(),AcessoTemporal::DiretoNaoCertificado);
                                            println!("S337 caminho positivo instrumental {:?}, matéria curvada exclusiva bloqueia ponto {:?}, preservada espera temporal, nenhum receptor/entrega inventado",livre,ocupado);
                                        }
                                        if std::env::var_os("V21_CURVA_CAPTACAO_REAL").is_some(){
                                            use crate::adam::pcrt::dispersao::FaceMaterial;
                                            let q=Voxel::novo(-5576755241,6483410814,-68828102);
                                            let mut seeds=vec![];
                                            for v in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{seeds.push(FaceMaterial::nova(q,q.deslocar(v[0],v[1],v[2]).unwrap()).unwrap());}
                                            let sementes=[(234315,seeds)];
                                            let rs=super::super::captacao_disco_ril::receptores_curvos(malha,reg,*x,5000,3000,&sementes).unwrap();
                                            for (id,b) in &rs{println!("S336 Ustr={} prova={} inferior={:?} testemunho={:?}",id,b.provada,b.menor_pendente,b.melhor);}
                                            assert!(motor.admitir_captacao_curva_com_limites(*x,5000,3000,&sementes).unwrap(),"captação real ainda não certificada");
                                            assert!(motor.bases_curvas_intervalares.iter().any(|b|b.1==*x));
                                            println!("S336 BASE DE CAPTAÇÃO DE INCIDÊNCIA TRANSDUTIVA REAL, sem entrega artificial: {:?}",motor.bases_curvas_intervalares);
                                        }
                                        return;
                                    }
                                }
                                if motor.proximo_instante().is_none_or(|t|t>limite){break;}
                                match motor.proximo(){
                                    Ok(Some(l))=>{assert!(l.uints.is_empty());lote=l;},
                                    Ok(None)=>break,
                                    Err(e)=>{println!("S331 controle real interrompido legitimamente por {:?} em {:?}",e,motor.instante());break;}
                                }
                            }
                            panic!("S331 não alcançou incidência curva real antes de outra pendência");
                        }
                    }else{assert!(matches!(motor.proximo(),Err(ErroMotor::CrescimentoPendente)));}
                    println!("S325 três avanços autônomos, quarto sem passo físico, nenhum estímulo/Uint inventado");return;
                }
                continue;
            }
            if !l.pendencias_regionais.is_empty(){println!("S233 ponto de pendência regional: {:?}",l.detalhes_pendencias_regionais);pendentes=l.pendencias_regionais;break;}
            if let Some(max)=limite_observacao{
                if !l.fronteiras_regionais.is_empty(){println!("S283 fronteiras observadas={} quantum={} detalhe={:?}",fronteiras,l.instante.femtossegundos(),l.fronteiras_regionais);}
                if fronteiras>=max{println!("S283 limite de observação atingido, motor não considerado imóvel ou encerrado");break;}
            }
        }
        #[cfg(feature="certificacao-numerica")]
        assert!(std::env::var_os("V21_TATEAMENTO_PONTO_REAL").is_none(),"fronteira física S308 não foi alcançada");
        assert_eq!(nascimentos,orgs.len());assert!(dentro>0);assert!(brutas<=total);assert!(pontas<=saidas);assert_eq!(spp,pontas);
        println!("S229 coorte={} entradas={}/{} nascimentos={} encontros_internos={} saídas={} pontas_regionais={} fronteiras={} pendentes={:?} agora_fs={} (controle sem dispersão efetiva, sem Uint)",orgs.len(),brutas,total,nascimentos,dentro,saidas,pontas,fronteiras,pendentes,motor.instante().femtossegundos());
        println!("S234 spp={} receptores_potenciais_pendentes={} (mesmo sinal por disco)",spp,spp_pendentes);
        // S244: tentar avançar duas vezes sem prova não consome pacote
        // ou relógio e não transforma espera recuperável em falha fatal.
        if spp_pendentes>0{
            let t=motor.instante();let pend=motor.dispersoes_pendentes().to_vec();
            assert_eq!(pend.len(),spp_pendentes);
            for _ in 0..2{assert!(matches!(motor.proximo(),Err(ErroMotor::DispersaoPendente)));assert_eq!(motor.instante(),t);assert_eq!(motor.dispersoes_pendentes(),pend);assert!(!motor.bloqueado);}
            println!("S244 pacote real preservado, espera repetida não altera relógio nem bloqueia permanentemente");
        }
        if std::env::var_os("V21_COORTE_CONTIGUA").is_some(){
            if !motor.dispersoes_pendentes().is_empty(){motor.habilitar_horizonte_causal_inicial().unwrap();continuar_malha_intervalar(&mut motor,false,false,Some(&tr));}
            else{println!("S280 ainda sem SPP regional de qualquer origem da coorte; sem criar receptor");}
        }
        if std::env::var_os("V21_ESTACAO_INTERVALAR_REAL").is_some(){
            observar_estacao_intervalar_no_motor(&mut motor,testemunho_spp.expect("SPP real"));
        }
        if std::env::var_os("V21_BASES_CAUSAIS_REAIS").is_some(){
            let v=testemunho_spp.expect("precisa do SPP real");observar_bases_causais_reais(&mut motor,v);
        }
        if std::env::var_os("V21_HORIZONTE_CAUSAL_REAL").is_some(){
            let v=testemunho_spp.expect("precisa do SPP real");
            observar_primeira_estacao_com_horizonte(&mut motor,v);
        }
        if std::env::var_os("V21_PROVAR_ACESSO_DISCO").is_some(){
            let v=testemunho_spp.expect("reprodução S234 precisa chegar ao seu SPP");
            observar_acesso_disco_temporal(&mut motor,v);
        }
    }

    /// S269: a primeira captação permanece integralmente EXATA.
    /// Os outros SPPs podem nascer durante a pesquisa material e
    /// permanecem pendentes. Só processar cada evento exato com
    /// limite de efeito estritamente posterior. Nenhum bypass
    /// manual da fila, nenhum timestamp aproximado.
    fn observar_primeira_estacao_com_horizonte(motor:&mut MotorCandidato<'_>,v:SppRegionalObservado){
        use super::super::captacao_disco_ril::PesquisaCaptacaoInicial;
        motor.habilitar_horizonte_causal_inicial().unwrap();
        let disco=v.disco.expect("disco real");
        let p=PesquisaCaptacaoInicial::pesquisar(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),disco,v.encontro.upro,(5_000_000,5_000_000)).unwrap();
        if p.buscas().iter().any(|b|!b.busca.provada){println!("S269 prova integral ainda pendente");return;}
        let t=p.buscas().iter().filter_map(|b|b.busca.melhor.map(|x|x.recepcao.quantum_caracteristico)).max().expect("captação real");
        let mut passos=0u64;
        while motor.proximo_instante().is_some_and(|a|a<=t){
            let l=motor.proximo().unwrap().unwrap();let h=l.horizonte_causal.expect("prova de horizonte");
            assert!(h.quantum<h.primeiro_efeito&&l.ustr.is_empty()&&l.uints.is_empty()&&l.pendencias_regionais.is_empty());passos+=1;
        }
        if motor.instante()<t{
            let h=motor.avancar_inativo_com_prova(t).unwrap();assert!(h.quantum<h.primeiro_efeito);
        }
        let c=p.confirmar(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),motor.instante()).unwrap().expect("captação temporal integral");
        let esperado=c.recepcoes().iter().map(|r|(r.ustr,r.soma_em)).min_by_key(|x|x.1).unwrap();
        let antes=motor.dispersoes_pendentes().len();motor.confirmar_captacoes_iniciais(vec![c]).unwrap();
        assert_eq!(motor.dispersoes_pendentes().len()+1,antes);
        println!("S269 captação exata admitida, restantes={} soma={:?}, avanços provados={}",motor.dispersoes_pendentes().len(),esperado,passos);
        while let Some(t)=motor.proximo_instante(){
            match motor.proximo(){
                Ok(Some(l))=>{
                    if let Some(h)=l.horizonte_causal{assert_eq!(h.quantum,t);assert!(h.quantum<h.primeiro_efeito);passos+=1;}
                    assert!(l.uints.is_empty());
                    if !l.marcas_estacoes.is_empty(){
                        assert_eq!(l.marcas_estacoes.len(),1);
                        let m=l.marcas_estacoes[0];assert_eq!((m.ustr,m.marca.chegou),(esperado.0,esperado.1));assert_eq!(m.sinal,v.sinal);
                        println!("S269 PRIMEIRA ESTAÇÃO REAL: {:?}; SPPs ainda pendentes={} avanços causais={}",m,motor.dispersoes_pendentes().len(),passos);break;
                    }
                    if !l.pendencias_regionais.is_empty(){println!("S269 pendência crescimento={:?}",l.detalhes_pendencias_regionais);break;}
                },
                Err(ErroMotor::DispersaoPendente)=>{println!("S269 refino necessário antes de {:?}; pendentes={:?}",t,motor.dispersoes_pendentes());break;},
                Err(e)=>panic!("erro causal {e:?}"),
                Ok(None)=>break,
            }
        }
    }

    /// S276: primeira estação física sem resolver seu quantum
    /// específico, mas com presença e precedência provadas.
    /// A referência S255 só valida contenção OFFLINE, não alimenta
    /// agenda. O Motor exato continua exibindo seu próprio relógio.
    fn observar_estacao_intervalar_no_motor(motor:&mut MotorCandidato<'_>,v:SppRegionalObservado){
        use super::super::captacao_disco_ril::PesquisaCaptacaoInicial;
        motor.habilitar_horizonte_causal_inicial().unwrap();
        if std::env::var_os("V21_REVEZAMENTO_SO_TRILHOS").is_some(){motor.configurar_escopo_dispersao_ustr(EscopoDispersaoUstr::RedeRepresentacional).unwrap();}
        let disco=v.disco.unwrap();let p=PesquisaCaptacaoInicial::pesquisar_limites(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),disco,v.encontro.upro).unwrap();
        let t=p.buscas().iter().filter_map(|c|c.busca.melhor.map(|x|x.recepcao.quantum_caracteristico)).max().unwrap();
        while motor.proximo_instante().is_some_and(|a|a<=t){
            let l=motor.proximo().unwrap().unwrap();assert!(l.ustr.is_empty()&&l.uints.is_empty()&&l.horizonte_causal.is_some());
        }
        if motor.instante()<t{motor.avancar_inativo_com_prova(t).unwrap();}
        let c=p.confirmar_limites(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),motor.instante()).unwrap().unwrap();
        assert_eq!(c.recepcoes.len(),1);let limite=c.recepcoes[0].soma;
        assert!(limite.minimo<limite.maximo);motor.admitir_captacao_com_limites(c).unwrap();
        let mut exatos=0;
        loop{
            match motor.proximo(){
                Ok(Some(l))=>{assert!(l.ustr.is_empty()&&l.uints.is_empty());assert!(l.horizonte_intervalar.is_some());exatos+=1;},
                Err(ErroMotor::EventoIntervalarPendente)=>{
                    let antes=motor.instante();let l=motor.processar_lote_intervalar().unwrap().unwrap();
                    assert_eq!(motor.instante(),antes);assert_eq!(l.marcas.len(),1);assert!(l.terminais.is_empty());
                    let m=l.marcas[0];assert_eq!((m.ustr,m.sinal,m.marca.chegou),(234232,v.sinal,limite));
                    let ex=Instante::de_femtossegundos(28800337577346961791);assert!(limite.minimo<=ex&&ex<=limite.maximo);
                    let g=motor.grupos_intervalares_estacao(m.ustr,m.tempo,crate::adam::pcrt::grupos_locais::BordaJanelaFonte::AteLimite).unwrap();
                    assert_eq!(g,crate::adam::pcrt::intervalo_causal::GruposCorrelacionados::Provados(vec![vec![m.marca.id]]));
                    println!("S277 grupo local real de uma única marca efetiva; sem compatibilidade interorigem ou nascimento");
                    println!("S276 PRIMEIRA ESTAÇÃO INTERVALAR NO MOTOR {:?}, relógio exato não alterado {:?}, eventos exatos antes={}, SPPs pendentes={}",m,antes,exatos,motor.dispersoes_pendentes().len());
                    if std::env::var_os("V21_CONTINUAR_MALHA_INTERVALAR").is_some(){continuar_malha_intervalar(motor,true,true,None);}
                    break;
                },
                Err(ErroMotor::DispersaoPendente)=>{println!("S276 precisa de refino físico anterior");break;},
                Err(e)=>panic!("{e:?}"),
                Ok(None)=>panic!("lote de estação não foi oferecido"),
            }
        }
    }

    /// S278: prosseguir na MESMA agenda após primeira estação
    /// simbólica. Admitir somente bases já testemunhadas, reter
    /// todas outras. Observar grupos de uma única origem e parar
    /// em terminal material ou antes de efeito ambíguo.
    /// S308: observa a decisão angular em estado físico REAIS do
    /// mesmo Motor, incluindo prefixos materiais de ambas Upros.
    /// O novo arco é apenas proposta até acoplar seu estado à agenda.
    #[cfg(feature="certificacao-numerica")]
    fn observar_tateamento_real(motor:&mut MotorCandidato<'_>,p:Voxel,t:Instante){
        use super::super::{upro_tateamento::{EscalaAngular,Tateador,ResultadoSonda},
            upro_arco_certificado::{teto_curvatura,ArcoMaterialCert},upro_guarda_curva::{curva_contra_ustr,curva_contra_cilindro,GuardaCurva,PlanoEixos},
            upro_crescimento_local_ril::{guardar_passo_primitivo_2d,GuardaTrecho},upro_direcao_local::{Permissao,ChaveEmpate,sorteio_reprodutivel},
            upro_crescimento_tempo::FS_PM_BASAL,upro_geometria::Espessura};
        use crate::{espaco::influencia::Caixa,adam::transducao::transdutor_candidato::UtrdAuditiva};
        let lado=UtrdAuditiva::Esquerda;let malha=motor.ustrs.malha_regional().unwrap();
        let mapa=motor.regional.as_ref().unwrap().1.mapa();let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let teto=teto_curvatura(esc,0,e).unwrap();assert_eq!(teto,1);
        let q=p.deslocar(0,-1,0).unwrap();
        let mut g=GuardaTrecho::Indeterminado{ustr:0};
        for max in [100_000,1_000_000,5_000_000]{
            g=guardar_passo_primitivo_2d(malha,lado,p,q,max).unwrap().0;
            if !matches!(g,GuardaTrecho::Indeterminado{..}){break;}
        }
        let GuardaTrecho::ColisaoCertificada{ustr,voxel}=g else{println!("S308 primeira direção não certificou obstáculo {:?}",g);return;};
        // Escolha inicial pela posição do contato já testemunhado,
        // não por qual arco posteriormente passa. No controle de
        // planos axiais usar maior componente transversal oposta.
        // Empate é reproduzível pela identidade da fonte + instante.
        let dx=i128::from(voxel.x)-i128::from(p.x);let dz=i128::from(voxel.z)-i128::from(p.z);
        // S310: a massa do disco importa. Para uma rotação +theta,
        // u cos(theta)+v sin(theta) <= plano terminal. A face do
        // setor de contato v>0 fica menos avançada longitudinalmente.
        // Orientar o plano lateral para o contato alivia o setor
        // tocante; não transladar centro como ponto que foge do contato.
        // Escolha antes de qualquer nova consulta de colisão.
        let aliviar=std::env::var_os("V21_TATEAMENTO_LADO_CONTATO").is_some();
        let x=if (dx>0)==aliviar{0}else{1};let z=if (dz>0)==aliviar{2}else{3};
        let candidatos=if dx==0&&dz==0{vec![0,1,2,3]}
            else if dx.abs()>dz.abs(){vec![x]}
            else if dz.abs()>dx.abs(){vec![z]}
            else{vec![x,z]};
        let(s,sorteio)=if candidatos.len()==1{(candidatos[0],None)}
        else{let(k,r)=sorteio_reprodutivel(ChaveEmpate{semente:0x53444f4d,upro:1495,ramo:0,decisao:1},candidatos.len()).unwrap();(candidatos[k],Some(r))};
        println!("S308 laterais candidatas antes do avanço={candidatos:?} escolha={s} sorteio={sorteio:?} alívio_setor={aliviar}");
        let planos=[[(1,-1),(0,1),(2,1)],[(1,-1),(0,-1),(2,1)],[(1,-1),(2,1),(0,1)],[(1,-1),(2,-1),(0,1)]];
        let r=i64::try_from(crate::medidas::raiz_inteira_teto(e.raio2_pm2())).unwrap()+1;
        let cx=Caixa::nova(p.deslocar(-r,-r,-r).unwrap(),p.deslocar(r,r,r).unwrap()).unwrap();
        let material=mapa.segmentos_historicos_em_caixa(cx,t).unwrap();
        assert!(material.iter().any(|x|x.upro==1495));
        println!("S308 fronteira real {:?} {:?}, colisão reta Ustr={} voxel={:?}, azimute inicial determinado antes da prova={}, segmentos materiais locais={:?}",p,t,ustr,voxel,s,material.iter().map(|x|(x.upro,x.id)).collect::<Vec<_>>());
        let mut tat=Tateador::novo(esc);
        let res=tat.propor_ate(teto,||s as u64,|sonda|{
            if sonda.grau==0{return Permissao::Impedida;}
            let arco=ArcoMaterialCert::novo(esc,0,sonda.grau,e,FS_PM_BASAL,FS_PM_BASAL,128).unwrap();
            let plano=PlanoEixos::novo(p,planos[sonda.lado.unwrap() as usize]).unwrap();
            let mut gp=GuardaCurva::Indeterminada;
            for max in [5_000,100_000,1_000_000]{
                let(g,n,id)=curva_contra_ustr(&arco,&plano,e,malha,lado,max).unwrap();
                println!("S308 guarda Ustr proposta={:?} {:?} caixas={} id={:?}",sonda,g,n,id);
                gp=g;if g!=GuardaCurva::Indeterminada{break;}
            }
            if gp!=GuardaCurva::Livre{return if gp==GuardaCurva::Indeterminada{Permissao::Indeterminada}else{Permissao::Impedida};}
            for b in &material{
                let mut gb=GuardaCurva::Indeterminada;
                for max in [5_000,100_000,1_000_000]{
                    let(g,n)=curva_contra_cilindro(&arco,&plano,e,b.trecho,max).unwrap();
                    println!("S308 guarda Upro={} segmento={} {:?} caixas={}",b.upro,b.id,g,n);gb=g;
                    if g!=GuardaCurva::Indeterminada{break;}
                }
                if gb!=GuardaCurva::Livre{return if gb==GuardaCurva::Indeterminada{Permissao::Indeterminada}else{Permissao::Impedida};}
            }
            Permissao::Livre
        }).unwrap();
        println!("S308 resultado de tateamento real {:?}; relógio inalterado, proposta ainda não publicada",res);
        if aliviar{println!("S310 horizonte físico próximo evento={:?}, próxima fronteira Upro={:?}, fim proposto={:?}",motor.proximo_instante(),mapa.proxima_fronteira(),t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)));}
        if let ResultadoSonda::Proposta(proposta)=res{
            assert!(proposta.grau>0&&proposta.grau<=teto);assert_eq!(proposta.lado,Some(s as u64));
            if std::env::var_os("V21_CURVA_REAL_ADMITIR").is_some(){
                let intercalado=std::env::var_os("V21_CURVA_EVENTO_INTERCALADO").is_some();
                if intercalado{
                    let d=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/4)).unwrap();
                    let e=motor.regional.as_ref().unwrap().1.controle_incidencia_saida(1495,d).unwrap();
                    motor.agenda.agendar(d,EventoMotor::EncontroCpro(e)).unwrap();
                }
                let controle=std::env::var_os("V21_CURVA_CONTROLE_INCIDENCIA").is_some();
                if controle{motor.regional.as_mut().unwrap().1.inserir_controle_incidencia_curva(1495,t).unwrap();}
                let fim=motor.admitir_primeira_curva_real(1495,proposta,tat,planos[s]).unwrap();
                if controle{
                    let previsto=motor.proximo_instante().unwrap();assert!(previsto>t&&previsto<fim);
                    let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,previsto);assert!(l.uints.is_empty()&&l.spp_regionais.is_empty());
                    assert_eq!(l.spp_curvos.len(),1);let x=l.spp_curvos[0];assert_eq!(x.encontro.incidencia.ordinal,1_000_000_000);assert_eq!(x.encontro.incidencia.magnitude,1);
                    assert_eq!(motor.spp_curvos_pendentes,vec![x]);
                    if std::env::var_os("V21_CURVA_FACE_REAL").is_some(){
                        use crate::adam::pcrt::dispersao::FaceMaterial;
                        let ext=p.deslocar(0,-1,0).unwrap();let f=FaceMaterial::nova(p,ext).unwrap();
                        let pacote=motor.testemunho_curvo(x,f).unwrap().expect("face terminal física exposta");
                        assert_eq!(pacote.sinal,SinalPlasticidade::from(x.sinal));assert_eq!(pacote.marca_fonte,x.encontro.incidencia.fonte);assert_eq!(pacote.liberado,previsto);
                        // Fora da extremidade: corpo anterior, vizinho
                        // ainda interior ao mesmo cilindro, não face.
                        let fback=FaceMaterial::nova(p,p.deslocar(0,1,0).unwrap()).unwrap();assert!(motor.testemunho_curvo(x,fback).unwrap().is_none());
                        assert_eq!(motor.spp_curvos_pendentes,vec![x]);
                        if std::env::var_os("V21_CURVA_FACE_MINIMA").is_some(){
                            let alvo=p.deslocar(0,-10,0).unwrap();let malha=motor.ustrs.malha_regional().unwrap();
                            let busca=motor.regional.as_ref().unwrap().1.buscar_face_curva(malha,x.encontro,alvo,100000).unwrap();
                            assert!(busca.provada);let w=busca.melhor.unwrap();
                            assert!(motor.testemunho_curvo(x,w.face).unwrap().is_some());
                            println!("S320 face mínima real do mesmo SPP a alvo instrumental {:?}: {:?}",alvo,busca);
                        }
                        if std::env::var_os("V21_CURVA_CAPTACAO").is_some(){
                            let malha=motor.ustrs.malha_regional().unwrap();let reg=&motor.regional.as_ref().unwrap().1;
                            let q=Voxel::novo(-5576755241,6483410814,-68828102);
                            let mut sementes=vec![];
                            for dir in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
                                sementes.push(FaceMaterial::nova(q,q.deslocar(dir[0],dir[1],dir[2]).unwrap()).unwrap());
                            }
                            // Ustr234315 é só controle real do obstáculo;
                            // sementes não são receptor escolhido.
                            let b=super::super::captacao_disco_ril::buscar_receptor_curvo(malha,reg,x,234315,100,3000,&sementes).unwrap();
                            if let Some(w)=b.melhor{assert_eq!(w.recepcao.pacote.sinal,SinalPlasticidade::from(x.sinal));}
                            assert!(b.provada||b.menor_pendente.is_some());
                            println!("S324 busca de toda superfície da Ustr real: {:?}; ainda sem entrega",b);
                            if std::env::var_os("V21_CURVA_TODOS_RECEPTORES").is_some(){
                                let todos=super::super::captacao_disco_ril::receptores_curvos(malha,reg,x,5000,3000,&[(234315,sementes)]).unwrap();
                                assert!(todos.iter().any(|v|v.0==234315));
                                for (id,b) in todos{
                                    assert!(b.provada||b.menor_pendente.is_some());
                                    if let Some(w)=b.melhor{assert_eq!(w.ustr,id);assert_eq!(w.recepcao.pacote.sinal,SinalPlasticidade::from(x.sinal));}
                                    println!("S326 Ustr={} prova={} caixas={} limite pendente={:?} testemunho={:?}",id,b.provada,b.caixas,b.menor_pendente,b.melhor.map(|w|w.soma_em));
                                }
                            }
                        }
                        println!("S319 face exposta real {:?} no quantum {:?}, testemunho único {:?}",f,previsto,pacote);
                        if std::env::var_os("V21_CURVA_INTERVALO").is_some(){
                            let q=Voxel::novo(-5576755241,6483410814,-68828102);
                            let mut seeds=vec![];for dir in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{seeds.push(FaceMaterial::nova(q,q.deslocar(dir[0],dir[1],dir[2]).unwrap()).unwrap());}
                            motor.habilitar_horizonte_causal_inicial().unwrap();
                            assert!(motor.admitir_captacao_curva_com_limites(x,5000,3000,&[(234315,seeds)]).unwrap());
                            assert_eq!(motor.bases_curvas_intervalares.len(),1);assert!(motor.spp_curvos_pendentes.is_empty());
                            let w=motor.bases_curvas_intervalares[0].2;assert_eq!(w.ustr,234315);assert!(w.soma.minimo>previsto);
                            println!("S335 estação física por base intervalar {:?} do SPP analítico; não inventar quantum",w);
                            return;
                        }
                    }
                    assert!(matches!(motor.proximo(),Err(ErroMotor::DispersaoPendente)));assert_eq!(motor.instante(),previsto);
                    if std::env::var_os("V21_CURVA_HORIZONTE").is_some(){
                        motor.habilitar_horizonte_causal_inicial().unwrap();
                        let h=motor.provar_horizonte_causal(fim).unwrap();assert!(h.primeiro_efeito>fim);
                        assert!(motor.provar_horizonte_causal(h.primeiro_efeito).is_err());
                        let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,fim);assert_eq!(l.horizonte_causal.unwrap().primeiro_efeito,h.primeiro_efeito);
                        assert_eq!(motor.spp_curvos_pendentes,vec![x]);assert!(l.ustr.is_empty()&&l.uints.is_empty()&&l.spp_curvos.is_empty());
                        let f2=motor.admitir_passo_curvo_real().unwrap().expect("segundo avanço sob horizonte");
                        let l2=motor.proximo().unwrap().unwrap();assert_eq!(l2.instante,f2);assert!(l2.horizonte_causal.is_some());assert_eq!(motor.spp_curvos_pendentes,vec![x]);assert!(l2.ustr.is_empty()&&l2.uints.is_empty());
                        println!("S323 SPP pendente preservado; segundo avanço real em {:?}, limite de efeito {:?}; igualdade no limite bloqueada",f2,h.primeiro_efeito);
                    }
                    println!("S318 CONTROLE instrumental isolado: encontro em disco analítico {:?}; identidade preservada, uma emissão pendente, sem arredondar centro nem entregar",x);
                    return;
                }
                assert_eq!(motor.instante(),t);
                if intercalado{
                    let d=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/4)).unwrap();
                    assert_eq!(motor.proximo_instante(),Some(d));let l=motor.proximo().unwrap().unwrap();
                    assert_eq!(l.instante,d);assert!(l.cpro_encontros.iter().any(|e|e.incidencia.ordinal==1_000_000_001));
                    assert!(l.spp_curvos.is_empty()&&l.uints.is_empty());
                    assert!(motor.regional.as_ref().unwrap().1.voo_controle_preservado(1495));
                    println!("S332 encontro Cpro intercalado no arco em {:?}; incidência preservada em voo, relógio e matéria não congelados",d);
                }
                assert_eq!(motor.proximo_instante(),Some(fim));
                let w=p.deslocar(0,-1,100000).unwrap();let antes=t.somar(crate::Duracao::de_femtossegundos(60_000_029_999)).unwrap();let depois=t.somar(crate::Duracao::de_femtossegundos(60_000_030_000)).unwrap();
                let mais=depois.somar(crate::Duracao::de_femtossegundos(1)).unwrap();
                let alvo=[antes,depois,mais];
                let ativo=alvo.map(|d|motor.material_upro_em(w,d).unwrap());
                assert!(ativo[0].certos.is_empty()&&ativo[0].refinar.is_empty());
                assert!(ativo[1].refinar.is_empty()&&ativo[1].certos.len()==1&&ativo[1].certos[0].upro==1495);
                assert_eq!(ativo[1],ativo[2]);assert!(matches!(motor.material_upro_em(w,fim),Err(ErroMotor::CrescimentoPendente)));
                let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,fim);assert!(l.uints.is_empty()&&l.spp_regionais.is_empty());
                let confirmado=alvo.map(|d|motor.material_upro_em(w,d).unwrap());assert_eq!(confirmado,ativo);
                println!("S316 matéria única no Motor: quantum anterior ausente, primeiro e seguinte presentes, mesmo histórico após confirmar; fronteira futura vedada");
                let reg=&motor.regional.as_ref().unwrap().1;let curvas=reg.curvas_confirmadas();assert_eq!(curvas.len(),1);
                let a=&curvas[0];assert_eq!(a.identidade().1,1495);assert_eq!(a.inicio().unwrap(),t);assert_eq!(a.fim().unwrap(),fim);
                use super::super::upro_arco_certificado::MateriaArco;
                assert_eq!(a.certificar(antes,192).unwrap().unwrap().material_novo(w).unwrap(),MateriaArco::Fora);
                assert_eq!(a.certificar(depois,192).unwrap().unwrap().material_novo(w).unwrap(),MateriaArco::Dentro);
                println!("S312 PRIMEIRO ARCO REAL ADMITIDO E CONFIRMADO no Motor: Upro1495, inicio={:?} fim={:?}, voxel={:?} nasceu={:?}; sem incidência inventada",t,fim,w,depois);
                if std::env::var_os("V21_CURVA_REAL_CONTINUAR").is_some(){
                    let mut passos=1;
                    for _ in 0..7{
                        let Some(f)=motor.admitir_passo_curvo_real().unwrap()else{break;};
                        let l=motor.proximo().unwrap().unwrap();assert_eq!(l.instante,f);assert!(l.spp_regionais.is_empty()&&l.uints.is_empty());
                        passos+=1;
                        let pecas=motor.regional.as_ref().unwrap().1.curvas_confirmadas();
                        let z=pecas.last().unwrap();let traj=z.trajeto_ao_fim().unwrap();
                        assert_eq!(traj.comprimento_pm(),passos);
                        println!("S314 passo real {} confirmado fim={:?} grau={}",passos,f,traj.passos().last().unwrap().k1);
                    }
                    assert!(passos>=2,"nenhuma continuação certificada");
                    println!("S314 {} passos efetivos na mesma agenda; ainda sem encontro curvo integrado",passos);
                }
                assert!(matches!(motor.proximo(),Err(ErroMotor::CrescimentoPendente)));
            }
        }else if std::env::var_os("V21_CURVA_REAL_ADMITIR").is_some(){panic!("S312 não encontrou proposta física");}
    }
    fn continuar_malha_intervalar(motor:&mut MotorCandidato<'_>,primeira_ja_observada:bool,uma_origem:bool,tr:Option<&crate::adam::transducao::transdutor_candidato::TransdutorAuditivoCandidato>){
        use super::super::captacao_disco_ril::PesquisaCaptacaoInicial;
        use crate::adam::pcrt::{intervalo_causal::{GruposCorrelacionados,ProximoDependente},grupos_locais::BordaJanelaFonte};
        let mut pesquisas=BTreeMap::<Sinal,PesquisaCaptacaoInicial>::new();let mut refinadas_pendentes=std::collections::BTreeSet::<Sinal>::new();
        let n0=u64::from(primeira_ja_observada);
        let(mut exatos,mut estações,mut grupos,mut admitidos)=(0u64,n0,n0,n0);
        let contexto=if !uma_origem{
            let c=super::super::ril_configuracao::carregar_fixture();
            let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
            let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
            Some((c,esc))
        }else{None};
        let misto=std::env::var_os("V21_COORTE_CONVERGENCIA_MISTA").is_some();
        let robustez=std::env::var_os("V21_ROBUSTEZ_CRESCIMENTO").is_some();
        let (mut r_brutas,mut r_nasc,mut r_internas,mut r_saidas,mut r_pontas,mut r_curvas,mut r_pend_lotes)=(0usize,0usize,0usize,0usize,0usize,0usize,0usize);
        let mut r_motivos=std::collections::BTreeMap::<String,usize>::new();
        let reter=std::env::var_os("V21_TERMINAIS_RETIDOS").is_some();
        let gate=motor.gate_ril.is_some();let(mut inibidos,mut partidas_autorizadas)=(0usize,0usize);
        let mut amostra_inibida=Vec::<TerminalIntervalarPendente>::new();
        if reter{motor.configurar_escopo_dispersao_ustr(EscopoDispersaoUstr::RedeRepresentacional).unwrap();}
        let observacao=std::time::Instant::now();
        let limite_parede=std::env::var("V21_DIAGNOSTICO_PAREDE_S").ok().and_then(|s|s.parse::<u64>().ok());
        for passo in 0..10000{
            if limite_parede.is_some_and(|s|observacao.elapsed().as_secs()>=s){
                println!("S355 limite de OBSERVAÇÃO atingido após {:?}; não concluir imobilidade",observacao.elapsed());break;
            }
            if limite_parede.is_some()&&passo%25==0{println!("S355 passo {passo}, tempo de parede {:?}, universo {:?}, próximo {:?}, SPP retos pendentes {}, estações {}, fontes admitidas {}",observacao.elapsed(),motor.instante(),motor.proximo_instante(),motor.dispersoes_pendentes().len(),estações,admitidos);}

            #[cfg(feature="certificacao-numerica")]
            if misto{
                use crate::adam::pcrt::dispersao::FaceMaterial;
                for sp in motor.spp_curvos_pendentes.clone(){
                    // Semente do caminho REAL S336 na mesma
                    // coorte. É só testemunho inicial, TODOS
                    // receptores continuam no enumerador S326.
                    let mut sementes=vec![];
                    if sp.encontro.upro==1495&&(!robustez||std::env::var_os("V21_ROBUSTEZ_SEMENTE_MATERIAL").is_some()){
                        let q=Voxel::novo(-5576755241,6483410814,-68828102);
                        let mut faces=vec![];for d in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{faces.push(FaceMaterial::nova(q,q.deslocar(d[0],d[1],d[2]).unwrap()).unwrap());}
                        sementes.push((234315,faces));
                    }
                    if limite_parede.is_some(){println!("S355 confirmar SPP curvo {:?} em {:?}",sp.sinal,motor.instante());}
                    if motor.admitir_captacao_curva_com_limites(sp,5000,3000,&sementes).unwrap(){
                        admitidos+=1;println!("S352 base curva real admitida {:?}, origem {:?}",sp.sinal,sp.encontro.incidencia.origem);
                        if robustez&&std::env::var_os("V21_ROBUSTEZ_AUDITORIA").is_some(){
                            let r=motor.bases_curvas_intervalares.iter().filter(|(_,x,_)|x.sinal==sp.sinal).map(|(_,_,w)|(w.ustr,w.soma)).collect::<Vec<_>>();
                            println!("S454 CAPTACAO curva sinal={:?} origem={:?} quantum={:?} pose={:?} recepcoes={r:?}",sp.sinal,sp.encontro.incidencia.origem,sp.encontro.instante,sp.encontro.pose_em);
                        }
                    }
                }
            }
            for pkt in motor.dispersoes_pendentes().to_vec(){
                let Some(disco)=pkt.disco else{continue;};
                if !pesquisas.contains_key(&pkt.sinal){
                    if limite_parede.is_some(){println!("S355 pesquisar SPP reto {:?} em {:?}",pkt.sinal,motor.instante());}
                    let p=PesquisaCaptacaoInicial::pesquisar_limites(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),disco,pkt.encontro.upro).unwrap();
                    motor.registrar_limite_pendente(&p).unwrap();pesquisas.insert(pkt.sinal,p);
                }
                let p=&pesquisas[&pkt.sinal];
                let t=p.buscas().iter().filter_map(|b|b.busca.melhor.map(|w|w.recepcao.quantum_caracteristico)).max().unwrap_or(motor.instante());
                let agora=motor.horizonte_material_verificado(t).unwrap_or(motor.instante());
                #[cfg(feature="certificacao-numerica")]
                let c=if misto{p.confirmar_limites_misto(motor.ustrs.malha_regional().unwrap(),&motor.regional.as_ref().unwrap().1,agora).unwrap()}else{p.confirmar_limites(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),agora).unwrap()};
                #[cfg(not(feature="certificacao-numerica"))]
                let c=p.confirmar_limites(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),agora).unwrap();
                if c.is_some()&&agora>motor.instante(){println!("S282 histórico determinável além do último evento exato: sinal={:?} observação_fs={} relógio_fs={}",pkt.sinal,agora.femtossegundos(),motor.instante().femtossegundos());}
                if let Some(c)=c{
                    if robustez&&std::env::var_os("V21_ROBUSTEZ_AUDITORIA").is_some(){
                        let r=c.recepcoes.iter().map(|w|(w.ustr,w.soma)).collect::<Vec<_>>();
                        let candidatos=p.buscas().iter().map(|w|(w.ustr,w.busca.provada,w.busca.melhor.is_some())).collect::<Vec<_>>();
                        println!("S454 CAPTACAO reta sinal={:?} centro_disco={:?} liberado={:?} candidatos={candidatos:?} recepcoes={r:?}",pkt.sinal,c.emissao.disco.centro,c.emissao.liberado);
                    }
                    motor.admitir_captacao_com_limites(c).unwrap();
                    pesquisas.remove(&pkt.sinal);admitidos+=1;
                }
            }
            let suspenso=reter&&!motor.terminais_intervalares.is_empty();
            let proximo=if suspenso{
                // O relógio exato permanece bloqueado. Só observar
                // o trilho cuja precedência já é provada.
                assert!(matches!(motor.proximo(),Err(ErroMotor::DispersaoPendente)));
                Err(ErroMotor::EventoIntervalarPendente)
            }else{motor.proximo()};
            match proximo{
                Ok(Some(l))=>{
                    assert!(l.ustr.is_empty()&&l.uints.is_empty());exatos+=1;
                    if robustez{
                        r_brutas+=l.utrd_execucao.len();r_nasc+=l.nascimentos_regionais.len();
                        for x in &l.cpro_encontros{match x.lugar{LugarPonta::DentroCpro=>r_internas+=1,LugarPonta::NaSaidaCpro=>r_saidas+=1}}
                        r_pontas+=l.encontros_regionais.len();
                        if std::env::var_os("V21_ROBUSTEZ_AUDITORIA").is_some(){
                            for sp in &l.spp_regionais{
                                println!("S468 SPP observado sinal={:?} encontro={:?} disco_regional={} sem_receptor_potencial={}",sp.sinal,sp.encontro.instante,sp.disco.is_some(),sp.sem_receptor_potencial);
                            }
                        }
                        #[cfg(feature="certificacao-numerica")] {r_curvas+=l.spp_curvos.len();}
                        if !l.pendencias_regionais.is_empty(){r_pend_lotes+=1;for det in &l.detalhes_pendencias_regionais{*r_motivos.entry(format!("{:?}",det.4)).or_default()+=1;}}
                    }
                    if !l.pendencias_regionais.is_empty(){println!("S278 pendência crescimento {:?}",l.detalhes_pendencias_regionais);if !misto{break;}}
                },
                Err(ErroMotor::EventoIntervalarPendente)=>{
                    let anteriores=motor.terminais_intervalares.clone();
                    let t_exato=motor.instante();
                    let resultado=if gate{motor.processar_lote_intervalar_gate()}else if suspenso{
                        if std::env::var_os("V21_PREFIXO_RIL_INELEGIVEL").is_some(){
                            let (c,esc)=contexto.as_ref().unwrap();motor.observar_trilhos_ril_inelegiveis(c,esc)
                        }else{motor.observar_trilhos_com_terminais_retidos()}
                    }else{motor.processar_lote_intervalar()};
                    match resultado{
                        Ok(Some(l))=>{
                            if gate{
                                assert_eq!(motor.instante(),t_exato);assert_eq!(motor.uints.quantidade(),0);
                                estações+=l.marcas.len() as u64;inibidos+=l.terminais_inibidos_ril.len();
                                if amostra_inibida.len()<32{let n=32-amostra_inibida.len();amostra_inibida.extend(l.terminais_inibidos_ril.iter().take(n).copied());}
                                let g=motor.gate_ril.as_ref().unwrap();
                                for m in &l.marcas{
                                    if g.autoriza(m.ustr,m.sinal).unwrap(){
                                        partidas_autorizadas+=1;
                                        println!("S384 partida LOCAL autorizada na coorte real: {:?}; inibidos prévios={inibidos}, nenhuma Uint",m);
                                    }
                                }
                                assert!(l.terminais_inibidos_ril.iter().all(|q|!g.autoriza(q.fonte.ustr,q.sinal).unwrap()));
                                assert!(l.terminais.iter().all(|q|g.autoriza(q.fonte.ustr,q.sinal).unwrap()));
                                if !l.terminais.is_empty(){
                                    println!("S384 PRIMEIROS pedidos autorizados na agenda dependente: {:?}; inibidos={inibidos}, estações={estações}, partidas autorizadas={partidas_autorizadas}",l.terminais);
                                    assert!(matches!(motor.processar_lote_intervalar_gate(),Err(ErroMotor::DispersaoPendente)));
                                    break;
                                }
                                continue;
                            }
                            if suspenso{
                                assert_eq!(motor.instante(),t_exato);assert_eq!(motor.uints.quantidade(),0);
                                assert!(motor.terminais_intervalares.starts_with(&anteriores));
                                if !l.marcas.is_empty(){println!("S362 avanço de trilho com {} pedidos conservados, estações novas {:?}",anteriores.len(),l.marcas);}
                            }
                            for m in l.marcas{
                                estações+=1;
                                if std::env::var_os("V21_REVEZAMENTO_SO_TRILHOS").is_some()&&m.ustr!=234232{
                                    println!("S287 SEGUNDA Ustr REAL via trilho: {:?}; pedidos sem receptor representacional preservados={}",m,motor.terminais_sem_receptor_representacional.len());return;
                                }
                                if std::env::var_os("V21_PREFIXO_RIL_INELEGIVEL").is_some(){
                                    let (c,_)=contexto.as_ref().unwrap();
                                    use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
                                    if [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].iter().all(|&lado|c.campo(lado).localizar(m.centro).unwrap().is_none()){
                                        // Não declarar um grupo local ordenado
                                        // quando só se provou inelegibilidade
                                        // espacial. A marca segue intacta.
                                        continue;
                                    }
                                    println!("S366 marca NO campo RIL, Ustr={} centro={:?}",m.ustr,m.centro);
                                }
                                match motor.grupos_intervalares_estacao(m.ustr,m.tempo,BordaJanelaFonte::AteLimite).unwrap(){
                                    GruposCorrelacionados::Provados(gs)=>{
                                        for g in &gs{
                                            let origens=g.iter().map(|x|x.origem).collect::<std::collections::BTreeSet<_>>();
                                            if uma_origem{assert_eq!(origens.len(),1,"controle de uma origem não fabrica outra");}
                                            grupos+=1;
                                        }
                                        if gs.iter().any(|g|g.iter().map(|x|x.origem).collect::<std::collections::BTreeSet<_>>().len()>1){
                                            if let Some((c,esc))=&contexto{
                                                use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
                                                let ms=motor.registros_intervalares_estacao[&m.ustr].iter().map(|x|x.marca).collect::<Vec<_>>();
                                                for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
                                                    if let Some(cel)=c.campo(lado).localizar(m.centro).unwrap(){
                                                        let compat=crate::adam::pcrt::intervalo_causal::projetar_grupos_de_fontes(&ms,&gs,cel,esc).unwrap();
                                                        let n=compat.iter().map(|g|g.len()).sum::<usize>();
                                                        println!("S280 grupo físico interorigens Ustr={} centro={:?} região={:?} relações compatíveis={} (sem constituir)",m.ustr,m.centro,cel,n);
                                                        if n>0{
                                                            println!("S280 PRIMEIRA CONVERGÊNCIA LOCAL RIL efetiva: {:?}",compat);
                                                            let ex=motor.desvelar_convergencias_ril_estacao(m.ustr,m.tempo,BordaJanelaFonte::AteLimite,c.campo(lado),esc).unwrap();
                                                            println!("S353 desvelamento do grupo: {}",if ex.is_some(){"bases exatas, relações preservadas"}else{"bases ainda intervalares; não inventar chegada"});
                                                            return;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    },
                                    GruposCorrelacionados::Refinar{bases,marcas}=>{
                                        println!("S278 refino local bases={bases:?}, marcas={marcas:?}");return;
                                    }
                                }
                            }
                            if !l.terminais.is_empty(){
                                if std::env::var_os("V21_PROVAR_AUSENCIA_REPRESENTACIONAL").is_some(){
                                    let o=motor.provar_ausencia_representacional_inicial().expect("controle real monoorigem e sem Uint");
                                    println!("S284 ausência de receptor representacional provada: sessão fechada {:?}, zero Uint, pedido terminal preservado",o);
                                }
                                println!("S278 primeiros terminais de trilho no motor: {:?}; exatos={} estações={} grupos_de_uma_origem={} SPPs admitidos={} ainda pendentes={}",l.terminais,exatos,estações,grupos,admitidos,motor.dispersoes_pendentes().len());
                                if std::env::var_os("V21_REVEZAMENTO_SO_TRILHOS").is_some(){
                                    let n=motor.resolver_terminais_sem_receptor_representacional().unwrap();
                                    println!("S287 {} pedidos sem receptor representacional, todos preservados para auditoria",n);continue;
                                }
                                if reter{continue;}
                                return;
                            }
                        },
                        Err(ErroMotor::RefinoIntervalarPendente)=>{
                            if suspenso&&std::env::var_os("V21_TESTEMUNHAR_PREFIXO").is_some(){
                                let antes=motor.terminais_intervalares.clone();let t=motor.instante();
                                if let Some((m,ms,g))=motor.testemunhar_prefixo_interorigem().unwrap(){
                                    assert_eq!(motor.instante(),t);assert_eq!(motor.terminais_intervalares,antes);assert_eq!(motor.uints.quantidade(),0);
                                    println!("S364 testemunho de primeira visita interorigem sem publicar: {:?}, grupos={:?}, terminais retidos={}",m,g,antes.len());
                                    if let (GruposCorrelacionados::Provados(gs),Some((c,esc)))=(g,&contexto){
                                        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
                                        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
                                            if let Some(cel)=c.campo(lado).localizar(m.centro).unwrap(){
                                                let compat=crate::adam::pcrt::intervalo_causal::projetar_grupos_de_fontes(&ms,&gs,cel,esc).unwrap();
                                                println!("S364 estação={} célula={:?} relações RIL provadas={} {:?}",m.ustr,cel,compat.iter().map(|g|g.len()).sum::<usize>(),compat);
                                            }
                                        }
                                    }
                                    return;
                                }
                            }
                            let o=motor.onda_intervalar.as_ref().unwrap();
                            println!("S278 refino de ordem com próximo exato={:?}, próxima onda={:?}, estações={} SPPs admitidos={}",motor.proximo_instante(),o.proximo(),estações,admitidos);
                            if std::env::var_os("V21_REFINAR_BASES_CAUSAIS").is_some(){#[cfg(feature="certificacao-numerica")]
                            if std::env::var_os("V21_CORRELACAO_MATERIAL").is_some()&&motor.correlacionar_captacoes_estaticas().unwrap()>0{continue;}
                            let b=motor.bases_para_refinar().unwrap();let n=if std::env::var_os("V21_REFINO_POR_ETAPAS").is_some(){
                                let mut n=0;for q in [5000,20000,100000]{n=motor.refinar_bases_com_orcamento(&b,Some(q)).unwrap();println!("S356 orçamento {q}: bases estreitadas {n}");if n>0{break;}}n
                            }else{motor.refinar_bases_exatas(&b).unwrap()};println!("S279 bases refinadas agora={n}");if n>0{continue;}}
                            break;
                        },
                        Err(ErroMotor::DispersaoPendente)=>{
                            if suspenso{println!("S362 parar prefixo: possibilidade constitutiva ou condição não provada; {} terminais intactos",motor.terminais_intervalares.len());break;}
                            println!("S279 dispersões anteriores à onda: {:?}, limites provados={:?}",motor.dispersoes_pendentes(),motor.limites_pendentes);
                            let t=pesquisas.values().flat_map(|p|p.buscas()).filter_map(|c|c.busca.melhor.map(|w|w.recepcao.quantum_caracteristico)).filter(|&t|t>motor.instante()).min();
                            if let Some(t)=t{if motor.avancar_inativo_com_prova(t).is_ok(){continue;}}
                            if std::env::var_os("V21_REFINAR_BASES_CAUSAIS").is_some(){
                                let pkt=motor.dispersoes_pendentes().iter().filter(|p|!refinadas_pendentes.contains(&p.sinal)).min_by_key(|p|motor.limites_pendentes.get(&p.sinal).copied().unwrap_or(p.encontro.instante)).copied();
                                if let Some(pkt)=pkt{if let Some(disco)=pkt.disco{
                                    refinadas_pendentes.insert(pkt.sinal);
                                    let p=PesquisaCaptacaoInicial::pesquisar(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),disco,pkt.encontro.upro,(5_000_000,5_000_000)).unwrap();
                                    motor.registrar_limite_pendente(&p).unwrap();pesquisas.insert(pkt.sinal,p);
                                    println!("S279 refinado limite potencial de {:?}",pkt.sinal);continue;
                                }}
                            }break;
                        },
                        Ok(None)=>break,
                        Err(e)=>panic!("{e:?}"),
                    }
                },
                Err(ErroMotor::DispersaoPendente)=>{
                    let t=pesquisas.values().flat_map(|p|p.buscas()).filter_map(|c|c.busca.melhor.map(|w|w.recepcao.quantum_caracteristico)).filter(|&t|t>motor.instante()).min();
                    if let Some(t)=t{if motor.avancar_inativo_com_prova(t).is_ok(){continue;}}
                    println!("S278 dispersões não resolvidas={} relógio={:?} próxima agenda={:?}",motor.dispersoes_pendentes().len(),motor.instante(),motor.proximo_instante());break;
                },
                Err(ErroMotor::RefinoIntervalarPendente)=>{println!("S278 refino necessário para relógio comum");
                    if std::env::var_os("V21_REFINAR_BASES_CAUSAIS").is_some(){#[cfg(feature="certificacao-numerica")]
                            if std::env::var_os("V21_CORRELACAO_MATERIAL").is_some()&&motor.correlacionar_captacoes_estaticas().unwrap()>0{continue;}
                            let b=motor.bases_para_refinar().unwrap();let n=if std::env::var_os("V21_REFINO_POR_ETAPAS").is_some(){
                                let mut n=0;for q in [5000,20000,100000]{n=motor.refinar_bases_com_orcamento(&b,Some(q)).unwrap();println!("S356 orçamento {q}: bases estreitadas {n}");if n>0{break;}}n
                            }else{motor.refinar_bases_exatas(&b).unwrap()};println!("S279 bases refinadas agora={n}");if n>0{continue;}}break;},
                Err(ErroMotor::CrescimentoPendente) if misto=>{println!("S352 crescimento ainda pendente no quantum {:?}",motor.instante());break;},
                Err(e)=>panic!("{e:?}"),
                Ok(None)=>break,
            }
        }
        #[cfg(feature="certificacao-numerica")]
        if robustez{
            use super::super::upro_crescimento_tempo::{FS_PM_BASAL,FS_PM_MAIS_RAPIDO};
            use super::super::parametros::VIDA_MARCA;
            let reg=&motor.regional.as_ref().unwrap().1;
            assert_eq!(motor.uints.quantidade(),0);
            println!("S451 PREFIXO instrumento: fs_pm_basal={FS_PM_BASAL} fs_pm_teto={FS_PM_MAIS_RAPIDO} marca_fs={} relogio_fs={} entradas={} nascimentos={} dentro_cpro={} saida_cpro={} encontros_retos={} spp_curvos={} spp_admitidos={} estacoes={} pedidos_inibidos={} partidas_autorizadas={} terminais_pendentes={} dispersoes_pendentes={} curvas_pendentes={} lotes_pendentes={} motivos={:?} ramos={} pecas={:?} parede_s={:.3}; sem Uint, aceite ou perda final",
                VIDA_MARCA.femtossegundos(),motor.instante().femtossegundos(),r_brutas,r_nasc,r_internas,r_saidas,r_pontas,r_curvas,admitidos,estações,inibidos,partidas_autorizadas,motor.terminais_intervalares.len(),motor.dispersoes_pendentes().len(),motor.spp_curvos_pendentes.len(),r_pend_lotes,r_motivos,reg.quantidade(),reg.quantidade_pecas_fracionarias(),observacao.elapsed().as_secs_f64());
            if std::env::var_os("V21_ROBUSTEZ_CERT_PREFIXO").is_some(){
                let t=motor.instante();
                let (c,esc)=contexto.as_ref().unwrap();
                if let Some(p)=motor.certificar_prefixo_ril_estatico(c,esc,30_000_000_000_000_000){
                    println!("S452 CERTIFICADO primeira elegibilidade local {:?}, celula={:?}, limites={:?}, marcas_ativas={}, grupos={:?}; visitas={} incertas={}, não ocorrência de Uint",
                        p.registro.local,p.registro.celula,p.registro.limites_observado,p.registro.marcas_ativas.len(),p.registro.grupos,p.visitas,p.visitas_incertas);
                    if let Some(v)=p.insumos_procura(0){
                        println!("S452 grupo causal marcas={:?}, relações={:?}; referência não publicada",v.marcas,v.relacoes);
                    }
                }else{println!("S452 certificado indisponível no prefixo; NÃO ausência de convergência");}
                assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
            }
            return;
        }
        if gate{
            println!("S384 prefixo real: {} estações, {} pedidos inibidos e preserváveis, {} partidas autorizadas, {} terminais autorizados pendentes, {} SPPs admitidos, zero Uint",estações,inibidos,partidas_autorizadas,motor.terminais_intervalares.len(),admitidos);
            assert!(inibidos>0&&estações>0,"gate real precisa processar matéria na agenda, não só inicializar");
        }
        #[cfg(feature="certificacao-numerica")]
        if gate&&std::env::var_os("V21_MATERIALIZAR_PREFIXO_GATE").is_some(){
            let (c,esc)=contexto.as_ref().unwrap();
            let t=motor.instante();let old=motor.gate_ril.as_ref().unwrap().decisoes.len();
            let r=motor.materializar_prefixo_gate(c,esc,30_000_000_000_000_000).unwrap().expect("S385 prefixo estático real comprovado");
            assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
            assert_eq!(motor.gate_ril.as_ref().unwrap().decisoes.len(),r.visitas);
            assert!(motor.gate_ril.as_ref().unwrap().decisoes.values().all(|&v|!v));
            assert!(r.visitas>old&&r.terminais_abreviados>=inibidos);
            for q in &amostra_inibida{
                let x=motor.terminal_inibido_prefixo(q.sinal,q.fonte).expect("pedido histórico comprimido recuperável");
                assert_eq!(x.tempo,q.tempo);assert!(x.limites.minimo>=q.limites.minimo&&x.limites.maximo<=q.limites.maximo);
            }
            println!("S385 PREFIXO INIBIDO MATERIALIZADO NA AGENDA: {r:?}, amostras anteriores recuperadas={}, gate falso em todas visitas estritamente anteriores, relógio exato inalterado",amostra_inibida.len());
            // Executar a fronteira real com gate, sem injetar
            // chegada prevista pelo observador. Terminais
            // inibidos continuam rastreáveis; refinar ordem
            // quando necessária. Controle finito de observação.
            let mut n=0;let mut autorizadas=0;let mut terminais=0;
            let fronteira_parede=std::time::Instant::now();
            let mut abreviados=0usize;let mut compactar=true;
            let avancar_janela=std::env::var_os("V21_AVANCAR_JANELA_GATE").is_some();
            let teto_parede=std::env::var("V21_TETO_OBSERVACAO_GATE_S").ok().and_then(|x|x.parse::<u64>().ok()).unwrap_or(180);
            let max_lotes=if avancar_janela{5000}else{1000};
            for _ in 0..max_lotes{
                if avancar_janela&&motor.corte_prefixo_terminal.is_some(){
                    if let Err(e)=motor.atualizar_janelas_resposta_gate(){println!("S410 janela nova indeterminada: {e:?}");break;}
                }
                if !avancar_janela&&std::env::var_os("V21_EXPIRAR_GATE_SEPARADO").is_some()&&motor.corte_prefixo_terminal.is_some()&&
                    motor.limites_ida_partidas_gate().is_some_and(|xs|xs.values().any(|x|x.ida_resolvida)){
                    println!("S401 alguma ida já resolvida; preservar primeira fronteira da procura");break;
                }
                if std::env::var_os("V21_EXPIRAR_GATE_SEPARADO").is_some()&&motor.corte_prefixo_terminal.is_some()&&
                    !motor.emissoes_ustr_ativas_sem_candidato.is_empty(){
                    let t=motor.instante();
                    if let Some(n)=motor.expirar_ustr_antes_fronteira().unwrap(){
                        assert!(n>0&&motor.instante()==t);assert_eq!(motor.uints.quantidade(),0);
                        let xs=motor.limites_ida_partidas_gate().expect("S401 expiração sem perda de filhos");
                        if !avancar_janela&&xs.values().any(|x|x.ida_resolvida){
                            println!("S401 há ida resolvida; parar antes de qualquer nascimento ou conclusão do retorno");break;
                        }
                    }
                }
                if autorizadas==1&&motor.plano_prefixo_terminal.is_some()&&std::env::var_os("V21_MATERIALIZAR_TERMINAL_GATE").is_some(){
                    let exato=motor.instante();
                    let antes=motor.registros_intervalares_estacao.values().map(|x|x.len()).sum::<usize>();
                    if let Some((n,sim,inibidos,preservados))=motor.materializar_prefixo_terminal_gate(){
                        assert_eq!(motor.instante(),exato);assert_eq!(motor.uints.quantidade(),0);
                        assert!(n>antes&&sim>0&&motor.terminais_intervalares.is_empty());
                        println!("S395 SEGUNDO PREFIXO REAL MATERIALIZADO: visitas={n}, partidas autorizadas={sim}, inibidos={inibidos}, pendentes preservados={preservados}, corte={:?}; nenhuma emissão ainda",motor.corte_prefixo_terminal);
                        if std::env::var_os("V21_JANELAS_GATE_REAL").is_some(){
                            assert_eq!(motor.atualizar_janelas_resposta_gate().unwrap(),sim);
                            assert_eq!(motor.atualizar_janelas_resposta_gate().unwrap(),0);
                            let js=motor.primeira_janela_resposta_gate().expect("S409 fronteira entre janelas iniciadas");
                            println!("S409 PRIMEIRA JANELA ENTRE AS PARTIDAS ATUAIS: {js:?}; não é evento de vencimento");
                        }
                        if std::env::var_os("V21_EXECUTAR_TERMINAL_GATE").is_some(){autorizadas=sim;compactar=false;continue;}
                    }else{println!("S395 segundo prefixo não publicado; prova insuficiente");}
                    break;
                }
                if compactar&&autorizadas>0&&std::env::var_os("V21_COMPACTAR_GATE").is_some(){
                    let (x,y)=motor.compactar_terminais_gate().unwrap();
                    abreviados+=x;compactar=false;
                    if x+y>0{println!("S390 fila: {x} terminais inibidos e {y} visitas redundantes abreviadas, relógio inalterado");}
                }
                if fronteira_parede.elapsed().as_secs()>teto_parede{println!("S386 limite de observação da fronteira, sem concluir ausência");break;}
                let lote=if !motor.primeiros_terminais_gate.is_empty()&&std::env::var_os("V21_EXECUTAR_TERMINAL_GATE").is_some(){
                    motor.processar_primeiros_terminais_gate()
                }else{motor.processar_lote_intervalar_gate()};
                match lote{
                    Ok(Some(l))=>{
                        n+=1;terminais+=l.terminais_inibidos_ril.len();compactar=true;
                        let g=motor.gate_ril.as_ref().unwrap();
                        for m in &l.marcas{
                            if g.autoriza(m.ustr,m.sinal).unwrap(){
                                autorizadas+=1;println!("S385 PARTIDA ELEGÍVEL REAL PROCESSADA: {m:?}");
                            }
                        }
                        if !l.terminais.is_empty(){
                            println!("S385 primeiros pedidos materialmente autorizados pendentes: {:?}",l.terminais);
                            assert!(matches!(motor.processar_lote_intervalar_gate(),Err(ErroMotor::DispersaoPendente)));
                            if std::env::var_os("V21_EMISSAO_DISCO_REAL").is_some(){
                                if let Some((n,m))=motor.admitir_emissoes_ustr_intervalares(100000).unwrap(){
                                    assert_eq!(n+m,l.terminais.len());
                                    assert_eq!(motor.emissoes_ustr_pendentes.len(),n);
                                    for e in &motor.emissoes_ustr_pendentes{
                                        assert!(l.terminais.iter().any(|q|q.sinal==e.pedido.sinal&&q.fonte==e.pedido.fonte&&q.tempo==e.pedido.tempo));
                                        let disco=super::super::ustr_disco_terminal::DiscoUstr::novo(&e.forma,e.pedido.fonte.prolongamento).unwrap();
                                        assert_eq!(disco.e_terminal(e.testemunho).unwrap(),crate::adam::pcrt::disco_terminal::Exposicao::Livre);
                                        println!("S386 EMISSÃO DE DISCO USTR EFETIVA: pedido={:?}, testemunho={:?}, fim dependente={:?}; geometria integral, sem receptor",e.pedido,e.testemunho,e.fim_disponibilidade);
                                    }
                                    if n>0{assert!(matches!(motor.processar_lote_intervalar_gate(),Err(ErroMotor::DispersaoPendente)));}
                                    if std::env::var_os("V21_CRIVO_RECEPTOR_USTR").is_some(){
                                        let xs=motor.receptores_possiveis_emissoes_ustr().unwrap();assert_eq!(xs.len(),n);
                                        println!("S387 receptores de soma possíveis no estado material de emissão: {:?}; não é prova de ausência durante disponibilidade",xs.iter().map(|(p,s,x)|(*p,*s,x.len())).collect::<Vec<_>>());
                                    }
                                    println!("S386 terminal efetivo: {n} discos expostos, {m} integralmente impedidos, ainda sem resolução da recepção");
                                    if std::env::var_os("V21_ATIVAR_SPP_SEM_RECEPTOR").is_some(){
                                        if n>0{
                                            let k=motor.ativar_emissoes_ustr_sem_candidato().unwrap().expect("crivo local vazio da coorte inicial");
                                            assert_eq!(k,n);assert!(motor.emissoes_ustr_pendentes.is_empty());
                                        }
                                        println!("S391 emissões ativas={}, expiradas fisicamente sem receptor={}; não é fechamento da procura",motor.emissoes_ustr_ativas_sem_candidato.len(),motor.emissoes_ustr_expiradas_sem_receptor.len());
                                        if std::env::var_os("V21_INVENTARIO_PROCURA_GATE").is_some(){
                                            let (xs,fim)=motor.inventario_primeira_procura().expect("S398 cada filho deve ter um único estado causal");
                                            assert_eq!(xs.len(),14);
                                            if l.terminais.iter().any(|q|q.fonte.ustr==240057&&q.fonte.prolongamento==4)&&motor.emissoes_ustr_expiradas_sem_receptor.is_empty(){
                                                assert!(xs.iter().any(|(q,e)|q.fonte.prolongamento==4&&*e==EstadoPedidoProcura::Disponivel));
                                            }
                                            println!("S398 procura inicial por filho: {:?}, cota ida={fim:?}; retorno e constituição ainda não decididos",xs.iter().map(|(q,e)|(q.fonte.prolongamento,*e)).collect::<Vec<_>>());
                                        }
                                        compactar=true;continue;
                                    }
                                }else{println!("S386 exposição efetiva não provada; terminal retido");}
                            }
                            break;
                        }
                        if autorizadas>0&&std::env::var_os("V21_EMISSAO_DISCO_REAL").is_none(){break;}
                    },
                    Err(ErroMotor::RefinoIntervalarPendente)=>{
                        let bs=motor.bases_para_refinar().unwrap();let mut m=0;
                        for q in [5000,20000,100000]{m=motor.refinar_bases_com_orcamento(&bs,Some(q)).unwrap();if m>0{break;}}
                        println!("S385 refino de fronteira: {} bases estreitadas bases={:?} gate={:?}",m,bs,motor.bases_gate_refino);if m==0{break;}
                    },
                    Ok(None)=>break,
                    Err(ErroMotor::FronteiraProcuraPendente)=>{
                        println!("S403 fronteira da procura retida sem avançar a agenda");
                        if avancar_janela&&std::env::var_os("V21_VENCER_JANELA_GATE").is_some(){
                            let t=motor.instante();
                            if let Some((k,fim))=motor.vencer_primeira_janela_sem_resposta().unwrap(){
                                assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
                                assert_eq!(motor.janelas_vencidas_sem_resposta.get(&k),Some(&fim));
                            }
                        }
                        if !avancar_janela&&std::env::var_os("V21_EXPIRAR_IDA_CONCORRENTE").is_some(){
                            let t=motor.instante();
                            if let Some((k,n))=motor.expirar_primeira_ida_com_concorrentes().unwrap(){
                                assert!(n>0&&t==motor.instante()&&motor.uints.quantidade()==0);
                                let xs=motor.limites_ida_partidas_gate().unwrap();
                                assert_eq!(xs.values().filter(|x|x.ida_resolvida).count(),1);
                                assert!(xs.get(&k).unwrap().ida_resolvida);
                            }
                        }
                        break;
                    },
                    Err(e)=>panic!("S385 fronteira {e:?}"),
                }
            }
            assert_eq!(motor.uints.quantidade(),0);
            if abreviados>0{
                let ((s,u),mask)=motor.terminais_gate_abreviados.iter().next().unwrap();
                let pr=PontaRef{ustr:*u,prolongamento:mask.trailing_zeros() as u8};
                assert!(motor.terminal_inibido_abreviado(*s,pr).is_some());
                assert_eq!(abreviados,motor.terminais_gate_abreviados.values().map(|v|v.count_ones() as usize).sum::<usize>());
            }
            if std::env::var_os("V21_INVENTARIO_PROCURA_GATE").is_some()&&motor.gate_ril.as_ref().unwrap().decisoes.values().any(|&v|v){
                let (xs,fim)=motor.inventario_primeira_procura().expect("S398 inventário final sem filho perdido");
                println!("S398 inventário final da primeira partida: {:?}; cota ida={fim:?}; sem conclusão de ausência",xs.iter().map(|(q,e)|(q.fonte.prolongamento,*e)).collect::<Vec<_>>());
            }
            if std::env::var_os("V21_AUDITAR_TODAS_PROCURA").is_some()&&motor.gate_ril.as_ref().unwrap().decisoes.values().any(|&v|v){
                let xs=motor.limites_ida_partidas_gate().expect("S400 inventário integral das partidas");
                assert_eq!(xs.len(),motor.gate_ril.as_ref().unwrap().decisoes.values().filter(|&&v|v).count());
                let r=motor.prefixo_gate.unwrap();
                let primeira=xs.get(&(r.mediadora,r.gatilho)).unwrap();
                let (ys,fim)=motor.inventario_primeira_procura().unwrap();
                assert_eq!(primeira.estados,ys.iter().map(|(q,e)|(q.fonte.prolongamento,*e)).collect::<Vec<_>>());
                assert_eq!(primeira.cota_superior_ida,fim);
                let mut ls=xs.iter().map(|(k,x)|(*k,x.limite_inferior_ausencia,x.cota_superior_ida,x.ida_resolvida)).collect::<Vec<_>>();
                ls.sort_by_key(|x|x.1);
                println!("S400 inventário de {} partidas, {} filhos, {} idas resolvidas; primeiras cotas inferiores de ausência (não prazo): {:?}",ls.len(),xs.values().map(|x|x.estados.len()).sum::<usize>(),ls.iter().filter(|x|x.3).count(),ls.iter().take(8).collect::<Vec<_>>());
            }
            if std::env::var_os("V21_COTAS_RESPOSTA_TODAS").is_some()&&motor.gate_ril.as_ref().unwrap().decisoes.values().any(|&v|v){
                if let Some(xs)=motor.cotas_resposta_partidas_gate(30_000_000_000_000_000){
                    assert_eq!(xs.len(),motor.gate_ril.as_ref().unwrap().decisoes.values().filter(|&&v|v).count());
                    let r=motor.prefixo_gate.unwrap();let v=xs.get(&(r.mediadora,r.gatilho)).unwrap();
                    let d=motor.demanda_prefixo_gate.as_ref().unwrap();assert!(v.limites.maximo<d.teto_estrito_prazo);
                    let mut lista=xs.iter().map(|(k,v)|(*k,*v)).collect::<Vec<_>>();lista.sort_by_key(|x|x.1.limites.minimo);
                    println!("S404 cotas locais de resposta de {} partidas, primeira demandante={v:?}; primeiras cotas={:?}; NÃO prazo, retorno ou constituição",xs.len(),lista.iter().take(5).collect::<Vec<_>>());
                    if std::env::var_os("V21_INVENTARIO_MAGNITUDES").is_some(){
                        let v=d.inventario_magnitudes().expect("S406 marcas e magnitudes reais preservadas");
                        println!("S406 primeira convergência observada: grupo={} magnitude={}, participantes de relações={} magnitude={}, com predecessoras={} magnitude={:?}, predecessoras externas={:?}; nenhuma escolha de referência",v.grupo.len(),v.magnitude_grupo,v.relacoes.len(),v.magnitude_relacoes,v.relacoes_e_predecessoras.len(),v.magnitude_relacoes_e_predecessoras,v.predecessoras_fora_do_grupo);
                        if std::env::var_os("V21_UPROS_CONSTITUINTES").is_some(){
                            use crate::adam::pcrt::{grupos_locais::Localidade,busca_constitutiva::ErroBusca};
                            let Localidade::SomaUstr{id,..}=d.local else{panic!("procura sem soma real");};
                            let ms=motor.registros_intervalares_estacao.get(&id).expect("registros físicos de Ustr");
                            let v=d.inventario_upros_constituintes(|m,t|{
                                let mut orig=ms.iter().filter(|x|x.tempo==t&&x.marca.id==m.id);
                                let x=orig.next().ok_or(ErroBusca::Identidade)?;
                                if orig.next().is_some()||(x.marca.fonte,x.marca.magnitude)!=(m.fonte,m.magnitude){return Err(ErroBusca::Identidade);}
                                let Sinal::Ida(ida)=x.sinal else{return Err(ErroBusca::Identidade);};
                                let dados=motor.sinais.dados(x.sinal).ok_or(ErroBusca::Identidade)?;
                                if (dados.id,dados.fonte,dados.magnitude)!=(m.id,m.fonte,m.magnitude)||ida.ramo!=m.id.ramo||ida.emissao!=m.id.emissao{return Err(ErroBusca::Identidade);}
                                Ok(ida.upro)
                            }).expect("S422 vínculo de Upro da convergência efetiva");
                            println!("S422 Upros constituintes reais={:?}, soma de magnitudes observadas={:?}; escala após modulação deve ser compatível, ainda não limiar publicado",v.upros,v.soma_observada);
                            if std::env::var_os("V21_REFERENCIA_SEM_MODULACAO").is_some(){
                                let r=v.referencia_inicial_sem_modulacao().expect("S430 escala efetiva de referência, sem neuromodulação");
                                println!("S430 referência das Upros reais {:?}, magnitude efetiva={} escala={}; limiar exato 3/10, nenhuma entrega ou Uint publicada",r.identidades,r.magnitude_efetiva,r.escala);
                                assert_eq!(r.identidades.len(),v.upros.len());
                            }
                            assert_eq!(motor.uints.quantidade(),0);
                        }
                        if std::env::var_os("V21_PICOS_PARTICIPANTES").is_some(){
                            let o=motor.onda_intervalar.as_ref().unwrap();
                            let w=super::super::parametros::UINT_DURACAO_CONTRIBUICAO_INICIAL;
                            let v=d.picos_participantes(w,|a,b|o.ordem_tempos(a,b)).expect("S416 participantes reais");
                            println!("S416 picos de participantes em janela {:?}: fontes={}, chegada local entre {} e {}, origens={}; não usar como referência sem decisão",w,v.fontes,v.chegada_min,v.chegada_max,v.origens);
                        }
                    }
                }else{println!("S404 cota física de resposta ainda não provada para algum local; não escolher prazo");}
            }
            if std::env::var_os("V21_PREFIXO_JANELA_GATE").is_some()&&motor.corte_prefixo_terminal.is_some(){
                let t=motor.instante();
                let antes=motor.registros_intervalares_estacao.values().map(|v|v.len()).sum::<usize>();
                if let Some((n,sim,_,_,_))=motor.materializar_prefixo_janela_gate(){
                    assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
                    assert!(n>antes&&sim>0&&motor.janelas_vencidas_sem_resposta.is_empty());
                    let xs=motor.limites_ida_partidas_gate().expect("S414 nenhum pedido autorizado perdido");
                    assert_eq!(xs.len(),sim);
                    println!("S414 inventário após transação: {} partidas, {} filhos, {} idas resolvidas",xs.len(),xs.values().map(|v|v.estados.len()).sum::<usize>(),xs.values().filter(|v|v.ida_resolvida).count());
                    if std::env::var_os("V21_CONSUMIR_PONTAS_JANELA").is_some(){
                        let mut ok=true;
                        if let Some(l)=motor.processar_pontas_retidas_janela().unwrap(){
                            assert!(!l.terminais.is_empty());
                            if let Some((n,m))=motor.admitir_emissoes_ustr_intervalares(100000).unwrap(){
                                assert_eq!(n+m,l.terminais.len());
                                println!("S415 exposição efetiva dos pedidos retidos: {n} emitidos, {m} impedidos");
                                if n>0{assert_eq!(motor.ativar_emissoes_ustr_sem_candidato().unwrap(),Some(n));}
                            }else{println!("S415 exposição material pendente; não avançar janela");ok=false;}
                        }
                        if ok{
                            motor.expirar_pacotes_antes_janela().unwrap();
                            let xs=motor.limites_ida_partidas_gate().expect("S415 inventário sem pedidos perdidos");
                            println!("S415 {} idas resolvidas de {}",xs.values().filter(|x|x.ida_resolvida).count(),xs.len());
                            if let Some((k,fim))=motor.vencer_primeira_janela_sem_resposta().unwrap(){
                                assert_eq!(motor.janelas_vencidas_sem_resposta.get(&k),Some(&fim));assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
                                if std::env::var_os("V21_PUBLICAR_PRIMEIRA_CAMADA").is_some(){
                                    use super::super::ustr_volume_uint::ConsultaBrotamentoMaterial;
                                    let n=motor.onda_intervalar.as_ref().unwrap().efeitos_podem_preceder(fim).unwrap().len();
                                    let (raiz,primeiro)=motor.publicar_primeira_camada_broto(0,0x53444f4d,300000).expect("S494 publicação causal");
                                    assert!(matches!(motor.consultar_primeira_camada_broto(raiz,fim),Some(ConsultaBrotamentoMaterial::Definida{broto:None,..})));
                                    assert!(matches!(motor.consultar_primeira_camada_broto(raiz,primeiro),Some(ConsultaBrotamentoMaterial::Definida{broto:Some(0),..})));
                                    assert!(motor.consultar_primeira_camada_broto(raiz,primeiro.somar(crate::Duracao::de_femtossegundos(1)).unwrap()).is_none());
                                    assert_eq!(motor.onda_intervalar.as_ref().unwrap().efeitos_podem_preceder(fim).unwrap().len(),n);
                                    assert_eq!(motor.uints.quantidade(),0);assert!(matches!(motor.proximo(),Err(ErroMotor::FronteiraProcuraPendente)));
                                    assert!(matches!(motor.processar_lote_intervalar_gate(),Err(ErroMotor::FronteiraProcuraPendente)));
                                    println!("S494 primeira camada efetiva consultada na agenda física; fila preservada e avanço posterior protegido");
                                    if std::env::var_os("V21_CHECKPOINT_SESSAO_REAL").is_some(){
                                        let tr=tr.expect("S512 cóclea real disponível");let id=identidade_s512();
                                        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());
                                        std::fs::create_dir_all(&dir).unwrap();
                                        let d=motor.checkpoint_sessao(tr,id,512usize<<20,10_000_000).expect("S512 sessão real");
                                        std::fs::write(dir.join("agenda.bin"),&d).unwrap();
                                        println!("S512 sessão real salva transitoriamente: {} bytes",d.len());
                                        continuar_s512(motor);
                                        let x=motor.checkpoint_sessao(tr,id,512usize<<20,10_000_000).expect("S512 continuidade real");
                                        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
                                        println!("S512 referência de continuidade salva, sem publicar estado bruto");
                                        return;
                                    }

                                    if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){
                                        // Ensaio de restauração integral do estado REAL
                                        // deste prefixo. Somente RAM da mesma VM:
                                        // nunca publicar o snapshot em Actions/Pages.
                                        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
                                        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
                                        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
                                        let limite=512usize<<20;let eventos=10_000_000u64;let cfg=[0x98;32];
                                        let d=motor.checkpoint_motor(cfg,limite,eventos).expect("S498 salvar coorte real sem omitir pesquisa");println!("S498 checkpoint da coorte em RAM: {} bytes",d.len());
                                        // Medir somente tamanho em arquivo transitório do
                                        // runner GitHub; não publicar bytes nem artefato.
                                        if let Some(dir)=std::env::var_os("RUNNER_TEMP"){
                                            let p=std::path::PathBuf::from(dir).join("s505-medida-transitoria.bin");
                                            std::fs::write(&p,&d).unwrap();
                                            let z=std::process::Command::new("gzip").arg("-n").arg("-c").arg(&p).output();
                                            std::fs::remove_file(&p).unwrap();let z=z.unwrap();assert!(z.status.success());
                                            println!("S505 checkpoint comprimido: {} bytes de {} originais; nada publicado",z.stdout.len(),d.len());
                                        }
                                        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
                                        let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
                                        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
                                        let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
                                        let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
                                        let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
                                        let r=MotorCandidato::restaurar_motor(&d,cfg,ustr,&c,&esc,Some(tempos),Some(plano),limite,eventos,100000).expect("S498 restaurar coorte real");
                                        assert_eq!(r.checkpoint_motor(cfg,limite,eventos).unwrap(),d);
                                        assert_eq!(r.consultar_primeira_camada_broto(raiz,primeiro),motor.consultar_primeira_camada_broto(raiz,primeiro));
                                        assert_eq!(r.ultimo_intervalar,motor.ultimo_intervalar);
                                        assert_eq!(r.ultimo_lote_intervalar,motor.ultimo_lote_intervalar);
                                        assert_eq!(r.uints.quantidade(),0);
                                        println!("S498 estado composto da coorte real: {} bytes restaurados e comparados integralmente em RAM, broto e fila preservados",d.len());
                                    }

                                    if std::env::var_os("V21_PREFIXO_BROTAMENTO").is_some(){
                                        let (k,t)=motor.avancar_brotamento_sem_interacao().expect("S497 ao menos uma camada posterior sem interferência");
                                        assert!(k>0);assert!(matches!(motor.consultar_primeira_camada_broto(raiz,t),Some(ConsultaBrotamentoMaterial::Definida{broto:Some(0),..})));
                                        assert!(motor.consultar_primeira_camada_broto(raiz,t.somar(crate::Duracao::de_femtossegundos(1)).unwrap()).is_none());
                                        assert_eq!(motor.uints.quantidade(),0);println!("S497 prefixo material verificado na agenda");
                                        if std::env::var_os("V21_AUDITAR_PROCURA_SEGUINTE").is_some(){motor.auditar_proxima_procura_durante_broto().expect("S500 próxima janela");}
                                        if std::env::var_os("V21_RESOLVER_REPETICAO_BROTO").is_some(){let n=motor.janelas_vencidas_sem_resposta.len();let (k,fim)=motor.resolver_repeticao_durante_brotamento().expect("S502 prova da repetição no mesmo broto");assert_eq!(motor.janelas_vencidas_sem_resposta.len(),n+1);assert_eq!(motor.repeticoes_brotamento.get(&k),Some(&0));assert_eq!(motor.janelas_vencidas_sem_resposta.get(&k),Some(&fim));assert_eq!(motor.uints.quantidade(),0);println!("S502 procura repetida preservada sem duplicar constituição");
                                            if std::env::var_os("V21_AVANCAR_REPETICOES").is_some(){
                                                let mut repetidas=1usize;let mut prefixos=0usize;
                                                // Limite de controle, não prazo físico. Cada iteração
                                                // precisa cumprir uma janela/efeito da agenda, não
                                                // projetar a formação inteira por conveniência.
                                                for _ in 0..32{
                                                    if motor.avancar_brotamento_sem_interacao().is_none(){break;}prefixos+=1;
                                                    if motor.resolver_repeticao_durante_brotamento().is_none(){break;}repetidas+=1;
                                                }
                                                let (u,s,g,estritas)=motor.auditar_proxima_procura_durante_broto().expect("S506 próxima janela ainda preservada");
                                                println!("S506 avanço da constituição: camadas={}, repetidas={}, prefixos={}, próxima demanda ustr={} sinal={:?} grupos={} estritas={} zero Uint",motor.brotamento_camada()+1,repetidas,prefixos,u,s,g,estritas);
                                                assert!(motor.brotamento_camada()+1>15);assert_eq!(motor.uints.quantidade(),0);assert_eq!(motor.repeticoes_brotamento.len(),repetidas);
                                                if std::env::var_os("V21_DEMANDA_DISTINTA_BROTO").is_some(){
                                                    let n=motor.janelas_vencidas_sem_resposta.len();
                                                    if let Some((k,q))=motor.vencer_demanda_distinta_durante_broto(){
                                                        assert_eq!(motor.janelas_vencidas_sem_resposta.len(),n+1);assert_eq!(motor.demandas_nascimento_pendentes.get(&k).unwrap().len(),q);assert!(motor.avancar_brotamento_sem_interacao().is_none());
                                                        println!("S509 demanda distinta efetivamente registrada, não suprimida");
                                                        if std::env::var_os("V21_GEOMETRIA_DEMANDA_DISTINTA").is_some(){
                                                            let camada=motor.brotamento_camada();let n=motor.brotos_em_curso.quantidade();let t=motor.ultimo_intervalar;
                                                            if let Some(ps)=motor.preparar_brotamento_demanda_distinta(1,300000){
                                                                let separacao=ps.iter().filter_map(|b|b.envolvente()).map(|c|motor.brotamento_primeira().unwrap().envolvente().unwrap().distancia_minima_pm(c)).min();
                                                                println!("S511 geometrias candidatas da segunda mãe: {}; separação mínima entre envelopes pm={separacao:?}; camada primeira={}; nenhuma publicação",ps.len(),camada+1);
                                                            }else{println!("S511 geometria demanda distinta indeterminada; demanda mantida");}
                                                            assert_eq!(motor.brotamento_camada(),camada);assert_eq!(motor.brotos_em_curso.quantidade(),n);assert_eq!(motor.ultimo_intervalar,t);assert_eq!(motor.uints.quantidade(),0);assert!(motor.demandas_nascimento_pendentes.contains_key(&k));
                                                            if std::env::var_os("V21_PLANO_PREFIXOS_SIMULTANEOS").is_some(){
                                                                if let Some((b,ps))=motor.planejar_novo_broto_e_prefixos(1,0x53444f4d,300000){
                                                                    println!("S513 plano certificado antes da nova camada: prefixos={ps:?}, raiz={:?}, tempo={:?}; sem publicação",b.raiz(),b.primeira());
                                                                    assert_eq!(ps.len(),n);assert!(ps.iter().all(|(id,k)|*k>=motor.brotos_em_curso.camada(*id).unwrap()));
                                                                }else{println!("S513 plano simultâneo ainda não decidível; demanda preservada");}
                                                                assert_eq!(motor.brotamento_camada(),camada);assert_eq!(motor.brotos_em_curso.quantidade(),n);assert_eq!(motor.ultimo_intervalar,t);
                                                            }
                                                            if std::env::var_os("V21_ADMITIR_SEGUNDO_BROTO").is_some(){
                                                                let (raiz,t)=motor.publicar_novo_broto_simultaneo(1,0x53444f4d,300000).expect("S518 plano causal e transação");
                                                                assert_eq!(motor.brotos_em_curso.quantidade(),2);assert_eq!(motor.demandas_brotos_ativos.len(),2);
                                                                assert_eq!(motor.brotos_em_curso.camada(1),Some(0));assert!(motor.brotamento_camada()>=camada);
                                                                assert!(!motor.demandas_nascimento_pendentes.contains_key(&k));assert_eq!(motor.uints.quantidade(),0);
                                                                assert!(matches!(motor.consultar_primeira_camada_broto(raiz,t),Some(ConsultaBrotamentoMaterial::Definida{broto:Some(1),..})));
                                                                assert!(motor.avancar_brotamento_sem_interacao().is_none());assert!(motor.resolver_repeticao_durante_brotamento().is_none());
                                                                println!("S518 duas formações efetivas, primeira camada={}, segunda=1, zero Uint",motor.brotamento_camada()+1);
                                                                if std::env::var_os("V21_PREFIXOS_SIMULTANEOS").is_some(){
                                                                    let antes=motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<BTreeMap<_,_>>();
                                                                    if let Some((ps,_))=motor.avancar_prefixos_simultaneos(){
                                                                        assert_eq!(ps.len(),2);assert!(ps.iter().all(|(id,k)|*k>=antes[id]));
                                                                        assert!(ps.iter().any(|(id,k)|*k>antes[id]));
                                                                        println!("S519 dois prefixos publicados no mesmo corte causal");
                                                                        if std::env::var_os("V21_AMPLIAR_COORTE_PASSIVA").is_some(){
                                                                            let antes=(motor.ultimo_intervalar,motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>(),motor.gate_ril.as_ref().unwrap().decisoes.clone());
                                                                            let (t,total,novas)=motor.ampliar_coorte_passiva_completa(60_000_000_000_000_000,150_000_000_000_000_000).expect("S566 fechamento do catálogo sem efeitos");
                                                                            assert_eq!(antes,(motor.ultimo_intervalar,motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>(),motor.gate_ril.as_ref().unwrap().decisoes.clone()));
                                                                            let o=motor.onda_intervalar.as_ref().unwrap();
                                                                            assert!(motor.brotos_em_curso.iter().all(|(_,r,_)|o.limites(r.fim_formacao().unwrap()).unwrap().maximo<t));
                                                                            println!("S566 catálogo suficiente para fim dos brotos: total={total}, novas={novas}; nenhuma camada, marca ou efeito publicado");
                                                                            if std::env::var_os("V21_SONDA_DESCRITOR_PASSIVO").is_some(){
                                                                                let r=motor.sondar_descritor_passivo(30_000_000_000_000_000).expect("S567 reconstrução exata de todas visitas");
                                                                                assert_eq!(r.0+r.1,total);assert_eq!(r.1,novas);
                                                                                let o=motor.onda_intervalar.as_ref().unwrap();
                                                                                let fim=motor.brotos_em_curso.iter().map(|(_,b,_)|o.limites(b.fim_formacao().unwrap()).unwrap().minimo).min().unwrap();
                                                                                println!("S567 descritor passivo: {r:?}; primeiro fim de formação inferior={fim:?}, cauda estritamente anterior={}",r.2<fim);
                                                                                assert_eq!(antes,(motor.ultimo_intervalar,motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>(),motor.gate_ril.as_ref().unwrap().decisoes.clone()));
                                                                            }
                                                                        }
                                                                        if std::env::var_os("V21_TESTAR_GUARDA_FIM_FORMACAO").is_some(){
                                                                            let t=motor.brotos_em_curso.iter().next().unwrap().1.fim_formacao().unwrap();
                                                                            let antes=(motor.ultimo_intervalar,motor.brotos_em_curso.checkpoint(1<<20).unwrap());
                                                                            assert!(motor.publicar_ultima_camada_formacao(t).is_none());
                                                                            assert_eq!(antes,(motor.ultimo_intervalar,motor.brotos_em_curso.checkpoint(1<<20).unwrap()));
                                                                            println!("S569 guarda da última camada recusou salto de formação real e preservou estado");
                                                                        }
                                                                        if std::env::var_os("V21_SONDA_EXTENDER_COORTE").is_some(){
                                                                            let antes=(motor.ultimo_intervalar,motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>());
                                                                            for ate in [35_000_000_000_000_000u128,60_000_000_000_000_000,120_000_000_000_000_000]{
                                                                                let r=motor.sondar_extensao_coorte(ate).expect("S563 extensão sem alteração histórica");
                                                                                println!("S563 teto prospectivo {ate}fs: {r:?}; nenhuma visita/evento publicado");
                                                                                assert_eq!(antes,(motor.ultimo_intervalar,motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>()));
                                                                            }
                                                                        }
                                                                        if std::env::var_os("V21_SONDA_DESTINO_RADIAL").is_some(){
                                                                            use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
                                                                            let o=motor.onda_intervalar.as_ref().unwrap();let t=*motor.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
                                                                            let malha=motor.ustrs.malha_regional().unwrap();let reg=&motor.regional.as_ref().unwrap().1;let g=motor.gate_ril.as_ref().unwrap();
                                                                            for (id,b,_) in motor.brotos_em_curso.iter(){
                                                                                let (_,d)=motor.demandas_brotos_ativos.get(&id).unwrap();
                                                                                let (lado,campo)=[UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().zip(g.campos.iter()).find(|(_,c)|c.localizar(b.mae_centro()).unwrap()==Some(d.celula)).unwrap();
                                                                                let outras=motor.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,b,_)|b.envolvente().unwrap()).collect::<Vec<_>>();
                                                                                let r=super::super::uint_posicao_local::sondar_primeiro_radial_maduro(malha,reg,b,&outras,lado,campo,d.celula,li.minimo,20_000_000,256,300000).unwrap();
                                                                                println!("S572 direção do broto {id}: {r:?}; primeiro lugar maduro CERTIFICADO ao longo da reta se Some, não destino escolhido nem deslocamento");
                                                                            }
                                                                            assert_eq!(motor.uints.quantidade(),0);
                                                                        }
                                                                        if std::env::var_os("V21_SONDA_SAIDA_BROTOS").is_some(){
                                                                            let o=motor.onda_intervalar.as_ref().unwrap();let t=*motor.ultimo_lote_intervalar.first().unwrap();let li=o.limites(t).unwrap();
                                                                            let malha=motor.ustrs.malha_regional().unwrap();let reg=&motor.regional.as_ref().unwrap().1;
                                                                            let mut n=0;let mut livres=0;
                                                                            for (id,b,_) in motor.brotos_em_curso.iter(){
                                                                                let q=b.centro();let o=b.mae_centro();let d=q.deslocar((q.x-o.x).signum(),(q.y-o.y).signum(),(q.z-o.z).signum()).unwrap();
                                                                                let outras=motor.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,r,_)|r.envolvente().unwrap()).collect::<Vec<_>>();
                                                                                let res=super::super::uint_volume_regional::varredura_primeiro_passo_broto(malha,reg,b,d,&outras,li,300000).unwrap();
                                                                                n+=1;if res.is_some_and(|(livre,_)|livre){livres+=1;}
                                                                                println!("S522 sonda de saída id={id}: {res:?} no material atualmente observado; não autoriza deslocamento futuro");
                                                                            }
                                                                            if std::env::var_os("V21_SONDA_POS_BROTO").is_some(){
                                                                                // S555: sondagem PROSPECTIVA da forma desvinculada. O
                                                                                // estado real ainda é de formação. O relógio de ensaio
                                                                                // usa a geometria real e nós NÃO publicamos nele.
                                                                                use super::super::{ustr_volume_uint::{RegistroBrotamentoMaterial,PosBrotoMaterial},uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal,uint_volume_regional::{varredura_primeiro_passo_broto,varredura_frente_pos_broto}};
                                                                                let mut npos=0;let mut frentes=0;
                                                                                for (id,b,_) in motor.brotos_em_curso.iter(){
                                                                                    let q=b.centro();let c=b.mae_centro();let dir=DirecaoLocal::nova([(q.x-c.x).signum()as i8,(q.y-c.y).signum()as i8,(q.z-c.z).signum()as i8]).unwrap();
                                                                                    let outras=motor.brotos_em_curso.iter().filter(|(j,_,_)|*j!=id).map(|(_,r,_)|r.envolvente().unwrap()).collect::<Vec<_>>();
                                                                                    let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),q,dir,100).unwrap();
                                                                                    let d=mig.centro_no_passo(1).unwrap();let a=o.relogios_para_prova();
                                                                                    let t=mig.tempo_passo(1).unwrap();
                                                                                    if !varredura_primeiro_passo_broto(malha,reg,b,d,&outras,li,300000).unwrap().is_some_and(|(l,_)|l){continue;}
                                                                                    let raw=b.checkpoint();
                                                                                    let mut pos=PosBrotoMaterial::novo(RegistroBrotamentoMaterial::restaurar_checkpoint(&raw).unwrap(),b.quantidade_camadas()-1,mig,a,t,300000,|x,y,r|x==q&&y==d&&r==b.raio_semente()).unwrap();
                                                                                    npos+=1;let mut count=0;let(mut pausas,mut retomadas)=(0usize,0usize);
                                                                                    let tentar_pausas=std::env::var_os("V21_SONDA_PAUSA_POS_BROTO").is_some();
                                                                                    for _ in 0..if tentar_pausas{64}else{24}{
                                                                                        if tentar_pausas{
                                                                                            if let Some(f)=pos.sonda_expansao_pausada(){
                                                                                                if varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true){
                                                                                                    assert!(pos.retomar_relogios(a,pos.tempo_publicado(),false,true,|_,_,_|true));
                                                                                                    retomadas+=1;println!("S559 expansão liberada prospectivamente id={id}, centro={:?}, próximo raio={}",f.centro,f.raio);
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        let f=pos.proxima_frente(a).unwrap();let raw=pos.checkpoint();
                                                                                        let mut bloq=outras.clone();bloq.push(crate::espaco::influencia::Caixa::ponto(f.centro));
                                                                                        assert!(varredura_frente_pos_broto(malha,reg,&pos,f,&bloq,li,300000).unwrap().is_none());
                                                                                        assert_eq!(raw,pos.checkpoint());
                                                                                        let livre=varredura_frente_pos_broto(malha,reg,&pos,f,&outras,li,300000).unwrap()==Some(true);
                                                                                        if !livre{
                                                                                            if tentar_pausas{
                                                                                                let (c,r,n)=pos.estado_fisico().unwrap();
                                                                                                if f.centro==c&&f.raio==r+1&&f.recuperadas==n{
                                                                                                    if let Some(voxel)=pos.testemunha_materna(f,300000){
                                                                                                        assert!(pos.pausar_frente_unica(a,f,|p,x|p.testemunha_materna(x,300000)==Some(voxel)));
                                                                                                        pausas+=1;println!("S559 impedimento materno POSITIVO id={id}, voxel={voxel:?}, raio candidato={}, relógio pausado sem avanço",f.raio);
                                                                                                        continue;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            println!("S555 não certificada fronteira {f:?} de geometria prospectiva id={id}");break;
                                                                                        }
                                                                                        assert!(pos.confirmar_frente(a,f,|_,_|livre));count+=1;
                                                                                    }
                                                                                    frentes+=count;println!("S555 geometria prospectiva id={id}, {count} fronteiras, nenhuma publicação no motor");
                                                                                    if tentar_pausas{println!("S559 id={id}: matéria certificada={count}, pausas positivas={pausas}, retomadas livres={retomadas}, geometria prospectiva");}
                                                                                }
                                                                                assert!(npos>0);assert_eq!(motor.uints.quantidade(),0);
                                                                                println!("S555 prova prospectiva de {npos} brotos, {frentes} fronteiras; matéria estática no instante observado, não desprendimento efetivo");
                                                                            }
                                                                            println!("S522 {livres}/{n} sondas de varredura radial certificadas neste estado, nenhuma deslocada");
                                                                        }
                                                                        if std::env::var_os("V21_JANELAS_MULTIBROTOS").is_some(){
                                                                            let mut resolvidas=0usize;let mut nr=0usize;let mut nd=0usize;
                                                                            for _ in 0..64{
                                                                                let Some((_,r,d))=motor.resolver_janela_varios_brotos()else{break;};
                                                                                resolvidas+=1;nr+=r;nd+=d;if d>0{break;}
                                                                                if motor.avancar_prefixos_simultaneos().is_none(){break;}
                                                                            }
                                                                            println!("S520 controle duas formações: janelas={resolvidas}, repetidas={nr}, distintas={nd}, camadas={:?}",motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>());
                                                                            if std::env::var_os("V21_CONTINUAR_MULTIBROTOS").is_some(){
                                                                                let(mut novas,mut repetidas,mut janelas,mut prefixos)=(0usize,0usize,0usize,0usize);
                                                                                // Orçamento de observação, não lei de crescimento.
                                                                                // Parar no primeiro efeito não decidido, manter a
                                                                                // demanda intacta para refino em vez de inventar.
                                                                                for _ in 0..64{
                                                                                    if !motor.demandas_nascimento_pendentes.is_empty(){
                                                                                        let id=motor.brotos_em_curso.iter().map(|(id,_,_)|id).max().unwrap().checked_add(1).unwrap();
                                                                                        let n=motor.demandas_nascimento_pendentes.values().map(Vec::len).sum::<usize>();
                                                                                        if let Some((raiz,t))=motor.publicar_novo_broto_simultaneo(id,0x53444f4d,300000){
                                                                                            novas+=1;
                                                                                            assert!(matches!(motor.consultar_primeira_camada_broto(raiz,t),Some(ConsultaBrotamentoMaterial::Definida{broto:Some(x),..})if x==id));
                                                                                        }else{println!("S523 pendente: {n} grupos em {} janelas, proposta não decidida",motor.demandas_nascimento_pendentes.len());break;}
                                                                                    }
                                                                                    if motor.avancar_prefixos_simultaneos().is_some(){prefixos+=1;}
                                                                                    let Some((_,r,_d))=motor.resolver_janela_varios_brotos()else{break;};
                                                                                    janelas+=1;repetidas+=r;
                                                                                }
                                                                                assert_eq!(motor.brotos_em_curso.quantidade(),motor.demandas_brotos_ativos.len());
                                                                                assert_eq!(motor.uints.quantidade(),0);
                                                                                println!("S523 continuidade física: novos={novas}, janelas={janelas}, grupos repetidos={repetidas}, prefixos={prefixos}, camadas={:?}, pendentes={}",motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),motor.demandas_nascimento_pendentes.len());
                                                                                if std::env::var_os("V21_DIAG_MULTIBROTO").is_some(){
                                                                                    let reg=&motor.regional.as_ref().unwrap().1;
                                                                                    let abertas=motor.janelas_resposta_gate.keys().filter(|k|!motor.janelas_vencidas_sem_resposta.contains_key(k)).count();
                                                                                    println!("S525 fronteira atual {:?}, janelas abertas={abertas}, exato={:?}, regional={:?}, dispersões={}, pendências regionais={}",motor.ultimo_intervalar,motor.agenda.proximo(),reg.proxima_fronteira(),motor.tem_dispersao_pendente(),reg.pendentes().len());
                                                                                    let (n,_)=motor.compactar_terminais_gate().unwrap();let mut lotes=0;let mut marcas=0;
                                                                                    for _ in 0..1024{match motor.processar_trilhos_durante_broto(){
                                                                                        Ok(Some(l))=>{assert!(l.terminais.is_empty());lotes+=1;marcas+=l.marcas.len();},
                                                                                        Ok(None)|Err(ErroMotor::FronteiraProcuraPendente)|Err(ErroMotor::RefinoIntervalarPendente)=>break,
                                                                                        Err(e)=>panic!("S525 trilhos: {e:?}"),
                                                                                    }}
                                                                                    println!("S525 trilhos compactados={n}, lotes={lotes}, marcas={marcas}");
                                                                                    if motor.avancar_prefixos_simultaneos().is_some(){println!("S525 novo avanço após trilhos");}
                                                                                    else{println!("S525 próxima fronteira sem avanço; preservar todos efeitos");}
                                                                                    if std::env::var_os("V21_AUDITAR_PREFIXO_TRILHOS").is_some(){
                                                                                        let n=motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>();
                                                                                        let t=motor.ultimo_intervalar;
                                                                                        let publicar=std::env::var_os("V21_PUBLICAR_PREFIXO_TRILHOS").is_some();
                                                                                        if let Some((visitas,positivos,novos,corte))=motor.auditar_prefixo_trilhos_multibrotos(publicar){
                                                                                            if (publicar&&novos==0)||std::env::var_os("V21_PUBLICAR_ATE_NOVO_TERMINAL").is_some()&&motor.ultimo_intervalar>t{assert_eq!(motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),visitas);assert!(motor.ultimo_intervalar>t);println!("S531 corpo e grafo avançados juntos, novos pedidos preservados");
                                                                                            if std::env::var_os("V21_EMITIR_NOVO_TERMINAL_BROTOS").is_some(){
                                                                                                let antes=motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>();
                                                                                                if let Some(l)=motor.processar_novos_terminais_brotos().unwrap(){
                                                                                                    assert!(!l.terminais.is_empty());
                                                                                                    if let Some((n,bloq))=motor.admitir_emissoes_ustr_intervalares(300000).unwrap(){
                                                                                                        assert_eq!(n+bloq,l.terminais.len());
                                                                                                        let ativados=if n>0{motor.ativar_emissoes_ustr_sem_candidato().unwrap().unwrap_or(0)}else{0};
                                                                                                        println!("S532 exposição real: pedidos={}, emissores={n}, impedidos={bloq}, disponíveis={ativados}; sem receptor artificial",l.terminais.len());
                                                                                                    }else{println!("S532 disco ainda exige refino físico; pedido conservado");}
                                                                                                }else{println!("S532 ordem/material do próximo terminal ainda não decidível; fila preservada");}
                                                                                                assert_eq!(motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>(),antes);
                                                                                                assert_eq!(motor.uints.quantidade(),0);
                                                                                                if std::env::var_os("V21_REAL_DELTA_PERSIST").is_some(){
                                                                                                    let id=identidade_s512();let d=motor.checkpoint_sessao(tr.expect("cóclea"),id,512usize<<20,10_000_000).expect("S552 âncora real");
                                                                                                    let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();std::fs::write(dir.join("agenda.bin"),&d).unwrap();
                                                                                                    // Mesmo codec/parametrização do transportador legado, sem senha nem acesso ao banco.
                                                                                                    let z=std::process::Command::new("python3").args(["-c","import gzip,hashlib,sys,pathlib; p=pathlib.Path(sys.argv[1]); z=p.with_suffix('.gz');\nwith p.open('rb') as f,z.open('wb') as o,gzip.GzipFile(fileobj=o,mode='wb',filename='',mtime=0) as g:\n while data:=f.read(4*1024*1024):g.write(data)\nwith z.open('rb') as f: print(hashlib.file_digest(f,'sha256').hexdigest())\nz.unlink()"]).arg(dir.join("agenda.bin")).output().unwrap();
                                                                                                    assert!(z.status.success());let hash=std::str::from_utf8(&z.stdout).unwrap().trim();assert_eq!(hash.len(),64);std::fs::write(dir.join("base.sha"),hash).unwrap();
                                                                                                    println!("S552 âncora real de {} bytes, identidade trecho zero",d.len());
                                                                                                }
                                                                                                if std::env::var_os("V21_CHECKPOINT_FRONTEIRA_REAL").is_some(){
                                                                                                    let id=identidade_s512();
                                                                                                    let d=motor.checkpoint_sessao(tr.expect("cóclea"),id,512usize<<20,10_000_000).expect("sessão antes de expirar");
                                                                                                    let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();std::fs::write(dir.join("agenda.bin"),&d).unwrap();
                                                                                                    assert_eq!(motor.emissoes_ustr_ativas_sem_candidato.len(),1);assert_eq!(motor.brotos_em_curso.quantidade(),3);
                                                                                                    if std::env::var_os("V21_TESTAR_CODEC_COMPACTO").is_some(){
                                                                                                        let c=motor.checkpoint_sessao_formato(tr.expect("cóclea"),id,512usize<<20,10_000_000,true).expect("S564 codec candidato");
                                                                                                        assert!(c.len()<d.len());std::fs::write(dir.join("compacto.bin"),&c).unwrap();
                                                                                                        println!("S564 estado de referência {} bytes, compacto {} bytes, mesmas estruturas",d.len(),c.len());
                                                                                                    }
                                                                                                    println!("S545 sessão com três brotos e pacote ativo: {} bytes",d.len());
                                                                                                }
                                                                                                if std::env::var_os("V21_MEDIR_BLOCOS_CHECKPOINT").is_some(){
                                                                                                    let id=identidade_s512();let d=motor.checkpoint_sessao(tr.expect("sessão"),id,512usize<<20,10_000_000).expect("sessão antes da fronteira");
                                                                                                    s537_exportar_blocos_transitorios("antes",&d);
                                                                                                }
                                                                                                if std::env::var_os("V21_PROXIMA_FRONTEIRA_BROTOS").is_some(){
                                                                                                    let estado=motor.ultimo_intervalar;let ativos=motor.emissoes_ustr_ativas_sem_candidato.len();
                                                                                                    if let Some((tipo,corte))=motor.prefixo_proxima_fronteira_brotos(){
                                                                                                        println!("S533 próximo efeito aguardando execução física: tipo={tipo}, corte={corte:?}");
                                                                                                        assert!(motor.ultimo_intervalar>=estado);
                                                                                                        if std::env::var_os("V21_EXECUTAR_FRONTEIRA_BROTOS").is_some(){
                                                                                                            if tipo==1{
                                                                                                                if let Some(n)=motor.expirar_fronteira_brotos(corte).unwrap(){assert_eq!(motor.emissoes_ustr_ativas_sem_candidato.len()+n,ativos);}
                                                                                                                else{println!("S534 expiração não decidida, disponibilidade preservada");assert_eq!(motor.emissoes_ustr_ativas_sem_candidato.len(),ativos);}
                                                                                                            }else if tipo==0{
                                                                                                                if let Some(l)=motor.processar_novos_terminais_brotos().unwrap(){
                                                                                                                    assert!(l.terminais.iter().all(|q|motor.onda_intervalar.as_ref().unwrap().ordem_tempos(q.tempo,corte).unwrap()==crate::adam::pcrt::intervalo_causal::OrdemProvada::MesmoQuantum));
                                                                                                                    if let Some((n,bloq))=motor.admitir_emissoes_ustr_intervalares(300000).unwrap(){
                                                                                                                        assert_eq!(n+bloq,l.terminais.len());
                                                                                                                        let ativados=if n>0{motor.ativar_emissoes_ustr_sem_candidato().unwrap().unwrap_or(0)}else{0};
                                                                                                                        assert_eq!(motor.emissoes_ustr_ativas_sem_candidato.len(),ativos+ativados);
                                                                                                                        println!("S534 novo terminal efetivo: pedidos={}, emissores={n}, impedidos={bloq}, disponíveis novos={ativados}, anteriores preservados={ativos}",l.terminais.len());
                                                                                                                    }else{println!("S534 exposição pendente, terminal preservado");}
                                                                                                                }else{println!("S534 terminal não decidido, fila preservada");}
                                                                                                            }
                                                                                                        }
                                                                                                    }else{println!("S533 prefixo não publicado; efeito conservado");assert_eq!(motor.ultimo_intervalar,estado);}
                                                                                                    if std::env::var_os("V21_EXECUTAR_FRONTEIRA_BROTOS").is_none(){assert_eq!(motor.emissoes_ustr_ativas_sem_candidato.len(),ativos);}
                                                                                                    assert_eq!(motor.uints.quantidade(),0);
                                                                                                }
                                                                                                if std::env::var_os("V21_CONTINUAR_FRONTEIRAS_BROTOS").is_some(){
                                                                                                    let mut executadas=0usize;let mut novas_exp=0usize;let mut novos_term=0usize;let mut janelas_posteriores=0usize;let mut novos_brotos=0usize;
                                                                                                    let limite=std::env::var("V21_CONTAGEM_FRONTEIRAS_CONTROLE").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(12);
                                                                                                    for _ in 0..limite{
                                                                                                        let antes=motor.ultimo_intervalar;
                                                                                                        let Some((tipo,corte))=motor.prefixo_proxima_fronteira_brotos()else{println!("S535 próximo prefixo ainda não decidido");break;};
                                                                                                        if tipo==1{
                                                                                                            if let Some(n)=motor.expirar_fronteira_brotos(corte).unwrap(){novas_exp+=n;}
                                                                                                            else{println!("S535 expiração ainda exige prova");break;}
                                                                                                        }else if tipo==0{
                                                                                                            let Some(l)=motor.processar_novos_terminais_brotos().unwrap()else{println!("S535 terminal ainda exige prova");break;};
                                                                                                            assert!(l.terminais.iter().all(|q|motor.onda_intervalar.as_ref().unwrap().ordem_tempos(q.tempo,corte).unwrap()==crate::adam::pcrt::intervalo_causal::OrdemProvada::MesmoQuantum));
                                                                                                            let Some((n,bloq))=motor.admitir_emissoes_ustr_intervalares(300000).unwrap()else{println!("S535 exposição ainda exige prova");break;};
                                                                                                            assert_eq!(n+bloq,l.terminais.len());
                                                                                                            if n>0&&motor.ativar_emissoes_ustr_sem_candidato().unwrap()!=Some(n){println!("S535 receptor exige prova");break;}
                                                                                                            novos_term+=l.terminais.len();
                                                                                                        }else if tipo==2&&std::env::var_os("V21_RESOLVER_JANELA_POSTERIOR").is_some(){
                                                                                                            let Some((ch,nr,nd))=motor.resolver_janela_varios_brotos()else{println!("S550 janela posterior ainda exige prova, preservar");break;};
                                                                                                            assert_eq!(motor.janelas_vencidas_sem_resposta.get(&ch),Some(&corte));assert!(nr+nd>0);
                                                                                                            println!("S550 primeira janela posterior efetiva: {ch:?}, repetidas={nr}, distintas={nd}, camadas={:?}",motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>());
                                                                                                            assert_eq!(motor.uints.quantidade(),0);
                                                                                                            if std::env::var_os("V21_CONTINUAR_JANELAS_POSTERIORES").is_some(){
                                                                                                                janelas_posteriores+=1;
                                                                                                                if nd>0{
                                                                                                                    let id=motor.brotos_em_curso.iter().map(|(id,_,_)|id).max().unwrap().checked_add(1).unwrap();
                                                                                                                    let n=motor.demandas_nascimento_pendentes.values().map(Vec::len).sum::<usize>();
                                                                                                                    if let Some((raiz,t))=motor.publicar_novo_broto_simultaneo(id,0x53444f4d,300000){
                                                                                                                        assert!(matches!(motor.consultar_primeira_camada_broto(raiz,t),Some(ConsultaBrotamentoMaterial::Definida{broto:Some(x),..})if x==id));
                                                                                                                        novos_brotos+=1;
                                                                                                                        println!("S553 novo broto efetivo id={id}, raiz={raiz:?}, tempo={t:?}, formações={}",motor.brotos_em_curso.quantidade());
                                                                                                                    }else{
                                                                                                                        let geometrias=motor.preparar_brotamento_demanda_distinta(id,300000).map(|ps|ps.len());
                                                                                                                        println!("S553 demanda preservada: id candidato={id}, grupos={n}, geometrias={geometrias:?}; próxima camada não provada");break;
                                                                                                                    }
                                                                                                                }
                                                                                                                if janelas_posteriores>=std::env::var("V21_CONTAGEM_JANELAS_CONTROLE").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(6){break;}
                                                                                                                continue;
                                                                                                            }
                                                                                                            break;
                                                                                                        }else if tipo==3&&std::env::var_os("V21_ADMITIR_FIM_FORMACAO").is_some(){
                                                                                                            if motor.publicar_ultima_camada_formacao(corte).is_none(){println!("S569 última camada exige crivo, preservar");}break;
                                                                                                        }else{println!("S535 outra fronteira exige consumidor");break;}
                                                                                                        executadas+=1;
                                                                                                        assert!(motor.ultimo_intervalar>antes);
                                                                                                        assert_eq!(motor.uints.quantidade(),0);
                                                                                                        println!("S535 efeito real {executadas}: tipo={tipo}, ativos={}, camadas={:?}",motor.emissoes_ustr_ativas_sem_candidato.len(),motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>());
                                                                                                    }
                                                                                                    println!("S535 controle de até {limite} fronteiras adicionais: executadas={executadas}, terminais={novos_term}, expiradas={novas_exp}; nenhuma janela suprimida");
                                                                                                    println!("S553 janelas posteriores efetivas={janelas_posteriores}, novos brotos={novos_brotos}, formações={}",motor.brotos_em_curso.quantidade());
                                                                                                    if std::env::var_os("V21_CONTAGEM_JANELAS_CONTROLE").is_some(){println!("S556 estado após continuação: visitas={}, ativos={}, janelas pendentes={}, camadas={:?}, demandas distintas={}",motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),motor.emissoes_ustr_ativas_sem_candidato.len(),motor.janelas_resposta_gate.keys().filter(|k|!motor.janelas_vencidas_sem_resposta.contains_key(k)).count(),motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k+1)).collect::<Vec<_>>(),motor.demandas_nascimento_pendentes.values().map(Vec::len).sum::<usize>());}
                                                                                                }

                                                                                            }}
                                                                                            else{println!("S528 prefixo prospectivo {visitas} visitas, {positivos} positivos, {novos} novos; corte={corte:?}; nenhuma visita publicada");assert_eq!(motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),n);assert_eq!(motor.ultimo_intervalar,t);}
                                                                                        }else{println!("S529 prefixo prospectivo não certificado; fila preservada");assert_eq!(motor.registros_intervalares_estacao.values().map(Vec::len).sum::<usize>(),n);assert_eq!(motor.ultimo_intervalar,t);}
                                                                                    }
                                                                                    let tr=tr.expect("cóclea da sessão real");let id=identidade_s512();
                                                                                    let d=motor.checkpoint_sessao(tr,id,512usize<<20,10_000_000).expect("sessão real três brotos");
                                                                                    if std::env::var_os("V21_CHECKPOINT_FRONTEIRA_REAL").is_some(){
                                                                                        assert_eq!(motor.emissoes_ustr_ativas_sem_candidato.len(),0);assert_eq!(motor.brotos_em_curso.quantidade(),3);
                                                                                        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::write(dir.join("continuo.bin"),&d).unwrap();
                                                                                        println!("S545 referência após expiração real preservada");
                                                                                    }
                                                                                    if std::env::var_os("V21_REAL_DELTA_PERSIST").is_some(){
                                                                                        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());let hash=std::fs::read_to_string(dir.join("base.sha")).unwrap();
                                                                                        let prev:[u8;32]=std::array::from_fn(|i|u8::from_str_radix(&hash[2*i..2*i+2],16).unwrap());
                                                                                        let seguinte=id.seguinte(prev).expect("S552 identidade seguinte");
                                                                                        let next=motor.checkpoint_sessao(tr,seguinte,512usize<<20,10_000_000).expect("S552 alvo real");
                                                                                        std::fs::write(dir.join("target.bin"),&next).unwrap();println!("S552 alvo real de {} bytes, identidade trecho um",next.len());
                                                                                    }
                                                                                    let p=std::path::PathBuf::from(std::env::var("RUNNER_TEMP").unwrap()).join("s525-medida.bin");
                                                                                    if std::env::var_os("V21_MEDIR_BLOCOS_CHECKPOINT").is_some(){s537_exportar_blocos_transitorios("depois",&d);}
                                                                                    std::fs::write(&p,&d).unwrap();
                                                                                    if let Ok(destino)=std::env::var("V21_DIGEST_SECOES"){
                                                                                        let script=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../checkpoint/digest_secoes.py");
                                                                                        let out=std::process::Command::new("python3").arg(script).arg(&p).arg(destino).status().unwrap();assert!(out.success());
                                                                                    }
                                                                                    if std::env::var_os("V21_HASH_CONTROLE").is_some(){
                                                                                        let z=std::process::Command::new("sha256sum").arg(&p).output().unwrap();assert!(z.status.success());
                                                                                        let t=std::str::from_utf8(&z.stdout).unwrap();println!("S544 SHA integral {}",t.split_whitespace().next().unwrap());
                                                                                    }

                                                                                    let z=std::process::Command::new("gzip").args(["-n","-c"]).arg(&p).output();
                                                                                    if std::env::var_os("V21_COMPARAR_COMPRESSAO_PRIVADA").is_some(){
                                                                                        let cases:[(&str,&[&str],&[&str]);4]=[
                                                                                            ("gzip",&["-n","-c"],&["-d","-c"]),
                                                                                            ("zstd",&["-q","-3","-c"],&["-q","-d","-c"]),
                                                                                            ("zstd",&["-q","-9","-c"],&["-q","-d","-c"]),
                                                                                            ("xz",&["-3","-T2","-c"],&["-d","-c"])
                                                                                        ];
                                                                                        for (nome,enc,dec) in cases{
                                                                                            let inicio=std::time::Instant::now();
                                                                                            let ar=match std::process::Command::new(nome).args(enc).arg(&p).output(){
                                                                                                Ok(a)=>a,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{println!("S536 compressor indisponível: {nome}");continue;},Err(e)=>panic!("compressor: {e:?}"),
                                                                                            };assert!(ar.status.success());
                                                                                            let dt=inicio.elapsed();let cp=p.with_extension("compressao-teste");std::fs::write(&cp,&ar.stdout).unwrap();
                                                                                            let inicio=std::time::Instant::now();let dr=std::process::Command::new(nome).args(dec).arg(&cp).output();std::fs::remove_file(&cp).unwrap();
                                                                                            let dr=dr.unwrap();assert!(dr.status.success());assert_eq!(dr.stdout.len(),d.len());assert!(dr.stdout==d);
                                                                                            println!("S536 {nome} {enc:?}: {} bytes, codificação {:?}, decodificação {:?}, bytes integrais idênticos",ar.stdout.len(),dt,inicio.elapsed());
                                                                                        }
                                                                                    }
                                                                                    std::fs::remove_file(&p).unwrap();
                                                                                    let z=z.unwrap();assert!(z.status.success());
                                                                                    if std::env::var_os("V21_PRESERVAR_CONTINUACAO").is_some(){
                                                                                        assert!(motor.brotos_em_curso.quantidade()>=4);
                                                                                        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();
                                                                                        std::fs::write(dir.join("agenda.bin"),&d).unwrap();
                                                                                        let efeito=continuar_s556_um_efeito(motor);
                                                                                        let x=motor.checkpoint_sessao(tr,id,512usize<<20,10_000_000).unwrap();
                                                                                        std::fs::write(dir.join("continuo.bin"),&x).unwrap();
                                                                                        println!("S556 referência de continuidade: efeito seguinte={efeito:?}, formações={}, nenhum dado bruto público",motor.brotos_em_curso.quantidade());
                                                                                    }
                                                                                    println!("S525 sessão completa posterior: {} bytes, gzip {} bytes; nenhuma publicação bruta",d.len(),z.stdout.len());
                                                                                }
                                                                                if let Some((k,ds))=motor.demandas_nascimento_pendentes.iter().next(){
                                                                                    println!("S523 primeira fronteira pendente: {k:?}, grupos={}, localizações={:?}",ds.len(),ds.iter().map(|d|(d.local,d.celula,d.marcas.len(),d.relacoes.len())).collect::<Vec<_>>());
                                                                                }
                                                                            }
                                                                            if std::env::var_os("V21_TRILHOS_MULTIBROTOS").is_some(){
                                                                                let antes=motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>();
                                                                                let fronteira=motor.ultimo_intervalar;let (n,_)=motor.compactar_terminais_gate().unwrap();let mut lotes=0usize;let mut marcas=0usize;
                                                                                for _ in 0..1024{match motor.processar_trilhos_durante_broto(){
                                                                                    Ok(Some(l))=>{assert!(l.terminais.is_empty());lotes+=1;marcas+=l.marcas.len();},
                                                                                    Ok(None)|Err(ErroMotor::FronteiraProcuraPendente)|Err(ErroMotor::RefinoIntervalarPendente)=>break,
                                                                                    Err(e)=>panic!("S521 trilhos multibrotos: {e:?}"),
                                                                                }}
                                                                                assert_eq!(motor.brotos_em_curso.iter().map(|(id,_,k)|(id,k)).collect::<Vec<_>>(),antes);
                                                                                assert!(motor.ultimo_intervalar>=fronteira);assert_eq!(motor.uints.quantidade(),0);
                                                                                println!("S521 trilhos de todas as formações: compactados={n}, lotes={lotes}, marcas={marcas}; matéria preservada");
                                                                            }
                                                                            assert_eq!(motor.uints.quantidade(),0);
                                                                        }
                                                                    }else{assert!(motor.brotos_em_curso.iter().all(|(id,_,k)|k==antes[&id]));println!("S519 fronteira conjunta ainda não decidível; nenhum broto avançado");}
                                                                    assert_eq!(motor.uints.quantidade(),0);
                                                                }
                                                                if std::env::var_os("V21_CHECKPOINT_DOIS_BROTOS").is_some(){
                                                                    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,cpro_hardware_candidato::{ComprimentosCproFixos,ler_tempos},saidas_upro_cpro::SaidasUprosCandidatas};
                                                                    let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
                                                                    let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
                                                                    let limite=512usize<<20;let eventos=10_000_000u64;let cfg=[0x18;32];
                                                                    let d=motor.checkpoint_motor(cfg,limite,eventos).expect("S518 salvar dois brotos");
                                                                    let snap=SnapshotMalhaCandidata::ler(&std::fs::read(std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap()).unwrap()).unwrap();
                                                                    let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
                                                                    let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
                                                                    let cp=ComprimentosCproFixos::ler(&c,&std::fs::read(h.join("comprimentos-s172.bin")).unwrap(),&tempos).unwrap();
                                                                    let plano=PlanoCrescimentoRegional::novo(&c,&sa,cp).unwrap();
                                                                    let ustr=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(snap,RegraTempo::TetoGeometricoDiretoFs));
                                                                    let r=MotorCandidato::restaurar_motor(&d,cfg,ustr,&c,&esc,Some(tempos),Some(plano),limite,eventos,100000).expect("S518 restaurar dois brotos");
                                                                    assert_eq!(r.checkpoint_motor(cfg,limite,eventos).unwrap(),d);
                                                                    assert_eq!(r.demandas_brotos_ativos,motor.demandas_brotos_ativos);
                                                                    assert_eq!(r.brotamento_camada(),motor.brotamento_camada());assert_eq!(r.brotos_em_curso.camada(1),Some(0));
                                                                    println!("S518 checkpoint Motor dois brotos: {} bytes; igualdade integral em RAM",d.len());
                                                                    if let Some(dir)=std::env::var_os("RUNNER_TEMP"){
                                                                        let p=std::path::PathBuf::from(dir).join("s518-medida-transitoria.bin");
                                                                        std::fs::write(&p,&d).unwrap();
                                                                        let z=std::process::Command::new("gzip").args(["-n","-c"]).arg(&p).output();std::fs::remove_file(&p).unwrap();
                                                                        let z=z.unwrap();assert!(z.status.success());
                                                                        println!("S518 payload comprimido Motor dois brotos: {} bytes; nada publicado",z.stdout.len());
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }else{
                                                        assert_eq!(motor.janelas_vencidas_sem_resposta.len(),n);println!("S509 fronteira distinta ainda não decidível; nenhuma procura omitida");
                                                    }
                                                }

                                                if std::env::var_os("V21_TRILHOS_DURANTE_BROTO").is_some(){
                                                    let camada=motor.brotamento_camada();let(n,_)=motor.compactar_terminais_gate().unwrap();let mut lotes=0;let mut marcas=0;let mut terminais=0;
                                                    for _ in 0..1024{
                                                        match motor.processar_trilhos_durante_broto(){
                                                            Ok(Some(l))=>{lotes+=1;marcas+=l.marcas.len();terminais+=l.terminais_inibidos_ril.len();assert!(l.terminais.is_empty());},
                                                            Ok(None)|Err(ErroMotor::FronteiraProcuraPendente)|Err(ErroMotor::RefinoIntervalarPendente)=>break,
                                                            Err(e)=>panic!("S507 erro trilho: {e:?}"),
                                                        }
                                                    }
                                                    assert_eq!(motor.brotamento_camada(),camada);assert_eq!(motor.uints.quantidade(),0);
                                                    println!("S507 trilhos durante formação: compactados={n}, lotes={lotes}, marcas={marcas}, terminais_inibidos={terminais}, camada preservada={}",camada+1);
                                                }

                                            }
                                        }
                                    }
                                    return;
                                }
                                if std::env::var_os("V21_PREPARAR_BROTO_MOTOR").is_some(){
                                    let xs=motor.preparar_brotamento_primeira_janela(0,300000).expect("S492 pré-condições causais");
                                    assert_eq!(xs.len(),24);assert_eq!(motor.uints.quantidade(),0);
                                    assert_eq!(xs.iter().map(|b|{let p=b.centro();(p.x,p.y,p.z)}).collect::<std::collections::BTreeSet<_>>().len(),12);
                                    println!("S492 Motor preparou {} transações de primeira camada com propriedade material real, nenhuma publicada",xs.len());
                                }
                                if std::env::var_os("V21_VARREDURA_NASCIMENTO").is_some(){
                                    // S442: controle observacional na matéria real,
                                    // não escolher o centro da futura Uint. Usar a
                                    // testemunha livre do ensaio anterior S436 para
                                    // sondar a mesma vizinhança com corpo de 1µm.
                                    let malha=motor.ustrs.malha_regional().unwrap();
                                    let reg=&motor.regional.as_ref().unwrap().1;
                                    let li=motor.onda_intervalar.as_ref().unwrap().limites(fim).unwrap();
                                    let w=crate::Voxel::novo(-5542316019,5840681732,-106866447);
                                    let ps=[w,w.deslocar(1_000_000,0,0).unwrap(),w.deslocar(500_000,500_000,0).unwrap(),w.deslocar(0,500_000,500_000).unwrap()];
                                    let res=super::super::uint_volume_regional::varredura_mista_estavel_primeira(malha,reg,ps,500_000,li,1000,10000).unwrap().expect("S442 matéria estável");
                                    assert!(res.0);
                                    // Outra curva INSTRUMENTAL sai e retorna à
                                    // mesma testemunha passando pelo soma. Não
                                    // fabricar incidência nem executar essa rota.
                                    let o=malha.snapshot().centro(k.0).unwrap();
                                    let neg=super::super::uint_volume_regional::varredura_mista_estavel_primeira(malha,reg,[w,o,o,w],500_000,li,1000,10000).unwrap();
                                    assert!(neg.is_none_or(|x|!x.0));
                                    assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
                                    println!("S442 varredura mista real de uma sonda de 1µm: {res:?}; curva que passa pelo soma não liberada {neg:?}; sem nascimento");
                                    if std::env::var_os("V21_SEMENTE_MATERNA_REAL").is_some(){
                                        let s=super::super::uint_volume_regional::sondar_semente_materna_real(malha,reg,k.0,li,100_000).unwrap();
                                        if let Some((n,p,ls))=s{
                                            assert_eq!(n,26);assert!(ls.len()<=p&&p<=n);
                                            println!("S446 soma causal {}: {n} sondas, {p} partições maternas certificadas, {} sem outros corpos; centros instrumentais={ls:?}; sem nascimento",k.0,ls.len());
                                            if std::env::var_os("V21_ENVOLVENTE_BROTAMENTO").is_some(){
                                                let es=super::super::uint_volume_regional::sondar_envolventes_brotamento(malha,reg,k.0,&ls,li,100000,std::env::var_os("V21_EXTRUSAO_DIAGONAL").is_some()).unwrap();
                                                assert!(es.as_ref().is_none_or(|e|e.len()<=ls.len()&&e.iter().all(|(p,_)|ls.contains(p))));
                                                println!("S448 envolventes materiais no soma causal {}: {:?}; nenhuma deformação ou Uint efetuada",k.0,es);
                                                if std::env::var_os("V21_EXTRUSAO_DIAGONAL").is_some(){println!("S450 envolvente total das colunas diagonais: {:?}; nenhum corpo deslocado",es);}
                                                if std::env::var_os("V21_BROTO_CONEXO_REAL").is_some(){
                                                    let es=es.as_ref().expect("S462 matéria estável");
                                                    let bs=super::super::uint_volume_regional::sondar_brotos_conexos_reais(malha,reg,k.0,es,li,300_000).unwrap().expect("S462 matéria estável");
                                                    assert!(bs.len()<=es.len());
                                                    println!("S462 {} brotos contíguos e doadores livres no soma real {} de {} direções; face e propriedade certificadas; candidatos={bs:?}; sem nascimento",bs.len(),k.0,es.len());
                                                    if std::env::var_os("V21_RETIRADA_SUPERFICIAL_REAL").is_some(){
                                                        let xs=super::super::uint_volume_regional::sondar_retiradas_superficiais_reais(malha,k.0,&bs,100000).unwrap();
                                                        println!("S475 {} retiradas superficiais completas livres dos trilhos do soma causal; candidatos={xs:?}; nenhuma deformação publicada",xs.len());
                                                        if std::env::var_os("V21_BROTAMENTO_HORIZONTE_REAL").is_some(){
                                                            use super::super::ustr_volume_uint::{BrotoRetiradaSuperficial,BrotoDependenteCandidato,PropriedadeSemente};
                                                            let o=malha.snapshot().centro(k.0).unwrap();
                                                            let onda=motor.onda_intervalar.as_ref().unwrap();
                                                            let mut n=0;let mut livres_primeira=0;
                                                            let caixa=crate::espaco::influencia::Caixa::ponto(o).expandir(6_000_000).unwrap();
                                                            for &(p,eixo,_) in &xs{
                                                                let &(_,face,raiz,d)=bs.iter().find(|x|x.0==p).unwrap();
                                                                let b=BrotoRetiradaSuperficial::nova(o,4_000_000,p,500_000,raiz,face,d,eixo).unwrap();
                                                                let b=BrotoDependenteCandidato::novo(b,fim).unwrap();
                                                                let primeiro=b.primeira().unwrap();let ultimo=b.fim().unwrap();
                                                                let lp=onda.limites(primeiro).unwrap();let lu=onda.limites(ultimo).unwrap();
                                                                // Não escolher um quantum de início. A propriedade
                                                                // candidata muda só depois do primeiro atraso exato.
                                                                assert_eq!(b.propriedade_em(onda.relogios_para_prova(),fim,raiz).unwrap(),Some(PropriedadeSemente::Exterior));
                                                                assert_eq!(b.propriedade_em(onda.relogios_para_prova(),primeiro,raiz).unwrap(),Some(PropriedadeSemente::Semente));
                                                                assert_eq!(b.propriedade_em(onda.relogios_para_prova(),ultimo,p).unwrap(),Some(PropriedadeSemente::Semente));
                                                                let estavel1=reg.material_estavel_em_caixa(caixa,li.minimo,lp.maximo).unwrap();
                                                                let estavel120=reg.material_estavel_em_caixa(caixa,li.minimo,lu.maximo).unwrap();
                                                                let conc1=onda.efeitos_podem_preceder(primeiro).unwrap().len();
                                                                let conc120=onda.efeitos_podem_preceder(ultimo).unwrap().len();
                                                                let exato1=motor.agenda.proximo().is_some_and(|t|t<=lp.maximo);
                                                                if estavel1&&conc1==0&&!exato1{livres_primeira+=1;}
                                                                println!("S480 candidato {:?} eixo={eixo} primeira={lp:?} final={lu:?} estável_primeira={estavel1} estável_120s={estavel120} concorrentes_1={conc1} concorrentes_120={conc120} exato_1={exato1}",p);
                                                                if std::env::var_os("V21_BROTAMENTO_PRIMEIRA_CAUSAL").is_some()&&n==0{
                                                                    use super::super::ustr_onda_trilhos::EfeitoOnda;
                                                                    let plano=motor.ustrs.plano_regional().unwrap();let g=motor.gate_ril.as_ref().unwrap();
                                                                    let mut seg=BTreeMap::new();let(mut somas,mut inibidos,mut distantes,mut potenciais)=(0usize,0usize,0usize,0usize);
                                                                    for e in onda.efeitos_podem_preceder(primeiro).unwrap(){
                                                                        let s=e.efeito.sinal;
                                                                        match e.efeito.efeito{
                                                                            EfeitoOnda::Soma(_)=>somas+=1,
                                                                            EfeitoOnda::Ponta(pr)=>{
                                                                                let segura=if !g.autoriza(pr.ustr,s).unwrap(){inibidos+=1;true}else{
                                                                                    let f=plano.forma(pr.ustr).unwrap();let d=super::super::ustr_disco_terminal::DiscoUstr::novo(&f,pr.prolongamento).unwrap();
                                                                                    let (a,b)=d.caixa_faces_exteriores().unwrap();let c=crate::espaco::influencia::Caixa::nova(a,b).unwrap();
                                                                                    if caixas_podem_alcancar(c,caixa,RAIO_OPERACIONAL_PM+1){potenciais+=1;false}else{distantes+=1;true}
                                                                                };
                                                                                seg.entry((s,pr.ustr)).and_modify(|x|*x&=segura).or_insert(segura);
                                                                            }
                                                                        }
                                                                    }
                                                                    let ind=onda.concorrentes_independentes_do_fim(plano,primeiro,|s,u|seg.get(&(s,u)).copied().unwrap_or(false)).unwrap();
                                                                    let volta=onda.voltas_podem_preceder(primeiro).unwrap();
                                                                    assert_eq!(somas+inibidos+distantes+potenciais,conc1);
                                                                    if let Some((a,b))=ind{assert_eq!((a,b),(somas,inibidos+distantes+potenciais));}
                                                                    println!("S486 primeira camada: somas={somas} terminais_inibidos={inibidos} distantes={distantes} potencialmente_relevantes={potenciais} filhos_independentes={ind:?} volta_possivel={volta} materia_estavel={estavel1} evento_exato={exato1}; sem publicação");
                                                                    let demanda=motor.demanda_prefixo_gate.as_ref().unwrap();
                                                                    for campo in &g.campos{
                                                                        if campo.localizar(o).unwrap()==Some(demanda.celula){
                                                                            let caixa=campo.caixa_celula(demanda.celula).unwrap().unwrap();
                                                                            println!("S486 região elegível {:?} caixa {:?} soma causal {:?}; não destino escolhido",demanda.celula,caixa,o);
                                                                        }
                                                                    }
                                                                }

                                                                n+=1;
                                                            }
                                                            println!("S480 {n} geometrias consultadas em relógio dependente, {livres_primeira} sem concorrência bruta antes da primeira camada; sem publicação");
                                                        }
                                                    }
                                                }
                                            }
                                        }else{println!("S446 matéria temporalmente indeterminada; não admite partição");}
                                        assert_eq!(motor.uints.quantidade(),0);assert_eq!(motor.instante(),t);
                                    }
                                }
                                if std::env::var_os("V21_CONCORRENCIA_NASCIMENTO").is_some(){
                                    let x=motor.observar_concorrencia_nascimento().expect("S437 inventário de todos concorrentes");
                                    assert_eq!(motor.janelas_vencidas_sem_resposta.get(&k),Some(&fim));assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
                                    println!("S437 concorrência material: somas={} terminais inibidos={} disjuntos={} potencialmente relevantes={}; sem nascimento",x.0,x.1,x.2,x.3);
                                }
                                if std::env::var_os("V21_REFINAR_JANELA_NASCIMENTO").is_some(){
                                    let antes=motor.onda_intervalar.as_ref().unwrap().limites(fim).unwrap();
                                    let orcamento=std::env::var("V21_REFINAR_JANELA_ORCAMENTO").ok().map(|n|n.parse::<u64>().expect("orçamento inteiro")).unwrap_or(500000);
                                    let n=motor.refinar_bases_com_orcamento(&[fim.base],Some(orcamento)).expect("S432 refinamento da base física da janela");
                                    let depois=motor.onda_intervalar.as_ref().unwrap().limites(fim).unwrap();
                                    assert!(depois.minimo>=antes.minimo&&depois.maximo<=antes.maximo&&depois.minimo<=depois.maximo);
                                    assert_eq!(motor.janelas_vencidas_sem_resposta.get(&k),Some(&fim));assert_eq!(motor.instante(),t);
                                    assert_eq!(motor.uints.quantidade(),0);
                                    println!("S432 refinamento do relógio de nascimento: antes={antes:?}, depois={depois:?}, bases alteradas={n}, exato={}, dependência preservada, sem publicação",depois.minimo==depois.maximo);
                                }
                                if std::env::var_os("V21_VOLUME_JANELA_REAL").is_some(){
                                    let orcamento=std::env::var("V21_VOLUME_JANELA_CAIXAS").ok().map(|x|x.parse::<u64>().expect("orçamento inteiro de caixas")).unwrap_or(4096);
                                    let v=motor.consultar_volume_primeira_janela(orcamento,10000);
                                    if v.is_none(){println!("S417 consulta de volume não determinada no estado real; nenhuma permissão de nascer");}
                                    if let Some(v)=v{assert!(v.caixas<=orcamento);if v.exato{assert!(v.menor_pendente.is_none_or(|p|v.mais_proximos.first().is_some_and(|x|x.distancia2_pm<p)));}}
                                    assert_eq!(motor.instante(),t);assert_eq!(motor.uints.quantidade(),0);
                                }
                            }
                        }
                    }
                }else{println!("S414 terceiro prefixo não publicado, prova insuficiente");}
            }
            if std::env::var_os("V21_PLANEJAR_JANELA_ESTATICA").is_some()&&motor.corte_prefixo_terminal.is_some(){
                if let Some((js,n,a))=motor.planejar_primeira_janela_estatica(){
                    println!("S412 PRIMEIRA JANELA PROSPECTIVA DA COORTE ESTÁTICA: {js:?}, {n} partidas relevantes avaliadas, {a} autorizáveis; não é execução");
                }else{println!("S412 primeira janela prospectiva não provada; sem salto causal");}
            }
            if avancar_janela&&motor.corte_prefixo_terminal.is_some(){
                let js=motor.primeira_janela_resposta_gate();
                println!("S410 prefixo com relógios de resposta ativos: {}, primeira entre os existentes={js:?}, última fronteira intervalar={:?}; não há Uint",motor.janelas_resposta_gate.len(),motor.ultimo_intervalar);
            }
            println!("S385 fronteira após compressão: lotes={n}, partidas autorizadas={autorizadas}, terminais inibidos observados={terminais}, abreviados={abreviados}, pedidos autorizados pendentes={}",motor.terminais_intervalares.len());
        }
        println!("S278 prefixo interrompido, exatos={} estações={} grupos_observados={} SPPs admitidos={} ainda pendentes={} terminais_retidos={} sem Uint",exatos,estações,grupos,admitidos,motor.dispersoes_pendentes().len(),motor.terminais_intervalares.len());
        #[cfg(feature="certificacao-numerica")]
        if std::env::var_os("V21_OBSERVAR_GRAFO").is_some(){let (c,esc)=contexto.as_ref().unwrap();observar_alcance_grafo(motor,c,esc);}
    }

    /// S367: observador de alcance por grafo da MESMA malha.
    /// Controle independente do escalonador por eventos S366.
    /// Só mostra prefixo potencial da onda estática; nenhuma
    /// chegada, pedido, representação ou matéria é publicada.
    #[cfg(feature="certificacao-numerica")]
    fn observar_alcance_grafo(motor:&MotorCandidato<'_>,c:&super::super::ril_configuracao::ConfiguracaoRilCandidata,esc:&super::super::ril_campo::EscalasRil){
        let ate=std::env::var("V21_GRAFO_ATRASO_FS").ok().and_then(|x|x.parse::<u128>().ok()).unwrap_or(10_000_000_000_000_000);
        assert!(motor.certificar_prefixo_ril_estatico(c,esc,0).is_none());
        let antes=(motor.instante(),motor.registros_intervalares_estacao.values().map(|x|x.len()).sum::<usize>(),motor.terminais_intervalares.len());
        if let Some(p)=motor.certificar_prefixo_ril_estatico(c,esc,ate){
            assert_eq!(p.entradas.len(),23);
            assert_eq!(p.registro.marcas_ativas.len(),16);
            let procura=p.insumos_procura(0).expect("insumos causais de procura");
            assert_eq!(procura.marcas.len(),16);
            assert_eq!(procura.primeiras.len(),2);
            assert_eq!(procura.relacoes,p.registro.grupos[0].relacoes);
            for ramo in &procura.primeiras{
                let primeiro=procura.marcas.iter().map(|(m,_)|m).filter(|m|m.id.origem==ramo.origem&&m.id.ramo==ramo.ramo).min_by_key(|m|m.fonte).unwrap();
                assert_eq!(ramo.inicio,primeiro.fonte);
                let s=*p.entradas.keys().find(|&&s|motor.sinais.dados(s).unwrap().id==primeiro.id).unwrap();
                let liberado=motor.bases_intervalares.iter().find_map(|(_,id,d,_)|(*id==s).then_some(d.liberado)).or_else(||motor.bases_curvas_intervalares.iter().find_map(|(_,sp,_)|(sp.sinal==s).then_some(sp.encontro.instante))).unwrap();
                assert!(liberado>=ramo.inicio);
                println!("S372 ramo {:?}/{} primeiras={:?} fonte={:?} SPP liberado={:?} fim_marca={:?}",ramo.origem,ramo.ramo,ramo.fontes_simultaneas,ramo.inicio,liberado,ramo.fim_marca);
            }
            assert!(p.insumos_procura(1).is_none());
            println!("S372 procura elegível: {} marcas, {} ramos, teto estrito {:?}; prazo ainda NÃO determinado, zero Uint, sem publicação",procura.marcas.len(),procura.primeiras.len(),procura.teto_estrito_prazo);

            for t in &motor.terminais_intervalares{
                let q=p.pedido(t.sinal,t.fonte).expect("pedido histórico preservado");
                assert_eq!(q.tempo,t.tempo);
            }
            let mut n=0;let o=motor.onda_intervalar.as_ref().unwrap();
            use crate::adam::pcrt::{intervalo_causal::OrdemProvada,dispersao::DISPONIBILIDADE};
            for t in p.pedidos_nao_excluidos(){
                assert_ne!(o.ordem_tempos(t.tempo.somar(DISPONIBILIDADE).unwrap(),p.registro.observado).unwrap(),OrdemProvada::Antes);
                n+=1;
            }
            assert_eq!(n,p.vivos+p.terminais_incertos);
            let (fora,possiveis)=p.pedidos_possiveis_na_celula(c).expect("crivo só da célula elegível");
            assert_eq!(fora+possiveis.len(),n as usize);
            for q in &possiveis{assert_eq!(p.pedido(q.sinal,q.fonte),Some(*q));}
            println!("S373 crivo de alcance na célula {:?}: {} fora mesmo considerando toda matéria Ustr, {} pedidos conservados para possível soma (não recepção)",p.registro.celula,fora,possiveis.len());
            println!("S373 pedidos possivelmente locais: {:?}",possiveis.iter().take(20).map(|x|(x.sinal,x.fonte,x.tempo)).collect::<Vec<_>>());
            let filhos=p.projetar_pedidos_do_grupo(0).expect("filhos dos trilhos reais");
            assert_eq!(filhos.len(),procura.marcas.len()*14);
            use crate::adam::pcrt::grupos_locais::OrigemPcrt;
            let mut contagens=BTreeMap::<OrigemPcrt,[usize;5]>::new();
            let(mut primeiro_futuro,mut ultimo_fim)=(None::<(Instante,Instante)>,(Instante::ZERO,Instante::ZERO));
            let mut ids=std::collections::BTreeSet::new();
            for q in filhos{
                assert!(ids.insert((q.sinal,q.fonte)));
                let dados=motor.sinais.dados(q.sinal).unwrap();
                let n=contagens.entry(dados.id.origem).or_default();
                let fim=q.tempo.somar(DISPONIBILIDADE).unwrap();
                let limite_fim=o.limites(fim).unwrap();
                ultimo_fim=(ultimo_fim.0.max(limite_fim.minimo),ultimo_fim.1.max(limite_fim.maximo));
                match o.ordem_tempos(q.tempo,p.registro.observado).unwrap(){
                    OrdemProvada::Depois=>{
                        assert!(p.pedido(q.sinal,q.fonte).is_none());n[3]+=1;
                        primeiro_futuro=Some(primeiro_futuro.map_or((q.limites.minimo,q.limites.maximo),|(a,b)|(a.min(q.limites.minimo),b.min(q.limites.maximo))));
                    },
                    OrdemProvada::Indeterminada=>{assert_eq!(p.pedido(q.sinal,q.fonte).unwrap().tempo,q.tempo);n[4]+=1;},
                    _=>{
                        assert_eq!(p.pedido(q.sinal,q.fonte).unwrap().tempo,q.tempo);n[0]+=1;
                        if matches!(o.ordem_tempos(fim,p.registro.observado).unwrap(),OrdemProvada::Antes){n[1]+=1;}else{n[2]+=1;}
                    }
                }
            }
            for (origem,n) in &contagens{
                println!("S374 origem={origem:?}: anteriores={} expirados={} possivelmente vivos={} posteriores condicionais={} incertos={}",n[0],n[1],n[2],n[3],n[4]);
                assert_eq!(n[0],n[1]+n[2]);
            }
            println!("S374 primeira liberação posterior condicional={primeiro_futuro:?}, último fim de disponibilidade condicional={ultimo_fim:?}, próximo evento exato={:?}; não é relógio de procura nem prova de resposta",motor.proximo_instante());
            if let Some((n,ps,ex))=p.exposicao_pedidos_anteriores(0,10000){
                use super::super::ustr_disco_terminal::DiscoExposto;
                assert_eq!(n,168);assert_eq!(ps,14);
                let(m,aus,inc)=(ex.iter().filter(|x|matches!(x.1,DiscoExposto::Existe(_))).count(),
                    ex.iter().filter(|x|x.1==DiscoExposto::Ausente).count(),ex.iter().filter(|x|x.1==DiscoExposto::Indeterminado).count());
                assert_eq!(m+aus+inc,ps);
                println!("S375 pedidos prévios={n}, discos expostos={m}, inteiramente impedidos={aus}, indeterminados={inc}; nenhuma emissão pontual: {ex:?}");
            }else{println!("S375 caixa dinâmica não certificada, nenhuma conclusão de exposição");}



            if std::env::var_os("V21_JANELA_RESPOSTA_RIL").is_some(){
                let j=p.limites_janela_resposta_estatica(0,c,ate).expect("janela externa condicional de procura na região real");
                assert!(j.0>0&&j.1>=p.registro.limites_observado.maximo&&j.3==j.1.somar(j.2).unwrap());
                assert!(p.limites_janela_resposta_estatica(1,c,ate).is_none());
                assert!(p.limites_janela_resposta_estatica(0,c,0).is_none());
                println!("S376 região RIL {:?}: {} estações geometricamente possíveis, fim limite ida={:?}, cota percurso retorno={:?}, fim limite condicional={:?}; não é fechamento nem resposta",p.registro.celula,j.0,j.1,j.2,j.3);
            }
            if std::env::var_os("V21_GATE_LIBERACAO_RIL").is_some(){
                let ids=procura.partidas_liberadas(|a,b|o.ordem_tempos(a,b)).unwrap();
                let mut permitidos=std::collections::BTreeSet::new();
                for id in &ids{
                    let s=*p.entradas.keys().find(|&&s|motor.sinais.dados(s).unwrap().id==*id).unwrap();
                    permitidos.insert(s);
                }
                let filhos=p.projetar_pedidos_do_grupo(0).unwrap();
                let autorizados=filhos.iter().filter(|q|permitidos.contains(&q.sinal)).collect::<Vec<_>>();
                assert_eq!(autorizados.len(),14*ids.len());
                assert!(!autorizados.is_empty());assert!(ids.len()<procura.marcas.len());
                for q in &autorizados{assert_eq!(o.ordem_tempos(procura.observado,q.tempo).unwrap(),OrdemProvada::Antes);}
                for (m,t) in &procura.marcas{
                    assert_eq!(ids.contains(&m.id),o.ordem_tempos(*t,procura.observado).unwrap()==OrdemProvada::MesmoQuantum);
                }
                println!("S377 Ustr {:?}, célula {:?}: {} partidas do lote elegível, {} solicitações terminais autorizadas ao chegarem, {} partidas anteriores sem autorização retroativa; trilhos e sinal preservados, nenhuma emissão confirmada",procura.local,procura.celula,ids.len(),autorizados.len(),procura.marcas.len()-ids.len());
            }
            if std::env::var_os("V21_JANELA_LIBERACAO_LOCAL").is_some(){
                let j=p.limites_resposta_liberacao_local(0,ate).expect("cota física local, sem barreira RIL");
                assert!(j.0>0&&j.1>0&&j.2>p.registro.limites_observado.maximo&&j.4==j.2.somar(j.3).unwrap());
                assert!(p.limites_resposta_liberacao_local(1,ate).is_none());
                println!("S378 pedidos autorizados={}, Ustrs potencialmente captadoras de SPI={}, fim limite ida={:?}, cota retorno={:?}, fim limite condicional={:?}; fronteira RIL não exclui receptores, sem afirmar janela encerrada",j.0,j.1,j.2,j.3,j.4);
            }
            if std::env::var_os("V21_EXPOSICAO_SPP_LIBERADO").is_some(){
                if let Some((n,ps,ex))=p.exposicao_pedidos_liberados(0,100000){
                    use super::super::ustr_disco_terminal::DiscoExposto;
                    assert_eq!(n,14);assert_eq!(ps,14);
                    let(m,aus,inc)=(ex.iter().filter(|x|matches!(x.1,DiscoExposto::Existe(_))).count(),
                        ex.iter().filter(|x|x.1==DiscoExposto::Ausente).count(),ex.iter().filter(|x|x.1==DiscoExposto::Indeterminado).count());
                    assert_eq!(m+aus+inc,ps);
                    println!("S379 pedidos efetivamente autorizáveis={n}, discos expostos={m}, inteiramente impedidos={aus}, indeterminados={inc}; prova condicional à continuidade material, sem emissão: {ex:?}");
                }else{println!("S379 não provou estabilidade livre até os pedidos autorizáveis; nenhuma emissão");}
            }
            println!("S371 certificado consultável: visitas={}/{} expirados={} vivos={} incertos={} pedidos históricos recuperados={}",p.visitas,p.visitas_incertas,p.expirados,p.vivos,p.terminais_incertos,antes.2);
        }else if ate>=30_000_000_000_000_000{panic!("S371 prova anterior não reproduzida");}
        assert_eq!(antes,(motor.instante(),motor.registros_intervalares_estacao.values().map(|x|x.len()).sum::<usize>(),motor.terminais_intervalares.len()));
        assert_eq!(motor.uints.quantidade(),0);
    }
    /// S273: três SPPs reais, prova breve de TODOS receptores
    /// possíveis e limites superiores testemunhados no histórico.
    /// Admitir só a base simbólica (não o evento do Motor exato)
    /// após comprovar qual estação existe; ordem invariável.
    fn observar_bases_causais_reais(motor:&mut MotorCandidato<'_>,v:SppRegionalObservado){
        use super::super::captacao_disco_ril::PesquisaCaptacaoInicial;
        use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,EventoDependente,ProximoDependente};
        motor.habilitar_horizonte_causal_inicial().unwrap();
        let mut bases=AgendaDependente::nova();let mut index=0;let mut n=0u64;
        while index<motor.dispersoes_pendentes().len(){
            let pkt=motor.dispersoes_pendentes()[index];index+=1;
            let Some(disco)=pkt.disco else{println!("S273 disco pendente");return;};
            let p=PesquisaCaptacaoInicial::pesquisar_limites(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),disco,pkt.encontro.upro).unwrap();
            if p.buscas().iter().any(|c|c.busca.melhor.is_none()&&!c.busca.provada){println!("S273 receptor não resolvido");return;}
            let t=p.buscas().iter().filter_map(|c|c.busca.melhor.map(|x|x.recepcao.quantum_caracteristico)).max();
            if let Some(t)=t{
                while motor.proximo_instante().is_some_and(|a|a<=t){
                    let l=match motor.proximo(){Ok(Some(l))=>l,Err(ErroMotor::DispersaoPendente)=>{println!("S273 precisa refinar horizonte");return;},x=>panic!("{x:?}")};
                    assert!(l.ustr.is_empty()&&l.uints.is_empty()&&l.pendencias_regionais.is_empty());
                    assert!(l.horizonte_causal.is_some());
                }
                if motor.instante()<t{if motor.avancar_inativo_com_prova(t).is_err(){println!("S273 horizonte sem prova");return;}}
            }
            let Some(c)=p.confirmar_limites(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),motor.instante()).unwrap()else{println!("S273 acesso temporal pendente");return;};
            assert_eq!((c.emissao,c.upro),(disco,pkt.encontro.upro));
            for w in c.recepcoes{
                let id=BaseTemporal(n);bases.base(id,w.soma).unwrap();
                let e=EventoDependente{id:n,tempo:TempoDependente{base:id,atraso:crate::Duracao::de_femtossegundos(0)},efeito:(pkt.sinal,w.ustr)};
                bases.agendar(e).unwrap();n+=1;
                println!("S273 emissão {:?}, Ustr {}, base certificada {:?}",pkt.sinal,w.ustr,w.soma);
            }
        }
        assert_eq!(motor.dispersoes_pendentes().first(),Some(&v));
        let mut ordem=vec![];
        loop{match bases.proximo().unwrap(){
            ProximoDependente::LoteProvado(v)=>{for x in &v{ordem.push(x.efeito);}bases.remover_lote_provado(&v).unwrap();},
            ProximoDependente::Vazia=>break,
            ProximoDependente::Refinar(ids)=>{println!("S273 refino requerido para {:?}",ids);break;}
        }}
        println!("S273 estações em ordem causal provada={:?}; bases={} sem timestamp escolhido no Motor",ordem,n);
    }

    /// S236: controle da primeira dispersão. Sem Uint e sem estação
    /// pré-ativada, nenhuma captação deste primeiro SPP alcança
    /// o centro do soma durante os 5ms de disponibilidade:
    /// superfície de soma de raio 4µm, trilho 60µm/s -> >66ms.
    /// Portanto é possível observar crescimento em até 5ms sem
    /// publicar efeitos representacionais, e certificar testemunhos
    /// com matéria histórica. Ainda NÃO elege o primeiro receptor
    /// entre toda superfície e NÃO autoriza revezamento efetivo.
    fn observar_acesso_disco_temporal(motor:&mut MotorCandidato<'_>,v:SppRegionalObservado){
        use crate::adam::pcrt::{disco_terminal::{face_mais_proxima,Exposicao,ErroDisco},dispersao::{FaceMaterial,DISPONIBILIDADE}};
        use super::super::{ustr_superficie_ril::testemunhos_superficies,acesso_extracelular_temporal::{certificar_temporal,AcessoTemporal}};
        assert_eq!(motor.dispersoes_pendentes(), &[v]);
        assert!(motor.uints.quantidade()==0&&motor.ustrs.quantidade_estados_ativos()==0);
        let disco=v.disco.expect("disco regional comprovado");
        let mut opcoes=vec![];let mut exatas=vec![];
        if std::env::var_os("V21_CAPTACOES_REAIS").is_some(){
            let malha=motor.ustrs.malha_regional().unwrap();
            let mapa=motor.regional.as_ref().unwrap().1.mapa();
            let budget=if std::env::var_os("V21_CAPTACAO_EXATA_REAL").is_some(){Some((5_000_000,5_000_000))}else{None};
            let r=super::super::captacao_disco_ril::captacoes_emissao_real_completa(malha,mapa,disco,v.encontro.upro,5000,100000,budget).unwrap();
            assert!(!r.is_empty());
            for x in r{
                println!("S246 captação da emissão realmente pendente Ustr={} inferior={} superior={:?} estático_provado={} caixa_pendente={:?}",x.ustr,x.inferior.femtossegundos(),x.busca.melhor.map(|x|x.soma_em.femtossegundos()),x.busca.provada,x.busca.menor_pendente);
                if let Some(w)=x.busca.melhor{
                    assert!(w.soma_em>=x.inferior);
                    opcoes.push((w.recepcao.quantum_caracteristico,x.ustr,w.caminho.parte,w.recepcao.pacote,w.recepcao.receptor,w.fonte_minima_provada));
                    if x.busca.provada{exatas.push((x.ustr,w.recepcao.pacote.face,w.recepcao.receptor,w.soma_em));}
                }
            }
            assert_eq!(motor.dispersoes_pendentes(), &[v]);
        }
        let lado=v.encontro.incidencia.origem.utrd;let p=disco.disco.centro;let n=disco.disco.normal.componentes();
        let mut d=[0i64;3];let j=(0..3).find(|&i|n[i]!=0).unwrap();d[j]=i64::from(n[j]);
        // Centro só para sementes de testagem de receptores.
        // Emissão é o disco inteiro e a busca de face é separada.
        let face=FaceMaterial::nova(p,p.deslocar(d[0],d[1],d[2]).unwrap()).unwrap();
        let semente=disco.testemunho_de_face(face).unwrap();
        {
            let malha=motor.ustrs.malha_regional().unwrap();
            let mapa=motor.regional.as_ref().unwrap().1.mapa();
            let rs=testemunhos_superficies(malha,lado,semente).unwrap();
            for r in rs.testemunhos{
                let alvo=r.recepcao.receptor.exterior;
                let x=face_mais_proxima(disco.disco,alvo,100000,|f|{
                    let c=malha.material_local(f.exterior).map_err(|_|ErroDisco::Capacidade)?;
                    if !c.certos.is_empty(){return Ok(Exposicao::Impedida);}
                    if !c.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                    let a=mapa.material_historico(f.corpo,disco.liberado).map_err(|_|ErroDisco::Capacidade)?;
                    let b=mapa.material_historico(f.exterior,disco.liberado).map_err(|_|ErroDisco::Capacidade)?;
                    Ok(if a.iter().any(|s|s.upro==v.encontro.upro)&&b.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
                }).unwrap();
                if let Some(w)=x.melhor{
                    let pacote=disco.testemunho_de_face(w.face).unwrap();
                    if let Some(q)=pacote.propor_recepcao(r.recepcao.receptor).unwrap(){
                        opcoes.push((q.quantum_caracteristico,r.ustr,r.parte,pacote,r.recepcao.receptor,x.provada));
                    }
                }
            }
        }
        opcoes.sort_by_key(|x|(x.0,x.1));let mut verificadas=0;let mut fontes_exatas=0;let mut cert=0;
        for (t,ustr,parte,pacote,receptor,prova) in opcoes{
            assert!(t<=disco.liberado.somar(DISPONIBILIDADE).unwrap());
            // Avançar somente eventos de matéria/agenda que já
            // podem ocorrer antes de qualquer possível revezamento.
            while motor.proximo_instante().is_some_and(|a|a<=t){
                let pend=std::mem::take(&mut motor.dispersoes_pendentes);
                let l=motor.proximo().unwrap().unwrap();
                // Também pode nascer outro SPP durante a janela.
                // Não o suprimir: somente esta sonda, sem Uint e
                // sem atividade prévia, observa matéria antes de
                // qualquer chegada possível ao soma.
                let novas=std::mem::take(&mut motor.dispersoes_pendentes);
                motor.dispersoes_pendentes=pend;motor.dispersoes_pendentes.extend(novas);
                assert!(l.ustr.is_empty()&&l.uints.is_empty());
                assert!(l.pendencias_regionais.is_empty());
            }
            if motor.instante()<t{motor.agenda.avancar_sem_eventos(t).unwrap();}
            assert_eq!(motor.dispersoes_pendentes().first(), Some(&v));
            let ids=motor.dispersoes_pendentes().iter().map(|p|p.sinal).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(ids.len(),motor.dispersoes_pendentes().len());
            verificadas+=1;if prova{fontes_exatas+=1;}
            let malha=motor.ustrs.malha_regional().unwrap();let mapa=motor.regional.as_ref().unwrap().1.mapa();
            let r=certificar_temporal(malha,mapa,pacote,receptor,motor.instante(),100000).unwrap();
            if let AcessoTemporal::DiretoCertificado{chegada,caixas}=r{
                if let Some(x)=exatas.iter().find(|x|x.0==ustr&&x.1==pacote.face&&x.2==receptor){
                    println!("S255 primeira chegada EFETIVA integral Ustr={} superfície_fs={} soma_fs={} sinal={:?}; ainda não agendada",ustr,chegada.femtossegundos(),x.3.femtossegundos(),v.sinal);
                }
                cert+=1;println!("S236 testemunho temporal: origem={:?} ustr={} parte={:?} face_emissora={:?} face_receptora={:?} chegada_fs={} caixas={} mínimo_da_fonte_provado={}",v.sinal,ustr,parte,pacote.face,receptor,chegada.femtossegundos(),caixas,prova);
            }
        }
        println!("S246 todos os SPPs preservados na janela de observação: {}",motor.dispersoes_pendentes().len());
        println!("S236 receptores_amostrados={} mínimos_de_fonte_provados={} caminhos_temporais={} (testemunhos; não primeiro receptor global)",verificadas,fontes_exatas,cert);
        if std::env::var_os("V21_PROVAR_ORDENS_SPP").is_some(){observar_todos_sp_ps(motor,v);}
    }
    /// S251: sonda dos SPPs que emergiram na MESMA agenda, não
    /// importados de corpus ou de outra rodada. A menor chegada de
    /// cada um a cada soma permanece um intervalo físico certificado
    /// somente se há um caminho temporal testemunhado. Não inserir
    /// o extremo inferior/superior na agenda como chegada escolhida.
    fn observar_todos_sp_ps(motor:&mut MotorCandidato<'_>,primeiro:SppRegionalObservado){
        use crate::adam::pcrt::intervalo_causal::{IntervaloInstante,OrdemProvada};
        use super::super::{captacao_disco_ril::captacoes_emissao_real,acesso_extracelular_temporal::{certificar_temporal,AcessoTemporal},ustr_tempo::atraso_geometrico_quadrado};
        assert_eq!(motor.uints.quantidade(),0);assert_eq!(motor.ustrs.quantidade_estados_ativos(),0);
        let raio=(super::super::parametros::USTR_DIAMETRO_PM/2-1) as u128;
        let limite=primeiro.disco.unwrap().liberado.somar(atraso_geometrico_quadrado(raio*raio).unwrap()).unwrap();
        let mut x=0;let mut resultados=vec![];let mut pendentes=0;let mut pesquisas=vec![];let exato=std::env::var_os("V21_CAPTACAO_EXATA_TODAS").is_some();
        while x<motor.dispersoes_pendentes().len(){
            let pkt=motor.dispersoes_pendentes()[x];x+=1;
            let Some(disco)=pkt.disco else{pendentes+=1;continue;};
            let candidatos=if exato{
                let p=super::super::captacao_disco_ril::PesquisaCaptacaoInicial::pesquisar(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),disco,pkt.encontro.upro,(5_000_000,5_000_000)).unwrap();
                let ret=p.buscas().to_vec();pesquisas.push(p);ret
            }else{captacoes_emissao_real(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),disco,pkt.encontro.upro,5000,100000).unwrap()};
            if candidatos.is_empty(){continue;}
            for c in candidatos{
                let Some(w)=c.busca.melhor else{pendentes+=1;continue;};
                let t=w.recepcao.quantum_caracteristico;
                if t>=limite{pendentes+=1;continue;}
                while motor.proximo_instante().is_some_and(|a|a<=t){
                    let old=std::mem::take(&mut motor.dispersoes_pendentes);
                    let l=motor.proximo().unwrap().unwrap();
                    let novas=std::mem::take(&mut motor.dispersoes_pendentes);
                    motor.dispersoes_pendentes=old;motor.dispersoes_pendentes.extend(novas);
                    assert!(l.ustr.is_empty()&&l.uints.is_empty()&&l.pendencias_regionais.is_empty());
                }
                if motor.instante()<t{motor.agenda.avancar_sem_eventos(t).unwrap();}
                let acesso=certificar_temporal(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),
                    w.recepcao.pacote,w.recepcao.receptor,motor.instante(),100000).unwrap();
                let AcessoTemporal::DiretoCertificado{chegada,..}=acesso else{pendentes+=1;continue;};
                assert_eq!(chegada,t);
                let soma=t.somar(w.caminho.atraso).unwrap();assert_eq!(soma,w.soma_em);
                let i=IntervaloInstante::novo(c.inferior,soma).unwrap();
                resultados.push((pkt.sinal,c.ustr,i));
                println!("S251 SPP {:?} Ustr={} soma=[{},{}] fs (não agendado)",pkt.sinal,c.ustr,i.minimo.femtossegundos(),i.maximo.femtossegundos());
            }
        }
        let mut ordem=0;let mut indeterminadas=0;
        for a in 0..resultados.len(){for b in 0..a{
            if resultados[a].1!=resultados[b].1{continue;}
            match resultados[a].2.ordem(resultados[b].2){
                OrdemProvada::Indeterminada=>indeterminadas+=1,
                _=>ordem+=1,
            }
        }}
        if std::env::var_os("V21_ONDA_INTERVALAR").is_some(){
            // Prova condicional: cada sinal dispõe de UMA Ustr possível
            // e caminho testemunhado. A rede estática é a mesma; um
            // deslocamento de entrada é um deslocamento comum de todo
            // prefixo de efeitos. Não fixa tempos físicos na agenda.
            use crate::Duracao;
            use super::super::{ustr_onda_trilhos::OndaTrilhosCandidata,ustr_plano_regional::PlanoRegionalCandidato,ustr_transporte_candidato::RegraTempo};
            assert_eq!(resultados.len(),3);assert_eq!(pendentes,0);
            assert!(resultados.iter().all(|x|x.1==resultados[0].1));
            let id=resultados[0].1;let reg=PlanoRegionalCandidato::novo(motor.ustrs.malha_regional().unwrap().snapshot().clone(),RegraTempo::TetoGeometricoDiretoFs);
            let h=Duracao::de_femtossegundos(3_000_000_000_000_000);
            let executar=|inicio:Instante|{
                let mut o=OndaTrilhosCandidata::nova();o.entrada(id,inicio).unwrap();
                let fim=inicio.somar(h).unwrap();let mut r=vec![];
                while o.proximo().is_some_and(|t|t<=fim){let (t,es)=o.passo(&reg).unwrap().unwrap();r.push((t,es));}
                assert!(o.proximo().is_some());r
            };
            let base=executar(Instante::ZERO);
            let mut ordens=0u64;let mut efeitos=0u64;
            for &(_,_,a) in &resultados{
                for t in [a.minimo,a.maximo]{
                    let r=executar(t);assert_eq!(r.len(),base.len());
                    for ((rel,e),(abs,f)) in base.iter().zip(r.iter()){
                        assert_eq!(e,f);
                        let i=a.somar(Duracao::de_femtossegundos(rel.femtossegundos())).unwrap();
                        assert!(i.minimo<=*abs&&*abs<=i.maximo);
                        assert_eq!(t.somar(Duracao::de_femtossegundos(rel.femtossegundos())).unwrap(),*abs);
                        efeitos+=e.len() as u64;
                    }
                }
            }
            for (t,e) in &base{
                let d=Duracao::de_femtossegundos(t.femtossegundos());
                for j in 0..resultados.len(){for k in 0..j{
                    let a=resultados[j].2;let b=resultados[k].2;
                    assert_eq!(a.somar(d).unwrap().ordem(b.somar(d).unwrap()),a.ordem(b));
                    ordens+=e.len() as u64;
                }}
            }
            println!("S252 prefixo estático de trilhos em 3s: 6 extremos reais, {} efeitos exatos deslocados, {} ordens preservadas em estações/terminais; não agendados",efeitos,ordens);
        }
        let ids=motor.dispersoes_pendentes().iter().map(|x|x.sinal).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(ids.len(),motor.dispersoes_pendentes().len());
        println!("S251 SPPs preservados={} chegadas com limites={} pares de ordem provada={} pares indeterminados={} buscas pendentes={} (sem antecipar revezamento, sem Uint)",ids.len(),resultados.len(),ordem,indeterminadas,pendentes);
        if exato{
            let mut certificados=vec![];
            for p in pesquisas{
                if let Some(c)=p.confirmar(motor.ustrs.malha_regional().unwrap(),motor.regional.as_ref().unwrap().1.mapa(),motor.instante()).unwrap(){certificados.push(c);}
            }
            if certificados.len()!=motor.dispersoes_pendentes().len(){
                println!("S257 ainda pendente: {} provas integrais em {} SPPs",certificados.len(),motor.dispersoes_pendentes().len());
                return;
            }
            motor.confirmar_captacoes_iniciais(certificados).unwrap();
            println!("S257 captações iniciais integralmente certificadas e admitidas: {}",motor.captacoes_iniciais.len());
            for x in &motor.captacoes_iniciais{println!("S266 certificado integral {:?}",x);}
            // Mesma agenda do crescimento, sem avanço fora de ordem.
            // Parar na primeira estação efetiva, ou em outro SPP ainda
            // não certificado. Não pressupor reemissão/constituição.
            while motor.proximo_instante().is_some(){
                let l=motor.proximo().unwrap().unwrap();
                assert!(l.uints.is_empty());
                if !l.ustr.is_empty(){
                    println!("S257 PRIMEIRA estação na agenda comum: {:?}; marcas={:?}",l.ustr,l.marcas_estacoes);
                    break;
                }
                if !motor.dispersoes_pendentes().is_empty()||!l.pendencias_regionais.is_empty(){
                    println!("S266 antes da estação: quantum={} próximo={:?} dispersões={:?} crescimento={:?}",l.instante.femtossegundos(),motor.proximo_instante(),motor.dispersoes_pendentes(),l.detalhes_pendencias_regionais);
                    println!("S257 novo evento físico exige resolução antes de avançar");break;
                }
            }
        }

    }
    #[test]
    fn uniao_de_mecanismos_preserva_tracos_locais_e_simultaneidade(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(42_000_000,0,0);let mut refs=Vec::new();
        for x in -2..3{for y in -2..3{for z in -2..3{for k in [0,21_000_000]{
            refs.push(Voxel::novo(x*42_000_000+k,y*42_000_000+k,z*42_000_000+k));
        }}}}
        let material=RedeMaterialCandidata::nova_inicial(&refs,&[(7,a),(9,b)],25_000_000,1000).unwrap();
        let mut links=EnlacesCandidatos::novo(&material);
        assert!(matches!(links.constituir(7,9,Instante::ZERO),Ok(Constituicao::Criado(_))));
        let forma=|c:Voxel,w:Voxel|{
            let ps=certificar_interior(c,&refs).unwrap().into_iter().enumerate().map(|(i,p)|{
                let e=if p.vizinho==w{Extremidade::ContatoCandidato{vizinho:w}}
                    else{Extremidade::Livre{ponta:Voxel::novo((p.centro_disco_duplo[0]/2) as i64,(p.centro_disco_duplo[1]/2) as i64,(p.centro_disco_duplo[2]/2) as i64)}};
                Prolongamento{id:i as u8,extremidade:e}
            }).collect();
            FormaUstr::nova(c,ps).unwrap()
        };
        let fa=forma(a,b);let fb=forma(b,a);
        let entrada=PontaRef{ustr:7,prolongamento:fa.prolongamentos().iter().find(|p|matches!(p.extremidade,Extremidade::Livre{..})).unwrap().id};
        let mapa=MapaFormasCandidato::novo(vec![(7,fa),(9,fb)],25_000_000,1000).unwrap();
        let territorio=TerritorioInicialCandidato::novo(vec![UstrPresente{id:7,centro:a},UstrPresente{id:9,centro:b}]).unwrap();
        let mut uints=EstadoUintsCandidato::novo(&mapa,&territorio,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let p=PropostaConstitutiva{uint:42,centro:Voxel::novo(12_000_000,9_000_000,0),evento_constituicao:1,magnitude_referencia:100};
        assert!(matches!(uints.registrar_proposta(p,Instante::ZERO).unwrap(),ResultadoEstado::Candidato(_)));
        let pa=PlanoCandidato::novo(&mapa,&links,RegraTempo::TetoGeometricoDiretoFs).unwrap();
        let momento=Instante::de_femtossegundos(pa.trilho(entrada).unwrap().duracao.femtossegundos());
        let t=momento.femtossegundos();
        let mut isolado=TransporteCandidato::novo(pa);
        let s=Sinal::Ida(Ida{upro:2,ramo:1,emissao:1});isolado.entrada(entrada,s,Instante::ZERO).unwrap();
        let mut expectativa=Vec::new();while let Some(l)=isolado.proximo().unwrap(){expectativa.extend(l);}
        let mut motor=MotorCandidato::novo(ProcessadorUstrCandidato::novo(PlanoCandidato::novo(&mapa,&links,RegraTempo::TetoGeometricoDiretoFs).unwrap()),uints).unwrap();
        motor.entrada_ustr_candidata(entrada,s,Instante::ZERO).unwrap();
        let ar=|id,at,magnitude|Arrival{id,origin:id,emission:id,branch:1,at,duration:UINT_DURACAO_CONTRIBUICAO_INICIAL.femtossegundos(),magnitude};
        let (x,y,z)=(ar(1,t,15),ar(2,t,16),ar(3,t+100,100));
        motor.chegada_uint_instrumental(42,y).unwrap();motor.chegada_uint_instrumental(42,x).unwrap();
        motor.chegada_uint_instrumental(42,z).unwrap();
        let mut rastros=Vec::new();let mut efeitos=Vec::new();let mut simultaneo=false;
        while let Some(l)=motor.proximo().unwrap(){
            if l.instante==momento{assert!(!l.ustr.is_empty()&&!l.uints.is_empty());simultaneo=true;}
            rastros.extend(l.ustr);efeitos.extend(l.uints.into_iter().map(|(_,e)|e));
        }
        assert!(simultaneo);assert_eq!(rastros,expectativa);
        // Referência isolada em ordem canônica de identidade; o motor
        // recebeu o lote [y,x] e canonizou somente o registro, sem
        // tratar a ordem das incidências simultâneas como sequência causal.
        let mut iso=Uint::nova_inicial_constitutiva(100).unwrap();
        let fim=t+UINT_REFRATARIEDADE_ABSOLUTA_INICIAL.femtossegundos();
        let fim2=fim+UINT_REFRATARIEDADE_ABSOLUTA_INICIAL.femtossegundos();
        let e=vec![iso.step(t,&[x,y]).unwrap(),iso.step(t+100,&[z]).unwrap(),iso.step(fim,&[]).unwrap(),iso.step(fim2,&[]).unwrap()];
        assert_eq!(efeitos,e);assert!(efeitos[0].fired&&!efeitos[1].fired&&efeitos[2].fired&&!efeitos[3].fired);
        println!("S130 agenda unica: traço Ustr={} eventos, Uint={} lotes; simultaneidade e efeitos integrais preservados",rastros.len(),efeitos.len());
        // S258: controle instrumental de transporte, agora com
        // metadado de origem. Cada pedido de terminal permanece
        // pendente até resolver disco/exposição/receptor. Não é
        // captação de Utrd real nem rodada oficial.
        if std::env::var_os("V21_TESTAR_TERMINAL_PENDENTE").is_some(){
            use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
            use super::super::cpro_estado_candidato::IncidenciaCpro;
            let estado=EstadoUintsCandidato::novo(&mapa,&territorio,RegraOwnership::Centro,25_000_000,1000).unwrap();
            let mut m=MotorCandidato::novo(ProcessadorUstrCandidato::novo(PlanoCandidato::novo(&mapa,&links,RegraTempo::TetoGeometricoDiretoFs).unwrap()),estado).unwrap();
            let origem=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:32,ponto:0};
            let inc=IncidenciaCpro{origem,ordinal:1,fonte:Instante::ZERO,magnitude:31};
            let s=m.sinais.registrar_incidencia(2,1,inc,RegiaoFuncional(1)).unwrap();
            m.entrada_ustr_candidata(entrada,s,Instante::ZERO).unwrap();
            let mut marca_estacao=false;
            loop{
                let l=m.proximo().unwrap().unwrap();assert!(l.uints.is_empty());
                if !l.marcas_estacoes.is_empty(){
                    assert_eq!(l.marcas_estacoes.len(),1);let x=l.marcas_estacoes[0];
                    assert_eq!((x.ustr,x.centro,x.sinal,x.marca.fonte,x.marca.chegou,x.marca.magnitude),(7,a,s,Instante::ZERO,l.instante,31));
                    assert!(!marca_estacao);marca_estacao=true;
                    let g=m.registro_estacao(7).unwrap().grupos(l.instante,crate::adam::pcrt::grupos_locais::BordaJanelaFonte::AteLimite).unwrap();
                    assert_eq!(g.len(),1);assert_eq!(g[0].marcas,vec![x.marca]);assert_eq!(g[0].local,crate::adam::pcrt::grupos_locais::Localidade::SomaUstr{id:7,voxel:a});
                    println!("S275 registro PCRT local contém exatamente a marca efetiva da estação; sem constituição");
                    println!("S259 marca de estação: origem/ramo/emissão preservados, magnitude={}, chegada_fs={}",x.marca.magnitude,x.marca.chegou.femtossegundos());
                }
                if !l.terminais_pendentes.is_empty(){
                    assert_eq!(l.terminais_pendentes,m.terminais_pendentes());
                    let tem=l.ustr.iter().filter_map(|e|e.dispersao).collect::<Vec<_>>();
                    assert_eq!(tem,l.terminais_pendentes.iter().map(|p|p.requisicao).collect::<Vec<_>>());
                    assert!(l.terminais_pendentes.iter().all(|p|p.dados.magnitude==31&&p.dados.fonte==Instante::ZERO&&p.requisicao.sinal==s));
                    let t=m.instante();let pend=m.terminais_pendentes().to_vec();
                    for _ in 0..2{assert!(matches!(m.proximo(),Err(ErroMotor::DispersaoPendente)));assert_eq!(m.instante(),t);assert_eq!(m.terminais_pendentes(),pend);}
                    assert!(marca_estacao);
                    println!("S258 pedidos terminais={} todos preservados no quantum {}, sem emissão ou receptor inventado",pend.len(),t.femtossegundos());
                    break;
                }
            }
        }

    }
}

/// S467: tags estáveis, não layout de memória da enumeração.
/// A leitura abaixo só é admissível para um checkpoint autenticado
/// no mesmo manifesto de estímulos/geometria/código. Verificar os
/// quanta dos eventos e raízes exatas; ainda não valida a associação
/// com a matéria móvel e estados de cada componente.
mod checkpoint_eventos{
    use super::*;
    use crate::{Voxel,adam::transducao::{transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva,EmissaoUtrdCandidata},origens_fisicas::RaizTransdutivaCandidata}};
    use super::super::{ustr_encaminhamento::LeitorSinal,cpro_estado_candidato::IncidenciaCpro,aproximacao_agenda_candidata::TipoMarcoAproximacao,aproximacao_tempo::{EncontroAproximacao,LugarAproximacao},upro_avanco_tempo::DirecaoLocal};
    fn origem(b:&mut Vec<u8>,o:OrigemTransdutiva){b.push(match o.utrd{UtrdAuditiva::Esquerda=>0,UtrdAuditiva::Direita=>1});b.push(o.faixa);b.extend(o.ponto.to_le_bytes());}
    fn t(b:&mut Vec<u8>,p:Instante){b.extend(p.femtossegundos().to_le_bytes());}
    fn v(b:&mut Vec<u8>,p:Voxel){for x in [p.x,p.y,p.z]{b.extend(x.to_le_bytes());}}
    fn incidencia(b:&mut Vec<u8>,i:IncidenciaCpro){origem(b,i.origem);b.extend(i.ordinal.to_le_bytes());t(b,i.fonte);b.extend(i.magnitude.to_le_bytes());}
    fn raiz(b:&mut Vec<u8>,r:RaizTransdutivaCandidata){origem(b,r.origem);v(b,r.local_cabeca);b.extend(r.indice_geometria.to_le_bytes());for x in r.bits_mm_referencia{b.extend(x.to_le_bytes());}}
    fn execucao(b:&mut Vec<u8>,e:EmissaoUtrdCandidata){origem(b,e.origem);b.extend(e.instante_bits_v18.to_le_bytes());t(b,e.instante_candidato);b.push(u8::from(e.quantizacao_necessaria));match e.cruzamento_amostral{None=>b.push(0),Some((i,f))=>{b.push(1);b.extend(i.to_le_bytes());b.extend(f.to_le_bytes());}}b.push(e.magnitude_bruta);}
    #[cfg(feature="certificacao-numerica")]
    fn cert(b:&mut Vec<u8>,e:EmissaoUtrdCertificada){origem(b,e.origem());t(b,e.instante());}
    pub(super) fn codificar(e:EventoMotor)->Vec<u8>{
        let mut b=vec![];
        match e{
            EventoMotor::Ustr(e)=>{b.push(0);b.extend(super::super::ustr_transporte_candidato::codificar_evento_ustr(e));},
            #[cfg(feature="certificacao-numerica")]
            EventoMotor::Utrd(e)=>{b.push(1);cert(&mut b,e);},
            #[cfg(feature="certificacao-numerica")]
            EventoMotor::UtrdNaRaiz(e)=>{b.push(2);cert(&mut b,e.evento());raiz(&mut b,e.raiz());},
            EventoMotor::UtrdExecucao(e)=>{b.push(3);execucao(&mut b,e.evento());raiz(&mut b,e.raiz());},
            EventoMotor::EncontroCpro(e)=>{b.push(4);b.extend(super::super::cpro_estado_candidato::codificar_encontro(&e));},
            EventoMotor::MarcoAproximacao(e)=>{b.push(5);origem(&mut b,e.origem);t(&mut b,e.instante);b.push(match e.tipo{TipoMarcoAproximacao::Inicio=>0,TipoMarcoAproximacao::Fronteira=>1});},
            EventoMotor::EncontroAproximacao(e)=>{b.push(6);incidencia(&mut b,e.incidencia);let p=e.encontro;t(&mut b,p.instante);b.extend(p.distancia_pm.to_le_bytes());b.push(match p.lugar{LugarAproximacao::DentroAproximacao=>0,LugarAproximacao::FronteiraNucleo=>1});v(&mut b,p.voxel);b.extend(p.refinamentos.to_le_bytes());},
            EventoMotor::InicioRegional(o)=>{b.push(7);origem(&mut b,o);},
            EventoMotor::FronteiraRegional=>b.push(8),
            EventoMotor::EncontroPontaRegional(e)=>{b.push(9);b.extend(e.upro.to_le_bytes());match e.plano{None=>b.push(0),Some(p)=>{b.push(1);b.extend(p.to_le_bytes());}}
                incidencia(&mut b,e.incidencia);t(&mut b,e.instante);v(&mut b,e.voxel);for d in e.direcao_material.componentes(){b.push(d as u8);}b.push(u8::from(e.disco_regional));},
            #[cfg(feature="certificacao-numerica")]
            EventoMotor::EncontroPontaCurva(e)=>{b.push(10);b.extend(e.upro.to_le_bytes());b.extend(e.peca.to_le_bytes());incidencia(&mut b,e.incidencia);t(&mut b,e.instante);t(&mut b,e.pose_em);b.extend(e.elapsed.to_le_bytes());},
            EventoMotor::ChegadaUintInstrumental{uint,entrada}=>{b.push(11);b.extend(uint.to_le_bytes());b.extend(super::super::integracao::codificar_arrival(entrada));},
            EventoMotor::PrazoUint{uint}=>{b.push(12);b.extend(uint.to_le_bytes());},
        }b
    }
    fn ler_origem(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<OrigemTransdutiva>{
        let utrd=match l.u8()?{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return None};
        let faixa=l.u8()?;let ponto=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);let o=OrigemTransdutiva{utrd,faixa,ponto};c.consultar(o).ok()?;Some(o)
    }
    fn bool_(l:&mut LeitorSinal<'_>)->Option<bool>{match l.u8()?{0=>Some(false),1=>Some(true),_=>None}}
    fn ler_v(l:&mut LeitorSinal<'_>)->Option<Voxel>{Some(Voxel::novo(l.i64()?,l.i64()?,l.i64()?))}
    fn ler_inc(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<IncidenciaCpro>{
        let i=IncidenciaCpro{origem:ler_origem(l,c)?,ordinal:l.u64()?,fonte:l.instante()?,magnitude:l.u64()?};
        (i.magnitude!=0).then_some(i)
    }
    fn ler_raiz(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<RaizTransdutivaCandidata>{
        let origem=ler_origem(l,c)?;let local_cabeca=ler_v(l)?;let indice_geometria=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);
        let mut bits_mm_referencia=[0;3];for x in &mut bits_mm_referencia{*x=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);}
        let r=RaizTransdutivaCandidata{origem,local_cabeca,indice_geometria,bits_mm_referencia};
        (r==c.consultar(origem).ok()?).then_some(r)
    }
    #[cfg(feature="certificacao-numerica")]
    fn ler_cert(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<EmissaoUtrdCertificada>{
        Some(EmissaoUtrdCertificada::de_checkpoint(ler_origem(l,c)?,l.instante()?))
    }
    pub(super) fn decodificar(d:&[u8],c:&CatalogoRaizesCandidato)->Option<EventoMotor>{
        let mut l=LeitorSinal::novo(d);let tag=l.u8()?;
        let e=match tag{
            0=>return Some(EventoMotor::Ustr(super::super::ustr_transporte_candidato::decodificar_evento_ustr(&d[1..])?)),
            #[cfg(feature="certificacao-numerica")]
            1=>EventoMotor::Utrd(ler_cert(&mut l,c)?),
            #[cfg(feature="certificacao-numerica")]
            2=>{let e=ler_cert(&mut l,c)?;let r=ler_raiz(&mut l,c)?;let v=c.localizar(e).ok()?;if v.raiz()!=r{return None;}EventoMotor::UtrdNaRaiz(v)},
            3=>{
                let origem=ler_origem(&mut l,c)?;let instante_bits_v18=l.u64()?;let instante_candidato=l.instante()?;let quantizacao_necessaria=bool_(&mut l)?;
                let cruzamento_amostral=if bool_(&mut l)?{Some((l.i64()?,l.u64()?))}else{None};let magnitude_bruta=l.u8()?;
                let q=if let Some((i,f))=cruzamento_amostral{teto_amostra_fs(i,f).ok()?}else{teto_fs(instante_bits_v18).ok()?};
                if q.instante!=instante_candidato||q.arredondado!=quantizacao_necessaria||magnitude_bruta!=1{return None;}
                let r=ler_raiz(&mut l,c)?;let e=c.localizar_execucao(EmissaoUtrdCandidata{origem,instante_bits_v18,instante_candidato,quantizacao_necessaria,cruzamento_amostral,magnitude_bruta}).ok()?;
                if e.raiz()!=r{return None;}EventoMotor::UtrdExecucao(e)
            },
            4=>{let p=super::super::cpro_estado_candidato::decodificar_encontro(&d[1..]).ok()?;c.consultar(p.incidencia.origem).ok()?;return Some(EventoMotor::EncontroCpro(p));},
            5=>{let origem=ler_origem(&mut l,c)?;let instante=l.instante()?;let tipo=match l.u8()?{0=>TipoMarcoAproximacao::Inicio,1=>TipoMarcoAproximacao::Fronteira,_=>return None};EventoMotor::MarcoAproximacao(MarcoAproximacao{origem,instante,tipo})},
            6=>{let incidencia=ler_inc(&mut l,c)?;let instante=l.instante()?;let distancia_pm=l.u64()?;let lugar=match l.u8()?{0=>LugarAproximacao::DentroAproximacao,1=>LugarAproximacao::FronteiraNucleo,_=>return None};let voxel=ler_v(&mut l)?;let refinamentos=u32::from_le_bytes(l.ler(4)?.try_into().ok()?);
                if instante<incidencia.fonte{return None;}EventoMotor::EncontroAproximacao(RegistroAproximacao{incidencia,encontro:EncontroAproximacao{instante,distancia_pm,lugar,voxel,refinamentos}})},
            7=>EventoMotor::InicioRegional(ler_origem(&mut l,c)?),
            8=>EventoMotor::FronteiraRegional,
            9=>{let upro=l.u64()?;let plano=if bool_(&mut l)?{Some(l.u64()?)}else{None};let incidencia=ler_inc(&mut l,c)?;let instante=l.instante()?;let voxel=ler_v(&mut l)?;
                let direcao_material=DirecaoLocal::nova([l.u8()? as i8,l.u8()? as i8,l.u8()? as i8]).ok()?;let disco_regional=bool_(&mut l)?;
                if instante<incidencia.fonte{return None;}EventoMotor::EncontroPontaRegional(IncidenciaNaPontaRegional{upro,plano,incidencia,instante,voxel,direcao_material,disco_regional})},
            #[cfg(feature="certificacao-numerica")]
            10=>{let upro=l.u64()?;let peca=l.u64()?;let incidencia=ler_inc(&mut l,c)?;let instante=l.instante()?;let pose_em=l.instante()?;let elapsed=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);
                if instante<incidencia.fonte||pose_em>instante{return None;}EventoMotor::EncontroPontaCurva(super::super::crescimento_regional_candidato::IncidenciaNaPontaCurva{upro,peca,incidencia,instante,pose_em,elapsed})},
            11=>{let uint=l.u64()?;return Some(EventoMotor::ChegadaUintInstrumental{uint,entrada:super::super::integracao::decodificar_arrival(&d[9..])?});},
            12=>EventoMotor::PrazoUint{uint:l.u64()?},
            _=>return None
        };
        l.fim().then_some(e)
    }
    #[cfg(test)]
    #[test]
    fn s467_checkpoint_eventos_motor(){
        use crate::tempo::agenda::ErroCheckpointAgenda;
        let c=super::super::ril_configuracao::carregar_fixture();let c=c.raizes();let o=c.iter().next().unwrap().origem;
        let t=Instante::de_femtossegundos;let n=1u128<<70;
        let i=IncidenciaCpro{origem:o,ordinal:7,fonte:t(n),magnitude:1};
        let voxel=Voxel::novo(-7,8,9);
        let qt=teto_amostra_fs(1234,0.5f64.to_bits()).unwrap();
        let e=c.localizar_execucao(EmissaoUtrdCandidata{origem:o,instante_bits_v18:0.01f64.to_bits(),instante_candidato:qt.instante,quantizacao_necessaria:qt.arredondado,cruzamento_amostral:Some((1234,0.5f64.to_bits())),magnitude_bruta:1}).unwrap();
        let mut es=vec![EventoMotor::Ustr(EventoUstr::ChegadaEstacao{ustr:17,s:Sinal::Ida(super::super::ustr_encaminhamento::Ida{upro:1,ramo:0,emissao:7})}),
            EventoMotor::UtrdExecucao(e),EventoMotor::EncontroCpro(EncontroPonta{incidencia:i,instante:t(n+7),lugar:LugarPonta::DentroCpro}),
            EventoMotor::MarcoAproximacao(MarcoAproximacao{origem:o,instante:t(n+9),tipo:TipoMarcoAproximacao::Fronteira}),
            EventoMotor::EncontroAproximacao(RegistroAproximacao{incidencia:i,encontro:EncontroAproximacao{instante:t(n+8),distancia_pm:23,lugar:LugarAproximacao::DentroAproximacao,voxel,refinamentos:2}}),
            EventoMotor::InicioRegional(o),EventoMotor::FronteiraRegional,
            EventoMotor::EncontroPontaRegional(IncidenciaNaPontaRegional{upro:42,plano:Some(15),incidencia:i,instante:t(n+10),voxel,direcao_material:DirecaoLocal::nova([-1,1,0]).unwrap(),disco_regional:true}),
            EventoMotor::ChegadaUintInstrumental{uint:7,entrada:Arrival{id:3,origin:4,emission:5,branch:6,at:n+12,duration:20,magnitude:7}},EventoMotor::PrazoUint{uint:7}];
        #[cfg(feature="certificacao-numerica")]{
            // Dados instrumentais para verificar codec, não
            // cruzamentos efetivamente certificados por cálculo.
            let e=EmissaoUtrdCertificada::de_checkpoint(o,t(n+1));
            es.push(EventoMotor::Utrd(e));es.push(EventoMotor::UtrdNaRaiz(c.localizar(e).unwrap()));
            es.push(EventoMotor::EncontroPontaCurva(super::super::crescimento_regional_candidato::IncidenciaNaPontaCurva{upro:42,peca:5,incidencia:i,instante:t(n+100),pose_em:t(n+50),elapsed:18}));
        }
        for &e in &es{let b=codificar(e);assert_eq!(decodificar(&b,c),Some(e));for j in 0..b.len(){assert!(decodificar(&b[..j],c).is_none());}let mut p=b;p.push(0);assert!(decodificar(&p,c).is_none());}
        let mut a=Agenda::nova();for &e in &es{a.agendar(t(n+1000),e).unwrap();}
        let enc=|e:&EventoMotor|Ok(codificar(*e));let dec=|b:&[u8]|decodificar(b,c).ok_or(ErroCheckpointAgenda::Evento);
        let b=a.checkpoint(1<<20,100,enc).unwrap();
        let mut r=Agenda::restaurar(&b,1<<20,100,dec).unwrap();let lote=r.abrir_proximo().unwrap().unwrap();
        assert_eq!(lote.eventos,es);r.fechar().unwrap();
        assert_eq!(r.proximo(),None);
        println!("S467 {} variantes EventoMotor preservadas no codec e na agenda; insumos sintéticos, não execução física",es.len());
    }
}

#[cfg(feature="certificacao-numerica")]
mod checkpoint_gate{
    use super::*;
    use crate::adam::pcrt::{intervalo_causal::{BaseTemporal,TempoDependente,IntervaloInstante,checkpoint_intervalos::{put_t,get_t,put_l,get_l}},busca_constitutiva::InsumosProcuraDependente};
    use super::super::{ustr_encaminhamento::{LeitorSinal,codificar_sinal},ustr_onda_trilhos::OndaDependenteCandidata,ril_configuracao::ConfiguracaoRilCandidata,ril_campo::EscalasRil};
    fn n(b:&mut Vec<u8>,x:u64){b.extend(x.to_le_bytes());}
    fn ti(b:&mut Vec<u8>,t:Instante){b.extend(t.femtossegundos().to_le_bytes());}
    fn dur(b:&mut Vec<u8>,d:crate::Duracao){b.extend(d.femtossegundos().to_le_bytes());}
    fn gd(l:&mut LeitorSinal<'_>)->Option<crate::Duracao>{Some(crate::Duracao::de_femtossegundos(u128::from_le_bytes(l.ler(16)?.try_into().ok()?)))}
    fn quant(l:&mut LeitorSinal<'_>,max:u64)->Option<u64>{let v=l.u64()?;(v<=max).then_some(v)}
    fn opt<T>(b:&mut Vec<u8>,v:Option<T>,write:impl FnOnce(&mut Vec<u8>,T)->Option<()>)->Option<()>{match v{None=>b.push(0),Some(v)=>{b.push(1);write(b,v)?;}}Some(())}
    fn read_opt<T>(l:&mut LeitorSinal<'_>,read:impl FnOnce(&mut LeitorSinal<'_>)->Option<T>)->Option<Option<T>>{match l.u8()?{0=>Some(None),1=>Some(Some(read(l)?)),_=>None}}
    fn term(b:&mut Vec<u8>,e:TerminalIntervalarPendente){n(b,e.fonte.ustr);b.push(e.fonte.prolongamento);codificar_sinal(b,e.sinal);put_t(b,e.tempo);put_l(b,e.limites);}
    fn get_term(l:&mut LeitorSinal<'_>)->Option<TerminalIntervalarPendente>{
        let fonte=PontaRef{ustr:l.u64()?,prolongamento:l.u8()?};if fonte.prolongamento>=14{return None;}
        Some(TerminalIntervalarPendente{fonte,sinal:l.sinal()?,tempo:get_t(l)?,limites:get_l(l)?})
    }
    fn termos(b:&mut Vec<u8>,v:&[TerminalIntervalarPendente],max:usize)->Option<()>{
        n(b,v.len()as u64);for &e in v{term(b,e);if b.len()>max{return None;}}Some(())
    }
    fn gt(l:&mut LeitorSinal<'_>,max:u64)->Option<Vec<TerminalIntervalarPendente>>{let mut r=vec![];for _ in 0..quant(l,max)?{r.push(get_term(l)?);}Some(r)}
    fn plano(b:&mut Vec<u8>,p:&PlanoPrefixoTerminalGate,max:usize)->Option<()>{
        ti(b,p.instante);ti(b,p.horizonte);n(b,p.entradas.len()as u64);
        for (&s,&(base,u)) in &p.entradas{codificar_sinal(b,s);n(b,base.0);n(b,u);if b.len()>max{return None;}}
        n(b,p.mapas.len()as u64);for (&u,m) in &p.mapas{n(b,u);n(b,m.len()as u64);for (&v,&d) in m{n(b,v);b.extend(d.to_le_bytes());if b.len()>max{return None;}}}
        n(b,p.alvos_ril.len()as u64);for &u in &p.alvos_ril{n(b,u);}termos(b,&p.primeiros,max)
    }
    fn get_plano(l:&mut LeitorSinal<'_>,max:u64)->Option<PlanoPrefixoTerminalGate>{
        let instante=l.instante()?;let horizonte=l.instante()?;if instante>horizonte{return None;}
        let mut entradas=BTreeMap::new();for _ in 0..quant(l,max)?{let s=l.sinal()?;let b=BaseTemporal(l.u64()?);let u=l.u64()?;if entradas.insert(s,(b,u)).is_some(){return None;}}
        let mut mapas=BTreeMap::new();for _ in 0..quant(l,max)?{let u=l.u64()?;let mut m=BTreeMap::new();for _ in 0..quant(l,max)?{let v=l.u64()?;let d=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);if m.insert(v,d).is_some(){return None;}}if mapas.insert(u,m).is_some(){return None;}}
        let mut alvos_ril=std::collections::BTreeSet::new();for _ in 0..quant(l,max)?{if !alvos_ril.insert(l.u64()?){return None;}}
        Some(PlanoPrefixoTerminalGate{instante,horizonte,entradas,ordenado:PlanoPrefixoTerminalGate::ordenar(&mapas),mapas,alvos_ril,primeiros:gt(l,max)?})
    }
    struct GateGuardado{
        gate:Option<GateRilLocal>,prefixo:Option<ResumoPrefixoGate>,plano:Option<PlanoPrefixoTerminalGate>,coorte:Option<PlanoPrefixoTerminalGate>,
        corte_terminal:Option<TempoDependente>,corte_janela:Option<TempoDependente>,primeiros:Vec<TerminalIntervalarPendente>,
        janelas:BTreeMap<(u64,Sinal),CotaRespostaPartida>,vencidas:BTreeMap<(u64,Sinal),TempoDependente>,cache:BTreeMap<u64,(usize,crate::Duracao,crate::Duracao)>,
        instante_exato:Option<Instante>,demanda:Option<InsumosProcuraDependente>,abreviados:BTreeMap<(Sinal,u64),u16>,bases:Vec<BaseTemporal>,
    }
    impl MotorCandidato<'_>{
        pub(crate) fn checkpoint_gate_intervalar(&self,max:usize)->Option<Vec<u8>>{
            self.checkpoint_gate_formato(max,false)
        }
        pub(super) fn checkpoint_gate_formato(&self,max:usize,compacto:bool)->Option<Vec<u8>>{
            let mut b=if compacto{b"V21GAT02".to_vec()}else{b"V21GAT01".to_vec()};
            opt(&mut b,self.gate_ril.as_ref(),|b,g|{
                n(b,g.decisoes.len()as u64);
                if compacto{
                    // S585: só referenciar o inventário de chaves se
                    // ele for exatamente igual ao do gate. Cada bit é
                    // uma decisão real explícita, inclusive falsas.
                    let iguais=self.onda_intervalar.as_ref().is_some_and(|o|{
                        let it=o.chaves_visitas_confirmadas();
                        it.len()==g.decisoes.len()&&it.into_iter().all(|(s,u)|g.decisoes.contains_key(&(u,s)))
                    });
                    b.push(u8::from(iguais));
                    if iguais{
                        let o=self.onda_intervalar.as_ref()?;let mut bits=0u8;
                        for (i,(s,u)) in o.chaves_visitas_confirmadas().enumerate(){
                            if *g.decisoes.get(&(u,s))?{bits|=1u8<<(i%8);}
                            if i%8==7{b.push(bits);bits=0;}
                        }
                        if g.decisoes.len()%8!=0{b.push(bits);}
                        return (b.len()<=max).then_some(());
                    }
                }
                for (&(u,s),&d) in &g.decisoes{n(b,u);codificar_sinal(b,s);b.push(u8::from(d));if b.len()>max{return None;}}Some(())
            })?;
            opt(&mut b,self.prefixo_gate,|b,p|{put_t(b,p.corte);n(b,p.mediadora);codificar_sinal(b,p.gatilho);ti(b,p.limite);for x in [p.visitas,p.terminais_abreviados,p.redundantes,p.pendentes_originais_preservados]{n(b,x as u64);}Some(())})?;
            for p in [&self.plano_prefixo_terminal,&self.plano_coorte_estatica]{opt(&mut b,p.as_ref(),|b,p|plano(b,p,max))?;}
            for t in [self.corte_prefixo_terminal,self.corte_prefixo_janela]{opt(&mut b,t,|b,t|{put_t(b,t);Some(())})?;}
            termos(&mut b,&self.primeiros_terminais_gate,max)?;
            n(&mut b,self.janelas_resposta_gate.len()as u64);for (&(u,s),j) in &self.janelas_resposta_gate{
                n(&mut b,u);codificar_sinal(&mut b,s);n(&mut b,j.captadoras as u64);put_t(&mut b,j.fim_ida);dur(&mut b,j.retorno);put_t(&mut b,j.fim_resposta);put_l(&mut b,j.limites);if b.len()>max{return None;}
            }
            n(&mut b,self.janelas_vencidas_sem_resposta.len()as u64);for (&(u,s),&t) in &self.janelas_vencidas_sem_resposta{n(&mut b,u);codificar_sinal(&mut b,s);put_t(&mut b,t);}
            n(&mut b,self.cache_geometria_resposta.len()as u64);for (&u,&(c,a,z)) in &self.cache_geometria_resposta{n(&mut b,u);n(&mut b,c as u64);dur(&mut b,a);dur(&mut b,z);}
            opt(&mut b,self.instante_exato_janelas,|b,t|{ti(b,t);Some(())})?;
            opt(&mut b,self.demanda_prefixo_gate.as_ref(),|b,d|{let p=d.checkpoint(max)?;n(b,p.len()as u64);b.extend(p);Some(())})?;
            n(&mut b,self.terminais_gate_abreviados.len()as u64);for (&(s,u),&bits) in &self.terminais_gate_abreviados{codificar_sinal(&mut b,s);n(&mut b,u);b.extend(bits.to_le_bytes());}
            n(&mut b,self.bases_gate_refino.len()as u64);for &a in &self.bases_gate_refino{n(&mut b,a.0);}
            (b.len()<=max).then_some(b)
        }
        /// Onda, catálogo de sinais e plano material precisam estar
        /// restaurados antes deste bloco. Nenhuma janela é rearmada.
        pub(crate) fn restaurar_gate_intervalar(&mut self,d:&[u8],c:&ConfiguracaoRilCandidata,esc:&EscalasRil,max:usize,max_n:u64)->Option<()>{
            if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);let tag=l.ler(8)?;let compacto=tag==b"V21GAT02";if !compacto&&tag!=b"V21GAT01"{return None;}
            let onda=self.onda_intervalar.as_ref();let geom=self.ustrs.plano_regional()?;
            let s_val=|s|self.sinais.dados(s).is_some();let u_val=|u|geom.existe(u);
            let rel=|t:TempoDependente|onda?.limites(t).ok();
            let lim=|t:TempoDependente,i:IntervaloInstante|rel(t).is_some_and(|v|v.minimo>=i.minimo&&v.maximo<=i.maximo);
            let term_ok=|e:&TerminalIntervalarPendente|u_val(e.fonte.ustr)&&s_val(e.sinal)&&lim(e.tempo,e.limites);
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: decisoes");}
            let gate=read_opt(&mut l,|l|{let mut g=GateRilLocal::novo(c,esc);let n=quant(l,max_n)?;
                let modo=if compacto{l.u8()?}else{0};
                if modo==1{
                    let o=onda?;let it=o.chaves_visitas_confirmadas();
                    if it.len()as u64!=n{return None;}
                    let bytes=l.ler(usize::try_from(n.checked_add(7)?/8).ok()?)?;
                    if n%8!=0&&bytes.last().is_none_or(|x|x>>(n%8)!=0){return None;}
                    for (i,(s,u)) in it.enumerate(){
                        let d=bytes[i/8]&(1u8<<(i%8))!=0;
                        if !u_val(u)||!s_val(s)||g.decisoes.insert((u,s),d).is_some(){return None;}
                    }
                }else if modo==0{
                    for _ in 0..n{
                        let u=l.u64()?;let s=l.sinal()?;let d=match l.u8()?{0=>false,1=>true,_=>return None};
                        if !u_val(u)||!s_val(s)||g.decisoes.insert((u,s),d).is_some(){return None;}
                    }
                }else{return None;}Some(g)
            })?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: prefixo");}
            let prefixo=read_opt(&mut l,|l|{let corte=get_t(l)?;let mediadora=l.u64()?;let gatilho=l.sinal()?;let limite=l.instante()?;
                let p=ResumoPrefixoGate{corte,mediadora,gatilho,limite,visitas:usize::try_from(l.u64()?).ok()?,terminais_abreviados:usize::try_from(l.u64()?).ok()?,redundantes:usize::try_from(l.u64()?).ok()?,pendentes_originais_preservados:usize::try_from(l.u64()?).ok()?};
                // limite é o máximo histórico das VISITAS anteriores, não o máximo do corte de elegibilidade.
                if !u_val(mediadora)||!s_val(gatilho){return None;}rel(corte)?;Some(p)})?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: planos");}
            let plano=read_opt(&mut l,|l|get_plano(l,max_n))?;let coorte=read_opt(&mut l,|l|get_plano(l,max_n))?;
            for p in [&plano,&coorte].into_iter().flatten(){
                if p.entradas.iter().any(|(&s,&(b,u))|!s_val(s)||!u_val(u)||rel(TempoDependente{base:b,atraso:crate::Duracao::de_femtossegundos(0)}).is_none())||
                    p.mapas.iter().any(|(&u,m)|!u_val(u)||m.keys().any(|&v|!u_val(v)))||p.alvos_ril.iter().any(|&u|!u_val(u))||p.primeiros.iter().any(|e|!term_ok(e)){return None;}
            }
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: cortes");}
            let ct=read_opt(&mut l,get_t)?;let cj=read_opt(&mut l,get_t)?;for t in [ct,cj].into_iter().flatten(){rel(t)?;}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: terminais");}
            let primeiros=gt(&mut l,max_n)?;if primeiros.iter().any(|e|!term_ok(e)){return None;}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: janelas");}
            let mut janelas=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{
                let u=l.u64()?;let s=l.sinal()?;let captadoras=usize::try_from(l.u64()?).ok()?;let fim_ida=get_t(&mut l)?;let retorno=gd(&mut l)?;let fim_resposta=get_t(&mut l)?;let limites=get_l(&mut l)?;
                if !u_val(u)||!s_val(s)||fim_ida.somar(retorno).ok()?!=fim_resposta||!lim(fim_resposta,limites)||janelas.insert((u,s),CotaRespostaPartida{captadoras,fim_ida,retorno,fim_resposta,limites}).is_some(){return None;}
            }
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: vencidas");}
            let mut vencidas=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let u=l.u64()?;let s=l.sinal()?;let t=get_t(&mut l)?;if janelas.get(&(u,s))?.fim_resposta!=t||vencidas.insert((u,s),t).is_some(){return None;}}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: cache");}
            let mut cache=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let u=l.u64()?;let v=(usize::try_from(l.u64()?).ok()?,gd(&mut l)?,gd(&mut l)?);if !u_val(u)||cache.insert(u,v).is_some(){return None;}}
            let instante_exato=read_opt(&mut l,|l|l.instante())?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: demanda");}
            let demanda=read_opt(&mut l,|l|{let n=usize::try_from(l.u64()?).ok()?;if n>max{return None;}InsumosProcuraDependente::restaurar_checkpoint(l.ler(n)?,onda?.relogios_para_prova(),c.raizes(),max,max_n)})?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: mascaras");}
            let mut abreviados=BTreeMap::new();for _ in 0..quant(&mut l,max_n)?{let s=l.sinal()?;let u=l.u64()?;let bits=u16::from_le_bytes(l.ler(2)?.try_into().ok()?);if !u_val(u)||!s_val(s)||bits>>14!=0||abreviados.insert((s,u),bits).is_some(){return None;}}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S505 gate: bases");}
            let mut bases=vec![];for _ in 0..quant(&mut l,max_n)?{let b=BaseTemporal(l.u64()?);rel(TempoDependente{base:b,atraso:crate::Duracao::de_femtossegundos(0)})?;bases.push(b);}
            if !l.fim(){return None;}
            let z=GateGuardado{gate,prefixo,plano,coorte,corte_terminal:ct,corte_janela:cj,primeiros,janelas,vencidas,cache,instante_exato,demanda,abreviados,bases};
            self.gate_ril=z.gate;self.prefixo_gate=z.prefixo;self.plano_prefixo_terminal=z.plano;self.plano_coorte_estatica=z.coorte;
            self.corte_prefixo_terminal=z.corte_terminal;self.corte_prefixo_janela=z.corte_janela;self.primeiros_terminais_gate=z.primeiros;
            self.janelas_resposta_gate=z.janelas;self.janelas_vencidas_sem_resposta=z.vencidas;self.cache_geometria_resposta=z.cache;
            self.instante_exato_janelas=z.instante_exato;self.demanda_prefixo_gate=z.demanda;self.terminais_gate_abreviados=z.abreviados;self.bases_gate_refino=z.bases;
            Some(())
        }
    }
    #[test]
    fn s493_checkpoint_gate(){
        if std::env::var_os("V21_CHECKPOINT_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,ustr_transporte_candidato::RegraTempo,cpro_estado_candidato::IncidenciaCpro};
        let path=std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=super::super::ril_configuracao::carregar_fixture();let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap(),RegraTempo::TetoGeometricoDiretoFs);
        let mut m=MotorCandidato::novo(ProcessadorUstrCandidato::novo_regional(p),EstadoUintsCandidato::novo_regional()).unwrap();
        let t=Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;let u=240057;
        let base=BaseTemporal(0);let li=IntervaloInstante::novo(t(100),t(150)).unwrap();let ta=TempoDependente{base,atraso:dt(0)};
        let sig=m.sinais.registrar_incidencia(5,0,IncidenciaCpro{origem:c.raizes().iter().next().unwrap().origem,ordinal:7,fonte:t(1),magnitude:1},RegiaoFuncional(1)).unwrap();
        let mut onda=OndaDependenteCandidata::nova();onda.entrada(base,li,u,sig).unwrap();m.onda_intervalar=Some(onda);
        let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();let max=1<<20;
        let produzir=std::env::var("V21_CHECKPOINT_MODO").unwrap()=="produzir";
        if produzir{
            let mut g=GateRilLocal::novo(&c,&esc);g.decisoes.insert((u,sig),true);m.gate_ril=Some(g);
            let fim_ida=ta.somar(dt(100)).unwrap();let fim_resposta=fim_ida.somar(dt(7)).unwrap();let limites=m.onda_intervalar.as_ref().unwrap().limites(fim_resposta).unwrap();
            m.janelas_resposta_gate.insert((u,sig),CotaRespostaPartida{captadoras:2,fim_ida,retorno:dt(7),fim_resposta,limites});
            m.janelas_vencidas_sem_resposta.insert((u,sig),fim_resposta);m.corte_prefixo_janela=Some(fim_resposta);m.bases_gate_refino.push(base);
            let d=m.checkpoint_gate_intervalar(max).unwrap();std::fs::write(dir.join("agenda.bin"),d).unwrap();println!("S493 referência gate e janela resolvida, controle instrumental");
        }else{
            let d=std::fs::read(dir.join("agenda.bin")).unwrap();assert!(m.restaurar_gate_intervalar(&d[..d.len()-1],&c,&esc,max,1000).is_none());assert!(m.gate_ril.is_none());
            m.restaurar_gate_intervalar(&d,&c,&esc,max,1000).unwrap();assert_eq!(m.checkpoint_gate_intervalar(max).unwrap(),d);
            assert_eq!(m.gate_ril.as_ref().unwrap().autoriza(u,sig),Ok(true));assert_eq!(m.janelas_vencidas_sem_resposta.len(),1);
            assert_eq!(m.janelas_resposta_gate[&(u,sig)].fim_resposta,m.corte_prefixo_janela.unwrap());
            println!("S493 retomada gate, autorização e janela vencida intactas");
        }
    }
}

#[cfg(feature="certificacao-numerica")]
pub(crate) mod checkpoint_motor_composto{
    use super::*;
    use super::super::{ustr_encaminhamento::{LeitorSinal,codificar_sinal},ustr_onda_trilhos::OndaDependenteCandidata,
        ustr_morfologia::{FormaUstr,Extremidade},ustr_dispersao::RequisicaoDispersao,ril_configuracao::ConfiguracaoRilCandidata,ril_campo::EscalasRil,
        upro_distal_ril::TemposCproCompleta,ustr_volume_uint::RegistroBrotamentoMaterial};
    use crate::adam::{pcrt::{intervalo_causal::{BaseTemporal,TempoDependente,IntervaloInstante,MarcaIntervalar,checkpoint_intervalos::{put_t,get_t,put_l,get_l,put_m,get_m}},grupos_locais::RegistroPcrtLocal,dispersao::FaceMaterial},transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
    use crate::{Voxel,tempo::agenda::ErroCheckpointAgenda};
    fn n(b:&mut Vec<u8>,x:u64){b.extend(x.to_le_bytes());}
    fn t(b:&mut Vec<u8>,x:Instante){b.extend(x.femtossegundos().to_le_bytes());}
    fn v(b:&mut Vec<u8>,p:Voxel){for x in [p.x,p.y,p.z]{b.extend(x.to_le_bytes());}}
    fn gv(l:&mut LeitorSinal<'_>)->Option<Voxel>{Some(Voxel::novo(l.i64()?,l.i64()?,l.i64()?))}
    fn quant(l:&mut LeitorSinal<'_>,max:u64)->Option<u64>{let x=l.u64()?;(x<=max).then_some(x)}
    fn bool_l(l:&mut LeitorSinal<'_>)->Option<bool>{match l.u8()?{0=>Some(false),1=>Some(true),_=>None}}
    fn blob(b:&mut Vec<u8>,z:&[u8],max:usize)->Option<()>{if b.len().checked_add(8)?.checked_add(z.len())?>max{return None;}n(b,z.len()as u64);b.extend(z);Some(())}
    fn gb<'a>(l:&mut LeitorSinal<'a>,max:usize)->Option<&'a[u8]>{let k=usize::try_from(l.u64()?).ok()?;if k>max{return None;}l.ler(k)}
    fn opt<T>(b:&mut Vec<u8>,z:Option<T>,f:impl FnOnce(&mut Vec<u8>,T)->Option<()>)->Option<()>{b.push(u8::from(z.is_some()));if let Some(x)=z{f(b,x)?;}Some(())}
    fn go<T>(l:&mut LeitorSinal<'_>,f:impl FnOnce(&mut LeitorSinal<'_>)->Option<T>)->Option<Option<T>>{if bool_l(l)?{Some(Some(f(l)?))}else{Some(None)}}
    fn origem(b:&mut Vec<u8>,o:OrigemTransdutiva){b.push(match o.utrd{UtrdAuditiva::Esquerda=>0,UtrdAuditiva::Direita=>1});b.push(o.faixa);b.extend(o.ponto.to_le_bytes());}
    fn gorigem(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato)->Option<OrigemTransdutiva>{let utrd=match l.u8()?{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return None};let o=OrigemTransdutiva{utrd,faixa:l.u8()?,ponto:u32::from_le_bytes(l.ler(4)?.try_into().ok()?)};c.consultar(o).ok()?;Some(o)}
    fn ponta(b:&mut Vec<u8>,p:PontaRef){n(b,p.ustr);b.push(p.prolongamento);}
    fn gp(l:&mut LeitorSinal<'_>)->Option<PontaRef>{let p=PontaRef{ustr:l.u64()?,prolongamento:l.u8()?};(p.prolongamento<14).then_some(p)}
    fn term_dep(b:&mut Vec<u8>,p:TerminalIntervalarPendente){ponta(b,p.fonte);codificar_sinal(b,p.sinal);put_t(b,p.tempo);put_l(b,p.limites);}
    fn gd(l:&mut LeitorSinal<'_>)->Option<TerminalIntervalarPendente>{Some(TerminalIntervalarPendente{fonte:gp(l)?,sinal:l.sinal()?,tempo:get_t(l)?,limites:get_l(l)?})}
    fn term_exato(b:&mut Vec<u8>,p:TerminalPendente,c:&CatalogoSinais)->Option<()>{
        let x=p.requisicao;if c.dados(x.sinal)!=Some(p.dados){return None;}ponta(b,x.fonte);codificar_sinal(b,x.sinal);t(b,x.instante);v(b,x.centro_soma);
        match x.geometria_terminal{Extremidade::Livre{ponta}=>{b.push(0);v(b,ponta);},Extremidade::ContatoCandidato{vizinho}=>{b.push(1);v(b,vizinho);}}v(b,x.voxel_referencia);Some(())
    }
    fn ge(l:&mut LeitorSinal<'_>,c:&CatalogoSinais)->Option<TerminalPendente>{
        let fonte=gp(l)?;let sinal=l.sinal()?;let instante=l.instante()?;let centro_soma=gv(l)?;
        let geometria_terminal=match l.u8()?{0=>Extremidade::Livre{ponta:gv(l)?},1=>Extremidade::ContatoCandidato{vizinho:gv(l)?},_=>return None};
        let requisicao=RequisicaoDispersao{fonte,sinal,instante,centro_soma,geometria_terminal,voxel_referencia:gv(l)?};
        Some(TerminalPendente{requisicao,dados:c.dados(sinal)?})
    }
    fn em(b:&mut Vec<u8>,p:&EmissaoDiscoUstrDependente,c:&CatalogoSinais,max:usize)->Option<()>{
        if c.dados(p.pedido.sinal)!=Some(p.dados){return None;}term_dep(b,p.pedido);blob(b,p.forma.registro().as_bytes(),max)?;
        v(b,p.testemunho.corpo);v(b,p.testemunho.exterior);put_t(b,p.fim_disponibilidade);Some(())
    }
    fn gem(l:&mut LeitorSinal<'_>,c:&CatalogoSinais,max:usize)->Option<EmissaoDiscoUstrDependente>{
        let pedido=gd(l)?;let forma=FormaUstr::ler(std::str::from_utf8(gb(l,max)?).ok()?).ok()?;
        let testemunho=FaceMaterial::nova(gv(l)?,gv(l)?).ok()?;let fim_disponibilidade=get_t(l)?;
        if pedido.tempo.somar(crate::adam::pcrt::dispersao::DISPONIBILIDADE).ok()?!=fim_disponibilidade{return None;}
        Some(EmissaoDiscoUstrDependente{pedido,dados:c.dados(pedido.sinal)?,forma,testemunho,fim_disponibilidade})
    }


    use super::super::{captacao_disco_ril::{ReceptorPotencial,RecepcaoInicialComLimite,PesquisaCaptacaoCurva,BuscaReceptor},ustr_captacao_material::{SuperficieUstr,certificar},malha_snapshot_indice::MalhaRegionalIndexada,upro_avanco_tempo::DirecaoLocal};
    use crate::adam::pcrt::dispersao::PacotePlasticidade;
    fn face(b:&mut Vec<u8>,f:FaceMaterial){v(b,f.corpo);v(b,f.exterior);}
    fn gf(l:&mut LeitorSinal<'_>)->Option<FaceMaterial>{FaceMaterial::nova(gv(l)?,gv(l)?).ok()}
    fn pacote(b:&mut Vec<u8>,p:PacoteDiscoUpro){codificar_sinal(b,p.sinal.into());t(b,p.marca_fonte);t(b,p.liberado);n(b,p.magnitude);v(b,p.disco.centro);for d in p.disco.normal.componentes(){b.push(d as u8);}b.extend(p.disco.raio2_pm2.to_le_bytes());}
    fn gpack(l:&mut LeitorSinal<'_>)->Option<PacoteDiscoUpro>{
        let s=l.sinal()?;let fonte=l.instante()?;let liberado=l.instante()?;let magnitude=l.u64()?;let centro=gv(l)?;
        let normal=DirecaoLocal::nova([l.u8()? as i8,l.u8()? as i8,l.u8()? as i8]).ok()?;
        let raio2_pm2=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);if raio2_pm2==0{return None;}
        let disco=DiscoTerminal{centro,normal,raio2_pm2};disco.caixa_exterior().ok()?;
        PacoteDiscoUpro::novo(s.into(),fonte,liberado,magnitude,disco).ok()
    }
    fn rpot(b:&mut Vec<u8>,r:ReceptorPotencial){
        n(b,r.ustr);let p=r.recepcao.pacote;codificar_sinal(b,p.sinal.into());t(b,p.marca_fonte);t(b,p.liberado);n(b,p.magnitude);face(b,p.face);face(b,r.recepcao.receptor);t(b,r.recepcao.quantum_caracteristico);b.extend(r.recepcao.distancia2_pm.to_le_bytes());
        match r.caminho.parte{SuperficieUstr::Soma=>b.push(0),SuperficieUstr::Prolongamento(id)=>{b.push(1);b.push(id);}}v(b,r.caminho.receptor);v(b,r.caminho.soma);b.extend(r.caminho.distancia.quadrado_pm2().to_le_bytes());b.extend(r.caminho.atraso.femtossegundos().to_le_bytes());n(b,r.caminho.caixas_certificadas);
        t(b,r.soma_em);b.push(u8::from(r.fonte_minima_provada));
    }
    fn grpot(l:&mut LeitorSinal<'_>,malha:&MalhaRegionalIndexada,cat:&CatalogoSinais)->Option<ReceptorPotencial>{
        let ustr=l.u64()?;let sinal=l.sinal()?;let fonte=l.instante()?;let liberado=l.instante()?;let magnitude=l.u64()?;
        let d=cat.dados(sinal)?;if (fonte,magnitude)!=(d.fonte,d.magnitude){return None;}
        let pacote=PacotePlasticidade::novo(sinal.into(),fonte,liberado,magnitude,gf(l)?).ok()?;
        let receptor=gf(l)?;let q=l.instante()?;let distancia2_pm=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);
        let recepcao=pacote.propor_recepcao(receptor).ok()??;if (recepcao.quantum_caracteristico,recepcao.distancia2_pm)!=(q,distancia2_pm){return None;}
        let parte=match l.u8()?{0=>SuperficieUstr::Soma,1=>{let id=l.u8()?;if id>=14{return None;}SuperficieUstr::Prolongamento(id)},_=>return None};
        let rp=gv(l)?;let soma=gv(l)?;let distancia=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let atraso=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let caixas=l.u64()?;
        if rp!=receptor.corpo{return None;}
        // Revalidar somente o certificado histórico de caminho
        // interno contra a forma ORIGINAL referenciada pelo
        // snapshot. Isto NÃO admite uma captação nova.
        let f=malha.snapshot().forma(ustr).ok()?;let caminho=certificar(&f,rp,parte).ok()?;
        if caminho.soma!=soma||caminho.distancia.quadrado_pm2()!=distancia||caminho.atraso.femtossegundos()!=atraso||caminho.caixas_certificadas!=caixas{return None;}
        let soma_em=l.instante()?;let fonte_minima_provada=bool_l(l)?;if q.somar(caminho.atraso)?!=soma_em{return None;}
        Some(ReceptorPotencial{ustr,recepcao,caminho,soma_em,fonte_minima_provada})
    }
    fn rlim(b:&mut Vec<u8>,r:RecepcaoInicialComLimite){n(b,r.ustr);put_l(b,r.soma);rpot(b,r.testemunho);}
    fn grlim(l:&mut LeitorSinal<'_>,malha:&MalhaRegionalIndexada,cat:&CatalogoSinais)->Option<RecepcaoInicialComLimite>{
        let ustr=l.u64()?;let soma=get_l(l)?;let testemunho=grpot(l,malha,cat)?;
        if ustr!=testemunho.ustr||soma.maximo!=testemunho.soma_em{return None;}Some(RecepcaoInicialComLimite{ustr,soma,testemunho})
    }
    fn spcurvo(b:&mut Vec<u8>,p:SppCurvoPendente,max:usize)->Option<()>{codificar_sinal(b,p.sinal);blob(b,&checkpoint_eventos::codificar(EventoMotor::EncontroPontaCurva(p.encontro)),max)}
    fn gsp(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato,max:usize)->Option<SppCurvoPendente>{
        let sinal=l.sinal()?;let EventoMotor::EncontroPontaCurva(encontro)=checkpoint_eventos::decodificar(gb(l,max)?,c)? else{return None;};Some(SppCurvoPendente{sinal,encontro})
    }
    fn spr(b:&mut Vec<u8>,p:SppRegionalObservado,max:usize)->Option<()>{
        codificar_sinal(b,p.sinal);blob(b,&checkpoint_eventos::codificar(EventoMotor::EncontroPontaRegional(p.encontro)),max)?;
        opt(b,p.disco,|b,p|{pacote(b,p);Some(())})?;b.push(u8::from(p.sem_receptor_potencial));Some(())
    }
    fn gspr(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato,max:usize)->Option<SppRegionalObservado>{
        let sinal=l.sinal()?;let EventoMotor::EncontroPontaRegional(encontro)=checkpoint_eventos::decodificar(gb(l,max)?,c)?else{return None;};
        let disco=go(l,gpack)?;if disco.is_some_and(|p|Sinal::from(p.sinal)!=sinal){return None;}Some(SppRegionalObservado{encontro,sinal,disco,sem_receptor_potencial:bool_l(l)?})
    }
    fn pesquisa(b:&mut Vec<u8>,q:&PesquisaCaptacaoCurva,max:usize)->Option<()>{
        let(sp,caixas,fonte,semente,buscas)=q.partes_checkpoint();spcurvo(b,sp,max)?;n(b,caixas);n(b,fonte);
        n(b,semente.len()as u64);for (u,fs) in semente{n(b,*u);n(b,fs.len()as u64);for &f in fs{face(b,f);if b.len()>max{return None;}}}
        n(b,buscas.len()as u64);for &(u,x) in buscas{n(b,u);opt(b,x.melhor,|b,r|{rpot(b,r);Some(())})?;b.push(u8::from(x.provada));n(b,x.caixas);opt(b,x.menor_pendente,|b,x|{t(b,x);Some(())})?;if b.len()>max{return None;}}Some(())
    }
    fn gpesquisa(l:&mut LeitorSinal<'_>,c:&CatalogoRaizesCandidato,malha:&MalhaRegionalIndexada,cat:&CatalogoSinais,max:usize,max_n:u64)->Option<PesquisaCaptacaoCurva>{
        let sp=gsp(l,c,max)?;cat.dados(sp.sinal)?;let caixas=l.u64()?;let fonte=l.u64()?;let mut sementes=vec![];
        for _ in 0..quant(l,max_n)?{let u=l.u64()?;malha.snapshot().centro(u)?;let mut fs=vec![];for _ in 0..quant(l,max_n)?{fs.push(gf(l)?);}sementes.push((u,fs));}
        let mut buscas=vec![];for _ in 0..quant(l,max_n)?{let u=l.u64()?;malha.snapshot().centro(u)?;let melhor=go(l,|l|grpot(l,malha,cat))?;
            if melhor.is_some_and(|x|x.ustr!=u){return None;}let x=BuscaReceptor{melhor,provada:bool_l(l)?,caixas:l.u64()?,menor_pendente:go(l,|l|l.instante())?};buscas.push((u,x));}
        Some(PesquisaCaptacaoCurva::de_checkpoint(sp,caixas,fonte,sementes,buscas))
    }

    impl<'a> MotorCandidato<'a>{
        /// S496: composição versionada dos mecanismos já
        /// testados. Falha fechada em estados de pesquisa ainda
        /// sem codec, em vez de apagar material/eventos ao salvar.
        pub(crate) fn checkpoint_motor(&self,cfg:[u8;32],max:usize,max_n:u64)->Option<Vec<u8>>{
            self.checkpoint_motor_formato(cfg,max,max_n,false)
        }
        fn checkpoint_motor_formato(&self,cfg:[u8;32],max:usize,max_n:u64,compacto:bool)->Option<Vec<u8>>{
            self.checkpoint_motor_codec(cfg,max,max_n,if compacto{10}else{9})
        }
        fn checkpoint_motor_codec(&self,cfg:[u8;32],max:usize,max_n:u64,codec:u8)->Option<Vec<u8>>{
            let compacto=codec>=10;
            if self.aproximacao.is_some(){return None;} // contrato legado não utilizado em V21
            let mut b=match codec{9=>b"V21MOT09".to_vec(),10=>b"V21MOT10".to_vec(),11=>b"V21MOT11".to_vec(),12=>b"V21MOT12".to_vec(),_=>return None};b.extend(cfg);t(&mut b,self.instante());
            for x in [self.bloqueado,self.utrd_instalada,self.tateamento_automatico,self.horizonte_causal_ativo,self.entrada_instrumental_usada]{b.push(u8::from(x));}
            b.push(match self.escopo_dispersao_ustr{None=>0,Some(EscopoDispersaoUstr::RedeRepresentacional)=>1,Some(EscopoDispersaoUstr::IncluiUstr)=>2});
            n(&mut b,self.proxima_base);opt(&mut b,self.utrd_amostras,|b,x|{n(b,x);Some(())})?;
            blob(&mut b,&self.agenda.checkpoint(max,max_n,|e|Ok(checkpoint_eventos::codificar(*e))).ok()?,max)?;
            blob(&mut b,&self.ustrs.checkpoint(cfg,max)?,max)?;blob(&mut b,&self.uints.checkpoint(self.instante(),max)?,max)?;
            let max_u=usize::try_from(max_n).ok()?;
            opt(&mut b,self.cpro.as_ref(),|b,p|blob(b,&p.checkpoint(max_u).ok()?,max))?;
            opt(&mut b,self.regional.as_ref(),|b,(_,p)|blob(b,&p.checkpoint(self.instante(),max)?,max))?;
            opt(&mut b,self.regional_agendada,|b,x|{t(b,x);Some(())})?;
            blob(&mut b,&self.sinais.checkpoint(max)?,max)?;
            opt(&mut b,self.onda_intervalar.as_ref(),|b,x|blob(b,&x.checkpoint(cfg,max,max_n)?,max))?;
            blob(&mut b,&self.checkpoint_gate_formato(max,codec>=12)?,max)?;
            blob(&mut b,&self.brotos_em_curso.checkpoint(max)?,max)?;opt(&mut b,self.primeiro_broto,|b,id|{n(b,id);Some(())})?;n(&mut b,self.repeticoes_brotamento.len()as u64);for (&(u,s),&broto) in &self.repeticoes_brotamento{n(&mut b,u);codificar_sinal(&mut b,s);n(&mut b,broto);}
            n(&mut b,self.demandas_nascimento_pendentes.len()as u64);for (&(u,s),ds) in &self.demandas_nascimento_pendentes{n(&mut b,u);codificar_sinal(&mut b,s);n(&mut b,ds.len()as u64);for d in ds{blob(&mut b,&d.checkpoint(max)?,max)?;}}
            n(&mut b,self.demandas_brotos_ativos.len()as u64);for (&id,((u,s),d)) in &self.demandas_brotos_ativos{n(&mut b,id);n(&mut b,*u);codificar_sinal(&mut b,*s);blob(&mut b,&d.checkpoint(max)?,max)?;}
            n(&mut b,self.repeticoes_multibrotos.len()as u64);for (&(u,s),ds) in &self.repeticoes_multibrotos{n(&mut b,u);codificar_sinal(&mut b,s);n(&mut b,ds.len()as u64);for (id,d) in ds{n(&mut b,*id);blob(&mut b,&d.checkpoint(max)?,max)?;}}
            opt(&mut b,self.ultimo_intervalar,|b,x|{t(b,x);Some(())})?;
            n(&mut b,self.ultimo_lote_intervalar.len()as u64);for &x in &self.ultimo_lote_intervalar{put_t(&mut b,x);}
            n(&mut b,self.refinos_intervalares.len()as u64);for &(x,l,y) in &self.refinos_intervalares{n(&mut b,x.0);put_l(&mut b,l);t(&mut b,y);}
            n(&mut b,self.registros_estacao.len()as u64);for (&u,r) in &self.registros_estacao{n(&mut b,u);blob(&mut b,&r.checkpoint(max)?,max)?;}
            n(&mut b,self.registros_intervalares_estacao.len()as u64);for (&u,rs) in &self.registros_intervalares_estacao{
                n(&mut b,u);n(&mut b,rs.len()as u64);for r in rs{
                    if r.ustr!=u{return None;}
                    if compacto{
                        // S564: retirar SOMENTE redundância certificada
                        // do codec, não da matéria/agenda. Centro da
                        // estação e identidade/fonte/magnitude do sinal
                        // podem ser reconstruídos de seções já salvas.
                        // Limite histórico e atraso ficam ipsis literis.
                        let centro=self.ustrs.plano_regional()?.material().snapshot().centro(u)?;
                        let d=self.sinais.dados(r.sinal)?;let i=self.onda_intervalar.as_ref()?.limites(r.tempo).ok()?;
                        if r.centro!=centro||(r.marca.id,r.marca.fonte,r.marca.magnitude)!=(d.id,d.fonte,d.magnitude)||
                           i.minimo<r.marca.chegou.minimo||i.maximo>r.marca.chegou.maximo{return None;}
                        codificar_sinal(&mut b,r.sinal);
                        if codec>=11{
                            // S579: tempo só referenciado se a onda já confirma
                            // exatamente a visita; limites históricos só omitidos
                            // se idênticos aos limites atuais, não mero subconjunto.
                            let o=self.onda_intervalar.as_ref()?;
                            let ref_t=o.tempo_visita_confirmada(r.sinal,u)==Some(r.tempo);
                            let ref_l=i==r.marca.chegou;
                            b.push(u8::from(ref_t)|u8::from(ref_l)<<1);
                            if !ref_l{put_l(&mut b,r.marca.chegou);}
                            if !ref_t{put_t(&mut b,r.tempo);}
                        }else{put_l(&mut b,r.marca.chegou);put_t(&mut b,r.tempo);}
                    }else{v(&mut b,r.centro);codificar_sinal(&mut b,r.sinal);put_m(&mut b,r.marca);put_t(&mut b,r.tempo);}
                    if b.len()>max{return None;}
                }
            }
            n(&mut b,self.limites_pendentes.len()as u64);for (&s,&x) in &self.limites_pendentes{codificar_sinal(&mut b,s);t(&mut b,x);}
            opt(&mut b,self.fontes_sessao_fechada.as_ref(),|b,x|{n(b,x.len()as u64);for &o in x{origem(b,o);}Some(())})?;
            n(&mut b,self.terminais_pendentes.len()as u64);for &p in &self.terminais_pendentes{term_exato(&mut b,p,&self.sinais)?;}
            for xs in [&self.terminais_intervalares,&self.terminais_ustr_sem_exposicao]{n(&mut b,xs.len()as u64);for &p in xs{term_dep(&mut b,p);if b.len()>max{return None;}}}
            for xs in [&self.emissoes_ustr_pendentes,&self.emissoes_ustr_ativas_sem_candidato,&self.emissoes_ustr_expiradas_sem_receptor]{n(&mut b,xs.len()as u64);for p in xs{em(&mut b,p,&self.sinais,max)?;}}
            n(&mut b,self.terminais_sem_receptor_representacional.len()as u64);for &p in &self.terminais_sem_receptor_representacional{
                match p{TerminalSemReceptorRepresentacional::Exato(x)=>{b.push(0);term_exato(&mut b,x,&self.sinais)?;},TerminalSemReceptorRepresentacional::Dependente(x)=>{b.push(1);term_dep(&mut b,x);}}
            }

            n(&mut b,self.dispersoes_pendentes.len()as u64);for &x in &self.dispersoes_pendentes{spr(&mut b,x,max)?;}
            n(&mut b,self.spp_curvos_pendentes.len()as u64);for &x in &self.spp_curvos_pendentes{spcurvo(&mut b,x,max)?;}
            n(&mut b,self.pesquisas_curvas.len()as u64);for (&s,x) in &self.pesquisas_curvas{if x.partes_checkpoint().0.sinal!=s{return None;}codificar_sinal(&mut b,s);pesquisa(&mut b,x,max)?;}
            n(&mut b,self.captacoes_iniciais.len()as u64);for &(s,r) in &self.captacoes_iniciais{codificar_sinal(&mut b,s);rpot(&mut b,r);}
            n(&mut b,self.bases_curvas_intervalares.len()as u64);for &(x,s,r) in &self.bases_curvas_intervalares{n(&mut b,x.0);spcurvo(&mut b,s,max)?;rlim(&mut b,r);}
            n(&mut b,self.bases_intervalares.len()as u64);for &(x,s,p,r) in &self.bases_intervalares{n(&mut b,x.0);codificar_sinal(&mut b,s);pacote(&mut b,p);rlim(&mut b,r);}
            (b.len()<=max).then_some(b)
        }
        /// Planos imutáveis e hash são fornecidos da mesma versão
        /// da execução, não inferidos do checkpoint. Não publicar
        /// efeitos ao desserializar: construir novo Motor e só
        /// entregar após todas as partes se validarem.
        pub(crate) fn restaurar_motor(d:&[u8],cfg:[u8;32],ustrs:ProcessadorUstrCandidato,c:&ConfiguracaoRilCandidata,esc:&EscalasRil,
            perfis:Option<BTreeMap<OrigemTransdutiva,TemposCproCompleta>>,plano_regional:Option<PlanoCrescimentoRegional>,max:usize,max_n:u64,max_caixas:u64)->Option<Self>{
            if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);let v=l.ler(8)?;let codec=match v{b"V21MOT09"=>9,b"V21MOT10"=>10,b"V21MOT11"=>11,b"V21MOT12"=>12,_=>return None};let compacto=codec>=10;if l.ler(32)?!=cfg{return None;}
            let agora=l.instante()?;let mut m=Self::novo(ustrs,EstadoUintsCandidato::novo_regional()).ok()?;
            m.bloqueado=bool_l(&mut l)?;m.utrd_instalada=bool_l(&mut l)?;m.tateamento_automatico=bool_l(&mut l)?;m.horizonte_causal_ativo=bool_l(&mut l)?;m.entrada_instrumental_usada=bool_l(&mut l)?;
            m.escopo_dispersao_ustr=match l.u8()?{0=>None,1=>Some(EscopoDispersaoUstr::RedeRepresentacional),2=>Some(EscopoDispersaoUstr::IncluiUstr),_=>return None};
            m.proxima_base=l.u64()?;m.utrd_amostras=go(&mut l,|l|l.u64())?;
            if m.utrd_instalada!=m.utrd_amostras.is_some(){return None;}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: agenda");}
            m.agenda=Agenda::restaurar(gb(&mut l,max)?,max,max_n,|z|checkpoint_eventos::decodificar(z,c.raizes()).ok_or(ErroCheckpointAgenda::Evento)).ok()?;
            if m.instante()!=agora{return None;}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: ustrs");}
            m.ustrs.restaurar_checkpoint(gb(&mut l,max)?,cfg,max,max_n,max_n)?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: uints");}
            m.uints=EstadoUintsCandidato::restaurar_checkpoint(gb(&mut l,max)?,agora,max,max_n)?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: cpro");}
            m.cpro=go(&mut l,|l|EstadoCproCandidato::restaurar(perfis?,gb(l,max)?,usize::try_from(max_n).ok()?).ok())?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: regional");}
            m.regional=go(&mut l,|l|Some((plano_regional?,CrescimentoRegionalCandidato::restaurar_checkpoint(gb(l,max)?,agora,c.raizes(),max,max_n,max_caixas)?)))?;
            m.regional_agendada=go(&mut l,|l|l.instante())?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: sinais");}
            m.sinais=CatalogoSinais::retomar(gb(&mut l,max)?,max,max_n)?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: onda");}
            m.onda_intervalar=go(&mut l,|l|OndaDependenteCandidata::restaurar_checkpoint(gb(l,max)?,cfg,max,max_n,m.ustrs.plano_regional()?))?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: gate");}
            m.restaurar_gate_intervalar(gb(&mut l,max)?,c,esc,max,max_n)?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: broto");}
            m.brotos_em_curso=super::super::ustr_volume_uint::BrotosEmCurso::restaurar_checkpoint(gb(&mut l,max)?,max,max_n)?;m.primeiro_broto=go(&mut l,|l|l.u64())?;if m.primeiro_broto.is_some_and(|x|m.brotos_em_curso.get(x).is_none())||m.primeiro_broto.is_none()&&!m.brotos_em_curso.vazio(){return None;}
            for _ in 0..quant(&mut l,max_n)?{let u=l.u64()?;let s=l.sinal()?;let b=l.u64()?;if !m.janelas_vencidas_sem_resposta.contains_key(&(u,s))||m.repeticoes_brotamento.insert((u,s),b).is_some(){return None;}}
            for _ in 0..quant(&mut l,max_n)?{let u=l.u64()?;let s=l.sinal()?;if !m.janelas_vencidas_sem_resposta.contains_key(&(u,s)){return None;}let n=quant(&mut l,max_n)?;if n==0{return None;}let mut ds=vec![];for _ in 0..n{let d=crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente::restaurar_checkpoint(gb(&mut l,max)?,m.onda_intervalar.as_ref()?.relogios_para_prova(),c.raizes(),max,max_n)?;ds.push(d);}if m.demandas_nascimento_pendentes.insert((u,s),ds).is_some(){return None;}}
            for _ in 0..quant(&mut l,max_n)?{
                let id=l.u64()?;let u=l.u64()?;let s=l.sinal()?;let k=(u,s);let r=m.brotos_em_curso.get(id)?;
                let &fim=m.janelas_vencidas_sem_resposta.get(&k)?;let o=m.onda_intervalar.as_ref()?;
                let d=crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente::restaurar_checkpoint(gb(&mut l,max)?,o.relogios_para_prova(),c.raizes(),max,max_n)?;
                if r.mae_id()!=u||d.local!=(crate::adam::pcrt::grupos_locais::Localidade::SomaUstr{id:u,voxel:r.mae_centro()})||
                    o.ordem_tempos(d.observado,fim).ok()?!=crate::adam::pcrt::intervalo_causal::OrdemProvada::Antes||
                    o.ordem_tempos(fim,r.primeira()?).ok()?!=crate::adam::pcrt::intervalo_causal::OrdemProvada::Antes||
                    m.demandas_nascimento_pendentes.contains_key(&k)||m.demandas_brotos_ativos.insert(id,(k,d)).is_some(){return None;}
            }
            if m.demandas_brotos_ativos.len()!=m.brotos_em_curso.quantidade(){return None;}
            if m.repeticoes_brotamento.values().any(|id|!m.demandas_brotos_ativos.contains_key(id)){return None;}
            for _ in 0..quant(&mut l,max_n)?{
                let u=l.u64()?;let s=l.sinal()?;let k=(u,s);let &fim=m.janelas_vencidas_sem_resposta.get(&k)?;
                let o=m.onda_intervalar.as_ref()?;let nn=quant(&mut l,max_n)?;if nn==0{return None;}
                let mut ds=vec![];for _ in 0..nn{
                    let id=l.u64()?;let (_,d0)=m.demandas_brotos_ativos.get(&id)?;
                    let d=crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente::restaurar_checkpoint(gb(&mut l,max)?,o.relogios_para_prova(),c.raizes(),max,max_n)?;
                    let r=m.brotos_em_curso.get(id)?;
                    let pares=|d:&crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente|d.relacoes.iter().map(|(a,b)|((a.origem,a.ramo),(b.origem,b.ramo))).collect::<std::collections::BTreeSet<_>>();
                    let origens=|d:&crate::adam::pcrt::busca_constitutiva::InsumosProcuraDependente|d.marcas.iter().map(|(m,_)|(m.id.origem,m.id.ramo)).collect::<std::collections::BTreeSet<_>>();
                    if r.mae_id()!=u||d.local!=d0.local||d.celula!=d0.celula||!d.relacoes.iter().any(|x|d0.relacoes.contains(x))||pares(&d)!=pares(d0)||origens(&d)!=origens(d0)||
                        o.ordem_tempos(d.observado,fim).ok()?!=crate::adam::pcrt::intervalo_causal::OrdemProvada::Antes{return None;}
                    ds.push((id,d));
                }
                if m.repeticoes_brotamento.contains_key(&k)||m.repeticoes_multibrotos.insert(k,ds).is_some(){return None;}
            }


            m.ultimo_intervalar=go(&mut l,|l|l.instante())?;
            for _ in 0..quant(&mut l,max_n)?{let x=get_t(&mut l)?;let i=m.onda_intervalar.as_ref()?.limites(x).ok()?;if m.ultimo_intervalar.is_none_or(|t|i.maximo>t){return None;}m.ultimo_lote_intervalar.push(x);}
            for _ in 0..quant(&mut l,max_n)?{let b=BaseTemporal(l.u64()?);let i=get_l(&mut l)?;let t=l.instante()?;if t<i.minimo||t>i.maximo{return None;}m.refinos_intervalares.push((b,i,t));}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: estacoes");}
            let p=m.ustrs.plano_regional()?;
            for _ in 0..quant(&mut l,max_n)?{let u=l.u64()?;if !p.existe(u)||m.registros_estacao.insert(u,RegistroPcrtLocal::restaurar_checkpoint(gb(&mut l,max)?,c.raizes(),max,max_n)?).is_some(){return None;}}
            for _ in 0..quant(&mut l,max_n)?{let u=l.u64()?;let mut rs=vec![];for _ in 0..quant(&mut l,max_n)?{
                let (centro,sinal,marca,tempo)=if compacto{
                    let centro=p.material().snapshot().centro(u)?;let sinal=l.sinal()?;let d=m.sinais.dados(sinal)?;
                    let (chegou,tempo)=if codec>=11{
                        let tag=l.u8()?;if tag>3{return None;}
                        let li=if tag&2==0{Some(get_l(&mut l)?)}else{None};
                        let o=m.onda_intervalar.as_ref()?;
                        let tempo=if tag&1!=0{o.tempo_visita_confirmada(sinal,u)?}else{get_t(&mut l)?};
                        (if let Some(x)=li{x}else{o.limites(tempo).ok()?},tempo)
                    }else{(get_l(&mut l)?,get_t(&mut l)?)};
                    let marca=MarcaIntervalar{id:d.id,fonte:d.fonte,magnitude:d.magnitude,chegou};
                    (centro,sinal,marca,tempo)
                }else{
                    let centro=gv(&mut l)?;if p.material().snapshot().centro(u)!=Some(centro){return None;}
                    (centro,l.sinal()?,get_m(&mut l,c.raizes())?,get_t(&mut l)?)
                };
                let d=m.sinais.dados(sinal)?;let i=m.onda_intervalar.as_ref()?.limites(tempo).ok()?;
                if (d.id,d.fonte,d.magnitude)!=(marca.id,marca.fonte,marca.magnitude)||i.minimo<marca.chegou.minimo||i.maximo>marca.chegou.maximo{return None;}
                rs.push(MarcaEstacaoIntervalar{ustr:u,centro,sinal,marca,tempo});
            }if m.registros_intervalares_estacao.insert(u,rs).is_some(){return None;}}
            for _ in 0..quant(&mut l,max_n)?{let s=l.sinal()?;m.sinais.dados(s)?;if m.limites_pendentes.insert(s,l.instante()?).is_some(){return None;}}
            m.fontes_sessao_fechada=go(&mut l,|l|{let mut xs=std::collections::BTreeSet::new();for _ in 0..quant(l,max_n)?{if !xs.insert(gorigem(l,c.raizes())?){return None;}}Some(xs)})?;
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: terminais");}
            let okd=|x:&TerminalIntervalarPendente|p.existe(x.fonte.ustr)&&m.sinais.dados(x.sinal).is_some()&&m.onda_intervalar.as_ref().and_then(|o|o.limites(x.tempo).ok()).is_some_and(|i|i.minimo>=x.limites.minimo&&i.maximo<=x.limites.maximo);
            for _ in 0..quant(&mut l,max_n)?{let x=ge(&mut l,&m.sinais)?;if !p.existe(x.requisicao.fonte.ustr){return None;}m.terminais_pendentes.push(x);}
            let mut ler_terminais=|l:&mut LeitorSinal<'_>|->Option<Vec<TerminalIntervalarPendente>>{let mut v=vec![];for _ in 0..quant(l,max_n)?{let x=gd(l)?;if !okd(&x){return None;}v.push(x);}Some(v)};
            m.terminais_intervalares=ler_terminais(&mut l)?;m.terminais_ustr_sem_exposicao=ler_terminais(&mut l)?;
            let mut ler_em=|l:&mut LeitorSinal<'_>|->Option<Vec<EmissaoDiscoUstrDependente>>{let mut v=vec![];for _ in 0..quant(l,max_n)?{let x=gem(l,&m.sinais,max)?;if !okd(&x.pedido)||p.forma(x.pedido.fonte.ustr).ok()!=Some(x.forma.clone()){return None;}v.push(x);}Some(v)};
            m.emissoes_ustr_pendentes=ler_em(&mut l)?;m.emissoes_ustr_ativas_sem_candidato=ler_em(&mut l)?;m.emissoes_ustr_expiradas_sem_receptor=ler_em(&mut l)?;
            for _ in 0..quant(&mut l,max_n)?{let x=match l.u8()?{0=>{let x=ge(&mut l,&m.sinais)?;if !p.existe(x.requisicao.fonte.ustr){return None;}TerminalSemReceptorRepresentacional::Exato(x)},1=>{let x=gd(&mut l)?;if !okd(&x){return None;}TerminalSemReceptorRepresentacional::Dependente(x)},_=>return None};m.terminais_sem_receptor_representacional.push(x);}

            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: pesquisas e bases");}
            let malha=p.material();let cat=&m.sinais;let cr=c.raizes();
            let s_ok=|s|cat.dados(s).is_some();
            for _ in 0..quant(&mut l,max_n)?{let x=gspr(&mut l,cr,max)?;if !s_ok(x.sinal){return None;}m.dispersoes_pendentes.push(x);}
            for _ in 0..quant(&mut l,max_n)?{let x=gsp(&mut l,cr,max)?;if !s_ok(x.sinal){return None;}m.spp_curvos_pendentes.push(x);}
            for _ in 0..quant(&mut l,max_n)?{let s=l.sinal()?;let x=gpesquisa(&mut l,cr,malha,cat,max,max_n)?;if s!=x.partes_checkpoint().0.sinal||m.pesquisas_curvas.insert(s,x).is_some(){return None;}}
            for _ in 0..quant(&mut l,max_n)?{let s=l.sinal()?;let x=grpot(&mut l,malha,cat)?;if Sinal::from(x.recepcao.pacote.sinal)!=s{return None;}m.captacoes_iniciais.push((s,x));}
            let base_ok=|x:BaseTemporal,r:&RecepcaoInicialComLimite|m.onda_intervalar.as_ref().and_then(|o|o.limites(TempoDependente{base:x,atraso:crate::Duracao::de_femtossegundos(0)}).ok()).is_some_and(|i|i.minimo>=r.soma.minimo&&i.maximo<=r.soma.maximo);
            for _ in 0..quant(&mut l,max_n)?{let b=BaseTemporal(l.u64()?);let s=gsp(&mut l,cr,max)?;let r=grlim(&mut l,malha,cat)?;if Sinal::from(r.testemunho.recepcao.pacote.sinal)!=s.sinal||!base_ok(b,&r){return None;}m.bases_curvas_intervalares.push((b,s,r));}
            for _ in 0..quant(&mut l,max_n)?{let b=BaseTemporal(l.u64()?);let s=l.sinal()?;let p=gpack(&mut l)?;let r=grlim(&mut l,malha,cat)?;if Sinal::from(p.sinal)!=s||Sinal::from(r.testemunho.recepcao.pacote.sinal)!=s||!base_ok(b,&r){return None;}m.bases_intervalares.push((b,s,p,r));}
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: fechamento");}
            if !l.fim(){return None;}
            if !m.brotos_em_curso.vazio(){
                use crate::adam::pcrt::intervalo_causal::OrdemProvada;
                let o=m.onda_intervalar.as_ref()?;let mut fronteira=false;
                let parcial=if let Some(c)=m.brotos_em_curso.cotas(){
                    if !c.revalidar(&m.brotos_em_curso,o.relogios_para_prova())||if c.referencias.is_empty(){!m.ultimo_lote_intervalar.contains(&c.corte)}else{!c.referencias.iter().all(|r|m.ultimo_lote_intervalar.contains(r))}{return None;}true
                }else{false};
                for (_,r,k) in m.brotos_em_curso.iter(){
                    let t=r.camada(k)?;let i=o.limites(t).ok()?;
                    if m.ultimo_intervalar.is_none_or(|z|z<i.maximo){return None;}
                    fronteira|=m.ultimo_lote_intervalar.contains(&t);
                    for &x in &m.ultimo_lote_intervalar{
                        if let Some(prox)=r.camada(k.checked_add(1)?){
                            if !parcial&&!matches!(o.ordem_tempos(x,prox).ok()?,OrdemProvada::Antes){return None;}
                        }
                    }
                }
                fronteira|=m.repeticoes_brotamento.keys().chain(m.repeticoes_multibrotos.keys()).chain(m.demandas_nascimento_pendentes.keys()).any(|k|m.janelas_vencidas_sem_resposta.get(k).is_some_and(|x|m.ultimo_lote_intervalar.contains(x)));
                fronteira|=m.registros_intervalares_estacao.values().flatten().any(|x|m.ultimo_lote_intervalar.contains(&x.tempo));
                fronteira|=m.terminais_intervalares.iter().chain(m.terminais_ustr_sem_exposicao.iter()).any(|x|m.ultimo_lote_intervalar.contains(&x.tempo));
                fronteira|=m.emissoes_ustr_pendentes.iter().chain(&m.emissoes_ustr_ativas_sem_candidato).chain(&m.emissoes_ustr_expiradas_sem_receptor).any(|x|m.ultimo_lote_intervalar.contains(&x.pedido.tempo)||m.ultimo_lote_intervalar.contains(&x.fim_disponibilidade));
                if !fronteira{return None;}
            }
            if std::env::var_os("V21_CHECKPOINT_COORTE_REAL").is_some(){eprintln!("S498 restaurar seção: canonicidade");}
            if m.prefixo_gate.is_some_and(|p|m.ultimo_intervalar.is_none_or(|x|x<p.limite)){return None;}
            if m.checkpoint_motor_codec(cfg,max,max_n,codec)?.as_slice()!=d{return None;}Some(m)
        }
    }
    /// S501: envelope da sessão; liga a identidade experimental
    /// e os insumos imutáveis ao estado da cóclea E do Sdom.
    /// Três horas reais são limite operacional de cada trecho,
    /// jamais uma duração da física do Sdom.
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub(crate) struct IdentidadeSessao{
        pub rodada:[u8;16],pub versao:[u8;20],pub cfg:[u8;32],pub estimulo:[u8;32],
        pub trecho:u64,pub anterior:[u8;32],
    }
    impl IdentidadeSessao{
        pub(crate) fn seguinte(self,sha_validado:[u8;32])->Option<Self>{
            if sha_validado==[0;32]{return None;}
            Some(Self{trecho:self.trecho.checked_add(1)?,anterior:sha_validado,..self})
        }
        fn valida(self)->bool{self.rodada!=[0;16]&&self.versao!=[0;20]&&self.cfg!=[0;32]&&self.estimulo!=[0;32]&&(self.trecho==0)==(self.anterior==[0;32])}
    }
    pub(crate) const LIMITE_TRECHO_REAL:std::time::Duration=std::time::Duration::from_secs(3*3600);
    pub(crate) fn solicitar_pausa_trecho(decorrido:std::time::Duration)->bool{decorrido>=LIMITE_TRECHO_REAL}
    fn put_sessao(b:&mut Vec<u8>,i:IdentidadeSessao){b.extend(i.rodada);b.extend(i.versao);b.extend(i.cfg);b.extend(i.estimulo);n(b,i.trecho);b.extend(i.anterior);}
    fn get_sessao(l:&mut LeitorSinal<'_>)->Option<IdentidadeSessao>{Some(IdentidadeSessao{rodada:l.ler(16)?.try_into().ok()?,versao:l.ler(20)?.try_into().ok()?,cfg:l.ler(32)?.try_into().ok()?,estimulo:l.ler(32)?.try_into().ok()?,trecho:l.u64()?,anterior:l.ler(32)?.try_into().ok()?})}
    use crate::adam::transducao::{transdutor_candidato::TransdutorAuditivoCandidato,hardware_v18::{HardwareAuditivoV18,HardwareBordaV18}};
    impl<'a> MotorCandidato<'a>{
        pub(crate) fn checkpoint_sessao(&self,tr:&TransdutorAuditivoCandidato,i:IdentidadeSessao,max:usize,max_n:u64)->Option<Vec<u8>>{
            self.checkpoint_sessao_formato(tr,i,max,max_n,false)
        }
        pub(crate) fn checkpoint_sessao_formato(&self,tr:&TransdutorAuditivoCandidato,i:IdentidadeSessao,max:usize,max_n:u64,compacto:bool)->Option<Vec<u8>>{
            self.checkpoint_sessao_codec(tr,i,max,max_n,if compacto{10}else{9})
        }
        pub(crate) fn checkpoint_sessao_codec(&self,tr:&TransdutorAuditivoCandidato,i:IdentidadeSessao,max:usize,max_n:u64,codec:u8)->Option<Vec<u8>>{
            if !i.valida()||self.utrd_amostras!=Some(tr.cursor_checkpoint())||!self.utrd_instalada{return None;}
            let mut b=b"V21SES01".to_vec();put_sessao(&mut b,i);n(&mut b,LIMITE_TRECHO_REAL.as_secs());n(&mut b,tr.cursor_checkpoint());t(&mut b,self.instante());
            blob(&mut b,&tr.checkpoint(max)?,max)?;blob(&mut b,&self.checkpoint_motor_codec(i.cfg,max,max_n,codec)?,max)?;Some(b)
        }
        pub(crate) fn restaurar_sessao(d:&[u8],esperado:IdentidadeSessao,hw:HardwareAuditivoV18,bd:HardwareBordaV18,
            ustr:ProcessadorUstrCandidato,c:&ConfiguracaoRilCandidata,esc:&EscalasRil,perfis:Option<BTreeMap<OrigemTransdutiva,TemposCproCompleta>>,
            plano:Option<PlanoCrescimentoRegional>,max:usize,max_n:u64,max_caixas:u64)->Option<(TransdutorAuditivoCandidato,Self)>{
            if d.len()>max||!esperado.valida(){return None;}let mut l=LeitorSinal::novo(d);
            if l.ler(8)?!=b"V21SES01"||get_sessao(&mut l)?!=esperado||l.u64()?!=LIMITE_TRECHO_REAL.as_secs(){return None;}
            let cursor=l.u64()?;let agora=l.instante()?;let tr=TransdutorAuditivoCandidato::restaurar_checkpoint(hw,bd,gb(&mut l,max)?,max)?;
            let m=Self::restaurar_motor(gb(&mut l,max)?,esperado.cfg,ustr,c,esc,perfis,plano,max,max_n,max_caixas)?;
            if !l.fim()||tr.cursor_checkpoint()!=cursor||m.utrd_amostras!=Some(cursor)||m.instante()!=agora{return None;}
            Some((tr,m))
        }
    }
    #[test]
    fn s501_checkpoint_sessao(){
        if std::env::var_os("V21_CHECKPOINT_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,ustr_transporte_candidato::RegraTempo};
        let path=std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap();let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();
        let c=super::super::ril_configuracao::carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let cfg=[0x51;32];let id=IdentidadeSessao{rodada:[1;16],versao:[2;20],cfg,estimulo:[3;32],trecho:0,anterior:[0;32]};
        assert!(!solicitar_pausa_trecho(std::time::Duration::from_secs(10799)));assert!(solicitar_pausa_trecho(std::time::Duration::from_secs(10800)));assert_eq!(id.seguinte([9;32]).unwrap().trecho,1);assert!(id.seguinte([0;32]).is_none());
        let max=64<<20;let max_n=100000;
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();let bd=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap(),RegraTempo::TetoGeometricoDiretoFs);let ustr=ProcessadorUstrCandidato::novo_regional(p);
        let produzir=std::env::var("V21_CHECKPOINT_MODO").unwrap()=="produzir";
        let (tr,mut m)=if produzir{
            let mut tr=TransdutorAuditivoCandidato::novo_relogio_amostral(hw,bd).unwrap();
            let p:[Vec<f64>;2]=std::array::from_fn(|ear|(0..512).map(|i|((i+ear*17)%97)as f64*0.01-0.48).collect());
            let mut lote=tr.processar(&p,&p,500000).unwrap();assert!(lote.emissoes.len()>20);
            // Coorte instrumental fixa antes de qualquer dinâmica:
            // não é uma rodada oficial nem seleção de representação.
            lote.emissoes.truncate(20);
            let mut m=MotorCandidato::novo(ustr,EstadoUintsCandidato::novo_regional()).unwrap();m.entrada_utrd_execucao(vec![lote],c.raizes()).unwrap();
            let l=m.proximo().unwrap().unwrap();assert!(!l.utrd_execucao.is_empty());
            let x=m.checkpoint_sessao(&tr,id,max,max_n).unwrap();std::fs::write(dir.join("agenda.bin"),&x).unwrap();(tr,m)
        }else{let x=std::fs::read(dir.join("agenda.bin")).unwrap();MotorCandidato::restaurar_sessao(&x,id,hw,bd,ustr,&c,&esc,None,None,max,max_n,100000).unwrap()};
        let mut trace=String::new();let mut qtd=0;while let Some(l)=m.proximo().unwrap(){qtd+=l.utrd_execucao.len();trace.push_str(&format!("{:?} {:?}\n",l.instante,l.utrd_execucao));}
        assert!(qtd>0);let mut x=trace.into_bytes();x.extend(m.checkpoint_sessao(&tr,id,max,max_n).unwrap());
        if produzir{std::fs::write(dir.join("continuo.bin"),x).unwrap();println!("S501 referência sessão, cursor e eventos");}
        else{assert_eq!(x,std::fs::read(dir.join("continuo.bin")).unwrap());println!("S501 sessão retomada em VM separada, cursor e efeitos iguais; pausa operacional 3h");}
    }
    #[test]
    fn s496_checkpoint_motor_composto(){
        if std::env::var_os("V21_CHECKPOINT_MODO").is_none(){return;}
        use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,ustr_transporte_candidato::RegraTempo,cpro_estado_candidato::IncidenciaCpro};
        let path=std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap();let dir=std::path::PathBuf::from(std::env::var("V21_CHECKPOINT_DIR").unwrap());std::fs::create_dir_all(&dir).unwrap();
        let c=super::super::ril_configuracao::carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");let esc=EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
        let p=PlanoRegionalCandidato::novo(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap(),RegraTempo::TetoGeometricoDiretoFs);let u=240057;
        let cfg=[0x96;32];let max=16<<20;let max_n=10000;let produzir=std::env::var("V21_CHECKPOINT_MODO").unwrap()=="produzir";
        let t=Instante::de_femtossegundos;let inicio=t(28811347604313378784);let grupo=t(inicio.femtossegundos()+1);
        let mut m=if produzir{
            let mut m=MotorCandidato::novo(ProcessadorUstrCandidato::novo_regional(p),EstadoUintsCandidato::novo_regional()).unwrap();
            m.configurar_gate_liberacao_ril(&c,&esc).unwrap();m.entrada_instrumental_usada=true;
            for (ponto,e,fonte,chegada) in [(0,13,28800165869862637861,inicio),(0,14,28800166186404492297,grupo),(0,15,28800170842256579096,grupo),(1,14,28800170927822967480,grupo)]{
                let s=m.sinais.registrar_incidencia(ponto as u64+500,0,IncidenciaCpro{origem:OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:7,ponto},ordinal:e,fonte:t(fonte),magnitude:1},RegiaoFuncional(1)).unwrap();m.agenda.agendar(chegada,EventoMotor::Ustr(EventoUstr::ChegadaEstacao{ustr:u,s})).unwrap();
            }assert_eq!(m.proximo().unwrap().unwrap().instante,inicio);
            let b=m.checkpoint_motor(cfg,max,max_n).unwrap();std::fs::write(dir.join("agenda.bin"),&b).unwrap();m
        }else{let b=std::fs::read(dir.join("agenda.bin")).unwrap();MotorCandidato::restaurar_motor(&b,cfg,ProcessadorUstrCandidato::novo_regional(p),&c,&esc,None,None,max,max_n,100000).unwrap()};
        let mut trace=String::new();for _ in 0..3{let l=m.proximo().unwrap().unwrap();trace.push_str(&format!("{:?} {:?} {:?} {:?}\n",l.instante,l.ustr,l.marcas_estacoes,l.terminais_pendentes));}
        assert_eq!(m.uints.quantidade(),0);assert!(!m.terminais_pendentes.is_empty());let mut x=trace.into_bytes();x.extend(m.checkpoint_motor(cfg,max,max_n).unwrap());
        if produzir{std::fs::write(dir.join("continuo.bin"),x).unwrap();println!("S496 referência composta com próximo lote e terminais");}
        else{assert_eq!(x,std::fs::read(dir.join("continuo.bin")).unwrap());println!("S496 retomada composta: efeitos e bytes posteriores idênticos");}
    }
}
