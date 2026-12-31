//! S309: extensão retilínea depois da curva, na tangente atual.
//! Posição analítica intervalar mas matéria inteira de voxel; mesma
//! espessura, comprimento e velocidade basal. Disco inicial pertence
//! ao corpo existente, não à matéria nova. Não autoriza ocupação.
use crate::{Instante,Voxel};
use rug::{Rational,Integer};
use super::{upro_pose_curva::{TrajetoAnalitico,PassoPose,ErroPose,PosicaoCertificada,QuadroCurvo},upro_arco_certificado::MateriaArco,upro_crescimento_tempo::FS_PM_BASAL};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroRetaPose{Pose(ErroPose),Capacidade,Tempo,Angulo}
fn rat(n:u128,d:u128)->Rational{Rational::from((Integer::from(n),Integer::from(d)))}
#[derive(Clone)]
struct I{lo:Rational,hi:Rational}
impl I{
    fn vez(&self,b:&Rational)->Self{let a=Rational::from(&self.lo*b);let c=Rational::from(&self.hi*b);if a<=c{Self{lo:a,hi:c}}else{Self{lo:c,hi:a}}}
    fn soma(&self,b:&Self)->Self{Self{lo:Rational::from(&self.lo+&b.lo),hi:Rational::from(&self.hi+&b.hi)}}
    fn quadrado(&self)->Self{let a=Rational::from(&self.lo*&self.lo);let b=Rational::from(&self.hi*&self.hi);if self.lo<=0&&self.hi>=0{Self{lo:0.into(),hi:a.max(b)}}else{Self{lo:a.clone().min(b.clone()),hi:a.max(b)}}}
}
#[derive(Clone,Debug)]
pub struct RetaUniverso{pub id:u64,pub upro:u64,pub ramo:u64,epoca:Instante,prefixo:TrajetoAnalitico,passo:PassoPose}
impl RetaUniverso{
    pub fn novo(id:u64,upro:u64,ramo:u64,epoca:Instante,prefixo:TrajetoAnalitico,passo:PassoPose)->Result<Self,ErroRetaPose>{
        if passo.pm==0||passo.k0!=passo.k1{return Err(ErroRetaPose::Angulo);}
        let mut check=prefixo.clone();check.adicionar(passo.clone()).map_err(ErroRetaPose::Pose)?;
        Ok(Self{id,upro,ramo,epoca,prefixo,passo})
    }
    pub fn prefixo(&self)->&TrajetoAnalitico{&self.prefixo}
    pub fn epoca(&self)->Instante{self.epoca}
    pub fn inicio(&self)->Result<Instante,ErroRetaPose>{
        self.epoca.somar(crate::Duracao::de_femtossegundos(self.prefixo.crescimento_fs().map_err(ErroRetaPose::Pose)?)).ok_or(ErroRetaPose::Tempo)
    }
    pub fn fim(&self)->Result<Instante,ErroRetaPose>{
        self.inicio()?.somar(crate::Duracao::de_femtossegundos(u128::from(self.passo.pm).checked_mul(FS_PM_BASAL).ok_or(ErroRetaPose::Capacidade)?)).ok_or(ErroRetaPose::Tempo)
    }
    pub fn trajeto_ao_fim(&self)->Result<TrajetoAnalitico,ErroRetaPose>{
        let mut t=self.prefixo.clone();t.adicionar(self.passo.clone()).map_err(ErroRetaPose::Pose)?;Ok(t)
    }
    pub fn certificar_prefixo(&self,t:Instante,bits:u32)->Result<Option<PrefixoReta>,ErroRetaPose>{
        let ini=self.inicio()?;if t<ini{return Ok(None);}
        let fim=self.fim()?;let comprimento=rat(t.min(fim).femtossegundos()-ini.femtossegundos(),FS_PM_BASAL);
        let tang=self.prefixo.escala().tangente(self.passo.k0).map_err(|_|ErroRetaPose::Angulo)?;
        let pos=self.prefixo.certificar(bits).map_err(ErroRetaPose::Pose)?;
        let c=rat(tang.longitudinal,tang.den);let s=rat(tang.lateral,tang.den);
        let raio2=Rational::from(Integer::from(self.prefixo.espessura().raio2_pm2()));
        let raio=Rational::from(Integer::from(crate::medidas::raiz_inteira_teto(self.prefixo.espessura().raio2_pm2())));
        let rx=Rational::from(&raio*&s);let ry=Rational::from(&raio*&c);
        let l=[-rx.clone(),-ry.clone(),-raio.clone()];
        let h=[Rational::from(&c*&comprimento)+rx,Rational::from(&s*&comprimento)+ry,raio];
        let (lo,hi)=pos.caixa_mundo(&self.passo.quadro,l,h).map_err(ErroRetaPose::Pose)?;
        Ok(Some(PrefixoReta{pos,quadro:self.passo.quadro.clone(),c,s,comprimento,raio2,lo,hi}))
    }
}
pub struct PrefixoReta{pos:PosicaoCertificada,quadro:QuadroCurvo,c:Rational,s:Rational,comprimento:Rational,raio2:Rational,lo:Voxel,hi:Voxel}
impl PrefixoReta{
    pub fn limites(&self)->(Voxel,Voxel){(self.lo,self.hi)}
    pub(super) fn limite_terminal(&self)->Result<super::upro_pose_curva::LimiteDiscoAnalitico,ErroRetaPose>{
        let p=[Rational::from(&self.c*&self.comprimento),Rational::from(&self.s*&self.comprimento),self.c.clone(),self.s.clone()].map(|x|(x.clone(),x));
        let raio2=self.raio2.clone().ceil().numer().to_u128().ok_or(ErroRetaPose::Capacidade)?;
        self.pos.limite_disco(&self.quadro,p,raio2).map_err(ErroRetaPose::Pose)
    }
    pub fn caixa(&self,l:Voxel,h:Voxel,apenas_novo:bool)->Result<MateriaArco,ErroRetaPose>{
        let(lo,hi)=self.pos.caixa_local(&self.quadro,l,h).map_err(ErroRetaPose::Pose)?;
        let a=std::array::from_fn::<_,3,_>(|i|I{lo:lo[i].clone(),hi:hi[i].clone()});
        let axial=a[0].vez(&self.c).soma(&a[1].vez(&self.s));
        if axial.hi<0||apenas_novo&&axial.hi<=0||axial.lo>self.comprimento{return Ok(MateriaArco::Fora);}
        let radial=a[0].vez(&(-self.s.clone())).soma(&a[1].vez(&self.c)).quadrado().soma(&a[2].quadrado());
        if radial.lo>self.raio2{return Ok(MateriaArco::Fora);}
        if (if apenas_novo{axial.lo>0}else{axial.lo>=0})&&axial.hi<=self.comprimento&&radial.hi<=self.raio2{Ok(MateriaArco::Dentro)}else{Ok(MateriaArco::Refinar)}
    }
    pub fn face_terminal(&self,a:Voxel,b:Voxel)->Result<MateriaArco,ErroRetaPose>{self.face_terminal_caixa(a,a,b,b)}
    pub fn face_terminal_caixa(&self,l:Voxel,h:Voxel,el:Voxel,eh:Voxel)->Result<MateriaArco,ErroRetaPose>{
        let x=self.pos.caixa_local(&self.quadro,l,h).map_err(ErroRetaPose::Pose)?;
        let y=self.pos.caixa_local(&self.quadro,el,eh).map_err(ErroRetaPose::Pose)?;
        Ok(super::upro_arco_certificado::cruzamento_disco_reto(x,y,&self.c,&self.s,&self.comprimento,&self.raio2))
    }
    pub fn material_novo(&self,p:Voxel)->Result<MateriaArco,ErroRetaPose>{self.caixa(p,p,true)}
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{upro_geometria::{Espessura,TrechoUpro},upro_tateamento::EscalaAngular};
    #[test]
    fn s309_reta_racional_contra_cilindro_antigo(){
        let e=Espessura::inicial();let esc=EscalaAngular::nova(2).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let t=Instante::de_femtossegundos(100);let p=TrajetoAnalitico::novo(v(0,0,0),esc,e);
        let a=RetaUniverso::novo(1,1,0,t,p,PassoPose{quadro:q,k0:1,k1:1,pm:5}).unwrap();
        let velho=TrechoUpro::novo(v(0,0,0),v(3,4,0),e).unwrap();
        let m=a.certificar_prefixo(a.fim().unwrap(),96).unwrap().unwrap();let mut n=0;
        for x in [-400001,-240000,-1,0,1,2,3,4,5,240000,400001]{for y in [-400001,-320000,-1,0,1,2,3,4,5,320000,400001]{for z in [-400001,-1,0,1,400001]{
            let p=v(x,y,z);let ex=velho.contem(p).unwrap();let a=m.caixa(p,p,false).unwrap();assert_eq!(a,if ex{MateriaArco::Dentro}else{MateriaArco::Fora});n+=1;
        }}}
        assert_eq!(m.material_novo(v(0,0,0)).unwrap(),MateriaArco::Fora);
        assert_eq!(m.material_novo(v(3,4,0)).unwrap(),MateriaArco::Dentro);
        let b=a.certificar_prefixo(Instante::de_femtossegundos(100+2*FS_PM_BASAL),128).unwrap().unwrap();
        assert_eq!(b.material_novo(v(3,4,0)).unwrap(),MateriaArco::Fora);
        println!("S309 {} consultas de reta racional iguais ao cilindro de referência, plano inicial contínuo e prefixo temporal preservado",n);
    }
}
