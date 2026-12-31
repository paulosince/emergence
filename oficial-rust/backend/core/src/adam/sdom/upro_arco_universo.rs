//! S307: peça curva candidata no tempo comum, com prefixo físico
//! e quadro 3D racional. Nenhum arco se torna matéria por esta
//! representação isoladamente; admissão exige guarda contra todos.
use crate::{Instante,Voxel};
use rug::{Rational,Integer};
use super::{upro_pose_curva::{TrajetoAnalitico,PassoPose,ErroPose,PosicaoCertificada},upro_arco_certificado::{ArcoMaterialCert,MateriaArco,ErroArcoCert},
    upro_crescimento_tempo::FS_PM_BASAL};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroArcoUniverso{Pose(ErroPose),Curva(ErroArcoCert),Capacidade,Tempo,Identidade}
#[derive(Clone,Debug)]
pub struct ArcoUniverso{pub id:u64,pub upro:u64,pub ramo:u64,epoca:Instante,prefixo:TrajetoAnalitico,passo:PassoPose}
impl ArcoUniverso{
    pub fn novo(id:u64,upro:u64,ramo:u64,epoca:Instante,prefixo:TrajetoAnalitico,passo:PassoPose)->Result<Self,ErroArcoUniverso>{
        if passo.pm!=1||passo.k0==passo.k1{return Err(ErroArcoUniverso::Identidade);}
        let mut check=prefixo.clone();check.adicionar(passo.clone()).map_err(ErroArcoUniverso::Pose)?;
        Ok(Self{id,upro,ramo,epoca,prefixo,passo})
    }
    pub fn prefixo(&self)->&TrajetoAnalitico{&self.prefixo}
    pub fn epoca(&self)->Instante{self.epoca}
    pub fn inicio(&self)->Result<Instante,ErroArcoUniverso>{
        let fs=self.prefixo.crescimento_fs().map_err(ErroArcoUniverso::Pose)?;
        self.epoca.somar(crate::Duracao::de_femtossegundos(fs)).ok_or(ErroArcoUniverso::Tempo)
    }
    pub fn fim(&self)->Result<Instante,ErroArcoUniverso>{self.inicio()?.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).ok_or(ErroArcoUniverso::Tempo)}
    pub fn trajeto_ao_fim(&self)->Result<TrajetoAnalitico,ErroArcoUniverso>{
        let mut t=self.prefixo.clone();t.adicionar(self.passo.clone()).map_err(ErroArcoUniverso::Pose)?;Ok(t)
    }
    /// A junção inicial é provada pelo MESMO trajeto anterior e
    /// continuidade da tangente. Os dois setores ficam em
    /// semiespaços opostos do plano do disco comum; o disco inteiro
    /// pertence à matéria já registrada, não nova massa.
    pub fn precede_por_juncao(&self,b:&Self)->Result<bool,ErroArcoUniverso>{
        if self.id==b.id||self.upro!=b.upro||self.ramo!=b.ramo||self.epoca!=b.epoca{return Ok(false);}
        Ok(self.fim()?==b.inicio()?&&self.trajeto_ao_fim()?==b.prefixo)
    }
    pub fn certificar_prefixo(&self,t:Instante,bits:u32)->Result<Option<PrefixoCurvo>,ErroArcoUniverso>{
        let inicio=self.inicio()?;if t<inicio{return Ok(None);}
        let elapsed=(t.femtossegundos()-inicio.femtossegundos()).min(FS_PM_BASAL);
        let pos=self.prefixo.certificar(bits).map_err(ErroArcoUniverso::Pose)?;
        let a=ArcoMaterialCert::novo(self.prefixo.escala(),self.passo.k0,self.passo.k1,self.prefixo.espessura(),elapsed,FS_PM_BASAL,bits).map_err(ErroArcoUniverso::Curva)?;
        let (l,h)=a.envolvente_continua(self.prefixo.espessura(),false).map_err(ErroArcoUniverso::Curva)?;
        let (lo,hi)=pos.caixa_mundo(&self.passo.quadro,l,h).map_err(ErroArcoUniverso::Pose)?;
        Ok(Some(PrefixoCurvo{a,pos,quadro:self.passo.quadro.clone(),lo,hi}))
    }
}
pub struct PrefixoCurvo{a:ArcoMaterialCert,pos:PosicaoCertificada,quadro:super::upro_pose_curva::QuadroCurvo,lo:Voxel,hi:Voxel}
impl PrefixoCurvo{
    pub fn limites(&self)->(Voxel,Voxel){(self.lo,self.hi)}
    pub(super) fn limite_terminal(&self)->Result<super::upro_pose_curva::LimiteDiscoAnalitico,ErroArcoUniverso>{
        self.pos.limite_disco(&self.quadro,self.a.pose_local(),self.a.raio2_terminal().map_err(ErroArcoUniverso::Curva)?).map_err(ErroArcoUniverso::Pose)
    }
    pub fn caixa(&self,l:Voxel,h:Voxel,apenas_novo:bool)->Result<MateriaArco,ErroArcoUniverso>{
        let(lo,hi)=self.pos.caixa_local(&self.quadro,l,h).map_err(ErroArcoUniverso::Pose)?;
        self.a.caixa_racional(lo,hi,apenas_novo).map_err(ErroArcoUniverso::Curva)
    }
    pub fn face_terminal(&self,a:Voxel,b:Voxel)->Result<MateriaArco,ErroArcoUniverso>{self.face_terminal_caixa(a,a,b,b)}
    pub fn face_terminal_caixa(&self,l:Voxel,h:Voxel,el:Voxel,eh:Voxel)->Result<MateriaArco,ErroArcoUniverso>{
        let x=self.pos.caixa_local(&self.quadro,l,h).map_err(ErroArcoUniverso::Pose)?;
        let y=self.pos.caixa_local(&self.quadro,el,eh).map_err(ErroArcoUniverso::Pose)?;
        Ok(self.a.face_terminal_local(x,y))
    }
    pub fn material_novo(&self,p:Voxel)->Result<MateriaArco,ErroArcoUniverso>{self.caixa(p,p,true)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ColisaoCurvas{Livre,Colisao(Voxel),Indeterminada}
pub fn colidir_concluidos(a:&ArcoUniverso,b:&ArcoUniverso,bits:u32,max:u64)->Result<(ColisaoCurvas,u64),ErroArcoUniverso>{
    if a.precede_por_juncao(b)?||b.precede_por_juncao(a)?{return Ok((ColisaoCurvas::Livre,0));}
    let a=a.certificar_prefixo(a.fim()?,bits)?.ok_or(ErroArcoUniverso::Tempo)?;
    let b=b.certificar_prefixo(b.fim()?,bits)?.ok_or(ErroArcoUniverso::Tempo)?;
    let (l1,h1)=a.limites();let(l2,h2)=b.limites();
    let l=Voxel::novo(l1.x.max(l2.x),l1.y.max(l2.y),l1.z.max(l2.z));
    let h=Voxel::novo(h1.x.min(h2.x),h1.y.min(h2.y),h1.z.min(h2.z));
    if l.x>h.x||l.y>h.y||l.z>h.z{return Ok((ColisaoCurvas::Livre,0));}
    let mut pilha=vec![(l,h)];let mut n=0;let mut inc=false;
    while let Some((l,h))=pilha.pop(){
        if n>=max{return Ok((ColisaoCurvas::Indeterminada,n));}n+=1;
        let cls1=a.caixa(l,h,true)?;let cls2=b.caixa(l,h,true)?;
        if cls1==MateriaArco::Fora||cls2==MateriaArco::Fora{continue;}
        let v=[l.x,l.y,l.z];let z=[h.x,h.y,h.z];let d=std::array::from_fn::<_,3,_>(|i|z[i].abs_diff(v[i]));
        let m=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(v[i])+i128::from(d[i]/2)).unwrap());
        let q=Voxel::novo(m[0],m[1],m[2]);let x=a.material_novo(q)?;let y=b.material_novo(q)?;
        if x==MateriaArco::Dentro&&y==MateriaArco::Dentro{return Ok((ColisaoCurvas::Colisao(q),n));}
        if l==h{if x!=MateriaArco::Fora&&y!=MateriaArco::Fora{inc=true;}continue;}
        let k=(0..3).max_by_key(|&i|d[i]).unwrap();let(mut he,mut ld)=(z,v);he[k]=m[k];ld[k]=m[k]+1;
        let v=|p:[i64;3]|Voxel::novo(p[0],p[1],p[2]);pilha.push((v(ld),h));pilha.push((l,v(he)));
    }
    Ok((if inc{ColisaoCurvas::Indeterminada}else{ColisaoCurvas::Livre},n))
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{upro_geometria::Espessura,upro_tateamento::EscalaAngular,upro_pose_curva::QuadroCurvo};
    #[test]
    fn s307_curvas_historicas_e_conflito_proprio(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let p=TrajetoAnalitico::novo(v(0,0,0),esc,e);let t=Instante::de_femtossegundos(1_000_000);
        let passo=PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1};
        let a=ArcoUniverso::novo(1,10,0,t,p.clone(),passo.clone()).unwrap();
        let b=ArcoUniverso::novo(2,10,0,t,a.trajeto_ao_fim().unwrap(),PassoPose{quadro:q,k0:1,k1:2,pm:1}).unwrap();
        assert_eq!(a.fim().unwrap(),b.inicio().unwrap());assert!(a.precede_por_juncao(&b).unwrap());
        assert_eq!(colidir_concluidos(&a,&b,128,100).unwrap(),(ColisaoCurvas::Livre,0));
        assert!(a.certificar_prefixo(Instante::de_femtossegundos(999999),128).unwrap().is_none());
        let v1=v(1,-100000,0);
        let antes=a.certificar_prefixo(Instante::de_femtossegundos(1_000_000+60_000_029_999),128).unwrap().unwrap();
        let depois=a.certificar_prefixo(Instante::de_femtossegundos(1_000_000+60_000_030_000),128).unwrap().unwrap();
        assert_eq!(antes.material_novo(v1).unwrap(),MateriaArco::Fora);assert_eq!(depois.material_novo(v1).unwrap(),MateriaArco::Dentro);
        let c=ArcoUniverso::novo(3,10,0,t,p,passo).unwrap();
        assert!(!a.precede_por_juncao(&c).unwrap());
        // Mesmo proprietário e ramo não dispensa a colisão.
        assert_eq!(a.certificar_prefixo(a.fim().unwrap(),128).unwrap().unwrap().material_novo(v1).unwrap(),MateriaArco::Dentro);
        assert_eq!(c.certificar_prefixo(c.fim().unwrap(),128).unwrap().unwrap().material_novo(v1).unwrap(),MateriaArco::Dentro);
        println!("S307 curva adjacente distinta comprovada por disco/pose, voxel histórico primeiro fs, duplicata não é junção mesmo dono");
    }
}
