//! S300: volume analítico candidato de setores tubulares curvos.
//! A geometria de prova é racional; a matéria continua exclusivamente
//! centros inteiros de voxels, não subvoxels. Plano orientado 3D,
//! setor angular exato (não só 90°), raio corporal inalterado.
//! Não incorpora trajetória previamente escolhida nem relógio ainda.
use crate::Voxel;
use super::upro_geometria::Espessura;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSetor{Capacidade,Base,Angulo,Raio}
fn dot(a:[i128;3],b:[i128;3])->Result<i128,ErroSetor>{a.into_iter().zip(b).try_fold(0i128,|z,(x,y)|x.checked_mul(y).and_then(|m|z.checked_add(m)).ok_or(ErroSetor::Capacidade))}
fn cross(a:[i128;2],b:[i128;2])->Result<i128,ErroSetor>{a[0].checked_mul(b[1]).and_then(|x|a[1].checked_mul(b[0]).and_then(|y|x.checked_sub(y))).ok_or(ErroSetor::Capacidade)}
fn mul256(a:u128,b:u128)->[u64;4]{
    let a=[a as u64,(a>>64) as u64];let b=[b as u64,(b>>64) as u64];let mut x=[0u64;4];
    for i in 0..2{let mut c=0u128;for j in 0..2{
        let v=u128::from(a[i])*u128::from(b[j])+u128::from(x[i+j])+c;
        x[i+j]=v as u64;c=v>>64;
    }x[i+2]=c as u64;}
    // Mais significativa primeiro: comparação lexicográfica exata.
    x.reverse();x
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CentroRacional{pub num:[i128;3],pub den:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PlanoRacional{e:[[i128;3];3],den:u64}
impl PlanoRacional{
    pub fn novo(e:[[i128;3];3],den:u64)->Result<Self,ErroSetor>{
        if den==0{return Err(ErroSetor::Base);}
        let d=i128::from(den);let d2=d.checked_mul(d).ok_or(ErroSetor::Capacidade)?;
        for i in 0..3{for j in 0..3{if dot(e[i],e[j])?!=if i==j{d2}else{0}{return Err(ErroSetor::Base);}}}
        Ok(Self{e,den})
    }
    fn local(self,p:Voxel,c:CentroRacional)->Result<([i128;3],u128),ErroSetor>{
        if c.den==0{return Err(ErroSetor::Base);}
        let mut w=[0i128;3];
        for (i,x) in [p.x,p.y,p.z].into_iter().enumerate(){w[i]=i128::from(x).checked_mul(i128::from(c.den)).and_then(|v|v.checked_sub(c.num[i])).ok_or(ErroSetor::Capacidade)?;}
        let mut a=[0i128;3];for i in 0..3{a[i]=dot(w,self.e[i])?;}
        Ok((a,u128::from(self.den)*u128::from(c.den)))
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SetorCurvo{
    centro:CentroRacional,plano:PlanoRacional,r_curva:u64,raio2:u128,inicio:[i128;2],fim:[i128;2]
}
impl SetorCurvo{
    /// O setor é anti-horário, maior que zero e até 90°; para
    /// sentido contrário permutar os extremos geométricos.
    pub fn novo(centro:CentroRacional,plano:PlanoRacional,r_curva:u64,e:Espessura,inicio:[i128;2],fim:[i128;2])->Result<Self,ErroSetor>{
        if centro.den==0{return Err(ErroSetor::Base);}
        let raio2=e.raio2_pm2();if u128::from(r_curva).pow(2)<=raio2{return Err(ErroSetor::Raio);}
        if cross(inicio,fim)?<=0{return Err(ErroSetor::Angulo);}
        let d=inicio[0].checked_mul(fim[0]).and_then(|a|inicio[1].checked_mul(fim[1]).and_then(|b|a.checked_add(b))).ok_or(ErroSetor::Capacidade)?;
        if d<0{return Err(ErroSetor::Angulo);}
        Ok(Self{centro,plano,r_curva,raio2,inicio,fim})
    }
    /// Exata, sem sqrt aproximada. Se capacidade da escala for
    /// insuficiente precisamos de representação maior/refino.
    pub fn contem(self,p:Voxel)->Result<bool,ErroSetor>{
        let ([x,y,z],den)=self.plano.local(p,self.centro)?;
        if cross(self.inicio,[x,y])?<0||cross([x,y],self.fim)?<0{return Ok(false);}
        let sq=|x:i128|x.unsigned_abs().checked_pow(2).ok_or(ErroSetor::Capacidade);
        let s=sq(x)?.checked_add(sq(y)?).ok_or(ErroSetor::Capacidade)?;
        let r2=u128::from(self.r_curva).checked_mul(den).and_then(|x|x.checked_pow(2)).ok_or(ErroSetor::Capacidade)?;
        let corpo=self.raio2.checked_mul(den).and_then(|x|x.checked_mul(den)).ok_or(ErroSetor::Capacidade)?;
        let a=s.checked_add(r2).and_then(|v|v.checked_add(sq(z).ok()?)).ok_or(ErroSetor::Capacidade)?;
        if a<=corpo{return Ok(true);}
        let lhs=a-corpo;
        Ok(mul256(lhs,lhs)<=mul256(r2.checked_mul(4).ok_or(ErroSetor::Capacidade)?,s))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s300_produto_largo_exato(){
        assert_eq!(mul256(u128::MAX,u128::MAX),[u64::MAX,u64::MAX-1,0,1]);
        assert_eq!(mul256(3,7),[0,0,0,21]);
        for a in [0,1,127,u64::MAX as u128,1u128<<64,(1u128<<80)+37,u128::MAX]{
            for b in [0,3,127,u64::MAX as u128,1u128<<64,u128::MAX]{
                assert_eq!(mul256(a,b),mul256(b,a));
                if let Some(c)=a.checked_mul(b){assert_eq!(mul256(a,b),[0,0,(c>>64)as u64,c as u64]);}
            }
        }
    }
    #[test]
    fn s300_setores_em_planos_racionais(){
        let e=Espessura::inicial();let r=400_001;let v=Voxel::novo;
        let p=PlanoRacional::novo([[1,0,0],[0,1,0],[0,0,1]],1).unwrap();
        let c=CentroRacional{num:[0;3],den:1};
        let q=SetorCurvo::novo(c,p,r,e,[1,0],[0,1]).unwrap();
        let ang=SetorCurvo::novo(c,p,r,e,[1,0],[3,4]).unwrap();
        let mut n=0;let mut mats=0;
        for x in [-1i64,0,1,20,99_999,100_000,240_000,400_001,800_001,800_002]{
            for y in [-1i64,0,1,20,99_999,100_000,320_000,400_001,800_001,800_002]{
                for z in [-400_001,-400_000,0,399_999,400_000,400_001]{
                    let w=v(x,y,z);let a=q.contem(w).unwrap();let b=super::super::upro_geometria::contem_quarto_tubo(w,r,e).unwrap();
                    assert_eq!(a,b);assert_eq!(ang.contem(w).unwrap(),a&&4*i128::from(x)>=3*i128::from(y));
                    n+=1;mats+=u64::from(a);
                }
            }
        }
        // Plano oblíquo, coordenadas em múltiplos de 5 pm para
        // compará-las com a mesma geometria em coordenadas locais.
        let ob=PlanoRacional::novo([[3,0,4],[0,5,0],[-4,0,3]],5).unwrap();
        let c2=CentroRacional{num:[5,10,15],den:5};
        let a=SetorCurvo::novo(c2,ob,r,e,[1,0],[3,4]).unwrap();
        assert!(PlanoRacional::novo([[3,0,4],[0,5,0],[4,0,3]],5).is_err());
        for x in [0i64,1,20,1000,48000,80000,160000]{for y in [0i64,1,20,64000,80000]{for z in [-80000i64,0,80000]{
            let mundo=v(1+3*x-4*z,2+5*y,3+4*x+3*z);
            assert_eq!(a.contem(mundo).unwrap(),ang.contem(v(5*x,5*y,5*z)).unwrap());n+=1;
        }}}
        // Mesma posição material com fração de centro escrita com
        // denominador grande, obriga produto de 256 bits sem mudar
        // resultado. Não é uma nova resolução do voxel.
        let d=10_000_000_000u64;
        let a=SetorCurvo::novo(CentroRacional{num:[0;3],den:d},p,r,e,[1,0],[3,4]).unwrap();
        for w in [v(240000,320000,0),v(400001,1,400000),v(800002,0,0),v(1,1,0)]{assert_eq!(a.contem(w).unwrap(),ang.contem(w).unwrap());n+=1;}
        println!("S300 {} consultas setor curvo, {} matéria em quarto de referência, plano 3D racional e produto 256 bits",n,mats);
    }
}
