//! S156: forma inicial candidata sob demanda, sem varrer o núcleo
//! inteiro para consultar um voxel. A população de centros EFETIVOS
//! é fixada na inicialização; cache/consulta não cria unidade nova.
//! Referências BCC ausentes orientam pontas livres, NÃO são Ustrs,
//! não registram material de somas, contato ou transmissão.
use std::collections::{BTreeMap,BTreeSet};
use crate::Voxel;
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
use super::{ril_configuracao::ConfiguracaoRilCandidata,sementes_ril::{semear_nucleo_regional,SementeNoNucleo,EncaixeSoma,ErroSementesRil},
    ustr_semeadura::{amostrar,dentro_alcance_maximo,SitioBcc,ErroSemeadura},
    ustr_prolongamentos::{certificar_interior,ErroProlongamento},
    ustr_morfologia::{FormaUstr,Prolongamento,Extremidade,ErroForma},
    parametros::{USTR_INITIAL_BCC_STEP_PM,USTR_INITIAL_JITTER_MAX_PM,USTR_CREATION_RADIUS_PM,UINT_DIAMETRO_PM}};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct ChaveUstrInicial{pub lado:UtrdAuditiva,pub sitio:SitioBcc}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CentroInicial{pub id:u64,pub chave:ChaveUstrInicial,pub centro:Voxel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMalha{Semente(ErroSementesRil),Referencia(ErroSemeadura),Prolongamento(ErroProlongamento),Forma(ErroForma),Capacidade,Ausente,Incompativel,FronteiraPendente}
pub struct MalhaInicialCandidata{
    centros:BTreeMap<ChaveUstrInicial,CentroInicial>,ids:Vec<ChaveUstrInicial>,
    pendentes_fronteira:Vec<SementeNoNucleo>,pendentes_chaves:BTreeSet<ChaveUstrInicial>,
    origens:[Voxel;2],seeds:[u64;2],
}
impl MalhaInicialCandidata{
    /// Referência de S99, não densidade congelada. Só centros cuja
    /// caixa circunscrita ao soma cabe no núcleo entram na população
    /// candidata. A fronteira permanece pendente explicitamente, não
    /// desclassificada como ausência material definitiva.
    pub fn nova(c:&ConfiguracaoRilCandidata,seeds:[u64;2],cap_por_ouvido:usize)->Result<Self,ErroMalha>{
        Self::nova_com_padding(c,seeds,cap_por_ouvido,None)
    }
    /// S186 aprovado: fronteira é regional; padding de raio Uint
    /// para distribuição de centros. Os prolongamentos podem ultrapassar
    /// a região, a ausência fora da semeadura não é muro físico.
    pub fn nova_regional(c:&ConfiguracaoRilCandidata,seeds:[u64;2],cap_por_ouvido:usize)->Result<Self,ErroMalha>{
        Self::nova_com_padding(c,seeds,cap_por_ouvido,Some(UINT_DIAMETRO_PM/2))
    }
    fn nova_com_padding(c:&ConfiguracaoRilCandidata,seeds:[u64;2],cap_por_ouvido:usize,padding:Option<i64>)->Result<Self,ErroMalha>{
        let mut m=Self{centros:BTreeMap::new(),ids:vec![],pendentes_fronteira:vec![],pendentes_chaves:BTreeSet::new(),
            origens:[c.nucleo(UtrdAuditiva::Esquerda).centro(),c.nucleo(UtrdAuditiva::Direita).centro()],seeds};
        for (i,lado)in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita].into_iter().enumerate(){
            let d=semear_nucleo_regional(c,lado,seeds[i],cap_por_ouvido,padding).map_err(ErroMalha::Semente)?;
            for s in d.sementes{
                if s.encaixe==EncaixeSoma::InvestigarFronteira{
                    m.pendentes_chaves.insert(ChaveUstrInicial{lado,sitio:s.semente.sitio});m.pendentes_fronteira.push(s);continue;
                }
                let k=ChaveUstrInicial{lado,sitio:s.semente.sitio};
                let id=u64::try_from(m.ids.len()).map_err(|_|ErroMalha::Capacidade)?;
                let x=CentroInicial{id,chave:k,centro:s.semente.centro};
                if m.centros.insert(k,x).is_some(){return Err(ErroMalha::Incompativel);}
                m.ids.push(k);
            }
        }
        Ok(m)
    }
    pub fn len(&self)->usize{self.ids.len()}
    pub fn pendentes_fronteira(&self)->&[SementeNoNucleo]{&self.pendentes_fronteira}
    pub fn centros(&self)->impl Iterator<Item=CentroInicial>+'_ {self.centros.values().copied()}
    fn ear(l:UtrdAuditiva)->usize{if l==UtrdAuditiva::Esquerda{0}else{1}}
    pub fn centro(&self,id:u64)->Option<CentroInicial>{
        let k=self.ids.get(usize::try_from(id).ok()?)?;
        self.centros.get(k).copied()
    }
    /// 6 vizinhos axiais + 8 da sublattice oposta. O próximo BCC
    /// nominal tem distância sqrt(2)*42 µm; jitter relativo máximo
    /// sqrt(3)*1 µm. Ele ainda fica >50 µm. Os 14 primeiros ficam
    /// <50 µm mesmo com jitter, logo o filtro radial S101 recebe
    /// exatamente os vizinhos geométricos necessários.
    fn sitios_vizinhos(s:SitioBcc)->Result<Vec<SitioBcc>,ErroMalha>{
        let mut out=Vec::with_capacity(14);
        let mut add=|dx:i64,dy:i64,dz:i64,corpo:bool|->Result<(),ErroMalha>{
            out.push(SitioBcc{x:s.x.checked_add(dx).ok_or(ErroMalha::Capacidade)?,y:s.y.checked_add(dy).ok_or(ErroMalha::Capacidade)?,z:s.z.checked_add(dz).ok_or(ErroMalha::Capacidade)?,corpo});Ok(())
        };
        for (x,y,z)in [(-1,0,0),(1,0,0),(0,-1,0),(0,1,0),(0,0,-1),(0,0,1)]{add(x,y,z,s.corpo)?;}
        let q=if s.corpo{[0,1]}else{[-1,0]};
        for x in q{for y in q{for z in q{add(x,y,z,!s.corpo)?;}}}
        Ok(out)
    }
    pub fn forma(&self,id:u64)->Result<FormaUstr,ErroMalha>{
        let u=self.centro(id).ok_or(ErroMalha::Ausente)?;let ear=Self::ear(u.chave.lado);
        let mut refs=vec![u.centro];let mut presentes=BTreeSet::new();
        for sitio in Self::sitios_vizinhos(u.chave.sitio)?{
            let k=ChaveUstrInicial{lado:u.chave.lado,sitio};
            if self.pendentes_chaves.contains(&k){return Err(ErroMalha::FronteiraPendente);}
            let referencia=amostrar(self.origens[ear],sitio,self.seeds[ear]).map_err(ErroMalha::Referencia)?.centro;
            if let Some(v)=self.centros.get(&k){
                if v.centro!=referencia{return Err(ErroMalha::Incompativel);}
                presentes.insert((v.centro.x,v.centro.y,v.centro.z));
            }
            refs.push(referencia);
        }
        let p=certificar_interior(u.centro,&refs).map_err(ErroMalha::Prolongamento)?;
        // Centro de disco é racional /2. Para extremo LIVRE, não
        // interface material, escolher centro de voxel mais próximo
        // empate par; a forma verifica raio e ângulo em seguida.
        let meio=|n:i128|->Result<i64,ErroMalha>{
            let q=n.div_euclid(2);let v=q+if n.rem_euclid(2)!=0&&q.rem_euclid(2)!=0{1}else{0};
            i64::try_from(v).map_err(|_|ErroMalha::Capacidade)
        };
        let mut ps=Vec::with_capacity(p.len());
        for (i,v)in p.into_iter().enumerate(){
            let ext=if presentes.contains(&(v.vizinho.x,v.vizinho.y,v.vizinho.z)){
                Extremidade::ContatoCandidato{vizinho:v.vizinho}
            }else{
                let a=v.centro_disco_duplo;Extremidade::Livre{ponta:Voxel::novo(meio(a[0])?,meio(a[1])?,meio(a[2])?)}
            };
            ps.push(Prolongamento{id:i as u8,extremidade:ext});
        }
        FormaUstr::nova(u.centro,ps).map_err(ErroMalha::Forma)
    }
    pub fn vizinhos_reais(&self,id:u64)->Result<Vec<CentroInicial>,ErroMalha>{
        let u=self.centro(id).ok_or(ErroMalha::Ausente)?;
        let mut out=Vec::new();
        for sitio in Self::sitios_vizinhos(u.chave.sitio)?{
            let k=ChaveUstrInicial{lado:u.chave.lado,sitio};
            if self.pendentes_chaves.contains(&k){return Err(ErroMalha::FronteiraPendente);}
            if let Some(v)=self.centros.get(&k){out.push(*v);}
        }
        out.sort_by_key(|v|v.id);Ok(out)
    }
    /// Rede inicial é fixa independentemente da consulta. Usa chaves
    /// espaciais locais para recuperar todos os centros que podem
    /// reivindicar p (raio máximo 25µm). Não inferir ocupação da área
    /// territorial. Consultar forma e material efetivo em seguida.
    pub fn centros_locais(&self,lado:UtrdAuditiva,p:Voxel)->Result<Vec<CentroInicial>,ErroMalha>{
        self.centros_locais_impl(lado,p,USTR_CREATION_RADIUS_PM,false)
    }
    /// Consulta para decisão material: uma fronteira pendente dentro do
    /// envelope físico impede declarar exclusividade ou espaço livre.
    pub fn centros_locais_para_material(&self,lado:UtrdAuditiva,p:Voxel)->Result<Vec<CentroInicial>,ErroMalha>{
        self.centros_locais_impl(lado,p,USTR_CREATION_RADIUS_PM,true)
    }
    /// Busca conservadora de centros cujas formas podem tocar uma
    /// esfera material de raio dado. O alcance não é ownership.
    pub fn centros_locais_para_esfera(&self,lado:UtrdAuditiva,p:Voxel,raio:i64)->Result<Vec<CentroInicial>,ErroMalha>{
        let r=USTR_CREATION_RADIUS_PM.checked_add(raio).ok_or(ErroMalha::Capacidade)?;
        if raio<0||r>USTR_INITIAL_BCC_STEP_PM{return Err(ErroMalha::Capacidade);}
        self.centros_locais_impl(lado,p,r,true)
    }
    fn centros_locais_impl(&self,lado:UtrdAuditiva,p:Voxel,raio:i64,verificar_pendentes:bool)->Result<Vec<CentroInicial>,ErroMalha>{
        let o=self.origens[Self::ear(lado)];let a=i128::from(USTR_INITIAL_BCC_STEP_PM);
        let base=[(i128::from(p.x)-i128::from(o.x)).div_euclid(a),(i128::from(p.y)-i128::from(o.y)).div_euclid(a),(i128::from(p.z)-i128::from(o.z)).div_euclid(a)];
        let ix=|v:i128|i64::try_from(v).map_err(|_|ErroMalha::Capacidade);
        let mut out=Vec::new();let r2=i128::from(raio)*i128::from(raio);
        let dentro=|v:Voxel|{let d=[i128::from(v.x)-i128::from(p.x),i128::from(v.y)-i128::from(p.y),i128::from(v.z)-i128::from(p.z)];d.iter().all(|x|x.abs()<=i128::from(raio))&&d.iter().map(|x|x*x).sum::<i128>()<=r2};
        for x in -2..=2{for y in -2..=2{for z in -2..=2{for corpo in [false,true]{
            let k=ChaveUstrInicial{lado,sitio:SitioBcc{x:ix(base[0]+x)?,y:ix(base[1]+y)?,z:ix(base[2]+z)?,corpo}};
            if let Some(u)=self.centros.get(&k){if dentro(u.centro){out.push(*u);}}
            if verificar_pendentes&&self.pendentes_chaves.contains(&k){
                let u=amostrar(o,k.sitio,self.seeds[Self::ear(lado)]).map_err(ErroMalha::Referencia)?;
                if dentro(u.centro){return Err(ErroMalha::FronteiraPendente);}
            }
        }}}}
        out.sort_by_key(|u|u.id);Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ril_configuracao::carregar_fixture;
    #[test]
    fn s186_regiao_com_padding_raio_uint(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let mut n=[0usize;2];let r=UINT_DIAMETRO_PM/2;
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            let nuc=c.nucleo(lado);let inset=nuc.com_padding_distribuicao(r).unwrap();
            let d=semear_nucleo_regional(&c,lado,[0x53444f45,0x53444f44][MalhaInicialCandidata::ear(lado)],1_000_000,Some(r)).unwrap();
            assert_eq!(d.fronteira,0);
            println!("S186 {:?} centros={} padding_excluidos={} fora_regiao={} eixos_inset_pm={:?}",lado,d.contidas,d.rejeitadas_padding,d.rejeitadas_fora_nucleo,inset.eixos());
            for u in m.centros().filter(|v|v.chave.lado==lado){
                assert!(inset.contem(u.centro).unwrap());assert!(nuc.caixa_soma_contida(u.centro,super::super::parametros::USTR_DIAMETRO_PM/2).unwrap());n[MalhaInicialCandidata::ear(lado)]+=1;
            }
        }
        assert_eq!(m.pendentes_fronteira().len(),0);assert_eq!(m.len(),n[0]+n[1]);assert!(m.len()<836057);
        println!("S186 total={} fronteira_pendente=0 padding_pm={} (fronteira regional, não parede)",m.len(),r);
    }
    #[test]
    fn s156_catalogo_e_formas_locais_sem_varrer_todo_nucleo(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let passo=i128::from(USTR_INITIAL_BCC_STEP_PM);let j=2*i128::from(USTR_INITIAL_JITTER_MAX_PM);let alc=i128::from(USTR_CREATION_RADIUS_PM)*2;
        // Prova suficiente do conjunto local BCC, independente de
        // seed (axial <= passo+j em uma coordenada, outras <=j;
        // diagonal de body <= passo/2+j, próximas 14 sempre <50).
        assert!((passo+j).pow(2)+2*j*j<alc*alc);
        assert!(3*(passo/2+j).pow(2)<alc*alc);
        // Próximo de mesma sublattice: duas componentes +/- passo.
        assert!(2*(passo-j).pow(2)>alc*alc);
        // Próximo da oposta tem pelo menos uma componente 3*passo/2.
        assert!((3*passo/2-j).pow(2)>alc*alc);
        assert_eq!(m.len(),825878);assert_eq!(m.pendentes_fronteira().len(),10179);
        let mut consultas=0;let mut formas=0;let mut pendentes=0;
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            let n=c.nucleo(lado);let[o1,o2,o3]=n.eixos();let o=n.centro();
            for v in [[0,0,0],[o1/2,0,0],[-o1/2,0,0],[0,o2/2,0],[0,0,o3/2],[0,0,o3-10_000_000],[o1-10_000_000,0,0]]{
                let p=o.deslocar(v[0],v[1],v[2]).unwrap();
                let a=m.centros_locais(lado,p).unwrap();let mut b=m.centros().filter(|x|x.chave.lado==lado&&dentro_alcance_maximo(x.centro,p)).collect::<Vec<_>>();
                b.sort_by_key(|x|x.id);assert_eq!(a,b);consultas+=1;
                for u in a{
                    let f=match m.forma(u.id){Ok(f)=>f,Err(ErroMalha::FronteiraPendente)=>{pendentes+=1;continue;},Err(e)=>panic!("forma local: {e:?}")};assert_eq!(f.centro(),u.centro);
                    assert_eq!(f.prolongamentos().len(),14);formas+=1;
                    assert_eq!(f,m.forma(u.id).unwrap());
                }
            }
        }
        println!("S156 centros={} fronteira_pendente={} consultas_exaustivas={} formas_locais={} formas_pendentes={} (não cria enlaces)",m.len(),m.pendentes_fronteira().len(),consultas,formas,pendentes);
    }
}
