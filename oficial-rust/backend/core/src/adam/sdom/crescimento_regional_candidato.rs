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
    upro_material_dinamico::{SegmentoMaterial,GuardaUpro},upro_crescimento_local_ril::{guardar_passo_refinado,GuardaTrecho,ErroGuarda},
    upro_direcao_local::{escolher_ou_manter,ChaveEmpate,EscolhaDirecao,Permissao,ErroDirecao},
    upro_barreira_axial::{primeira_barreira_blocos,BarreiraAxial,ErroBarreira},upro_bloco_contorno::{bloco_ustr_estatico,ErroBlocoLocal}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPrimario{Ativos(ErroAtivos),Avanco(ErroAvanco),Geometria(ErroUproGeom),Guarda(ErroGuarda),Direcao(ErroDirecao),Barreira(ErroBarreira),Bloco(ErroBlocoLocal),Capacidade,Causalidade,Identidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PendentePrimario{DirecaoIndeterminada,SemPassoLocal,VolumeIndeterminado}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NascimentoPrimario{pub upro:u64,pub origem:OrigemTransdutiva,pub saida:Voxel,pub sg:i8,pub instante:Instante}
struct RamoPrimario{
    origem:OrigemTransdutiva,ponta:Voxel,preferencia:[i64;3],atual:Option<DirecaoLocal>,impedida:Option<DirecaoLocal>,
    epoca:Instante,cre:[u64;3],con:[u64;3],cpro:LimitesComprimento,chave:ChaveEmpate,
    plano:Option<u64>,inicio_plano:Voxel,pendente:Option<PendentePrimario>,
}
fn qs(n:[u64;3])->Vec<u128>{n.into_iter().enumerate().filter(|(_,x)|*x>0).map(|(i,x)|u128::from(x).pow(2)*(i as u128+1)).collect()}
fn passos(a:Voxel,b:Voxel,d:DirecaoLocal)->Result<u64,ErroPrimario>{
    let delta=[a.x.abs_diff(b.x),a.y.abs_diff(b.y),a.z.abs_diff(b.z)];let k=*delta.iter().max().unwrap();
    if d.ponto(a,k).map_err(ErroPrimario::Avanco)?!=b{return Err(ErroPrimario::Identidade);}Ok(k)
}
pub struct CrescimentoRegionalCandidato{mapa:MapaAvancosCandidato,ramos:BTreeMap<u64,RamoPrimario>,proximo_id:u64,semente:u64}
impl CrescimentoRegionalCandidato{
    pub fn novo(semente:u64)->Result<Self,ErroPrimario>{Ok(Self{mapa:MapaAvancosCandidato::novo(25_000_000,10000).map_err(ErroPrimario::Ativos)?,ramos:BTreeMap::new(),proximo_id:1,semente})}
    pub fn mapa(&self)->&MapaAvancosCandidato{&self.mapa}
    pub fn proxima_fronteira(&self)->Option<Instante>{self.mapa.proxima_fronteira()}
    pub fn quantidade(&self)->usize{self.ramos.len()}
    pub fn pendentes(&self)->Vec<(u64,PendentePrimario)>{self.ramos.iter().filter_map(|(&id,r)|r.pendente.map(|p|(id,p))).collect()}
    pub fn ponta_confirmada(&self,id:u64)->Option<Voxel>{self.ramos.get(&id).map(|r|r.ponta)}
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
                plano:None,inicio_plano:n.saida,pendente:None});ids.push(n.upro);
        }
        self.planejar(malha,t,&ids)
    }
    fn planejar(&mut self,malha:&MalhaRegionalIndexada,t:Instante,ids:&[u64])->Result<(),ErroPrimario>{
        let mut propostas=Vec::new();
        for &id in ids{
            let r=self.ramos.get_mut(&id).ok_or(ErroPrimario::Identidade)?;
            if r.plano.is_some(){return Err(ErroPrimario::Causalidade);}
            let p=r.ponta;let lado=r.origem.utrd;
            let verificar=|d:DirecaoLocal,k:u64,max:u64|->Result<Permissao,ErroPrimario>{
                let q=d.ponto(p,k).map_err(ErroPrimario::Avanco)?;
                let t0=TrechoUpro::novo(p,q,Espessura::inicial()).map_err(ErroPrimario::Geometria)?;
                let st=SegmentoMaterial{id:u64::MAX,upro:id,ramo:0,trecho:t0};
                let u=guardar_passo_refinado(malha,lado,p,q,max).map_err(ErroPrimario::Guarda)?.0;
                let g=self.mapa.guardar_em(st,t,max).map_err(ErroPrimario::Ativos)?;
                if matches!(u,GuardaTrecho::ColisaoCertificada{..})||matches!(g,GuardaUpro::Colisao{..}){Ok(Permissao::Impedida)}
                else if u==GuardaTrecho::LivreQuantoUstr&&g==GuardaUpro::LivreQuantoUpros{Ok(Permissao::Livre)}else{Ok(Permissao::Indeterminada)}
            };
            let mut falha=None;let mut escolha=EscolhaDirecao::Indeterminada;let mut max=100_000;
            for capacidade in [100_000,1_000_000]{
                max=capacidade;
                escolha=escolher_ou_manter(r.preferencia,r.chave,r.atual,|d|{
                    if r.impedida==Some(d){return Ok(Permissao::Impedida);}
                    match verificar(d,1,max){Ok(x)=>Ok(x),Err(e)=>{falha=Some(e);Err(ErroDirecao::Capacidade)}}
                }).map_err(|e|falha.unwrap_or(ErroPrimario::Direcao(e)))?;
                if escolha!=EscolhaDirecao::Indeterminada{break;}
            }
            let d=match escolha{
                EscolhaDirecao::Escolhida{direcao,..}=>direcao,
                EscolhaDirecao::Indeterminada=>{r.pendente=Some(PendentePrimario::DirecaoIndeterminada);continue;},
                EscolhaDirecao::SemPassoLocal=>{r.pendente=Some(PendentePrimario::SemPassoLocal);continue;},
            };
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
            if k==0{r.pendente=Some(PendentePrimario::VolumeIndeterminado);continue;}
            // Ustr verificada pelo horizonte acima. A prova de matéria
            // Upro atualmente existente pode limitar antes. Prefixos
            // do cilindro retilíneo são aninhados.
            let(mut lo,mut hi)=(0,k);
            while lo<hi{
                let mid=lo+(hi-lo)/2+(hi-lo)%2;
                let q=d.ponto(p,mid).map_err(ErroPrimario::Avanco)?;
                let seg=SegmentoMaterial{id:u64::MAX,upro:id,ramo:0,trecho:TrechoUpro::novo(p,q,Espessura::inicial()).map_err(ErroPrimario::Geometria)?};
                if self.mapa.guardar_em(seg,t,max).map_err(ErroPrimario::Ativos)?==GuardaUpro::LivreQuantoUpros{lo=mid;}else{hi=mid-1;}
            }
            if lo==0{r.pendente=Some(PendentePrimario::VolumeIndeterminado);continue;}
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
    pub fn resolver_fronteira(&mut self,malha:&MalhaRegionalIndexada,t:Instante)->Result<Vec<FronteiraAvanco>,ErroPrimario>{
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
            r.ponta=f.ponto;r.atual=Some(f.direcao);r.plano=None;ids.push(f.upro);
        }
        self.planejar(malha,t,&ids)?;Ok(fronteiras)
    }
}
