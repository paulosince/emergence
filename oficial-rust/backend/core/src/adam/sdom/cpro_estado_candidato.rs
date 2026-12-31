//! S171: contrato de relógio individual para Upro guiada na Cpro.
//! Não autoriza material, não inventa condução a uma Uint, não decide
//! o destino/efeito da incidência que encontra a ponta móvel. Só
//! calcula quando e em qual estado físico ela a encontra. No piloto
//! V20 o crescimento inicial começava na primeira incidência; aqui o
//! nascimento é uma entrada EXPLÍCITA, não inferido por esta API.
use std::collections::BTreeMap;
use crate::{Instante,Duracao};
use crate::adam::transducao::transdutor_candidato::OrigemTransdutiva;
use super::upro_distal_ril::TemposCproCompleta;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCpro{Ausente,Duplicada,AntesNascimento,ForaDeOrdem,Capacidade,Identidade,Tempo,PreparacaoObsoleta}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LugarPonta{DentroCpro,NaSaidaCpro}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IncidenciaCpro{pub origem:OrigemTransdutiva,pub ordinal:u64,pub fonte:Instante,pub magnitude:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EncontroPonta{pub incidencia:IncidenciaCpro,pub instante:Instante,pub lugar:LugarPonta}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EstadoUproGuiada{pub nascimento:Instante,pub prazo_saida:Instante,ultimo:Option<Instante>,ordinal:u64}
pub struct EstadoCproCandidato{perfis:BTreeMap<OrigemTransdutiva,TemposCproCompleta>,ativas:BTreeMap<OrigemTransdutiva,EstadoUproGuiada>,geracao:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct InicioCproCandidato{pub origem:OrigemTransdutiva,pub instante:Instante,pub prazo_saida:Instante}
pub struct LoteCproPreparado{geracao:u64,estados:BTreeMap<OrigemTransdutiva,EstadoUproGuiada>,pub inicios:Vec<InicioCproCandidato>,pub encontros:Vec<EncontroPonta>}
impl EstadoCproCandidato{
    /// Perfis são contratos geométricos candidatos; seu conteúdo deve
    /// ser certificado separadamente. Não instala corpos ao carregar.
    pub fn novo(perfis:BTreeMap<OrigemTransdutiva,TemposCproCompleta>)->Result<Self,ErroCpro>{
        for t in perfis.values(){
            let a=t.crescimento.duracao.femtossegundos();let b=t.conducao.duracao.femtossegundos();
            let max=b.checked_mul(10).ok_or(ErroCpro::Capacidade)?;
            if a==0||b==0||a>max||max-a>9{return Err(ErroCpro::Tempo);}
        }
        Ok(Self{perfis,ativas:BTreeMap::new(),geracao:0})
    }
    pub fn estado(&self,o:OrigemTransdutiva)->Option<EstadoUproGuiada>{self.ativas.get(&o).copied()}
    pub fn quantidade(&self)->usize{self.ativas.len()}
    /// Ações futuras devem fornecer prova de origem/material e evento
    /// causal. Este método somente registra o relógio do nascimento.
    pub fn iniciar(&mut self,o:OrigemTransdutiva,quando:Instante)->Result<EstadoUproGuiada,ErroCpro>{
        if self.ativas.contains_key(&o){return Err(ErroCpro::Duplicada);}
        let p=self.perfis.get(&o).ok_or(ErroCpro::Ausente)?;
        let prazo_saida=quando.somar(p.crescimento.duracao).ok_or(ErroCpro::Capacidade)?;
        let e=EstadoUproGuiada{nascimento:quando,prazo_saida,ultimo:None,ordinal:0};
        self.geracao=self.geracao.checked_add(1).ok_or(ErroCpro::Capacidade)?;
        self.ativas.insert(o,e);Ok(e)
    }
    /// Encontro pela mesma trajetória física, velocidade relativa
    /// vc-vg. Para vg=vc/10, tempo móvel = nascimento +
    /// ceil((emissão-nascimento)*10/9). Se a ponta alcança a saída
    /// primeiro, encontro pela condução no comprimento completo.
    /// Na coincidência de quanta, não inventar ordem subquantum;
    /// classificar pelo estado da ponta no próprio quantum de encontro.
    pub fn receber(&mut self,o:OrigemTransdutiva,fonte:Instante,magnitude:u64)->Result<EncontroPonta,ErroCpro>{
        let p=self.perfis.get(&o).ok_or(ErroCpro::Ausente)?;
        let u=self.ativas.get_mut(&o).ok_or(ErroCpro::Ausente)?;
        let geracao=self.geracao.checked_add(1).ok_or(ErroCpro::Capacidade)?;
        let r=Self::receber_em_estado(p,u,o,fonte,magnitude)?;self.geracao=geracao;Ok(r)
    }
    fn receber_em_estado(p:&TemposCproCompleta,u:&mut EstadoUproGuiada,o:OrigemTransdutiva,fonte:Instante,magnitude:u64)->Result<EncontroPonta,ErroCpro>{
        if magnitude==0{return Err(ErroCpro::Identidade);}
        if u.ultimo.is_some_and(|t|fonte<t){return Err(ErroCpro::ForaDeOrdem);}
        let dt=fonte.femtossegundos().checked_sub(u.nascimento.femtossegundos()).ok_or(ErroCpro::AntesNascimento)?;
        let d=dt.checked_add(dt/9).and_then(|x|x.checked_add(u128::from(dt%9!=0))).ok_or(ErroCpro::Capacidade)?;
        let movel=u.nascimento.somar(Duracao::de_femtossegundos(d)).ok_or(ErroCpro::Capacidade)?;
        let fixo=fonte.somar(p.conducao.duracao).ok_or(ErroCpro::Capacidade)?;
        let t=movel.min(fixo);
        let lugar=if t<u.prazo_saida{LugarPonta::DentroCpro}else{LugarPonta::NaSaidaCpro};
        let ordinal=u.ordinal;let prox=ordinal.checked_add(1).ok_or(ErroCpro::Capacidade)?;
        u.ordinal=prox;u.ultimo=Some(fonte);
        Ok(EncontroPonta{incidencia:IncidenciaCpro{origem:o,ordinal,fonte,magnitude},instante:t,lugar})
    }
    /// S176: retomada explícita do gatilho do piloto V203: primeira
    /// emissão na própria raiz inicia o relógio da Upro guiada.
    /// Só estações/raízes atingidas são preparadas. Nenhuma Upro é
    /// criada pela mera existência de um perfil de hardware.
    pub fn preparar_lote(&self,t:Instante,emissoes:&[(OrigemTransdutiva,u64)])->Result<LoteCproPreparado,ErroCpro>{
        self.geracao.checked_add(1).ok_or(ErroCpro::Capacidade)?;
        let mut estados=BTreeMap::new();let mut inicios=vec![];let mut encontros=vec![];
        for &(o,m) in emissoes{
            let p=self.perfis.get(&o).ok_or(ErroCpro::Ausente)?;
            if !estados.contains_key(&o){
                let u=if let Some(u)=self.ativas.get(&o){*u}else{
                    let prazo_saida=t.somar(p.crescimento.duracao).ok_or(ErroCpro::Capacidade)?;
                    inicios.push(InicioCproCandidato{origem:o,instante:t,prazo_saida});
                    EstadoUproGuiada{nascimento:t,prazo_saida,ultimo:None,ordinal:0}
                };estados.insert(o,u);
            }
            encontros.push(Self::receber_em_estado(p,estados.get_mut(&o).unwrap(),o,t,m)?);
        }
        Ok(LoteCproPreparado{geracao:self.geracao,estados,inicios,encontros})
    }
    pub fn confirmar_lote(&mut self,p:LoteCproPreparado)->Result<(Vec<InicioCproCandidato>,Vec<EncontroPonta>),ErroCpro>{
        if p.geracao!=self.geracao{return Err(ErroCpro::PreparacaoObsoleta);}
        self.geracao=self.geracao.checked_add(1).ok_or(ErroCpro::Capacidade)?;
        self.ativas.extend(p.estados);Ok((p.inicios,p.encontros))
    }
}

const MAGIC_CPRO_CHECKPOINT:&[u8;8]=b"V21CPR01";
fn gravar_origem(b:&mut Vec<u8>,o:OrigemTransdutiva){
    use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
    b.push(match o.utrd{UtrdAuditiva::Esquerda=>0,UtrdAuditiva::Direita=>1});b.push(o.faixa);b.extend_from_slice(&o.ponto.to_le_bytes());
}
struct LeitorCheckpointCpro<'a>{d:&'a[u8],i:usize}
impl<'a> LeitorCheckpointCpro<'a>{
    fn bytes<const N:usize>(&mut self)->Result<[u8;N],ErroCpro>{let j=self.i.checked_add(N).ok_or(ErroCpro::Capacidade)?;let a=self.d.get(self.i..j).ok_or(ErroCpro::Identidade)?.try_into().map_err(|_|ErroCpro::Identidade)?;self.i=j;Ok(a)}
    fn u64(&mut self)->Result<u64,ErroCpro>{Ok(u64::from_le_bytes(self.bytes()?))}
    fn u32(&mut self)->Result<u32,ErroCpro>{Ok(u32::from_le_bytes(self.bytes()?))}
    fn u128(&mut self)->Result<u128,ErroCpro>{Ok(u128::from_le_bytes(self.bytes()?))}
    fn t(&mut self)->Result<Instante,ErroCpro>{Ok(Instante::de_femtossegundos(self.u128()?))}
    fn origem(&mut self)->Result<OrigemTransdutiva,ErroCpro>{
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        let utrd=match self.bytes::<1>()?[0]{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return Err(ErroCpro::Identidade)};
        let faixa=self.bytes::<1>()?[0];if faixa>=64{return Err(ErroCpro::Identidade);}
        Ok(OrigemTransdutiva{utrd,faixa,ponto:self.u32()?})
    }
}
fn tempo_bin(b:&mut Vec<u8>,t:Instante){b.extend_from_slice(&t.femtossegundos().to_le_bytes());}
impl EstadoCproCandidato{
    /// S458: estado íntegro dos relógios da Cpro, não instância
    /// do universo inteiro. Chamar em fronteira confirmada do
    /// motor; não admite um LoteCproPreparado parcialmente
    /// aplicado. Perfis são hardware imutável, cotejados na
    /// restauração, não reconstruídos de uma aproximação.
    pub(crate) fn checkpoint(&self,limite:usize)->Result<Vec<u8>,ErroCpro>{
        if self.perfis.len()>limite||self.ativas.len()>limite{return Err(ErroCpro::Capacidade);}
        let mut b=Vec::new();b.extend_from_slice(MAGIC_CPRO_CHECKPOINT);b.extend_from_slice(&self.geracao.to_le_bytes());
        b.extend_from_slice(&(self.perfis.len() as u64).to_le_bytes());
        for (&o,p) in &self.perfis{
            gravar_origem(&mut b,o);
            for a in [p.crescimento,p.conducao]{b.extend_from_slice(&a.duracao.femtossegundos().to_le_bytes());b.extend_from_slice(&a.precisao_bits.to_le_bytes());}
        }
        b.extend_from_slice(&(self.ativas.len() as u64).to_le_bytes());
        for (&o,a) in &self.ativas{
            gravar_origem(&mut b,o);tempo_bin(&mut b,a.nascimento);tempo_bin(&mut b,a.prazo_saida);
            match a.ultimo{None=>b.push(0),Some(t)=>{b.push(1);tempo_bin(&mut b,t);}}
            b.extend_from_slice(&a.ordinal.to_le_bytes());
        }
        Ok(b)
    }
    pub(crate) fn restaurar(perfis:BTreeMap<OrigemTransdutiva,TemposCproCompleta>,dados:&[u8],limite:usize)
        ->Result<Self,ErroCpro>{
        let mut s=Self::novo(perfis)?;let mut l=LeitorCheckpointCpro{d:dados,i:0};
        if l.bytes::<8>()?!=*MAGIC_CPRO_CHECKPOINT{return Err(ErroCpro::Identidade);}
        s.geracao=l.u64()?;
        let n=usize::try_from(l.u64()?).map_err(|_|ErroCpro::Capacidade)?;
        if n!=s.perfis.len()||n>limite{return Err(ErroCpro::Identidade);}
        for (&o,p) in &s.perfis{
            if l.origem()?!=o{return Err(ErroCpro::Identidade);}
            for a in [p.crescimento,p.conducao]{if l.u128()?!=a.duracao.femtossegundos()||l.u32()?!=a.precisao_bits{return Err(ErroCpro::Identidade);}}
        }
        let n=usize::try_from(l.u64()?).map_err(|_|ErroCpro::Capacidade)?;
        if n>limite||n>s.perfis.len()||(n>0&&s.geracao==0){return Err(ErroCpro::Identidade);}
        let mut anterior=None;
        for _ in 0..n{
            let o=l.origem()?;if anterior.is_some_and(|a|a>=o){return Err(ErroCpro::Identidade);}anterior=Some(o);
            let nascimento=l.t()?;let prazo_saida=l.t()?;
            let ultimo=match l.bytes::<1>()?[0]{0=>None,1=>Some(l.t()?),_=>return Err(ErroCpro::Identidade)};
            let ordinal=l.u64()?;
            let p=s.perfis.get(&o).ok_or(ErroCpro::Ausente)?;
            if nascimento.somar(p.crescimento.duracao)!=Some(prazo_saida)||ultimo.is_some_and(|t|t<nascimento)||(ultimo.is_none())!=(ordinal==0){return Err(ErroCpro::Identidade);}
            s.ativas.insert(o,EstadoUproGuiada{nascimento,prazo_saida,ultimo,ordinal});
        }
        if l.i!=dados.len(){return Err(ErroCpro::Identidade);}
        Ok(s)
    }
}
/// Codec do evento físico EncontroCpro. Mantém origem, ordinal,
/// fonte, magnitude, instante de encontro e lugar; não recalcula
/// o evento no destino durante a retomada.
pub(crate) fn codificar_encontro(e:&EncontroPonta)->Vec<u8>{
    let mut b=Vec::new();gravar_origem(&mut b,e.incidencia.origem);b.extend_from_slice(&e.incidencia.ordinal.to_le_bytes());
    tempo_bin(&mut b,e.incidencia.fonte);b.extend_from_slice(&e.incidencia.magnitude.to_le_bytes());tempo_bin(&mut b,e.instante);
    b.push(match e.lugar{LugarPonta::DentroCpro=>0,LugarPonta::NaSaidaCpro=>1});b
}
pub(crate) fn decodificar_encontro(d:&[u8])->Result<EncontroPonta,ErroCpro>{
    let mut l=LeitorCheckpointCpro{d,i:0};let origem=l.origem()?;let ordinal=l.u64()?;let fonte=l.t()?;let magnitude=l.u64()?;let instante=l.t()?;
    let lugar=match l.bytes::<1>()?[0]{0=>LugarPonta::DentroCpro,1=>LugarPonta::NaSaidaCpro,_=>return Err(ErroCpro::Identidade)};
    if l.i!=d.len()||instante<fonte||magnitude==0{return Err(ErroCpro::Identidade);}
    Ok(EncontroPonta{incidencia:IncidenciaCpro{origem,ordinal,fonte,magnitude},instante,lugar})
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::upro_tempo::AtrasoCertificado;
    use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;

    #[test]
    fn s458_checkpoint_cpro_e_agenda(){
        use crate::tempo::agenda::{Agenda,ErroCheckpointAgenda};
        use std::path::PathBuf;
        let o=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:0,ponto:1};
        let b=OrigemTransdutiva{ponto:2,..o};
        let d=|n|AtrasoCertificado{duracao:Duracao::de_femtossegundos(n),precisao_bits:0};
        let p=TemposCproCompleta{crescimento:d(1000),conducao:d(100)};
        let perfis=BTreeMap::from([(o,p),(b,p)]);
        let enc=|e:&EncontroPonta|Ok(codificar_encontro(e));
        let dec=|e:&[u8]|decodificar_encontro(e).map_err(|_|ErroCheckpointAgenda::Evento);
        let t=Instante::de_femtossegundos;
        let continuar=|mut c:EstadoCproCandidato,mut a:Agenda<EncontroPonta>|{
            let mut out=vec![];
            // Novos lotes de fontes e encontros realmente colocados
            // na agenda, mesma sequência nos dois processos.
            for (ts,origem,m) in [(450,o,4),(480,b,5),(900,o,6),(901,b,7),(1200,o,8)]{
                while a.proximo().is_some_and(|x|x<t(ts)){
                    let l=a.abrir_proximo().unwrap().unwrap();for e in l.eventos{out.extend(codificar_encontro(&e));}a.fechar().unwrap();
                }
                let e=c.receber(origem,t(ts),m).unwrap();a.agendar(e.instante,e).unwrap();
            }
            while let Some(l)=a.abrir_proximo().unwrap(){for e in l.eventos{out.extend(codificar_encontro(&e));}a.fechar().unwrap();}
            out.extend(c.checkpoint(10).unwrap());out.extend(a.checkpoint(1<<20,100,enc).unwrap());out
        };
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();
        let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(PathBuf::from);
        if modo=="retomar"{
            let pasta=pasta.unwrap();let c=EstadoCproCandidato::restaurar(perfis,&std::fs::read(pasta.join("cpro.bin")).unwrap(),10).unwrap();
            let a=Agenda::restaurar(&std::fs::read(pasta.join("agenda.bin")).unwrap(),1<<20,100,dec).unwrap();
            assert_eq!(continuar(c,a),std::fs::read(pasta.join("continuo.bin")).unwrap());
            println!("S458 Cpro + agenda de encontros retomadas em outro runner; traço completo restante idêntico");return;
        }
        let mut c=EstadoCproCandidato::novo(perfis.clone()).unwrap();let mut a=Agenda::nova();
        for (ts,origem,m) in [(0,o,1),(10,b,2),(200,o,3),(410,b,9)]{
            if c.estado(origem).is_none(){c.iniciar(origem,t(ts)).unwrap();}
            while a.proximo().is_some_and(|x|x<t(ts)){
                let l=a.abrir_proximo().unwrap().unwrap();assert!(!l.eventos.is_empty());a.fechar().unwrap();
            }
            let e=c.receber(origem,t(ts),m).unwrap();a.agendar(e.instante,e).unwrap();
        }
        assert!(a.proximo().is_some_and(|x|x>t(410)));
        let bc=c.checkpoint(10).unwrap();let ba=a.checkpoint(1<<20,100,enc).unwrap();
        assert_eq!(EstadoCproCandidato::restaurar(perfis.clone(),&bc,10).unwrap().checkpoint(10).unwrap(),bc);
        for i in 0..bc.len(){assert!(EstadoCproCandidato::restaurar(perfis.clone(),&bc[..i],10).is_err());}
        let mut outro=perfis.clone();outro.insert(o,TemposCproCompleta{crescimento:d(2000),conducao:d(200)});
        assert!(EstadoCproCandidato::restaurar(outro,&bc,10).is_err());
        let esperado=continuar(c,a);
        assert_eq!(continuar(EstadoCproCandidato::restaurar(perfis,&bc,10).unwrap(),Agenda::restaurar(&ba,1<<20,100,dec).unwrap()),esperado);
        if modo=="produzir"{let pasta=pasta.unwrap();std::fs::create_dir_all(&pasta).unwrap();std::fs::write(pasta.join("cpro.bin"),bc).unwrap();std::fs::write(pasta.join("agenda.bin"),ba).unwrap();std::fs::write(pasta.join("continuo.bin"),esperado).unwrap();}
        println!("S458 dois relógios Cpro, incidências em voo reais do componente, perfis incompatíveis recusados, traço contínuo de referência");
    }

    #[test]
    fn s171_encontro_na_ponta_individual_com_tempo_independente(){
        let a=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:0,ponto:1};
        let b=OrigemTransdutiva{ponto:2,..a};
        let d=|n|AtrasoCertificado{duracao:Duracao::de_femtossegundos(n),precisao_bits:0};
        let p=TemposCproCompleta{crescimento:d(1_000_000_000_000_000),conducao:d(100_000_000_000_000)};
        let t=|n|Instante::de_femtossegundos(n);
        let mut s=EstadoCproCandidato::novo(BTreeMap::from([(a,p),(b,p)])).unwrap();
        assert_eq!(s.quantidade(),0);assert_eq!(s.receber(a,t(0),1),Err(ErroCpro::Ausente));
        s.iniciar(a,t(0)).unwrap();s.iniciar(b,t(100)).unwrap();
        assert_eq!(s.iniciar(a,t(0)),Err(ErroCpro::Duplicada));
        let r=s.receber(a,t(0),3).unwrap();assert_eq!((r.instante,r.lugar),(t(0),LugarPonta::DentroCpro));
        let r=s.receber(a,t(450_000_000_000_000),5).unwrap();assert_eq!((r.instante,r.lugar),(t(500_000_000_000_000),LugarPonta::DentroCpro));
        let r=s.receber(b,t(450_000_000_000_100),7).unwrap();assert_eq!(r.instante,t(500_000_000_000_100));
        let r=s.receber(a,t(900_000_000_000_000),9).unwrap();assert_eq!((r.instante,r.lugar),(t(1_000_000_000_000_000),LugarPonta::NaSaidaCpro));
        let r=s.receber(a,t(1_000_000_000_000_000),13).unwrap();assert_eq!((r.instante,r.lugar),(t(1_100_000_000_000_000),LugarPonta::NaSaidaCpro));
        assert_eq!(r.incidencia.ordinal,3);assert_eq!(r.incidencia.magnitude,13);
        assert_eq!(s.receber(a,t(1),1),Err(ErroCpro::ForaDeOrdem));
        println!("S171 encontros físicos separados por origem, sem efeito autorizado ao chegar dentro/na saída da Cpro");
    }
}
