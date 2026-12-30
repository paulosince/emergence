//! S187: catálogo inicial REGIONAL candidato, com contato material
//! verificado para TODOS os pares de prolongamentos recíprocos.
//! Esta é geometria inicial estática, não a plasticidade da rede.
//! Não inventar contato porque territórios se sobrepõem.
//! Registros compactos de centros, 14 identidades e testemunhos; não
//! rasterizar trilhões de centros de voxel ou clonar toda a malha.
use crate::{Voxel,medidas::DistanciaEntreVoxels};
use super::{malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},
    ustr_morfologia::Extremidade,ustr_contato_voxel::{testemunhar,ErroContato},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::{classificar_frusto,classificar_soma,ErroOcupacao,OcupacaoCandidata},
    parametros::{USTR_INITIAL_BCC_STEP_PM,USTR_INITIAL_JITTER_MAX_PM,USTR_CREATION_RADIUS_PM,USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_PONTA_DIAM_PM}};
const LIVRE:u64=u64::MAX;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSnapshot{Malha(ErroMalha),Contato(ErroContato),Ocupacao(ErroOcupacao),Identidade,Geometria,Capacidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct LigacaoInicialCandidata{pub a:u64,pub b:u64,pub pa:u8,pub pb:u8,pub va:Voxel,pub vb:Voxel}
#[derive(Clone,Debug)]
pub struct SnapshotMalhaCandidata{
    centros:Vec<Voxel>,vizinhos:Vec<[u64;14]>,livres:Vec<(u64,u8,Voxel)>,pub pares:u64,pub sem_testemunho:u64,
}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a.into_iter().zip(b).map(|(x,y)|x*y).sum()}
/// Terceiro centro BCC ideal a pelo menos step/sqrt(2) do
/// ponto médio de um par adjacente. Componente de jitter relativo
/// <=2J; L1 <=6J. Testemunho desloca no máximo 8pm do meio.
/// Se essa margem ainda excede todo o alcance de MATERIAL, nenhum
/// outro corpo Ustr pode ocupar o voxel testemunho.
fn limite_terceiro()->bool{
    let passo=i128::from(USTR_INITIAL_BCC_STEP_PM);let j=i128::from(USTR_INITIAL_JITTER_MAX_PM);
    let m=i128::from(USTR_CREATION_RADIUS_PM)+6*j+8;
    passo*passo>2*m*m
}
fn certificar_segmento(a:Voxel,b:Voxel,p:Voxel)->bool{
    // Mesma condição suficiente de S115 para trilho até o terminal.
    let n=delta(a,b);let d=delta(a,p);let nn=dot(n,n);let h=dot(n,d);let dd=dot(d,d);
    let r=i128::from(USTR_PROTUBERANCIA_PONTA_DIAM_PM/2)-2;
    let opp=d.into_iter().zip(n).filter(|(x,y)|x*y<0).map(|(x,_)|x.abs()).sum::<i128>();
    h>0&&2*h<=nn&&opp<=r&&opp<=i128::from(USTR_DIAMETRO_PM/2)&&nn*dd-h*h<=r*r*nn
}
impl SnapshotMalhaCandidata{
    pub fn novo(m:&MalhaInicialCandidata)->Result<Self,ErroSnapshot>{
        if !limite_terceiro()||!m.pendentes_fronteira().is_empty(){return Err(ErroSnapshot::Geometria);}
        let n=m.len();let mut centros=vec![Voxel::novo(0,0,0);n];let mut vizinhos=vec![[LIVRE;14];n];let mut livres=vec![];
        for u in m.centros(){
            let id=usize::try_from(u.id).map_err(|_|ErroSnapshot::Capacidade)?;
            let slot=centros.get_mut(id).ok_or(ErroSnapshot::Identidade)?;*slot=u.centro;
            let f=m.forma(u.id).map_err(ErroSnapshot::Malha)?;
            let vs=m.vizinhos_reais(u.id).map_err(ErroSnapshot::Malha)?;
            for p in f.prolongamentos(){match p.extremidade{
                Extremidade::Livre{ponta}=>livres.push((u.id,p.id,ponta)),
                Extremidade::ContatoCandidato{vizinho}=>{
                    let v=vs.iter().find(|v|v.centro==vizinho).ok_or(ErroSnapshot::Identidade)?;
                    vizinhos[id][p.id as usize]=v.id;
                }
            }}
        }
        let mut ret=Self{centros,vizinhos,livres,pares:0,sem_testemunho:0};
        for a in 0..n{
            for pa in 0..14{
                let b=ret.vizinhos[a][pa];
                if b==LIVRE||b<=a as u64{continue;}
                ret.pares+=1;
                if ret.ligacao(a as u64,pa as u8)?.is_none(){ret.sem_testemunho+=1;}
            }
        }Ok(ret)
    }
    pub fn quantidade(&self)->usize{self.centros.len()}
    pub fn livres(&self)->usize{self.livres.len()}
    pub fn ligacao(&self,a:u64,pa:u8)->Result<Option<LigacaoInicialCandidata>,ErroSnapshot>{
        let aidx=usize::try_from(a).map_err(|_|ErroSnapshot::Identidade)?;
        let b=*self.vizinhos.get(aidx).and_then(|v|v.get(pa as usize)).ok_or(ErroSnapshot::Identidade)?;
        if b==LIVRE{return Ok(None);}
        let bi=usize::try_from(b).map_err(|_|ErroSnapshot::Identidade)?;
        let pb=self.vizinhos.get(bi).ok_or(ErroSnapshot::Identidade)?.iter().position(|v|*v==a).ok_or(ErroSnapshot::Identidade)? as u8;
        let ca=self.centros[aidx];let cb=self.centros[bi];let w=testemunhar(ca,cb,USTR_FRONTEIRA_INICIAL).map_err(ErroSnapshot::Contato)?;
        let Some(t)=w.primeiro else{return Ok(None);};
        let (va,vb)=if (ca.x,ca.y,ca.z)<(cb.x,cb.y,cb.z){(t.menor,t.maior)}else{(t.maior,t.menor)};
        if va.x.abs_diff(vb.x)+va.y.abs_diff(vb.y)+va.z.abs_diff(vb.z)!=1{return Err(ErroSnapshot::Geometria);}
        // Verificar cada testemunho inteiro perto do ponto médio.
        let mid=[i128::from(ca.x)+i128::from(cb.x),i128::from(ca.y)+i128::from(cb.y),i128::from(ca.z)+i128::from(cb.z)];
        for v in [va,vb]{let x=[i128::from(v.x),i128::from(v.y),i128::from(v.z)];if x.into_iter().zip(mid).map(|(a,b)|(2*a-b).abs()).sum::<i128>()>16{return Err(ErroSnapshot::Geometria);}}
        use OcupacaoCandidata::*;
        for (c,d,p,q) in [(ca,cb,va,vb),(cb,ca,vb,va)]{
            if classificar_frusto(c,d,p,USTR_FRONTEIRA_INICIAL).map_err(ErroSnapshot::Ocupacao)?!=Dentro||
                classificar_frusto(c,d,q,USTR_FRONTEIRA_INICIAL).map_err(ErroSnapshot::Ocupacao)?!=Fora||
                classificar_soma(c,p)!=Fora||!certificar_segmento(c,d,p){return Err(ErroSnapshot::Geometria);}
        }
        // Todo terceiro corpo está fora do alcance material provado
        // por limite_terceiro(); os frustos do mesmo corpo foram
        // certificados por FormaUstr::nova e certificar_interior.
        Ok(Some(LigacaoInicialCandidata{a,b,pa,pb,va,vb}))
    }
    /// Serialização das posições efetivas e dos IDs/direções, sem
    /// rerrolar uma vez carregado. Contatos recuperáveis pelos mesmos
    /// voxels e política S108; nenhuma topologia de representação.
    pub fn serializar(&self)->Vec<u8>{
        let mut b=b"V21MAL01".to_vec();b.extend((self.centros.len() as u64).to_le_bytes());b.extend((self.livres.len() as u64).to_le_bytes());
        for (p,v) in self.centros.iter().zip(&self.vizinhos){
            for x in [p.x,p.y,p.z]{b.extend(x.to_le_bytes());}for &id in v{b.extend(id.to_le_bytes());}
        }
        for &(id,p,v) in &self.livres{b.extend(id.to_le_bytes());b.push(p);for x in [v.x,v.y,v.z]{b.extend(x.to_le_bytes());}}
        b
    }
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::ril_configuracao::carregar_fixture;
    #[test]
    fn s187_malha_regional_todos_os_contatos_candidatos(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT")else{return;};
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let s=SnapshotMalhaCandidata::novo(&m).unwrap();
        assert_eq!(s.quantidade(),m.len());assert_eq!(s.pares*2+s.livres() as u64,14*s.quantidade() as u64);
        assert_eq!(s.sem_testemunho,0);
        let b=s.serializar();std::fs::write(path,&b).unwrap();
        println!("S187 centros={} prolongamentos={} pares_de_contato={} pontas_livres={} sem_testemunho={} snapshot_bytes={} (candidato estático, sem Uints)",s.quantidade(),s.quantidade()*14,s.pares,s.livres(),s.sem_testemunho,b.len());
    }
}
