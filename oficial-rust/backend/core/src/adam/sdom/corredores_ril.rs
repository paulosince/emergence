//! S155: auditoria das LINHAS CENTRAIS candidatas de corredores Cpro,
//! com saídas R reordenadas. Não cria matéria, não reinterpreta a
//! curva visual como Upro constituída. Envelopes que se aproximam
//! devem ser examinados antes de qualquer crescimento material.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Voxel,Duracao,medidas::{DistanciaEntreVoxels,raiz_inteira_teto},espaco::influencia::VelocidadeLimite as V};
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
use super::{ril_configuracao::ConfiguracaoRilCandidata,saidas_upro_cpro::SaidasUprosCandidatas,
    separacao_upro::{separar,EnvelopeSegmento,SeparacaoMaterial},
    upro_tempo::{atraso_por_quadrados,ErroTempoUpro},parametros::UPRO_DIAMETRO_INICIAL_PM};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCorredor{Formato,Capacidade,SaidaIncompativel,Tempo(ErroTempoUpro)}
#[derive(Clone,Debug)]
pub struct CorredorCandidato{
    pub lado:UtrdAuditiva,pub faixa:u8,pub pontos:Vec<Voxel>,pub raio_envelope_pm:u128,
    pub tempo_crescimento_guia:Duracao,pub tempo_conducao_guia:Duracao,
}
#[derive(Clone,Debug)]
pub struct CorredoresRilCandidatos{por_faixa:BTreeMap<(UtrdAuditiva,u8),CorredorCandidato>}
#[derive(Clone,Debug)]
pub struct ProximidadesCorredores{
    pub separados_caixa:u64,pub separados_capsula:u64,pub envelopes_proximos:u64,pub indeterminados:u64,
    pub pares_faixas:BTreeSet<(UtrdAuditiva,u8,u8)>,
}
impl CorredoresRilCandidatos{
    pub fn ler(b:&[u8],c:&ConfiguracaoRilCandidata,saidas:&SaidasUprosCandidatas)->Result<Self,ErroCorredor>{
        if b.len()<8||&b[..8]!=b"V21GUI01"{return Err(ErroCorredor::Formato);}
        let mut rmax=BTreeMap::<(UtrdAuditiva,u8),(u128,Voxel)>::new();
        for s in saidas.iter(){
            let k=(s.origem.utrd,s.origem.faixa);let p=s.porta.local_cabeca;
            let q=s.saida_local_cabeca;let d=DistanciaEntreVoxels::medir(p,q).ok_or(ErroCorredor::Capacidade)?.quadrado_pm2();
            let v=rmax.entry(k).or_insert((0,p));if v.1!=p{return Err(ErroCorredor::Formato);}v.0=v.0.max(d);
        }
        let mut i=8usize;let mut por_faixa=BTreeMap::new();
        while i<b.len(){
            let head=b.get(i..i+6).ok_or(ErroCorredor::Formato)?;let lado=match head[0]{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return Err(ErroCorredor::Formato)};
            let faixa=head[1];if faixa>=64{return Err(ErroCorredor::Formato);}
            let n=u32::from_le_bytes(head[2..6].try_into().unwrap()) as usize;i+=6;
            if n<2||n>100000{return Err(ErroCorredor::Formato);}
            let bytes=n.checked_mul(24).ok_or(ErroCorredor::Capacidade)?;
            let raw=b.get(i..i.checked_add(bytes).ok_or(ErroCorredor::Capacidade)?).ok_or(ErroCorredor::Formato)?;i+=bytes;
            let pontos=raw.chunks_exact(24).map(|s|Voxel::novo(i64::from_le_bytes(s[..8].try_into().unwrap()),i64::from_le_bytes(s[8..16].try_into().unwrap()),i64::from_le_bytes(s[16..24].try_into().unwrap()))).collect::<Vec<_>>();
            let (r,p)=rmax.get(&(lado,faixa)).copied().ok_or(ErroCorredor::Formato)?;
            if pontos.last()!=Some(&p){return Err(ErroCorredor::SaidaIncompativel);}
            let orig=crate::adam::transducao::transdutor_candidato::OrigemTransdutiva{utrd:lado,faixa,ponto:0};
            if c.extremos_potenciais(orig).map_err(|_|ErroCorredor::Formato)?.porta.local_cabeca!=p{return Err(ErroCorredor::SaidaIncompativel);}
            let raio=raiz_inteira_teto(r).checked_add((UPRO_DIAMETRO_INICIAL_PM/2) as u128).ok_or(ErroCorredor::Capacidade)?;
            let qs=pontos.windows(2).map(|p|{
                let d=DistanciaEntreVoxels::medir(p[0],p[1]).ok_or(ErroCorredor::Capacidade)?.quadrado_pm2();
                if d==0{return Err(ErroCorredor::Formato);}Ok(d)
            }).collect::<Result<Vec<_>,_>>()?;
            let cg=atraso_por_quadrados(&qs,V::CRESCIMENTO_GUIADO_CPRO).map_err(ErroCorredor::Tempo)?.duracao;
            let cc=atraso_por_quadrados(&qs,V::CONDUCAO_UPRO).map_err(ErroCorredor::Tempo)?.duracao;
            if por_faixa.insert((lado,faixa),CorredorCandidato{lado,faixa,pontos,raio_envelope_pm:raio,tempo_crescimento_guia:cg,tempo_conducao_guia:cc}).is_some(){return Err(ErroCorredor::Formato);}
        }
        if por_faixa.len()!=128{return Err(ErroCorredor::Formato);}Ok(Self{por_faixa})
    }
    pub fn iter(&self)->impl Iterator<Item=&CorredorCandidato>{self.por_faixa.values()}
    /// Prova de disjunção dos envelopes das linhas centrais por banda.
    /// Não examina fan individual da raiz ao corredor. Nenhuma
    /// proximidade é convertida automaticamente em colisão ou contato.
    pub fn auditar_envelopes(&self)->Result<ProximidadesCorredores,ErroCorredor>{
        let mut r=ProximidadesCorredores{separados_caixa:0,separados_capsula:0,envelopes_proximos:0,indeterminados:0,pares_faixas:BTreeSet::new()};
        let guias=self.por_faixa.values().collect::<Vec<_>>();
        for(i,a)in guias.iter().enumerate(){for b in &guias[i+1..]{
            if a.lado!=b.lado{continue;}
            let ar=a.raio_envelope_pm.checked_mul(a.raio_envelope_pm).ok_or(ErroCorredor::Capacidade)?;
            let br=b.raio_envelope_pm.checked_mul(b.raio_envelope_pm).ok_or(ErroCorredor::Capacidade)?;
            for x in a.pontos.windows(2){for y in b.pontos.windows(2){
                let s=separar(EnvelopeSegmento{inicio:x[0],fim:x[1],raio2_pm2:ar},EnvelopeSegmento{inicio:y[0],fim:y[1],raio2_pm2:br});
                match s{
                    SeparacaoMaterial::SeparadaPorCaixas=>r.separados_caixa+=1,
                    SeparacaoMaterial::SeparadaPorCapsulas=>r.separados_capsula+=1,
                    SeparacaoMaterial::EnvelopesTangentesOuSobrepostos=>{r.envelopes_proximos+=1;r.pares_faixas.insert((a.lado,a.faixa,b.faixa));},
                    SeparacaoMaterial::Indeterminada=>{r.indeterminados+=1;r.pares_faixas.insert((a.lado,a.faixa,b.faixa));}
                }
            }}
        }}Ok(r)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ril_configuracao::carregar_fixture;
    #[test]
    fn s155_audita_corredores_candidatos_sem_validar_colisao_por_resultado(){
        let Ok(path)=std::env::var("V21_GUIAS_RIL_BIN")else{return;};
        let c=carregar_fixture();let s=SaidasUprosCandidatas::novo(&c).unwrap();
        let v=CorredoresRilCandidatos::ler(&std::fs::read(path).unwrap(),&c,&s).unwrap();
        assert_eq!(v.iter().count(),128);
        let r=v.auditar_envelopes().unwrap();
        let min=v.iter().map(|g|g.tempo_crescimento_guia.femtossegundos()).min().unwrap();
        let max=v.iter().map(|g|g.tempo_crescimento_guia.femtossegundos()).max().unwrap();
        println!("S155 guias=128 separados_caixas={} separados_capsulas={} envelopes_proximos={} indeterminados={} pares_faixas={} crescimento_fs={}..{}",r.separados_caixa,r.separados_capsula,r.envelopes_proximos,r.indeterminados,r.pares_faixas.len(),min,max);
        if let Ok(path)=std::env::var("V21_GUIAS_RIL_TRACE"){
            let mut tr=String::new();use std::fmt::Write;
            for g in v.iter(){writeln!(tr,"{:?}\t{}\t{}\t{}\t{}",g.lado,g.faixa,g.raio_envelope_pm,g.tempo_crescimento_guia.femtossegundos(),g.tempo_conducao_guia.femtossegundos()).unwrap();}
            for (l,a,b) in r.pares_faixas{writeln!(tr,"P\t{:?}\t{}\t{}",l,a,b).unwrap();}
            std::fs::write(path,tr).unwrap();
        }
        // O resultado esperado é medir, não forçar que a proposta
        // seja disjunta mediante parâmetros ajustados.
        assert_eq!(r.separados_caixa+r.separados_capsula+r.envelopes_proximos+r.indeterminados,2*2016*38*38);
    }
}
