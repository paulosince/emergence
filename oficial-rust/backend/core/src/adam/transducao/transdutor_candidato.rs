//! S135: união dos componentes candidatos da Utrd V18. A saída
//! preserva origem e instante float da borda para auditoria; a projeção
//! em 1 fs permanece candidata, não pode ser injetada como motor oficial.
//! A Utrd não simula Upros, nem cria uma ligação por conta própria.
use crate::Instante;
use super::{hardware_v18::{HardwareAuditivoV18,HardwareBordaV18},coclea_v18::{CocleaContinua,ErroCoclea},
    reflexo_v18::{ReflexoV18,ErroReflexo},motor_v18::{BordaV18,ErroBorda},quanta::{teto_fs,ErroQuantizar}};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum UtrdAuditiva{Esquerda,Direita}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct OrigemTransdutiva{pub utrd:UtrdAuditiva,pub faixa:u8,pub ponto:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EmissaoUtrdCandidata{
    pub origem:OrigemTransdutiva,
    pub instante_bits_v18:u64,
    pub instante_candidato:Instante,
    pub quantizacao_necessaria:bool,
    /// Emissão bruta unitária V18; não é repasse de Upro.
    pub magnitude_bruta:u8,
}
#[derive(Debug,PartialEq,Eq)]
pub enum ErroTransdutor{Dados,Capacidade,Bloqueado,Reflexo(ErroReflexo),Coclea(ErroCoclea),Borda(ErroBorda),Tempo(ErroQuantizar)}
pub struct LoteUtrdCandidato{
    pub inicio_amostras:u64,pub fim_amostras:u64,
    pub emissoes:Vec<EmissaoUtrdCandidata>,
}
pub struct TransdutorAuditivoCandidato{
    reflexo:ReflexoV18,cocleas:[CocleaContinua;2],bordas:[BordaV18;2],
    proxima_amostra:u64,bloqueado:bool,
}
impl TransdutorAuditivoCandidato{
    pub fn novo(hw:HardwareAuditivoV18,b:HardwareBordaV18)->Result<Self,ErroTransdutor>{
        if b.pontos.len()!=64||b.pontos.iter().map(Vec::len).sum::<usize>()!=21731{return Err(ErroTransdutor::Dados);}
        Ok(Self{
            reflexo:ReflexoV18::novo(hw.reflexo,2).map_err(ErroTransdutor::Reflexo)?,
            cocleas:[CocleaContinua::nova(hw.coclea.clone()).map_err(ErroTransdutor::Coclea)?,CocleaContinua::nova(hw.coclea).map_err(ErroTransdutor::Coclea)?],
            bordas:[BordaV18::nova_utrd(b.pontos.clone(),b.calibracao).map_err(ErroTransdutor::Borda)?,BordaV18::nova_utrd(b.pontos,b.calibracao).map_err(ErroTransdutor::Borda)?],
            proxima_amostra:0,bloqueado:false,
        })
    }
    fn executar(&mut self,pre_microfone:&[Vec<f64>;2],microfone:&[Vec<f64>;2],cap_faixa:usize)->Result<LoteUtrdCandidato,ErroTransdutor>{
        let n=microfone[0].len();
        if n==0||cap_faixa==0||microfone.iter().chain(pre_microfone).any(|v|v.len()!=n||v.iter().any(|x|!x.is_finite())){return Err(ErroTransdutor::Dados);}
        let ini=self.proxima_amostra;
        let fim=ini.checked_add(u64::try_from(n).map_err(|_|ErroTransdutor::Capacidade)?).ok_or(ErroTransdutor::Capacidade)?;
        // A referência usa índice de amostra convertido a binário64.
        // Não ultrapassar sua capacidade de representar cada índice.
        if fim>(1u64<<53){return Err(ErroTransdutor::Capacidade);}
        let t0=ini as f64/48000.0;
        let (_,aten)=self.reflexo.processar(pre_microfone).map_err(ErroTransdutor::Reflexo)?;
        let mut emissoes=Vec::new();
        for ear in 0..2{
            let d=self.cocleas[ear].processar(&microfone[ear],&aten).map_err(ErroTransdutor::Coclea)?;
            let es=self.bordas[ear].rodar(&d,t0,cap_faixa).map_err(ErroTransdutor::Borda)?;
            let utrd=if ear==0{UtrdAuditiva::Esquerda}else{UtrdAuditiva::Direita};
            for(faixa,es)in es.into_iter().enumerate(){
                emissoes.try_reserve(es.eventos.len()).map_err(|_|ErroTransdutor::Capacidade)?;
                for e in es.eventos{
                    let t=teto_fs(e.instante_bits).map_err(ErroTransdutor::Tempo)?;
                    emissoes.push(EmissaoUtrdCandidata{origem:OrigemTransdutiva{utrd,faixa:faixa as u8,ponto:e.ponto},
                        instante_bits_v18:e.instante_bits,instante_candidato:t.instante,quantizacao_necessaria:t.arredondado,magnitude_bruta:1});
                }
            }
        }
        // Mantém a representação do lote por ouvido, faixa e ordem
        // de emissão do original. Não usar essa ordem de armazenamento
        // como ordem causal; a agenda comum agrupa instantes.
        self.proxima_amostra=fim;
        Ok(LoteUtrdCandidato{inicio_amostras:ini,fim_amostras:fim,emissoes})
    }
    pub fn processar(&mut self,pre_microfone:&[Vec<f64>;2],microfone:&[Vec<f64>;2],cap_faixa:usize)->Result<LoteUtrdCandidato,ErroTransdutor>{
        if self.bloqueado{return Err(ErroTransdutor::Bloqueado);}
        match self.executar(pre_microfone,microfone,cap_faixa){Ok(v)=>Ok(v),Err(e)=>{self.bloqueado=true;Err(e)}}
    }
}
