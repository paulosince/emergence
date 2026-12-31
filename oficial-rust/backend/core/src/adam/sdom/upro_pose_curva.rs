//! S305: pose analítica CERTIFICÁVEL do corpo curvo. Não inventa
//! centro subvoxel como matéria. A expressão de trajetória conserva
//! origem física inteira, parâmetros de cada passo e tangentes.
//! Refino reavalia desde a origem, nunca arredonda estado acumulado.
use rug::{Rational,Integer};
use crate::Voxel;
use super::{upro_tateamento::EscalaAngular,upro_geometria::Espessura,upro_arco_certificado::{certificar_arco,ValidadeRaio,ErroArcoCert,ArcoMaterialCert,AnguloAnalitico,MaterialAngularCert},upro_crescimento_tempo::FS_PM_BASAL};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPose{Base,Angulo,Continuidade,Arco(ErroArcoCert),Curvatura,Capacidade}
fn r(n:u128,d:u128)->Rational{Rational::from((Integer::from(n),Integer::from(d)))}
fn dot(a:&[Rational;3],b:&[Rational;3])->Rational{
    (0..3).fold(Rational::from(0),|s,i|s+Rational::from(&a[i]*&b[i]))
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct QuadroCurvo{e:[[Rational;3];3]}
impl QuadroCurvo{
    pub fn novo(e:[[Rational;3];3])->Result<Self,ErroPose>{
        for i in 0..3{for j in 0..3{if dot(&e[i],&e[j])!=if i==j{1}else{0}{return Err(ErroPose::Base);}}}
        Ok(Self{e})
    }
    pub fn de_eixos(e:[[i64;3];3])->Result<Self,ErroPose>{Self::novo(e.map(|linha|linha.map(Rational::from)))}
    pub fn tangente(&self,esc:EscalaAngular,k:u64)->Result<[Rational;3],ErroPose>{
        let t=esc.tangente(k).map_err(|_|ErroPose::Angulo)?;
        let a=r(t.longitudinal,t.den);let b=r(t.lateral,t.den);
        Ok(std::array::from_fn(|i|Rational::from(&self.e[0][i]*&a)+Rational::from(&self.e[1][i]*&b)))
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FaixaPos{pub lo:Rational,pub hi:Rational}
impl FaixaPos{
    fn ex(r:Rational)->Self{Self{lo:r.clone(),hi:r}}
    fn soma(&self,b:&Self)->Self{Self{lo:Rational::from(&self.lo+&b.lo),hi:Rational::from(&self.hi+&b.hi)}}
    fn sub(&self,b:&Self)->Self{Self{lo:Rational::from(&self.lo-&b.hi),hi:Rational::from(&self.hi-&b.lo)}}
    fn vezes(&self,b:&Rational)->Self{
        let x=Rational::from(&self.lo*b);let y=Rational::from(&self.hi*b);
        if x<=y{Self{lo:x,hi:y}}else{Self{lo:y,hi:x}}
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PosicaoCertificada{pub coords:[FaixaPos;3]}
impl PosicaoCertificada{
    pub fn de_voxel(p:Voxel)->Self{Self{coords:[p.x,p.y,p.z].map(|x|FaixaPos::ex(Rational::from(x)))}}
    /// Projeta caixas físicas de centros no quadro local da pose.
    /// As incertezas mantêm-se correlacionadas pelo trajeto de origem;
    /// esta caixa é conservadora e não atribui coordenada intermediária.
    pub fn caixa_local(&self,quadro:&QuadroCurvo,l:Voxel,h:Voxel)->Result<([Rational;3],[Rational;3]),ErroPose>{
        let l=[l.x,l.y,l.z];let h=[h.x,h.y,h.z];
        if (0..3).any(|i|l[i]>h[i]){return Err(ErroPose::Capacidade);}
        let w=std::array::from_fn::<_,3,_>(|i|FaixaPos{lo:l[i].into(),hi:h[i].into()}.sub(&self.coords[i]));
        let a=std::array::from_fn::<_,3,_>(|i|(0..3).fold(FaixaPos::ex(0.into()),|z,j|z.soma(&w[j].vezes(&quadro.e[i][j]))));
        Ok((a.clone().map(|x|x.lo),a.map(|x|x.hi)))
    }
    pub fn caixa_mundo(&self,quadro:&QuadroCurvo,lo:[Rational;3],hi:[Rational;3])->Result<(Voxel,Voxel),ErroPose>{
        if (0..3).any(|i|lo[i]>hi[i]){return Err(ErroPose::Capacidade);}
        let w=std::array::from_fn::<_,3,_>(|i|FaixaPos{lo:lo[i].clone(),hi:hi[i].clone()});
        let a=std::array::from_fn::<_,3,_>(|i|(0..3).fold(self.coords[i].clone(),|z,j|z.soma(&w[j].vezes(&quadro.e[j][i]))));
        let mut l=[0i64;3];let mut h=[0i64;3];
        for i in 0..3{
            l[i]=a[i].lo.clone().ceil().numer().to_i64().ok_or(ErroPose::Capacidade)?;
            h[i]=a[i].hi.clone().floor().numer().to_i64().ok_or(ErroPose::Capacidade)?;
        }
        Ok((Voxel::novo(l[0],l[1],l[2]),Voxel::novo(h[0],h[1],h[2])))
    }
    fn mover(&self,q:&QuadroCurvo,x:&FaixaPos,y:&FaixaPos)->Self{
        Self{coords:std::array::from_fn(|i|self.coords[i].soma(&x.vezes(&q.e[0][i])).soma(&y.vezes(&q.e[1][i])))}
    }
}
/// S358: envolvente inteira DIRIGIDA da pose analítica terminal.
/// A escala limita apenas o observador, não material nem a pose.
/// Os três eixos ortonormais reais pertencem a intervalos
/// racionais; o produto escalar inteiro fornece um limite inferior.
pub(super) struct LimiteDiscoAnalitico{
    centro_lo:[i64;3],centro_hi:[i64;3],
    e_lo:[[i64;3];3],e_hi:[[i64;3];3],raio:u128,
}
impl LimiteDiscoAnalitico{
    const ESCALA:i128=1_000_000;
    fn raiz_piso(n:u128)->u128{
        let r=crate::medidas::raiz_inteira_teto(n);
        if r!=0&&r>n/r{r-1}else{r}
    }
    /// S361: projeção aproximada apenas para SONDAGEM de faces.
    /// Não é pose/material autoritativo. Toda face retornada exige
    /// teste exato de cruzamento, corpo, exposição e distância.
    pub(super) fn sementes_exterior(&self,alvo:Voxel)->Result<Vec<crate::adam::pcrt::dispersao::FaceMaterial>,ErroPose>{
        use crate::adam::pcrt::dispersao::FaceMaterial;
        let c=std::array::from_fn::<_,3,_>(|j|(i128::from(self.centro_lo[j])+i128::from(self.centro_hi[j]))/2);
        let e=std::array::from_fn::<_,3,_>(|k|std::array::from_fn::<_,3,_>(|j|(i128::from(self.e_lo[k][j])+i128::from(self.e_hi[k][j]))/2));
        let v=[i128::from(alvo.x)-c[0],i128::from(alvo.y)-c[1],i128::from(alvo.z)-c[2]];
        let dot=|a:[i128;3],b:[i128;3]|(0..3).map(|j|a[j]*b[j]).sum::<i128>();
        let u=dot(v,e[1])/Self::ESCALA;let w=dot(v,e[2])/Self::ESCALA;
        let r2=u.unsigned_abs().checked_mul(u.unsigned_abs()).and_then(|x|w.unsigned_abs().checked_mul(w.unsigned_abs()).and_then(|y|x.checked_add(y))).ok_or(ErroPose::Capacidade)?;
        let r=crate::medidas::raiz_inteira_teto(r2);
        let k=(0..3).max_by_key(|&j|e[0][j].abs()).unwrap();
        if e[0][k]==0{return Ok(vec![]);}
        let nn=e[0][k];let sg=nn.signum();let ij=[(k+1)%3,(k+2)%3];
        let mut dir=[0i128;3];dir[k]=sg;
        let mut ret=vec![];
        for margem in [4u128,16,64,256,1024,0]{
            let rm=self.raio.saturating_sub(margem);
            let (a,b)=if r>rm&&r>0{(u*(rm as i128)/(r as i128),w*(rm as i128)/(r as i128))}else{(u,w)};
            let mid=std::array::from_fn::<_,3,_>(|j|c[j]+(a*e[1][j]+b*e[2][j])/Self::ESCALA);
            for (da,db) in [(0,0),(1,0),(-1,0),(0,1),(0,-1),(2,0),(-2,0),(0,2),(0,-2)]{
                let mut body=mid;body[ij[0]]+=da;body[ij[1]]+=db;
                let trans=(0..3).filter(|&j|j!=k).map(|j|(body[j]-c[j])*e[0][j]).sum::<i128>();
                let plane=c[k]-trans/nn;
                // O centro aproxima o ponto de cruzamento. Nos
                // dois sentidos de arredondamento, testar vizinhos
                // do plano em vez de escolher o lado por conveniência.
                for delta in [0,-1,1,-2,2,-3,3,-4,4]{
                    body[k]=plane+delta;
                    let ext=std::array::from_fn::<_,3,_>(|j|body[j]+dir[j]);
                    let p=|v:[i128;3]|->Result<Voxel,ErroPose>{Ok(Voxel::novo(i64::try_from(v[0]).map_err(|_|ErroPose::Capacidade)?,i64::try_from(v[1]).map_err(|_|ErroPose::Capacidade)?,i64::try_from(v[2]).map_err(|_|ErroPose::Capacidade)?))};
                    let face=FaceMaterial::nova(p(body)?,p(ext)?).map_err(|_|ErroPose::Capacidade)?;
                    if !ret.contains(&face){ret.push(face);}
                }
            }
        }
        Ok(ret)
    }
    pub(super) fn distancia2_exterior(&self,l:Voxel,h:Voxel)->Result<u128,ErroPose>{
        let lo=[l.x,l.y,l.z];let hi=[h.x,h.y,h.z];
        if (0..3).any(|i|lo[i]>hi[i]){return Err(ErroPose::Capacidade);}
        let mut comps=[0u128;3];
        for k in 0..3{
            let(mut a,mut b)=(0i128,0i128);
            for j in 0..3{
                let x=i128::from(lo[j])-i128::from(self.centro_hi[j]);
                let y=i128::from(hi[j])-i128::from(self.centro_lo[j]);
                let p=i128::from(self.e_lo[k][j]);let q=i128::from(self.e_hi[k][j]);
                let xs=[x*p,x*q,y*p,y*q];
                a+=*xs.iter().min().unwrap();b+=*xs.iter().max().unwrap();
            }
            comps[k]=if a<=0&&b>=0{0}else{a.unsigned_abs().min(b.unsigned_abs())/(Self::ESCALA as u128)};
        }
        let rad=comps[1].checked_mul(comps[1]).and_then(|x|comps[2].checked_mul(comps[2]).and_then(|y|x.checked_add(y))).ok_or(ErroPose::Capacidade)?;
        let gap=Self::raiz_piso(rad).saturating_sub(self.raio);
        let d2=comps[0].checked_mul(comps[0]).and_then(|x|gap.checked_mul(gap).and_then(|y|x.checked_add(y))).ok_or(ErroPose::Capacidade)?;
        // A aresta cruza o disco real; seu centro exterior está a
        // no máximo 1pm do ponto de cruzamento. Nenhuma face é
        // admitida por este limite: só excluir impossibilidades.
        let d=Self::raiz_piso(d2).saturating_sub(1);
        d.checked_mul(d).ok_or(ErroPose::Capacidade)
    }
}
impl PosicaoCertificada{
    pub(super) fn limite_disco(&self,q:&QuadroCurvo,pose:[(Rational,Rational);4],raio2:u128)->Result<LimiteDiscoAnalitico,ErroPose>{
        let [dx,dy,c,s]=pose.map(|(lo,hi)|FaixaPos{lo,hi});
        let centro=self.mover(q,&dx,&dy);
        let mut cl=[0;3];let mut ch=[0;3];
        let mut el=[[0;3];3];let mut eh=[[0;3];3];
        let esc=Rational::from(LimiteDiscoAnalitico::ESCALA);
        for j in 0..3{
            cl[j]=centro.coords[j].lo.clone().floor().numer().to_i64().ok_or(ErroPose::Capacidade)?;
            ch[j]=centro.coords[j].hi.clone().ceil().numer().to_i64().ok_or(ErroPose::Capacidade)?;
            let e=[c.vezes(&q.e[0][j]).soma(&s.vezes(&q.e[1][j])),
                s.vezes(&(-q.e[0][j].clone())).soma(&c.vezes(&q.e[1][j])),
                FaixaPos::ex(q.e[2][j].clone())];
            for k in 0..3{
                el[k][j]=Rational::from(&e[k].lo*&esc).floor().numer().to_i64().ok_or(ErroPose::Capacidade)?;
                eh[k][j]=Rational::from(&e[k].hi*&esc).ceil().numer().to_i64().ok_or(ErroPose::Capacidade)?;
            }
        }
        Ok(LimiteDiscoAnalitico{centro_lo:cl,centro_hi:ch,e_lo:el,e_hi:eh,raio:crate::medidas::raiz_inteira_teto(raio2)})
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PassoPose{pub quadro:QuadroCurvo,pub k0:u64,pub k1:u64,pub pm:u64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TrajetoAnalitico{origem:Voxel,esc:EscalaAngular,esp:Espessura,passos:Vec<PassoPose>,total:u128}
impl TrajetoAnalitico{
    pub fn novo(origem:Voxel,esc:EscalaAngular,esp:Espessura)->Self{Self{origem,esc,esp,passos:vec![],total:0}}
    /// Só armazena PROPOSTA geométrica para comparação. Quem chama
    /// o motor deve ter prova de volume e causalidade antes da
    /// constituição, não inferir permissão a partir desta função.
    pub fn adicionar(&mut self,p:PassoPose)->Result<(),ErroPose>{
        if p.pm==0||p.k0>self.esc.max()||p.k1>self.esc.max()||p.k0!=p.k1&&p.pm!=1{return Err(ErroPose::Angulo);}
        if let Some(a)=self.passos.last(){
            if a.quadro.tangente(self.esc,a.k1)?!=p.quadro.tangente(self.esc,p.k0)?{return Err(ErroPose::Continuidade);}
        }
        self.total=self.total.checked_add(u128::from(p.pm)).ok_or(ErroPose::Capacidade)?;
        self.passos.push(p);Ok(())
    }
    pub fn prefixo_exato_de(&self,b:&Self)->bool{
        self.origem==b.origem&&self.esc==b.esc&&self.esp==b.esp&&b.passos.starts_with(&self.passos)
    }
    pub fn origem(&self)->Voxel{self.origem}
    pub fn comprimento_pm(&self)->u128{self.total}
    pub fn escala(&self)->EscalaAngular{self.esc}
    pub fn espessura(&self)->Espessura{self.esp}
    pub fn passos(&self)->&[PassoPose]{&self.passos}
    pub fn crescimento_fs(&self)->Result<u128,ErroPose>{self.total.checked_mul(FS_PM_BASAL).ok_or(ErroPose::Capacidade)}
    pub fn certificar(&self,bits:u32)->Result<PosicaoCertificada,ErroPose>{
        let mut pos=PosicaoCertificada::de_voxel(self.origem);
        for p in &self.passos{
            let (x,y)=if p.k0==p.k1{
                let t=self.esc.tangente(p.k0).map_err(|_|ErroPose::Angulo)?;
                let l=Rational::from(p.pm);
                (FaixaPos::ex(r(t.longitudinal,t.den)*&l),FaixaPos::ex(r(t.lateral,t.den)*&l))
            } else {
                let a=certificar_arco(self.esc,p.k0,p.k1,self.esp,bits).map_err(ErroPose::Arco)?;
                if a.raiz!=ValidadeRaio::Livre{return Err(ErroPose::Curvatura);}
                (FaixaPos{lo:a.longitudinal.0,hi:a.longitudinal.1},FaixaPos{lo:a.lateral.0,hi:a.lateral.1})
            };
            pos=pos.mover(&p.quadro,&x,&y);
        }
        Ok(pos)
    }
}
/// S341: expressão da pose de uma peça interrompida entre dois
/// quanta de comprimento. O tempo decorrido inteiro em fs é o
/// parâmetro exato; o comprimento contínuo é sua razão pela
/// velocidade basal. A grade de ocupação permanece inteira.
/// O ângulo parcial é a expressão original (k0,k1,elapsed,total),
/// nunca um novo k inteiro aproximado.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PoseParcial{prefixo:TrajetoAnalitico,passo:PassoPose,elapsed_fs:u128}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PoseParcialCertificada{pub centro:PosicaoCertificada,pub tangente:[FaixaPos;3]}
impl PoseParcial{
    pub fn nova(prefixo:TrajetoAnalitico,passo:PassoPose,elapsed_fs:u128)->Result<Self,ErroPose>{
        let mut check=prefixo.clone();check.adicionar(passo.clone())?;
        if elapsed_fs>u128::from(passo.pm).checked_mul(FS_PM_BASAL).ok_or(ErroPose::Capacidade)?{return Err(ErroPose::Capacidade);}
        Ok(Self{prefixo,passo,elapsed_fs})
    }
    pub fn comprimento_pm(&self)->Rational{
        Rational::from(Integer::from(self.prefixo.comprimento_pm()))+r(self.elapsed_fs,FS_PM_BASAL)
    }
    pub fn elapsed_fs(&self)->u128{self.elapsed_fs}
    pub fn certificar(&self,bits:u32)->Result<PoseParcialCertificada,ErroPose>{
        let pos=self.prefixo.certificar(bits)?;
        let p=&self.passo;let (x,y,c,s)=if p.k0==p.k1{
            let t=self.prefixo.escala().tangente(p.k0).map_err(|_|ErroPose::Angulo)?;
            let c=r(t.longitudinal,t.den);let s=r(t.lateral,t.den);
            let l=r(self.elapsed_fs,FS_PM_BASAL);
            (FaixaPos::ex(Rational::from(&c*&l)),FaixaPos::ex(Rational::from(&s*&l)),FaixaPos::ex(c),FaixaPos::ex(s))
        }else{
            let a=ArcoMaterialCert::novo(self.prefixo.escala(),p.k0,p.k1,self.prefixo.espessura(),self.elapsed_fs,FS_PM_BASAL,bits).map_err(ErroPose::Arco)?;
            let [x,y,c,s]=a.pose_local().map(|(lo,hi)|FaixaPos{lo,hi});
            (x,y,c,s)
        };
        let tangente=std::array::from_fn(|i|c.vezes(&p.quadro.e[0][i]).soma(&s.vezes(&p.quadro.e[1][i])));
        Ok(PoseParcialCertificada{centro:pos.mover(&p.quadro,&x,&y),tangente})
    }
}
/// S343: trajetória de segmentos temporais inteiros em fs, sem
/// converter comprimento parcial a pm inteiro. A grade física
/// continua inteira; as expressões geométricas são certificadas
/// a partir de uma âncora original e de todas as peças.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PassoAngular{pub quadro:QuadroCurvo,pub inicio:AnguloAnalitico,pub fim:AnguloAnalitico,pub fs:u128}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TrajetoFracionario{origem:Voxel,esc:EscalaAngular,esp:Espessura,passos:Vec<PassoAngular>,total_fs:u128}
impl TrajetoFracionario{
    pub fn novo(origem:Voxel,esc:EscalaAngular,esp:Espessura)->Self{Self{origem,esc,esp,passos:vec![],total_fs:0}}
    pub fn de_inteiro(t:&TrajetoAnalitico)->Result<Self,ErroPose>{
        let mut a=Self::novo(t.origem(),t.escala(),t.espessura());
        for p in t.passos(){
            a.adicionar(PassoAngular{quadro:p.quadro.clone(),inicio:AnguloAnalitico::grade(p.k0),fim:AnguloAnalitico::grade(p.k1),fs:u128::from(p.pm).checked_mul(FS_PM_BASAL).ok_or(ErroPose::Capacidade)?})?;
        }Ok(a)
    }
    pub fn origem(&self)->Voxel{self.origem}
    pub fn escala(&self)->EscalaAngular{self.esc}
    pub fn espessura(&self)->Espessura{self.esp}
    pub fn passos(&self)->&[PassoAngular]{&self.passos}
    pub fn comprimento_pm(&self)->Rational{r(self.total_fs,FS_PM_BASAL)}
    pub fn crescimento_fs(&self)->u128{self.total_fs}
    pub fn prefixo_exato_de(&self,b:&Self)->bool{self.origem==b.origem&&self.esc==b.esc&&self.esp==b.esp&&b.passos.starts_with(&self.passos)}
    pub fn adicionar(&mut self,p:PassoAngular)->Result<(),ErroPose>{
        if p.fs==0{return Err(ErroPose::Capacidade);}
        if let Some(a)=self.passos.last(){
            if a.quadro!=p.quadro||a.fim!=p.inicio{
                let (Some(k),Some(j))=(a.fim.grau_exato(),p.inicio.grau_exato())else{return Err(ErroPose::Continuidade);};
                if a.quadro.tangente(self.esc,k)?!=p.quadro.tangente(self.esc,j)?{return Err(ErroPose::Continuidade);}
            }
        }
        self.total_fs=self.total_fs.checked_add(p.fs).ok_or(ErroPose::Capacidade)?;
        self.passos.push(p);Ok(())
    }
    pub fn certificar(&self,bits:u32)->Result<PosicaoCertificada,ErroPose>{
        let mut pos=PosicaoCertificada::de_voxel(self.origem);
        for p in &self.passos{
            let a=MaterialAngularCert::novo(self.esc,&p.inicio,&p.fim,self.esp,p.fs,p.fs,bits).map_err(ErroPose::Arco)?;
            let [x,y,_,_]=a.pose_local().map(|(lo,hi)|FaixaPos{lo,hi});
            pos=pos.mover(&p.quadro,&x,&y);
        }Ok(pos)
    }
}
impl PoseParcial{
    pub fn trajeto_fracionario(&self)->Result<TrajetoFracionario,ErroPose>{
        let mut t=TrajetoFracionario::de_inteiro(&self.prefixo)?;
        if self.elapsed_fs!=0{
            let a=AnguloAnalitico::grade(self.passo.k0);let b=AnguloAnalitico::grade(self.passo.k1);
            let tot=u128::from(self.passo.pm).checked_mul(FS_PM_BASAL).ok_or(ErroPose::Capacidade)?;
            let fim=a.interpolar(&b,self.elapsed_fs,tot).map_err(ErroPose::Arco)?;
            t.adicionar(PassoAngular{quadro:self.passo.quadro.clone(),inicio:a,fim,fs:self.elapsed_fs})?;
        }Ok(t)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s343_trajeto_parcial_continua_por_reta_simbolica_e_retorno(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let outra=QuadroCurvo::de_eixos([[1,0,0],[0,0,1],[0,1,0]]).unwrap();
        let a=AnguloAnalitico::grade(0);let b=AnguloAnalitico::grade(1);
        let m=a.interpolar(&b,1,2).unwrap();
        let p=TrajetoAnalitico::novo(Voxel::novo(0,0,0),esc,e);
        let corte=PoseParcial::nova(p,PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1},FS_PM_BASAL/2).unwrap();
        let original=corte.certificar(192).unwrap();
        let mut f=corte.trajeto_fracionario().unwrap();
        assert_eq!(f.comprimento_pm(),Rational::from((1,2)));
        let prefixo=f.clone();let origem=f.certificar(192).unwrap();
        for i in 0..3{assert!(origem.coords[i].lo<=original.centro.coords[i].hi&&origem.coords[i].hi>=original.centro.coords[i].lo);}
        assert_eq!(f.adicionar(PassoAngular{quadro:outra.clone(),inicio:m.clone(),fim:m.clone(),fs:FS_PM_BASAL/2}),Err(ErroPose::Continuidade));
        f.adicionar(PassoAngular{quadro:q.clone(),inicio:m.clone(),fim:m.clone(),fs:FS_PM_BASAL/2}).unwrap();
        let reto=f.certificar(192).unwrap();
        for i in 0..3{
            let dx=reto.coords[i].sub(&origem.coords[i]);
            let esperado=original.tangente[i].vezes(&Rational::from((1,2)));
            assert!(dx.lo<=esperado.hi&&dx.hi>=esperado.lo);
        }
        f.adicionar(PassoAngular{quadro:q,inicio:m,fim:a.clone(),fs:FS_PM_BASAL}).unwrap();
        f.adicionar(PassoAngular{quadro:outra,inicio:a.clone(),fim:a,fs:FS_PM_BASAL}).unwrap();
        assert!(prefixo.prefixo_exato_de(&f));assert_eq!(f.crescimento_fs(),3*FS_PM_BASAL);assert_eq!(f.comprimento_pm(),3);
        let l=f.certificar(96).unwrap();let h=f.certificar(192).unwrap();
        for i in 0..3{assert!(l.coords[i].lo<=h.coords[i].lo&&l.coords[i].hi>=h.coords[i].hi);}
        assert!(h.coords[0].lo>Rational::from((29,10))&&h.coords[0].hi<3);
        assert!(h.coords[1].lo>0&&h.coords[1].hi<Rational::from((1,10)));assert_eq!(h.coords[2],FaixaPos::ex(0.into()));
        println!("S343 quatro peças, extensão de corte/recta simbólica/retorno/continuação = 3 pm, {} fs; continuação sem arredondar pose ou tangente",f.crescimento_fs());
    }
    #[test]
    fn s358_limite_disco_vs_enumeracao_exterior(){
        let v=Voxel::novo;let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let pos=PosicaoCertificada::de_voxel(v(0,0,0));
        let pose=[0,0,1,0].map(|x|(Rational::from(x),Rational::from(x)));
        let p=pos.limite_disco(&q,pose,16).unwrap();
        let mut n=0;
        let mut faces=vec![];
        for y in -4i64..=4{for z in -4i64..=4{if y*y+z*z<=16{faces.push(v(1,y,z));}}}
        for x in -8i64..=8{for y in -8i64..=8{for z in -8i64..=8{
            let alvo=v(x,y,z);let b=p.distancia2_exterior(alvo,alvo).unwrap();
            let min=faces.iter().map(|f|((f.x-x).pow(2)+(f.y-y).pow(2)+(f.z-z).pow(2))as u128).min().unwrap();
            assert!(b<=min);n+=1;
        }}}
        let l=v(8,8,8);let h=v(9,9,9);
        let b=p.distancia2_exterior(l,h).unwrap();
        assert!(b>0);
        for x in 8..=9{for y in 8..=9{for z in 8..=9{assert!(b<=p.distancia2_exterior(v(x,y,z),v(x,y,z)).unwrap());}}}
        println!("S358 {n} alvos inteiros: limite nunca excedeu mínimo de faces enumeradas");
    }
    #[test]
    fn s305_refino_preserva_pose_e_conexao_tangente(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let outra=QuadroCurvo::de_eixos([[1,0,0],[0,0,1],[0,1,0]]).unwrap();
        let p=Voxel::novo(-5576482585,6483410815,-68535427);let mut t=TrajetoAnalitico::novo(p,esc,e);
        t.adicionar(PassoPose{quadro:q.clone(),k0:0,k1:0,pm:100}).unwrap();
        for(k0,k1)in [(0,1),(1,2),(2,3),(3,2),(2,1),(1,0)]{
            t.adicionar(PassoPose{quadro:q.clone(),k0,k1,pm:1}).unwrap();
            let a=t.certificar(96).unwrap();let b=t.certificar(192).unwrap();
            for i in 0..3{assert!(a.coords[i].lo<=b.coords[i].lo&&a.coords[i].hi>=b.coords[i].hi);}
            if k1!=0{assert_eq!(t.adicionar(PassoPose{quadro:outra.clone(),k0:k1,k1:k1,pm:1}),Err(ErroPose::Continuidade));}
        }
        t.adicionar(PassoPose{quadro:outra,k0:0,k1:0,pm:1}).unwrap();
        assert_eq!(t.comprimento_pm(),107);assert_eq!(t.crescimento_fs().unwrap(),107*FS_PM_BASAL);
        let a=t.certificar(192).unwrap();
        assert!(a.coords[0].lo>Rational::from(p.x+106)&&a.coords[0].hi<Rational::from(p.x+107));
        assert!(a.coords[1].lo>Rational::from(p.y)&&a.coords[1].hi<Rational::from(p.y+1));
        assert_eq!(a.coords[2],FaixaPos::ex(p.z.into()));
        let(lo,hi)=a.caixa_local(&q,p,p).unwrap();assert!(lo[0]<0&&hi[0]<0);
        println!("S305 7 poses por reexecução, continuidade de tangentes, 107 pm e {} fs, sem arredondar a posição analítica",t.crescimento_fs().unwrap());
    }
}

/// S482: representa as expressões analíticas, não os limites
/// de uma pose arredondada. Racionais em forma canônica num/den,
/// quadros revalidados ortonormais, pesos de ângulo positivos e
/// soma unitária. Não tomar a pose reconstruída como matéria
/// até o certificado de geometria/tempo do consumidor.
fn put_rat(b:&mut Vec<u8>,x:&Rational)->Option<()>{
    for i in [x.numer(),x.denom()]{let d=i.to_string_radix(10).into_bytes();b.extend(u32::try_from(d.len()).ok()?.to_le_bytes());b.extend(d);}Some(())
}
fn get_rat(l:&mut super::ustr_encaminhamento::LeitorSinal<'_>)->Option<Rational>{
    let mut z=vec![];
    for _ in 0..2{
        let n=u32::from_le_bytes(l.ler(4)?.try_into().ok()?) as usize;if n==0||n>65536{return None;}
        let s=std::str::from_utf8(l.ler(n)?).ok()?;let i=Integer::from_str_radix(s,10).ok()?;
        if i.to_string_radix(10)!=s{return None;}z.push(i);
    }
    if z[1]<=0{return None;}
    let r=Rational::from((z[0].clone(),z[1].clone()));
    if r.numer()!=&z[0]||r.denom()!=&z[1]{return None;}Some(r)
}
fn put_quadro(b:&mut Vec<u8>,q:&QuadroCurvo)->Option<()>{for x in q.e.iter().flatten(){put_rat(b,x)?;}Some(())}
fn get_quadro(l:&mut super::ustr_encaminhamento::LeitorSinal<'_>)->Option<QuadroCurvo>{
    let mut e=std::array::from_fn(|_|std::array::from_fn(|_|Rational::from(0)));for x in e.iter_mut().flatten(){*x=get_rat(l)?;}QuadroCurvo::novo(e).ok()
}
fn put_angulo(b:&mut Vec<u8>,a:&AnguloAnalitico)->Option<()>{
    let p=a.pesos_checkpoint();b.extend(u64::try_from(p.len()).ok()?.to_le_bytes());for (&k,r) in p{b.extend(k.to_le_bytes());put_rat(b,r)?;}Some(())
}
fn get_angulo(l:&mut super::ustr_encaminhamento::LeitorSinal<'_>,esc:EscalaAngular,max:u64)->Option<AnguloAnalitico>{
    let n=l.u64()?;if n>max{return None;}let mut p=std::collections::BTreeMap::new();let mut ant=None;
    for _ in 0..n{let k=l.u64()?;if ant.is_some_and(|a|k<=a){return None;}ant=Some(k);p.insert(k,get_rat(l)?);}
    AnguloAnalitico::de_pesos_checkpoint(p,esc)
}
pub(super) fn cod_passo_pose(p:&PassoPose)->Option<Vec<u8>>{
    let mut b=vec![];put_quadro(&mut b,&p.quadro)?;for x in [p.k0,p.k1,p.pm]{b.extend(x.to_le_bytes());}Some(b)
}
pub(super) fn dec_passo_pose(d:&[u8])->Option<PassoPose>{
    let mut l=super::ustr_encaminhamento::LeitorSinal::novo(d);let quadro=get_quadro(&mut l)?;let k0=l.u64()?;let k1=l.u64()?;let pm=l.u64()?;l.fim().then_some(PassoPose{quadro,k0,k1,pm})
}
pub(super) fn cod_passo_angular(p:&PassoAngular)->Option<Vec<u8>>{
    let mut b=vec![];put_quadro(&mut b,&p.quadro)?;put_angulo(&mut b,&p.inicio)?;put_angulo(&mut b,&p.fim)?;b.extend(p.fs.to_le_bytes());Some(b)
}
pub(super) fn dec_passo_angular(d:&[u8],esc:EscalaAngular,max:u64)->Option<PassoAngular>{
    let mut l=super::ustr_encaminhamento::LeitorSinal::novo(d);let quadro=get_quadro(&mut l)?;let inicio=get_angulo(&mut l,esc,max)?;let fim=get_angulo(&mut l,esc,max)?;
    let fs=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);l.fim().then_some(PassoAngular{quadro,inicio,fim,fs})
}
fn cabecalho(magic:&[u8;8],o:Voxel,esc:EscalaAngular,esp:Espessura,n:usize)->Option<Vec<u8>>{
    let mut b=magic.to_vec();for x in [o.x,o.y,o.z]{b.extend(x.to_le_bytes());}
    b.extend(esc.max().to_le_bytes());b.extend(esp.raio2_pm2().to_le_bytes());b.extend(u64::try_from(n).ok()?.to_le_bytes());Some(b)
}
fn ler_cabecalho(l:&mut super::ustr_encaminhamento::LeitorSinal<'_>,magic:&[u8;8],max:u64)->Option<(Voxel,EscalaAngular,Espessura,u64)>{
    if l.ler(8)?!=magic{return None;}let o=Voxel::novo(l.i64()?,l.i64()?,l.i64()?);let esc=EscalaAngular::nova(l.u64()?).ok()?;
    let esp=Espessura::de_checkpoint(u128::from_le_bytes(l.ler(16)?.try_into().ok()?))?;
    let n=l.u64()?;if n>max{return None;}Some((o,esc,esp,n))
}
fn anexar_passo(b:&mut Vec<u8>,p:&[u8],max:usize)->Option<()>{
    if b.len().checked_add(8)?.checked_add(p.len())?>max{return None;}b.extend((p.len()as u64).to_le_bytes());b.extend(p);Some(())
}
impl TrajetoAnalitico{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        let mut b=cabecalho(b"V21POS01",self.origem,self.esc,self.esp,self.passos.len())?;
        for p in &self.passos{anexar_passo(&mut b,&cod_passo_pose(p)?,max)?;} (b.len()<=max).then_some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],max:usize,max_n:u64)->Option<Self>{
        if d.len()>max{return None;}let mut l=super::ustr_encaminhamento::LeitorSinal::novo(d);let(o,esc,esp,n)=ler_cabecalho(&mut l,b"V21POS01",max_n)?;
        let mut t=Self::novo(o,esc,esp);
        for _ in 0..n{let p=usize::try_from(l.u64()?).ok()?;t.adicionar(dec_passo_pose(l.ler(p)?)?).ok()?;}
        l.fim().then_some(t)
    }
}
impl TrajetoFracionario{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        let mut b=cabecalho(b"V21FRP01",self.origem,self.esc,self.esp,self.passos.len())?;
        for p in &self.passos{anexar_passo(&mut b,&cod_passo_angular(p)?,max)?;}(b.len()<=max).then_some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],max:usize,max_n:u64)->Option<Self>{
        if d.len()>max{return None;}let mut l=super::ustr_encaminhamento::LeitorSinal::novo(d);let(o,esc,esp,n)=ler_cabecalho(&mut l,b"V21FRP01",max_n)?;
        let mut t=Self::novo(o,esc,esp);
        for _ in 0..n{let p=usize::try_from(l.u64()?).ok()?;t.adicionar(dec_passo_angular(l.ler(p)?,esc,max_n)?).ok()?;}
        l.fim().then_some(t)
    }
}
#[cfg(test)]
mod checkpoint_pose{
    use super::*;
    const L:usize=1<<20;
    fn preparar()->(TrajetoAnalitico,TrajetoFracionario){
        let esp=Espessura::inicial();let esc=EscalaAngular::da_secao(esp).unwrap();
        let q=QuadroCurvo::novo([[Rational::from((3,5)),Rational::from((4,5)),0.into()],[Rational::from((-4,5)),Rational::from((3,5)),0.into()],[0.into(),0.into(),1.into()]]).unwrap();
        let mut a=TrajetoAnalitico::novo(Voxel::novo(-9,7,2),esc,esp);
        a.adicionar(PassoPose{quadro:q.clone(),k0:0,k1:0,pm:101}).unwrap();
        a.adicionar(PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1}).unwrap();
        let mut b=TrajetoFracionario::de_inteiro(&a).unwrap();
        let i=AnguloAnalitico::grade(1);let f=i.interpolar(&AnguloAnalitico::grade(2),1,3).unwrap();
        b.adicionar(PassoAngular{quadro:q,inicio:i,fim:f,fs:FS_PM_BASAL/3}).unwrap();(a,b)
    }
    fn continuar(a:TrajetoAnalitico,b:TrajetoFracionario)->Vec<u8>{
        let mut out=vec![];
        for bits in [96,192,384]{
            for p in [a.certificar(bits).unwrap(),b.certificar(bits).unwrap()]{for x in &p.coords{put_rat(&mut out,&x.lo).unwrap();put_rat(&mut out,&x.hi).unwrap();}}
        }
        out.extend(a.checkpoint(L).unwrap());out.extend(b.checkpoint(L).unwrap());out
    }
    #[test]
    fn s482_checkpoint_pose(){
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);
        let da=|d:&[u8]|TrajetoAnalitico::restaurar_checkpoint(d,L,100);let db=|d:&[u8]|TrajetoFracionario::restaurar_checkpoint(d,L,100);
        if modo=="retomar"{let p=pasta.unwrap();let a=da(&std::fs::read(p.join("agenda.bin")).unwrap()).unwrap();let b=db(&std::fs::read(p.join("fracao.bin")).unwrap()).unwrap();
            assert_eq!(continuar(a,b),std::fs::read(p.join("continuo.bin")).unwrap());println!("S482 trajetos analíticos retomados com racionais idênticos");return;}
        let(a,b)=preparar();let x=a.checkpoint(L).unwrap();let y=b.checkpoint(L).unwrap();assert_eq!(da(&x).unwrap(),a);assert_eq!(db(&y).unwrap(),b);
        for n in 0..x.len(){assert!(da(&x[..n]).is_none());}for n in 0..y.len(){assert!(db(&y[..n]).is_none());}
        let tr=continuar(a,b);assert_eq!(continuar(da(&x).unwrap(),db(&y).unwrap()),tr);
        if modo=="produzir"{let p=pasta.unwrap();std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("agenda.bin"),x).unwrap();std::fs::write(p.join("fracao.bin"),y).unwrap();std::fs::write(p.join("continuo.bin"),tr).unwrap();}
        println!("S482 quadros ortonormais, ângulo fracionário e três precisões preservados");
    }
}
