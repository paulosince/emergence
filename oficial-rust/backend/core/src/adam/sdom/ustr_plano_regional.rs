//! S194: plano de trilhos da malha inicial arquivada, consultável
//! por região material sem construir milhões de objetos no motor.
//! O snapshot já contém todas as identidades/contatos. Cache de
//! leitura não cria enlace nem altera dinâmica, e não re-sorteia.
use std::{cell::RefCell,collections::BTreeMap};
use crate::{Voxel,Duracao};
use super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::{SnapshotMalhaCandidata,ErroSnapshot},ustr_morfologia::{FormaUstr,Extremidade},
    ustr_trilhos::PontaRef,ustr_transporte_candidato::{TrilhoMedido,RegraTempo},
    ustr_trilho_material::{certificar,ErroCertificado},ustr_tempo::{medir_segmento,MedidaSegmento,ErroAtraso},
    ustr_captacao_material::{certificar as certificar_captacao,ChegadaAoSomaCertificada,SuperficieUstr,ErroCaptacao}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPlanoRegional{Snapshot(ErroSnapshot),Ausente,Incompativel,Trilho(ErroCertificado),Atraso(ErroAtraso),Captacao(ErroCaptacao)}
fn tempo(m:MedidaSegmento,r:RegraTempo)->Duracao{match r{RegraTempo::TetoGeometricoDiretoFs=>m.atraso_geometrico_direto,RegraTempo::TetoPorPmS37=>m.atraso_geometrico_teto_pm}}
pub struct PlanoRegionalCandidato{malha:MalhaRegionalIndexada,regra:RegraTempo,cache:RefCell<BTreeMap<PontaRef,TrilhoMedido>>}
impl PlanoRegionalCandidato{
    pub fn novo(malha:SnapshotMalhaCandidata,regra:RegraTempo)->Self{Self{malha:MalhaRegionalIndexada::nova(malha),regra,cache:RefCell::new(BTreeMap::new())}}
    pub fn quantidade(&self)->usize{self.malha.snapshot().quantidade()}
    pub fn existe(&self,id:u64)->bool{self.malha.snapshot().centro(id).is_some()}
    pub fn forma(&self,id:u64)->Result<FormaUstr,ErroPlanoRegional>{self.malha.snapshot().forma(id).map_err(ErroPlanoRegional::Snapshot)}
    pub fn pontas(&self,id:u64)->Result<Vec<PontaRef>,ErroPlanoRegional>{
        if !self.existe(id){return Err(ErroPlanoRegional::Ausente);}
        Ok((0..14).map(|p|PontaRef{ustr:id,prolongamento:p}).collect())
    }
    pub fn trilho(&self,p:PontaRef)->Result<TrilhoMedido,ErroPlanoRegional>{
        if let Some(&t)=self.cache.borrow().get(&p){return Ok(t);}
        let f=self.forma(p.ustr)?;
        let ext=f.prolongamentos().iter().find(|x|x.id==p.prolongamento).ok_or(ErroPlanoRegional::Ausente)?.extremidade;
        let j=self.malha.snapshot().ligacao(p.ustr,p.prolongamento).map_err(ErroPlanoRegional::Snapshot)?;
        let (terminal,juncao)=match(ext,j){
            (Extremidade::Livre{ponta},None)=>(ponta,None),
            (Extremidade::ContatoCandidato{vizinho},Some(l))=>{
                if self.malha.snapshot().centro(l.b)!=Some(vizinho){return Err(ErroPlanoRegional::Incompativel);}
                let t=tempo(medir_segmento(l.va,l.vb).map_err(ErroPlanoRegional::Atraso)?,self.regra);
                (l.va,Some((PontaRef{ustr:l.b,prolongamento:l.pb},t)))
            },
            _=>return Err(ErroPlanoRegional::Incompativel),
        };
        certificar(&f,p.prolongamento,terminal).map_err(ErroPlanoRegional::Trilho)?;
        let t=TrilhoMedido{ponta:p,terminal,centro_soma:f.centro(),geometria_terminal:ext,
            duracao:tempo(medir_segmento(f.centro(),terminal).map_err(ErroPlanoRegional::Atraso)?,self.regra),juncao};
        self.cache.borrow_mut().insert(p,t);Ok(t)
    }
    /// Trajeto da superfície física até o soma pela mesma régua
    /// aprovada; não declara que pacote extracelular a alcançou.
    pub fn caminho_captacao(&self,id:u64,p:Voxel,parte:SuperficieUstr)->Result<ChegadaAoSomaCertificada,ErroPlanoRegional>{
        let f=self.forma(id)?;let mut c=certificar_captacao(&f,p,parte).map_err(ErroPlanoRegional::Captacao)?;
        c.atraso=tempo(medir_segmento(c.receptor,c.soma).map_err(ErroPlanoRegional::Atraso)?,self.regra);Ok(c)
    }
    pub fn material(&self)->&MalhaRegionalIndexada{&self.malha}
    pub fn cache_len(&self)->usize{self.cache.borrow().len()}
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas,
        upro_crescimento_local_ril::{guardar_passo,GuardaTrecho},ustr_superficie_ril::testemunhos_superficies,
        malha_inicial_ril::MalhaInicialCandidata,acesso_extracelular_ril::{certificar_direto,AcessoExtracelular},
        upro_geometria::{TrechoUpro,Espessura},ustr_transporte_candidato::{ProcessadorUstrCandidato,Evento},
        ustr_encaminhamento::{Ida,Sinal,Recepcao}};
    use crate::{Instante,tempo::agenda::Agenda,adam::{transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva},
        pcrt::dispersao::{SinalPlasticidade,PacotePlasticidade,FaceMaterial}}};
    #[test]
    fn s194_superficie_e_revezamento_no_snapshot_real(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let snapshot=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let c=carregar_fixture();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let plano=PlanoRegionalCandidato::novo(snapshot,RegraTempo::TetoGeometricoDiretoFs);
        let mut testemunhos=Vec::new();
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            if testemunhos.len()==2{break;}
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};let a=aproximacao(&c,&sa,o).unwrap();
            let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let mut p=a.primeiro_centro_no_nucleo;
            for _ in 0..100{
                let f=FaceMaterial::nova(p,p.deslocar(0,sg,0).unwrap()).unwrap();
                let pacote=PacotePlasticidade::novo(SinalPlasticidade::Propagacao(Ida{upro:faixa as u64,ramo:0,emissao:0}),Instante::ZERO,Instante::ZERO,1,f).unwrap();
                let Ok(r)=testemunhos_superficies(plano.material(),lado,pacote)else{break;};
                if !r.testemunhos.is_empty(){
                    for t in r.testemunhos{
                        let soma=matches!(t.parte,SuperficieUstr::Soma);
                        if testemunhos.iter().any(|(a,_)|*a==soma){continue;}
                        let tubo=TrechoUpro::novo(p.deslocar(0,-sg*3_000_000,0).unwrap(),p,Espessura::inicial()).unwrap();
                        if matches!(certificar_direto(plano.material(),lado,pacote.face,t.recepcao.receptor,&[tubo]).unwrap(),AcessoExtracelular::DiretoCertificado{..}){
                            testemunhos.push((soma,t));
                        }
                    }if testemunhos.len()==2{break;}
                }
                let q=p.deslocar(0,sg*1_000_000,0).unwrap();
                if !matches!(guardar_passo(plano.material(),lado,p,q).unwrap(),GuardaTrecho::LivreQuantoUstr){break;}p=q;
            }
        }}
        println!("S194 tipos com acesso demonstrado: {:?}",testemunhos.iter().map(|(_,t)|t.parte).collect::<Vec<_>>());
        assert!(!testemunhos.is_empty());
        let mut esperados=Vec::new();
        for (_,t) in &testemunhos{
            let c=plano.caminho_captacao(t.ustr,t.recepcao.receptor.corpo,t.parte).unwrap();
            assert_eq!(c,t.caminho);
            let tempo=t.recepcao.quantum_caracteristico.somar(c.atraso).unwrap();
            let mut menor=None;
            for p in plano.pontas(t.ustr).unwrap(){
                let r=plano.trilho(p).unwrap();
                if let Some((q,d))=r.juncao{
                    let rev=plano.trilho(q).unwrap();assert_eq!(rev.juncao.unwrap().0,p);
                    let t=tempo.somar(r.duracao).unwrap().somar(d).unwrap().somar(rev.duracao).unwrap();
                    menor=Some(menor.map_or(t,|a:Instante|a.min(t)));
                }
            }
            esperados.push((tempo,menor.unwrap()));
        }
        let quantidade=plano.quantidade();let cache=plano.cache_len();
        let mut process=ProcessadorUstrCandidato::novo_regional(plano);
        assert_eq!(process.quantidade_estacoes(),quantidade);assert_eq!(process.quantidade_estados_ativos(),0);
        // Não fabricar soma se nenhum testemunho direto se confirmou.
        // Processador idêntico ao da agenda do motor; observação
        // termina após primeiro vizinho, sem cancelar o sinal.
        for (i,(_,t)) in testemunhos.into_iter().enumerate(){
            let p=t.recepcao.receptor.corpo;let s=Sinal::Ida(Ida{upro:9999,ramo:i as u64,emissao:0});
            // Instantes devem ser monotônicos entre as duas sondas no
            // processador compartilhado: deslocamento de 10 segundos.
            let shift=Duracao::de_femtossegundos(i as u128*10_000_000_000_000_000);
            let mut agenda=Agenda::nova();let t0=t.recepcao.quantum_caracteristico.somar(shift).unwrap();
            agenda.agendar(t0,Evento::EntradaSuperficie{ustr:t.ustr,x:p.x,y:p.y,z:p.z,parte:t.parte,s}).unwrap();
            let mut recebidos=Vec::new();
            while let Some(l)=agenda.abrir_proximo().unwrap(){
                let b=process.preparar(l.instante,l.eventos).unwrap();
                for &(d,e) in b.futuros(){agenda.agendar(d,e).unwrap();}
                agenda.fechar().unwrap();
                for e in process.confirmar(b).unwrap(){if e.encaminhar==Some(Recepcao::Encaminhar){
                    let Evento::ChegadaEstacao{ustr,..}=e.evento else{panic!()};recebidos.push((ustr,e.tempo));
                }}
                if recebidos.len()>=2{break;}
            }
            assert_eq!(recebidos[0],(t.ustr,esperados[i].0.somar(shift).unwrap()));
            assert_ne!(recebidos[1].0,t.ustr);assert_eq!(recebidos[1].1,esperados[i].1.somar(shift).unwrap());
            println!("S194 parte={:?} estação={} chegada_fs={} primeiro_vizinho={} chegada_fs={}",t.parte,t.ustr,recebidos[0].1.femtossegundos(),recebidos[1].0,recebidos[1].1.femtossegundos());
        }
        println!("S194 snapshot_estacoes={} cache_inicial={} estados_ativos={} sem canal de influência (sondas instrumentais, observação até primeiro vizinho)",quantidade,cache,process.quantidade_estados_ativos());
    }
}
