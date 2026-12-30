//! S117: transporte candidato no relógio/agenda comuns.
//! S114/117: centro do soma é estação, trilhos materiais e junções
//! explícitas. Área de influência NÃO aparece nesta API.
//! Só plano completo, trilhos materialmente certificados e pontas
//! exclusivas. Não representa dispersão química ou o motor integrado.
use std::collections::BTreeMap;
use crate::{Instante,Duracao,Voxel,tempo::agenda::{Agenda,ErroAgenda}};
use super::{ustr_trilhos::{RedeTrilhosCandidata,NoTrilho,PontaRef,Trecho,ErroTrilho},
    ustr_mapa_formas::{MapaFormasCandidato,ErroMapaFormas},
    ustr_enlaces_candidatos::EnlacesCandidatos,ustr_morfologia::Extremidade,
    ustr_trilho_material::{certificar,ErroCertificado},
    ustr_tempo::{medir_segmento,MedidaSegmento,ErroAtraso},
    ustr_encaminhamento::{Sinal,Recepcao,Encaminhamentos,DeltaEncaminhamentos,ErroRecepcao},ustr_dispersao::RequisicaoDispersao,
    ustr_plano_regional::{PlanoRegionalCandidato,ErroPlanoRegional},ustr_captacao_material::SuperficieUstr};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RegraTempo{TetoGeometricoDiretoFs,TetoPorPmS37}
fn duracao(m:MedidaSegmento,r:RegraTempo)->Duracao{
    match r{RegraTempo::TetoGeometricoDiretoFs=>m.atraso_geometrico_direto,RegraTempo::TetoPorPmS37=>m.atraso_geometrico_teto_pm}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroTransporte{
    Regional(ErroPlanoRegional),Trilho(ErroTrilho),Mapa(ErroMapaFormas),Certificado(ErroCertificado),
    Atraso(ErroAtraso),Agenda(ErroAgenda),Recepcao(ErroRecepcao),
    TerminalIndeterminado,MaterialNaoExclusivo,Capacidade,NoAusente,Bloqueado,PreparacaoObsoleta,
}
#[derive(Clone,Copy,Debug)]
pub struct TrilhoMedido{pub ponta:PontaRef,pub terminal:Voxel,pub centro_soma:Voxel,pub geometria_terminal:Extremidade,pub duracao:Duracao,pub juncao:Option<(PontaRef,Duracao)>}
pub struct PlanoCandidato{
    trilhos:BTreeMap<PontaRef,TrilhoMedido>,estacoes:BTreeMap<u64,Vec<PontaRef>>,
}
impl PlanoCandidato{
    pub fn novo(mapa:&MapaFormasCandidato,enlaces:&EnlacesCandidatos<'_>,regra:RegraTempo)->Result<Self,ErroTransporte>{
        let topo=RedeTrilhosCandidata::nova(mapa,enlaces).map_err(ErroTransporte::Trilho)?;
        let mut trilhos=BTreeMap::new();let mut estacoes=BTreeMap::new();
        for id in mapa.ids(){
            let f=mapa.forma(id).ok_or(ErroTransporte::NoAusente)?;
            let qc=mapa.consultar(f.centro()).map_err(ErroTransporte::Mapa)?;
            if !qc.unico().is_some_and(|r|r.unidade==id&&r.soma){return Err(ErroTransporte::MaterialNaoExclusivo);}
            let mut ps=Vec::new();
            for p in f.prolongamentos(){
                let pr=PontaRef{ustr:id,prolongamento:p.id};
                let pass=topo.passagens(NoTrilho::Ponta(pr)).map_err(ErroTransporte::Trilho)?;
                let mut j=None;let mut terminal=None;
                for e in pass{
                    if let Trecho::Juncao{enlace}=e.trecho{
                        let w=enlace.contato;
                        let NoTrilho::Ponta(q)=e.destino else{return Err(ErroTransporte::NoAusente);};
                        let (x,y)=if id==w.menor{(w.voxel_menor,w.voxel_maior)}else{(w.voxel_maior,w.voxel_menor)};
                        let medida=medir_segmento(x,y).map_err(ErroTransporte::Atraso)?;
                        terminal=Some(x);j=Some((q,duracao(medida,regra)));
                    }
                }
                let t=match (terminal,p.extremidade){
                    (Some(x),Extremidade::ContatoCandidato{..})=>x,
                    (None,Extremidade::Livre{ponta})=>ponta,
                    // Contato apenas geométrico não recebe nem terminal
                    // de transporte fictício, nem autorização para saltar.
                    _=>return Err(ErroTransporte::TerminalIndeterminado)
                };
                let qt=mapa.consultar(t).map_err(ErroTransporte::Mapa)?;
                if !qt.unico().is_some_and(|r|r.unidade==id&&r.prolongamentos.contains(&p.id)){return Err(ErroTransporte::MaterialNaoExclusivo);}
                let _cert=certificar(f,p.id,t).map_err(ErroTransporte::Certificado)?;
                let m=medir_segmento(f.centro(),t).map_err(ErroTransporte::Atraso)?;
                trilhos.insert(pr,TrilhoMedido{ponta:pr,terminal:t,centro_soma:f.centro(),geometria_terminal:p.extremidade,duracao:duracao(m,regra),juncao:j});ps.push(pr);
            }
            estacoes.insert(id,ps);
        }
        Ok(Self{trilhos,estacoes})
    }
    pub fn trilho(&self,p:PontaRef)->Option<&TrilhoMedido>{self.trilhos.get(&p)}
}
enum PlanoTransporte{Materializado(PlanoCandidato),Regional(PlanoRegionalCandidato)}
impl PlanoTransporte{
    fn trilho(&self,p:PontaRef)->Result<TrilhoMedido,ErroTransporte>{
        match self{Self::Materializado(m)=>m.trilho(p).copied().ok_or(ErroTransporte::NoAusente),
        Self::Regional(m)=>m.trilho(p).map_err(ErroTransporte::Regional)}
    }
    fn pontas(&self,id:u64)->Result<Vec<PontaRef>,ErroTransporte>{
        match self{Self::Materializado(m)=>m.estacoes.get(&id).cloned().ok_or(ErroTransporte::NoAusente),
        Self::Regional(m)=>m.pontas(id).map_err(ErroTransporte::Regional)}
    }
    fn existe(&self,id:u64)->bool{match self{Self::Materializado(m)=>m.estacoes.contains_key(&id),Self::Regional(m)=>m.existe(id)}}
    fn quantidade(&self)->usize{match self{Self::Materializado(m)=>m.estacoes.len(),Self::Regional(m)=>m.quantidade()}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Evento{
    EntradaPonta{p:PontaRef,s:Sinal},
    /// Instrumental: ponto material observado, não receptor eleito pela PCRT.
    EntradaSuperficie{ustr:u64,x:i64,y:i64,z:i64,parte:SuperficieUstr,s:Sinal},
    ChegadaEstacao{ustr:u64,s:Sinal},
    SaidaPonta{p:PontaRef,s:Sinal},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RegistroEvento{
    pub tempo:Instante,pub evento:Evento,
    /// Só ChegadaEstacao distingue primeiro encaminhamento de supressão.
    /// SaidaPonta é testemunho de terminal alcançado, não partícula dispersa.
    pub encaminhar:Option<Recepcao>,
    /// S119: pedido de liberação sem alvo nem quantidade; não é partícula.
    pub dispersao:Option<RequisicaoDispersao>,
}
/// S130: processador de eventos Ustr SEM relógio/agenda próprios.
/// O coordenador global prepara e confirma efeitos de todos os mecanismos
/// de um mesmo instante; a bancada isolada abaixo utiliza o mesmo contrato.
pub struct ProcessadorUstrCandidato{
    plano:PlanoTransporte,esta:BTreeMap<u64,Encaminhamentos>,geracao:u64,
}
pub struct LoteUstrPreparado{
    geracao:u64,estados:BTreeMap<u64,DeltaEncaminhamentos>,
    futuros:Vec<(Instante,Evento)>,trace:Vec<RegistroEvento>,
}
impl LoteUstrPreparado{
    pub fn futuros(&self)->&[(Instante,Evento)]{&self.futuros}
}
impl ProcessadorUstrCandidato{
    pub fn novo(plano:PlanoCandidato)->Self{
        let esta=plano.estacoes.keys().map(|&id|(id,Encaminhamentos::default())).collect();
        Self{plano:PlanoTransporte::Materializado(plano),esta,geracao:0}
    }
    pub fn novo_regional(plano:PlanoRegionalCandidato)->Self{Self{plano:PlanoTransporte::Regional(plano),esta:BTreeMap::new(),geracao:0}}
    pub fn trilho(&self,p:PontaRef)->Option<TrilhoMedido>{self.plano.trilho(p).ok()}
    /// A estação é o centro do soma persistido no trilho.
    /// Consulta de posição, nunca escolha de alvo por direção.
    pub(super) fn plano_regional(&self)->Option<&PlanoRegionalCandidato>{
        match &self.plano{PlanoTransporte::Regional(p)=>Some(p),_=>None}
    }
    pub fn centro_estacao(&self,ustr:u64)->Result<Voxel,ErroTransporte>{
        if let PlanoTransporte::Regional(p)=&self.plano{
            return p.material().snapshot().centro(ustr).ok_or(ErroTransporte::NoAusente);
        }
        let ponta=self.plano.pontas(ustr)?.into_iter().next().ok_or(ErroTransporte::NoAusente)?;
        Ok(self.plano.trilho(ponta)?.centro_soma)
    }
    pub fn quantidade_estacoes(&self)->usize{self.plano.quantidade()}
    pub fn quantidade_estados_ativos(&self)->usize{self.esta.len()}
    pub fn malha_regional(&self)->Option<&super::malha_snapshot_indice::MalhaRegionalIndexada>{match &self.plano{PlanoTransporte::Regional(p)=>Some(p.material()),_=>None}}
    /// Preparar um lote completo, sem alterar estado publicado. A ordenação
    /// é só canônica para observação, não critério de seleção causal.
    pub fn preparar(&self,agora:Instante,mut eventos:Vec<Evento>)->Result<LoteUstrPreparado,ErroTransporte>{
        self.geracao.checked_add(1).ok_or(ErroTransporte::Capacidade)?;
        eventos.sort();
        let mut estados=BTreeMap::<u64,DeltaEncaminhamentos>::new();
        let mut futuros=Vec::new();let mut trace=Vec::new();
        let prazo=|d:Duracao|agora.somar(d).ok_or(ErroTransporte::Capacidade);
        for evento in eventos{
            let mut encaminhar=None;let mut dispersao=None;
            match evento{
                Evento::EntradaPonta{p,s}=>{
                    let r=self.plano.trilho(p)?;
                    futuros.push((prazo(r.duracao)?,Evento::ChegadaEstacao{ustr:p.ustr,s}));
                },
                Evento::EntradaSuperficie{ustr,x,y,z,parte,s}=>{
                    let PlanoTransporte::Regional(m)=&self.plano else{return Err(ErroTransporte::NoAusente);};
                    let c=m.caminho_captacao(ustr,Voxel::novo(x,y,z),parte).map_err(ErroTransporte::Regional)?;
                    futuros.push((prazo(c.atraso)?,Evento::ChegadaEstacao{ustr,s}));
                },
                Evento::ChegadaEstacao{ustr,s}=>{
                    if !self.plano.existe(ustr){return Err(ErroTransporte::NoAusente);}
                    let novo=Encaminhamentos::default();
                    let base=self.esta.get(&ustr).unwrap_or(&novo);
                    let u=estados.entry(ustr).or_default();
                    let d=u.receber(base,s,agora).map_err(ErroTransporte::Recepcao)?;encaminhar=Some(d);
                    if d==Recepcao::Encaminhar{
                        for p in self.plano.pontas(ustr)?{
                            let r=self.plano.trilho(p)?;
                            futuros.push((prazo(r.duracao)?,Evento::SaidaPonta{p,s}));
                        }
                    }
                },
                Evento::SaidaPonta{p,s}=>{
                    let r=self.plano.trilho(p)?;
                    if let Some((q,d))=r.juncao{futuros.push((prazo(d)?,Evento::EntradaPonta{p:q,s}));}
                    dispersao=Some(RequisicaoDispersao{fonte:p,sinal:s,instante:agora,centro_soma:r.centro_soma,geometria_terminal:r.geometria_terminal,voxel_referencia:r.terminal});
                },
            }
            trace.push(RegistroEvento{tempo:agora,evento,encaminhar,dispersao});
        }
        Ok(LoteUstrPreparado{geracao:self.geracao,estados,futuros,trace})
    }
    pub fn confirmar(&mut self,p:LoteUstrPreparado)->Result<Vec<RegistroEvento>,ErroTransporte>{
        if p.geracao!=self.geracao{return Err(ErroTransporte::PreparacaoObsoleta);}
        self.geracao=self.geracao.checked_add(1).ok_or(ErroTransporte::Capacidade)?;
        for (id,d) in p.estados{d.confirmar(self.esta.entry(id).or_default());}Ok(p.trace)
    }
}
/// Wrapper isolado de auditoria; o processador acima é reutilizável
/// na agenda única junto ao PCRT e às Uints.
pub struct TransporteCandidato{
    processador:ProcessadorUstrCandidato,agenda:Agenda<Evento>,bloqueado:bool,
}
impl TransporteCandidato{
    pub fn novo(plano:PlanoCandidato)->Self{Self{processador:ProcessadorUstrCandidato::novo(plano),agenda:Agenda::nova(),bloqueado:false}}
    pub fn entrada(&mut self,p:PontaRef,s:Sinal,t:Instante)->Result<(),ErroTransporte>{
        if self.bloqueado{return Err(ErroTransporte::Bloqueado);}
        if self.processador.trilho(p).is_none(){return Err(ErroTransporte::NoAusente);}
        self.agenda.agendar(t,Evento::EntradaPonta{p,s}).map_err(ErroTransporte::Agenda)
    }
    pub fn trilho(&self,p:PontaRef)->Option<TrilhoMedido>{self.processador.trilho(p)}
    pub fn proximo(&mut self)->Result<Option<Vec<RegistroEvento>>,ErroTransporte>{
        if self.bloqueado{return Err(ErroTransporte::Bloqueado);}
        let Some(lote)=self.agenda.abrir_proximo().map_err(ErroTransporte::Agenda)? else{return Ok(None);};
        let preparado=match self.processador.preparar(lote.instante,lote.eventos){Ok(p)=>p,Err(e)=>{self.bloqueado=true;return Err(e);}};
        for &(t,e) in preparado.futuros(){if let Err(e)=self.agenda.agendar(t,e){self.bloqueado=true;return Err(ErroTransporte::Agenda(e));}}
        if let Err(e)=self.agenda.fechar(){self.bloqueado=true;return Err(ErroTransporte::Agenda(e));}
        match self.processador.confirmar(preparado){Ok(t)=>Ok(Some(t)),Err(e)=>{self.bloqueado=true;Err(e)}}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_morfologia::{FormaUstr,Prolongamento},ustr_material_rede::RedeMaterialCandidata,ustr_enlaces_candidatos::Constituicao,ustr_encaminhamento::Ida};
    use std::fmt::Write;
    #[test]
    fn primeiro_revezamento_material_com_estacoes(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(42_000_000,0,0);
        let mut refs=Vec::new();
        for x in -2..3{for y in -2..3{for z in -2..3{for k in [0,21_000_000]{
            refs.push(Voxel::novo(x*42_000_000+k,y*42_000_000+k,z*42_000_000+k));
        }}}}
        let material=RedeMaterialCandidata::nova_inicial(&refs,&[(7,a),(9,b)],25_000_000,1000).unwrap();
        let mut enlaces=EnlacesCandidatos::novo(&material);
        // S104 IDs sorted lexicographically differ from this fixture's
        // explicit morphology indices. Rebuild the general forms with
        // initial recorded identities (no renumbering during geometry).
        // Fixture below uses S104 order to preserve actual prolongamento IDs.
        let fix=|c:Voxel,is_a:bool|{
            let base=super::super::ustr_prolongamentos::certificar_interior(c,&refs).unwrap();
            let wanted=if is_a{b}else{a};
            let ps=base.into_iter().enumerate().map(|(i,t)|{
                let ext=if t.vizinho==wanted{Extremidade::ContatoCandidato{vizinho:wanted}}
                else{Extremidade::Livre{ponta:Voxel::novo(
                    i64::try_from(t.centro_disco_duplo[0]/2).unwrap(),
                    i64::try_from(t.centro_disco_duplo[1]/2).unwrap(),
                    i64::try_from(t.centro_disco_duplo[2]/2).unwrap())}};
                Prolongamento{id:i as u8,extremidade:ext}
            }).collect();
            FormaUstr::nova(c,ps).unwrap()
        };
        let fa=fix(a,true);let fb=fix(b,false);
        let entra=fa.prolongamentos().iter().find(|p|matches!(p.extremidade,Extremidade::Livre{..})).unwrap().id;
        let mapa=MapaFormasCandidato::novo(vec![(7,fa),(9,fb)],25_000_000,1000).unwrap();
        assert!(matches!(PlanoCandidato::novo(&mapa,&enlaces,RegraTempo::TetoGeometricoDiretoFs),Err(ErroTransporte::TerminalIndeterminado)));
        let Constituicao::Criado(e)=enlaces.constituir(7,9,Instante::ZERO).unwrap()else{panic!("sem enlace");};
        let (pa,pb)=(PontaRef{ustr:7,prolongamento:e.contato.prolong_menor},PontaRef{ustr:9,prolongamento:e.contato.prolong_maior});
        let mut trace=String::from("USTR_TRANSPORTE_REF/1\n");
        for regra in [RegraTempo::TetoGeometricoDiretoFs,RegraTempo::TetoPorPmS37]{
            let plano=PlanoCandidato::novo(&mapa,&enlaces,regra).unwrap();
            let inlet=PontaRef{ustr:7,prolongamento:entra};
            let t0=Instante::ZERO;let da=plano.trilho(inlet).unwrap().duracao.femtossegundos();
            let dt=plano.trilho(pa).unwrap().duracao.femtossegundos()+plano.trilho(pa).unwrap().juncao.unwrap().1.femtossegundos()+plano.trilho(pb).unwrap().duracao.femtossegundos();
            let seq=[plano.trilho(inlet).unwrap().terminal,a,plano.trilho(pa).unwrap().terminal,plano.trilho(pb).unwrap().terminal,b];
            write!(trace,"R\t{:?}",regra).unwrap();
            for v in seq{write!(trace,"\t{}\t{}\t{}",v.x,v.y,v.z).unwrap();}trace.push('\n');
            let mut m=TransporteCandidato::novo(plano);let ida=Ida{upro:1,ramo:2,emissao:3};let s=Sinal::Ida(ida);
            m.entrada(inlet,s,t0).unwrap();
            let mut recebidas=Vec::new();let(mut em,mut suprimidas,mut lotes,mut pedidos)=(0,0,0,0);
            while let Some(l)=m.proximo().unwrap(){
                lotes+=1;assert!(lotes<100);
                for e in l{
                    if let Evento::SaidaPonta{p,s}=e.evento{
                        let d=e.dispersao.expect("pedido sem alvo");let r=m.trilho(p).unwrap();
                        assert_eq!((d.fonte,d.sinal,d.instante,d.voxel_referencia),(p,s,e.tempo,r.terminal));
                        assert_eq!((d.centro_soma,d.geometria_terminal),(r.centro_soma,r.geometria_terminal));pedidos+=1;
                    }else{assert!(e.dispersao.is_none());}
                    let (tag,u,p)=match e.evento{Evento::EntradaPonta{p,..}=>("I",p.ustr,p.prolongamento),Evento::EntradaSuperficie{ustr,..}=>("R",ustr,254),Evento::ChegadaEstacao{ustr,..}=>("S",ustr,255),Evento::SaidaPonta{p,..}=>("O",p.ustr,p.prolongamento)};
                    let f=match e.encaminhar{Some(Recepcao::Encaminhar)=>"E",Some(Recepcao::JaEncaminhado{..})=>"X",None=>"-"};
                    writeln!(trace,"E\t{}\t{}\t{}\t{}\t{}",e.tempo.femtossegundos(),tag,u,p,f).unwrap();
                    match e.evento{
                        Evento::ChegadaEstacao{ustr,..}=>{
                            if e.encaminhar==Some(Recepcao::Encaminhar){recebidas.push((ustr,e.tempo.femtossegundos()));}
                            else{suprimidas+=1;}
                        },
                        Evento::SaidaPonta{..}=>em+=1,
                        _=>{},
                    }
                }
            }
            assert_eq!(recebidas,vec![(7,da),(9,da+dt)]);
            assert_eq!(em,28);assert_eq!(pedidos,28);assert_eq!(suprimidas,1);
            let e=m.trilho(inlet).unwrap().terminal;
            let livres=super::super::ustr_dispersao::faces_sem_material_ustr(&mapa,inlet,e).unwrap();
            assert!(!livres.is_empty()); // terminal livre, testemunho local sem outro material Ustr
            let j=m.trilho(pa).unwrap().terminal;
            let faces_j=super::super::ustr_dispersao::faces_sem_material_ustr(&mapa,pa,j).unwrap();
            assert!(!faces_j.iter().any(|f|f.exterior==m.trilho(pb).unwrap().terminal));
            println!("S119 pedidos={} faces_livres_em_terminal_livre={} faces_livres_no_voxel_de_juncao={}",pedidos,livres.len(),faces_j.len());
            writeln!(trace,"RES\t{:?}\t{}\t{}\t{}\t{}\t{}",regra,da,dt,da+dt,em,suprimidas).unwrap();
            // overflow antes da chegada não produz emissão e bloqueia.
            let mut falha=TransporteCandidato::novo(PlanoCandidato::novo(&mapa,&enlaces,regra).unwrap());
            falha.entrada(inlet,s,Instante::de_femtossegundos(u128::MAX)).unwrap();
            assert_eq!(falha.proximo().unwrap_err(),ErroTransporte::Capacidade);
            assert_eq!(falha.proximo().unwrap_err(),ErroTransporte::Bloqueado);
        }
        if let Ok(path)=std::env::var("USTR_TRANSPORTE_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S117 duas estacoes, 28 pontas atingidas por modalidade, sem segundo encaminhamento");
    }
}
