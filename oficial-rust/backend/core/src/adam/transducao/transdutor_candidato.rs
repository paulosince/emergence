//! S135: união dos componentes candidatos da Utrd V18. A saída
//! preserva origem e instante float da borda para auditoria; a projeção
//! em 1 fs permanece candidata, não pode ser injetada como motor oficial.
//! A Utrd não simula Upros, nem cria uma ligação por conta própria.
use crate::Instante;
use super::{hardware_v18::{HardwareAuditivoV18,HardwareBordaV18},coclea_v18::{CocleaContinua,ErroCoclea},
    reflexo_v18::{ReflexoV18,ErroReflexo},motor_v18::{BordaV18,ErroBorda},quanta::{teto_fs,teto_amostra_fs,ErroQuantizar}};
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
    /// S229: prova da composição do relógio amostral da execução.
    /// O observador legado mantém None; bits absolutos não são fonte
    /// do instante quando a fase local está presente.
    pub cruzamento_amostral:Option<(i64,u64)>,
    /// Emissão bruta unitária V18; não é repasse de Upro.
    pub magnitude_bruta:u8,
}
#[derive(Debug,PartialEq,Eq)]
pub enum ErroTransdutor{Dados,Capacidade,Bloqueado,Reflexo(ErroReflexo),Coclea(ErroCoclea),Borda(ErroBorda),Tempo(ErroQuantizar)}
pub struct LoteUtrdCandidato{
    pub inicio_amostras:u64,pub fim_amostras:u64,
    pub emissoes:Vec<EmissaoUtrdCandidata>,
}
/// S193: prova exata de ciclo de silêncio. Se a busca não encontrar
/// ciclo, retorna progresso parcial; não inventa repouso ou apaga estado.
pub struct SilencioProcessado{
    pub lote:LoteUtrdCandidato,pub processadas:u64,pub saltadas:u64,pub periodo_comprovado:Option<u64>,
}
pub struct TransdutorAuditivoCandidato{
    reflexo:ReflexoV18,cocleas:[CocleaContinua;2],bordas:[BordaV18;2],
    proxima_amostra:u64,bloqueado:bool,relogio_amostral:bool,
}
impl TransdutorAuditivoCandidato{
    pub fn novo(hw:HardwareAuditivoV18,b:HardwareBordaV18)->Result<Self,ErroTransdutor>{
        if b.pontos.len()!=64||b.pontos.iter().map(Vec::len).sum::<usize>()!=21731{return Err(ErroTransdutor::Dados);}
        Ok(Self{
            reflexo:ReflexoV18::novo(hw.reflexo,2).map_err(ErroTransdutor::Reflexo)?,
            cocleas:[CocleaContinua::nova(hw.coclea.clone()).map_err(ErroTransdutor::Coclea)?,CocleaContinua::nova(hw.coclea).map_err(ErroTransdutor::Coclea)?],
            bordas:[BordaV18::nova_utrd(b.pontos.clone(),b.calibracao).map_err(ErroTransdutor::Borda)?,BordaV18::nova_utrd(b.pontos,b.calibracao).map_err(ErroTransdutor::Borda)?],
            proxima_amostra:0,bloqueado:false,relogio_amostral:false,
        })
    }
    /// S205: modo de execução candidato com cursor amostral inteiro
    /// e primeira fração local não anterior em fs. O legado permanece
    /// observador independente; o cálculo da fase ainda é aproximado
    /// e requer a auditoria offline S141/S164.
    pub fn novo_relogio_amostral(hw:HardwareAuditivoV18,b:HardwareBordaV18)->Result<Self,ErroTransdutor>{
        let mut x=Self::novo(hw,b)?;x.relogio_amostral=true;Ok(x)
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
            let es=if self.relogio_amostral{self.bordas[ear].rodar_amostras(&d,ini,cap_faixa)}else{self.bordas[ear].rodar(&d,t0,cap_faixa)}.map_err(ErroTransdutor::Borda)?;
            let utrd=if ear==0{UtrdAuditiva::Esquerda}else{UtrdAuditiva::Direita};
            for(faixa,es)in es.into_iter().enumerate(){
                emissoes.try_reserve(es.eventos.len()).map_err(|_|ErroTransdutor::Capacidade)?;
                if es.cruzamentos.len()!=es.eventos.len(){return Err(ErroTransdutor::Dados);}
                for (e,(ig,fr)) in es.eventos.into_iter().zip(es.cruzamentos){
                    let t=if self.relogio_amostral{teto_amostra_fs(ig,fr)}else{teto_fs(e.instante_bits)}.map_err(ErroTransdutor::Tempo)?;
                    emissoes.push(EmissaoUtrdCandidata{origem:OrigemTransdutiva{utrd,faixa:faixa as u8,ponto:e.ponto},
                        instante_bits_v18:e.instante_bits,instante_candidato:t.instante,quantizacao_necessaria:t.arredondado,cruzamento_amostral:self.relogio_amostral.then_some((ig,fr)),magnitude_bruta:1});
                }
            }
        }
        // Mantém a representação do lote por ouvido, faixa e ordem
        // de emissão do original. Não usar essa ordem de armazenamento
        // como ordem causal; a agenda comum agrupa instantes.
        self.proxima_amostra=fim;
        Ok(LoteUtrdCandidato{inicio_amostras:ini,fim_amostras:fim,emissoes})
    }
    fn estado_acustico_bits(&self)->Vec<u64>{
        let mut v=self.reflexo.estado_bits();for c in &self.cocleas{v.extend(c.estado_bits());}v
    }
    /// Repetir somente um bloco de zeros cujo estado acústico final
    /// coincide BIT A BIT com o inicial e em que a borda NÃO ativou
    /// nenhum ponto. Por indução, blocos idênticos não alteram estado
    /// nem produzem incidência. O cursor absoluto avança; a próxima
    /// ativação consulta o gap real desde seu último índice. Não
    /// substituir pressão desconhecida por silêncio e não saltar efeitos
    /// de outros mecanismos do Sdom.
    pub fn silencio_com_salto_exato(&mut self,n:u64,passo:usize,max_busca:u64,cap:usize)->Result<SilencioProcessado,ErroTransdutor>{
        if self.bloqueado{return Err(ErroTransdutor::Bloqueado);}
        if n==0||passo==0||max_busca==0||cap==0{return Err(ErroTransdutor::Dados);}
        let inicio=self.proxima_amostra;let fim=inicio.checked_add(n).filter(|&v|v<=1u64<<53).ok_or(ErroTransdutor::Capacidade)?;
        let(mut processadas,mut saltadas)=(0u64,0u64);let mut periodo=None;let mut emissoes=vec![];
        while self.proxima_amostra<fim&&processadas<max_busca{
            let q=(fim-self.proxima_amostra).min(passo as u64).min(max_busca-processadas);
            let zeros=[vec![0.;q as usize],vec![0.;q as usize]];
            let antes=self.estado_acustico_bits();let lote=self.processar(&zeros,&zeros,cap)?;
            processadas+=q;let sem=lote.emissoes.is_empty()&&self.bordas.iter().all(|b|b.ultima_sem_ativacao());
            emissoes.extend(lote.emissoes);
            if q==passo as u64&&sem&&self.estado_acustico_bits()==antes{
                periodo=Some(q);let salto=(fim-self.proxima_amostra)/q*q;
                if salto>0{
                    for b in &mut self.bordas{if let Err(e)=b.avancar_cursor_sem_ativacao(salto){self.bloqueado=true;return Err(ErroTransdutor::Borda(e));}}
                    self.proxima_amostra+=salto;saltadas+=salto;
                }
                let resto=fim-self.proxima_amostra;
                if resto>0{let zeros=[vec![0.;resto as usize],vec![0.;resto as usize]];let lote=self.processar(&zeros,&zeros,cap)?;processadas+=resto;emissoes.extend(lote.emissoes);}
                break;
            }
        }
        Ok(SilencioProcessado{lote:LoteUtrdCandidato{inicio_amostras:inicio,fim_amostras:self.proxima_amostra,emissoes},processadas,saltadas,periodo_comprovado:periodo})
    }
    pub fn processar(&mut self,pre_microfone:&[Vec<f64>;2],microfone:&[Vec<f64>;2],cap_faixa:usize)->Result<LoteUtrdCandidato,ErroTransdutor>{
        if self.bloqueado{return Err(ErroTransdutor::Bloqueado);}
        match self.executar(pre_microfone,microfone,cap_faixa){Ok(v)=>Ok(v),Err(e)=>{self.bloqueado=true;Err(e)}}
    }
}

#[cfg(test)]
mod testes{
    use super::*;
    use crate::adam::transducao::hardware_v18::Leitor;
    #[test]
    fn s205_cadeia_real_relogio_amostral_apos_silencio(){
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let mut a=TransdutorAuditivoCandidato::novo_relogio_amostral(hw.clone(),b.clone()).unwrap();
        let mut refa=TransdutorAuditivoCandidato::novo(hw,b).unwrap();
        let comparar=|a:&LoteUtrdCandidato,b:&LoteUtrdCandidato|{
            assert_eq!((a.inicio_amostras,a.fim_amostras,a.emissoes.len()),(b.inicio_amostras,b.fim_amostras,b.emissoes.len()));
            let(mut dif,mut max)=(0,0u128);
            for (x,y) in a.emissoes.iter().zip(&b.emissoes){
                assert_eq!((x.origem,x.instante_bits_v18,x.magnitude_bruta),(y.origem,y.instante_bits_v18,y.magnitude_bruta));
                let d=x.instante_candidato.femtossegundos().abs_diff(y.instante_candidato.femtossegundos());if d>0{dif+=1;max=max.max(d);}
            }(dif,max)
        };
        let x=a.processar(&p,&p,500000).unwrap();let y=refa.processar(&p,&p,500000).unwrap();
        let (d0,m0)=comparar(&x,&y);
        let longo=8*3600*48000u64;
        let x=a.silencio_com_salto_exato(longo,4096,30*48000,500000).unwrap();
        let y=refa.silencio_com_salto_exato(longo,4096,30*48000,500000).unwrap();
        assert_eq!((x.saltadas,x.periodo_comprovado),(y.saltadas,y.periodo_comprovado));assert!(x.saltadas>0);
        let _=comparar(&x.lote,&y.lote);
        let x=a.processar(&p,&p,500000).unwrap();let y=refa.processar(&p,&p,500000).unwrap();
        let (d8,m8)=comparar(&x,&y);assert_eq!(a.estado_acustico_bits(),refa.estado_acustico_bits());
        assert!(!x.emissoes.is_empty());
        println!("S205 cadeia real: inicial dif_fs={} max_fs={} após8h dif_fs={} max_fs={} eventos={} (origens, magnitude e observador idênticos; fase ainda candidata)",d0,m0,d8,m8,x.emissoes.len());
    }
    #[test]
    fn s193_silencio_exato_vs_bloco_literal_e_salto_de_horas(){
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let mut a=TransdutorAuditivoCandidato::novo(hw.clone(),b.clone()).unwrap();let mut refe=TransdutorAuditivoCandidato::novo(hw,b).unwrap();
        assert_eq!(a.processar(&p,&p,500000).unwrap().emissoes,refe.processar(&p,&p,500000).unwrap().emissoes);
        let curto=4*48000u64;let passo=4096usize;
        let x=a.silencio_com_salto_exato(curto,passo,curto,500000).unwrap();
        assert_eq!(x.lote.fim_amostras-x.lote.inicio_amostras,curto);
        let mut es=vec![];let mut rest=curto;
        while rest>0{let n=rest.min(passo as u64);let z=[vec![0.;n as usize],vec![0.;n as usize]];es.extend(refe.processar(&z,&z,500000).unwrap().emissoes);rest-=n;}
        assert_eq!(es,x.lote.emissoes);assert_eq!(refe.proxima_amostra,a.proxima_amostra);assert_eq!(refe.estado_acustico_bits(),a.estado_acustico_bits());
        assert_eq!(a.processar(&p,&p,500000).unwrap().emissoes,refe.processar(&p,&p,500000).unwrap().emissoes);
        let longo=8*3600*48000u64;let y=a.silencio_com_salto_exato(longo,passo,30*48000,500000).unwrap();
        println!("S193 curto={} saltadas={} período={:?} eventos={} longo_processadas={} saltadas={} período={:?} eventos={} fim_amostras={}",curto,x.saltadas,x.periodo_comprovado,x.lote.emissoes.len(),y.processadas,y.saltadas,y.periodo_comprovado,y.lote.emissoes.len(),y.lote.fim_amostras);
        if y.saltadas>0{assert_eq!(y.lote.fim_amostras-y.lote.inicio_amostras,longo);let e=a.processar(&p,&p,500000).unwrap();
            println!("S193 estímulo após 8h sem reset, emissões={} início_amostras={}",e.emissoes.len(),e.inicio_amostras);assert!(!e.emissoes.is_empty());}
        // Se a busca não demonstrar ciclo, o gap não é saltado.
    }
    #[test]
    fn lote_bruto_com_origem_fisica_tipificada(){
        let (Ok(fp),Ok(bp))=(std::env::var("V18_FILTRO_REFERENCIA"),std::env::var("V18_HARDWARE_BORDA"))else{return;};
        let dados=std::fs::read(fp).unwrap();let mut l=Leitor::novo(&dados);
        let hw=HardwareAuditivoV18::ler_prefixo(&mut l).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(bp).unwrap()).unwrap();
        assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let pressao=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let mut trans=TransdutorAuditivoCandidato::novo(hw.clone(),b.clone()).unwrap();
        let mut reflexo=ReflexoV18::novo(hw.reflexo,2).unwrap();
        let mut co=[CocleaContinua::nova(hw.coclea.clone()).unwrap(),CocleaContinua::nova(hw.coclea).unwrap()];
        let mut bo=[BordaV18::nova_utrd(b.pontos.clone(),b.calibracao).unwrap(),BordaV18::nova_utrd(b.pontos,b.calibracao).unwrap()];
        let mut total=0usize;
        for (ini,fim) in [(0,1920),(1920,3840),(3840,7680)]{
            let x=[pressao[0][ini..fim].to_vec(),pressao[1][ini..fim].to_vec()];
            let lote=trans.processar(&x,&x,500000).unwrap();
            assert_eq!((lote.inicio_amostras,lote.fim_amostras),(ini as u64,fim as u64));
            let (_,at)=reflexo.processar(&x).unwrap();
            let mut k=0;
            for ear in 0..2{
                let d=co[ear].processar(&x[ear],&at).unwrap();
                for(faixa,es) in bo[ear].rodar(&d,ini as f64/48000.0,500000).unwrap().iter().enumerate(){
                    for e in &es.eventos{
                        let a=lote.emissoes[k];let t=teto_fs(e.instante_bits).unwrap();
                        assert_eq!(a.origem,OrigemTransdutiva{utrd:if ear==0{UtrdAuditiva::Esquerda}else{UtrdAuditiva::Direita},faixa:faixa as u8,ponto:e.ponto});
                        assert_eq!((a.instante_bits_v18,a.instante_candidato,a.quantizacao_necessaria,a.magnitude_bruta),(e.instante_bits,t.instante,t.arredondado,1));
                        assert!(e.repasse_virtual_bits.is_none());k+=1;
                    }
                }
            }
            assert_eq!(k,lote.emissoes.len());total+=k;
        }
        println!("S135 {total} emissões Utrd reais da cadeia candidata, identidade e timestamp preservados na fronteira; não certifica equivalência S132");
        assert_eq!(total,349424);
        assert!(matches!(trans.processar(&[vec![],vec![]],&[vec![],vec![]],500000),Err(ErroTransdutor::Dados)));
        assert!(matches!(trans.processar(&[vec![0.],vec![0.]],&[vec![0.],vec![0.]],500000),Err(ErroTransdutor::Bloqueado)));
    }
}
