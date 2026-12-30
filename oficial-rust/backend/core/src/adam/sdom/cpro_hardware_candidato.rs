//! S175: carregar geometria candidata congelada S172 e relógios
//! próprios de cada raiz. Não rerotear, sortear, procurar parceiro,
//! instalar matéria ou afirmar uma rodada validada.
use std::collections::BTreeMap;
use crate::{Voxel,Duracao,adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
use super::{ril_configuracao::ConfiguracaoRilCandidata,upro_distal_ril::{GuiasDistaisCandidatas,ErroDistal,TemposCproCompleta},
    upro_tempo::AtrasoCertificado};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroHardwareCpro{Formato,Capacidade,Raiz,Distal(ErroDistal),Trajeto,Identidade}
fn n32(b:&[u8])->u32{u32::from_le_bytes(b.try_into().unwrap())}
fn n64(b:&[u8])->i64{i64::from_le_bytes(b.try_into().unwrap())}
fn n128(b:&[u8])->u128{u128::from_le_bytes(b.try_into().unwrap())}
fn o(b:&[u8])->Result<OrigemTransdutiva,ErroHardwareCpro>{
    let utrd=match b[0]{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return Err(ErroHardwareCpro::Identidade)};
    Ok(OrigemTransdutiva{utrd,faixa:b[1],ponto:n32(&b[2..6])})
}
pub struct GeometriaCproCandidata{distal:GuiasDistaisCandidatas,fan:BTreeMap<OrigemTransdutiva,Vec<Voxel>>}
impl GeometriaCproCandidata{
    pub fn ler(c:&ConfiguracaoRilCandidata,guias:&[u8],saidas:&[u8],fan:&[u8])->Result<Self,ErroHardwareCpro>{
        let distal=GuiasDistaisCandidatas::ler_fixas(c,guias,saidas).map_err(ErroHardwareCpro::Distal)?;
        if fan.len()<12||&fan[..8]!=b"V21FAN01"||n32(&fan[8..12]) as usize!=c.raizes().len(){return Err(ErroHardwareCpro::Formato);}
        let mut pos=12;let mut ret=BTreeMap::new();
        while pos<fan.len(){
            let head=fan.get(pos..pos+10).ok_or(ErroHardwareCpro::Formato)?;pos+=10;
            let o=o(head)?;let n=n32(&head[6..10]) as usize;
            if n<2||n>100000{return Err(ErroHardwareCpro::Formato);}
            let end=pos.checked_add(n.checked_mul(24).ok_or(ErroHardwareCpro::Capacidade)?).ok_or(ErroHardwareCpro::Capacidade)?;
            let b=fan.get(pos..end).ok_or(ErroHardwareCpro::Formato)?;pos=end;
            let ps=b.chunks_exact(24).map(|x|Voxel::novo(n64(&x[..8]),n64(&x[8..16]),n64(&x[16..24]))).collect::<Vec<_>>();
            let r=c.raizes().consultar(o).map_err(|_|ErroHardwareCpro::Raiz)?;
            let t=distal.ponto(o,0).map_err(ErroHardwareCpro::Distal)?;let q=distal.ponto(o,1).map_err(ErroHardwareCpro::Distal)?;
            let sg=(i128::from(q.y)-i128::from(t.y)).signum();
            if ps[0]!=r.local_cabeca||ps.last()!=Some(&t)||sg==0||ps.windows(2).any(|x|(i128::from(x[1].y)-i128::from(x[0].y)).signum()!=sg){return Err(ErroHardwareCpro::Trajeto);}
            if ret.insert(o,ps).is_some(){return Err(ErroHardwareCpro::Identidade);}
        }
        if ret.len()!=c.raizes().len(){return Err(ErroHardwareCpro::Identidade);}
        Ok(Self{distal,fan:ret})
    }
    pub fn fan(&self,o:OrigemTransdutiva)->Option<&[Voxel]>{self.fan.get(&o).map(Vec::as_slice)}
    pub fn distal(&self)->&GuiasDistaisCandidatas{&self.distal}
    pub fn tempos_offline(&self,c:&ConfiguracaoRilCandidata)->Result<BTreeMap<OrigemTransdutiva,TemposCproCompleta>,ErroHardwareCpro>{
        self.distal.tempos_cpro_completa(c,&self.fan).map_err(ErroHardwareCpro::Distal)
    }
}
pub fn serializar_tempos(m:&BTreeMap<OrigemTransdutiva,TemposCproCompleta>)->Result<Vec<u8>,ErroHardwareCpro>{
    let mut b=b"V21CLK01".to_vec();b.extend(u32::try_from(m.len()).map_err(|_|ErroHardwareCpro::Capacidade)?.to_le_bytes());
    for (&o,t) in m{
        b.push(if o.utrd==UtrdAuditiva::Esquerda{0}else{1});b.push(o.faixa);b.extend(o.ponto.to_le_bytes());
        for a in [t.crescimento,t.conducao]{b.extend(a.duracao.femtossegundos().to_le_bytes());b.extend(a.precisao_bits.to_le_bytes());}
    }Ok(b)
}
/// Carga de perfis estáticos previamente verificados. O manifesto
/// externo deve corresponder à geometria do mundo da sessão.
pub fn ler_tempos(c:&ConfiguracaoRilCandidata,b:&[u8])->Result<BTreeMap<OrigemTransdutiva,TemposCproCompleta>,ErroHardwareCpro>{
    if b.len()<12||&b[..8]!=b"V21CLK01"||n32(&b[8..12]) as usize!=c.raizes().len()||b.len()!=12+c.raizes().len()*46{return Err(ErroHardwareCpro::Formato);}
    let mut ret=BTreeMap::new();
    for r in b[12..].chunks_exact(46){
        let o=o(r)?;c.raizes().consultar(o).map_err(|_|ErroHardwareCpro::Raiz)?;
        let a=|p|AtrasoCertificado{duracao:Duracao::de_femtossegundos(n128(&r[p..p+16])),precisao_bits:n32(&r[p+16..p+20])};
        let t=TemposCproCompleta{crescimento:a(6),conducao:a(26)};
        let x=t.crescimento.duracao.femtossegundos();let y=t.conducao.duracao.femtossegundos();let max=y.checked_mul(10).ok_or(ErroHardwareCpro::Capacidade)?;
        if x==0||y==0||x>max||max-x>9{return Err(ErroHardwareCpro::Trajeto);}
        if ret.insert(o,t).is_some(){return Err(ErroHardwareCpro::Identidade);}
    }Ok(ret)
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{ril_configuracao::carregar_fixture,upro_tempo::atraso_por_quadrados,saidas_upro_cpro::AssociacaoSaidas};
    use crate::{medidas::DistanciaEntreVoxels,espaco::influencia::VelocidadeLimite as V};
    #[test]
    fn s175_carregar_geometria_congelada_e_todos_os_relogios(){
        let Ok(out)=std::env::var("V21_CPRO_TEMPOS_BIN")else{return;};
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=carregar_fixture();let g=std::fs::read(h.join("guias-distais-s159.bin")).unwrap();
        let s=std::fs::read(h.join("saidas-s172.bin")).unwrap();let f=std::fs::read(h.join("fan-s172.bin")).unwrap();
        let x=GeometriaCproCandidata::ler(&c,&g,&s,&f).unwrap();
        let recomputado=GuiasDistaisCandidatas::novo_com_associacao(&c,&g,AssociacaoSaidas::CustoQuadratico).unwrap();
        let a=x.tempos_offline(&c).unwrap();
        let mut n=0;let mut alterados=0;let mut segs=0;
        for r in c.raizes().iter(){
            let o=r.origem;let ps=x.fan(o).unwrap();segs+=ps.len()-1;if ps.len()>2{alterados+=1;}
            assert_eq!(x.distal.saidas().consultar(o),recomputado.saidas().consultar(o));
            let mut q=ps.windows(2).map(|p|DistanciaEntreVoxels::medir(p[0],p[1]).unwrap().quadrado_pm2()).collect::<Vec<_>>();
            let v=(0..x.distal.pontos_n(o).unwrap()).map(|i|x.distal.ponto(o,i).unwrap()).collect::<Vec<_>>();
            for p in v.windows(2){q.push(DistanciaEntreVoxels::medir(p[0],p[1]).unwrap().quadrado_pm2());}
            let t=TemposCproCompleta{crescimento:atraso_por_quadrados(&q,V::CRESCIMENTO_GUIADO_CPRO).unwrap(),conducao:atraso_por_quadrados(&q,V::CONDUCAO_UPRO).unwrap()};
            assert_eq!(t,a[&o]);n+=1;
        }
        assert_eq!(n,43462);assert_eq!(segs,43963);
        let b=serializar_tempos(&a).unwrap();assert_eq!(ler_tempos(&c,&b).unwrap(),a);
        std::fs::write(out,&b).unwrap();println!("S175 raízes={} segmentos_fan={} trajetos_com_detorno={} relógios_comparados={} bytes={} (nenhuma Upro criada)",n,segs,alterados,n*2,b.len());
    }
}
