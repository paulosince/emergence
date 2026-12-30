//! S147: organização tonotópica das saídas POTENCIAIS dos corredores
//! auditivos, sem instalar Cpro vazia ou Upro. Reutiliza o conjunto de
//! 64 posições disponíveis de cada feixe visual V20; troca apenas a
//! atribuição de banda para hipótese R monotônica. Não prova caminho
//! material da raiz até a saída, não escolhe região de Uint.
use std::collections::BTreeSet;
use crate::Voxel;
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
use super::nucleo_coclear::{NucleosCoclearesCandidatos,ErroNucleo,GradienteRegional};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPortas{Formato,Duplicada,Nucleo(ErroNucleo),Capacidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PortaCandidata{
    pub utrd:UtrdAuditiva,pub faixa:u8,pub local_cabeca:Voxel,
    pub slot_historico:u8,pub r:GradienteRegional,
}
#[derive(Clone,Debug)]
pub struct PortasTonotopicasCandidatas{por_ouvido:[Vec<PortaCandidata>;2]}
impl PortasTonotopicasCandidatas{
    pub fn ler_slots_v20(bytes:&[u8],nucleos:&NucleosCoclearesCandidatos)->Result<Self,ErroPortas>{
        if bytes.len()!=8+2*64*25||&bytes[..8]!=b"V21PHT01"{return Err(ErroPortas::Formato);}
        let mut por_ouvido=[Vec::with_capacity(64),Vec::with_capacity(64)];
        let mut centros=BTreeSet::new();
        for i in 0..2{
            let lado=if i==0{UtrdAuditiva::Esquerda}else{UtrdAuditiva::Direita};
            let n=nucleos.lado(lado);let mut slots=BTreeSet::new();
            for j in 0..64{
                let k=8+(i*64+j)*25;let slot=bytes[k];
                if slot>=64||!slots.insert(slot){return Err(ErroPortas::Duplicada);}
                let p:[i64;3]=std::array::from_fn(|a|i64::from_le_bytes(bytes[k+1+a*8..k+9+a*8].try_into().unwrap()));
                let v=Voxel::novo(p[0],p[1],p[2]);
                if !centros.insert((v.x,v.y,v.z)){return Err(ErroPortas::Duplicada);}
                let r=n.projecao_r(v).map_err(ErroPortas::Nucleo)?;
                por_ouvido[i].push(PortaCandidata{utrd:lado,faixa:slot,local_cabeca:v,slot_historico:slot,r});
            }
            // Empate de escore R: ordem geométrica lexicográfica, não
            // identidade/Cpro, nem frequência específica. É uma decisão
            // candidata de lay-out da entrada, não da constituição.
            por_ouvido[i].sort_by_key(|p|(p.r.numerador,p.local_cabeca.x,p.local_cabeca.y,p.local_cabeca.z));
            for (faixa,p)in por_ouvido[i].iter_mut().enumerate(){p.faixa=faixa as u8;}
        }
        Ok(Self{por_ouvido})
    }
    pub fn consultar(&self,lado:UtrdAuditiva,faixa:u8)->Option<PortaCandidata>{self.por_ouvido[if lado==UtrdAuditiva::Esquerda{0}else{1}].get(faixa as usize).copied()}
    pub fn iter(&self)->impl Iterator<Item=PortaCandidata>+'_ {self.por_ouvido.iter().flatten().copied()}
}
#[cfg(test)]
mod testes{
    use super::*;
    #[test]
    fn s147_ordenacao_r_preserva_slots_sem_criar_caminho(){
        let Ok(path)=std::env::var("V21_PORTAS_BIN")else{return;};
        let n=NucleosCoclearesCandidatos::referencia_v20().unwrap();
        let p=PortasTonotopicasCandidatas::ler_slots_v20(&std::fs::read(path).unwrap(),&n).unwrap();
        assert_eq!(p.iter().count(),128);
        use std::fmt::Write;let mut tr=String::new();
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            let mut last=None;let mut hist=BTreeSet::new();let mut mudaram=0;
            for f in 0..64{
                let a=p.consultar(lado,f).unwrap();assert_eq!(a.faixa,f);
                assert!(hist.insert(a.slot_historico));assert!(last.is_none_or(|x|x<=a.r.numerador));last=Some(a.r.numerador);
                mudaram+=usize::from(a.slot_historico!=a.faixa);
                writeln!(tr,"{:?}\t{}\t{}\t{}\t{}\t{}\t{}",lado,a.faixa,a.slot_historico,a.local_cabeca.x,a.local_cabeca.y,a.local_cabeca.z,a.r.numerador).unwrap();
            }
            println!("S147 {:?}: 64 portas potenciais, inversões=0, reatribuídas={mudaram}",lado);
        }
        if let Ok(path)=std::env::var("V21_PORTAS_TRACE"){std::fs::write(path,tr).unwrap();}
    }
}
