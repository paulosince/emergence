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
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::upro_tempo::AtrasoCertificado;
    use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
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
