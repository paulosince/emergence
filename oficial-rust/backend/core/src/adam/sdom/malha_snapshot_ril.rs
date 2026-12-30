//! S187: catálogo inicial REGIONAL candidato, com contato material
//! verificado para TODOS os pares de prolongamentos recíprocos.
//! Esta é geometria inicial estática, não a plasticidade da rede.
//! Não inventar contato porque territórios se sobrepõem.
//! Registros compactos de centros, 14 identidades e testemunhos; não
//! rasterizar trilhões de centros de voxel ou clonar toda a malha.
use crate::{Voxel,medidas::DistanciaEntreVoxels};
use super::{malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},
    ustr_morfologia::{Extremidade,FormaUstr,Prolongamento,ErroForma},ustr_contato_voxel::{testemunhar,ErroContato},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::{classificar_frusto,classificar_soma,ErroOcupacao,OcupacaoCandidata},
    parametros::{USTR_INITIAL_BCC_STEP_PM,USTR_INITIAL_JITTER_MAX_PM,USTR_CREATION_RADIUS_PM,USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_PONTA_DIAM_PM}};
const LIVRE:u64=u64::MAX;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSnapshot{Malha(ErroMalha),Contato(ErroContato),Ocupacao(ErroOcupacao),Forma(ErroForma),Identidade,Geometria,Capacidade,Formato}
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
    /// S192: carregar exatamente as posições, identidades e pontas
    /// livres do snapshot congelado, sem semeadura ou sorteio.
    pub fn ler(b:&[u8])->Result<Self,ErroSnapshot>{
        if b.len()<24||&b[..8]!=b"V21MAL01"{return Err(ErroSnapshot::Formato);}
        let u64l=|x:&[u8]|u64::from_le_bytes(x.try_into().unwrap());let il=|x:&[u8]|i64::from_le_bytes(x.try_into().unwrap());
        let n=usize::try_from(u64l(&b[8..16])).map_err(|_|ErroSnapshot::Capacidade)?;let l=usize::try_from(u64l(&b[16..24])).map_err(|_|ErroSnapshot::Capacidade)?;
        let limite=24usize.checked_add(n.checked_mul(136).ok_or(ErroSnapshot::Capacidade)?).ok_or(ErroSnapshot::Capacidade)?;
        if n==0||limite.checked_add(l.checked_mul(33).ok_or(ErroSnapshot::Capacidade)?)!=Some(b.len()){return Err(ErroSnapshot::Formato);}
        let mut centros=Vec::with_capacity(n);let mut vizinhos=Vec::with_capacity(n);
        let mut pares=0u64;for (id,r) in b[24..limite].chunks_exact(136).enumerate(){
            let c=Voxel::novo(il(&r[..8]),il(&r[8..16]),il(&r[16..24]));let v:[u64;14]=std::array::from_fn(|i|u64l(&r[24+i*8..32+i*8]));
            let mut ids=std::collections::BTreeSet::new();
            for &x in &v{if x!=LIVRE&&(x>=n as u64||x==id as u64||!ids.insert(x)){return Err(ErroSnapshot::Identidade);}if x!=LIVRE&&x>id as u64{pares+=1;}}
            centros.push(c);vizinhos.push(v);
        }
        let mut livres=Vec::with_capacity(l);for r in b[limite..].chunks_exact(33){let id=u64l(&r[..8]);let p=r[8];
            let q=Voxel::novo(il(&r[9..17]),il(&r[17..25]),il(&r[25..33]));
            if id>=n as u64||p>=14||vizinhos[id as usize][p as usize]!=LIVRE{return Err(ErroSnapshot::Identidade);}
            livres.push((id,p,q));
        }
        if !livres.windows(2).all(|x|(x[0].0,x[0].1)<(x[1].0,x[1].1))||pares*2+l as u64!=14*n as u64{return Err(ErroSnapshot::Identidade);}
        for (id,v) in vizinhos.iter().enumerate(){for &x in v{if x!=LIVRE&&!vizinhos[x as usize].contains(&(id as u64)){return Err(ErroSnapshot::Identidade);}}}
        Ok(Self{centros,vizinhos,livres,pares,sem_testemunho:0})
    }
    pub fn quantidade(&self)->usize{self.centros.len()}
    pub fn centros(&self)->impl Iterator<Item=(u64,Voxel)>+\'_ {self.centros.iter().enumerate().map(|(i,&p)|(i as u64,p))}
    pub fn centro(&self,id:u64)->Option<Voxel>{self.centros.get(usize::try_from(id).ok()?).copied()}
    pub fn forma(&self,id:u64)->Result<FormaUstr,ErroSnapshot>{
        let c=self.centro(id).ok_or(ErroSnapshot::Identidade)?;let v=&self.vizinhos[id as usize];let mut ps=vec![];
        for (p,&n) in v.iter().enumerate(){let p=p as u8;let extremidade=if n==LIVRE{
            let k=self.livres.binary_search_by_key(&(id,p),|x|(x.0,x.1)).map_err(|_|ErroSnapshot::Identidade)?;
            Extremidade::Livre{ponta:self.livres[k].2}
        }else{Extremidade::ContatoCandidato{vizinho:self.centro(n).ok_or(ErroSnapshot::Identidade)?}};
            ps.push(Prolongamento{id:p,extremidade});}
        FormaUstr::nova(c,ps).map_err(ErroSnapshot::Forma)
    }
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
    fn s192_snapshot_recarrega_sem_sortear_formas_ou_ligacoes(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let b=std::fs::read(path).unwrap();let s=SnapshotMalhaCandidata::ler(&b).unwrap();
        assert_eq!(s.serializar(),b);
        let(mut pares,mut sem)=(0,0);
        for (id,_) in s.centros(){for (p,&n) in s.vizinhos[id as usize].iter().enumerate(){
            if n!=LIVRE&&n>id{pares+=1;if s.ligacao(id,p as u8).unwrap().is_none(){sem+=1;}}
        }}
        assert_eq!(pares,s.pares);assert_eq!(sem,0);
        // A forma derivada dos registros explícitos tem os mesmos
        // IDs/posições da semeadura de referência, em amostra
        // declarada uniforme de IDs para evitar escolher por resultado.
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        assert_eq!(s.quantidade(),m.len());
        for (id,p) in s.centros(){assert_eq!(m.centro(id).unwrap().centro,p);if id%4096==0{assert_eq!(s.forma(id).unwrap(),m.forma(id).unwrap());}}
        println!("S192 centros recarregados={} arestas novamente testemunhadas={} bytes iguais={}",s.quantidade(),pares,b.len());
    }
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
