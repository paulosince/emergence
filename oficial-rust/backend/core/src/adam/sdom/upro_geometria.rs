//! S125: geometria material candidata da Upro S69/S70.
//! Segmentos cilíndricos de seção constante, raio² exato (não arredondar
//! a raiz ao bifurcar). A trajetória é explícita, provém do mecanismo
//! de crescimento ainda pendente; não escolhe caminho, destino ou conexão.
use crate::{Voxel,medidas::{DistanciaEntreVoxels,raiz_inteira_teto}};
use super::parametros::{UPRO_DIAMETRO_INICIAL_PM,UPRO_DIAMETRO_MINIMO_PM};
const R0:i128=(UPRO_DIAMETRO_INICIAL_PM/2) as i128;
const RMIN:i128=(UPRO_DIAMETRO_MINIMO_PM/2) as i128;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Espessura{raio2_pm2:u128}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroUproGeom{Capacidade,Espessura,SegmentoNulo,TrajetoriaVazia}
impl Espessura{
    pub fn inicial()->Self{Self{raio2_pm2:(R0*R0) as u128}}
    pub fn raio2_pm2(self)->u128{self.raio2_pm2}
    /// Conservação S70 de área proporcional a raio², filhos iguais.
    /// Abaixo do piso, raio² permanece no mínimo e deixa de conservar área.
    /// Na sequência aprovada, a divisão é exata até atingir o piso.
    pub fn bifurcar(self)->Result<(Self,Self),ErroUproGeom>{
        let piso=(RMIN*RMIN) as u128;
        if self.raio2_pm2<piso{return Err(ErroUproGeom::Espessura);}
        let q=if self.raio2_pm2<=2*piso{piso}else{
            if self.raio2_pm2%2!=0{return Err(ErroUproGeom::Espessura);}
            self.raio2_pm2/2
        };
        let e=Self{raio2_pm2:q};Ok((e,e))
    }
}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->Result<i128,ErroUproGeom>{
    a.into_iter().zip(b).try_fold(0i128,|s,(x,y)|s.checked_add(x.checked_mul(y).ok_or(ErroUproGeom::Capacidade)?).ok_or(ErroUproGeom::Capacidade))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TrechoUpro{inicio:Voxel,fim:Voxel,espessura:Espessura,distancia:DistanciaEntreVoxels}
impl TrechoUpro{
    pub fn novo(inicio:Voxel,fim:Voxel,espessura:Espessura)->Result<Self,ErroUproGeom>{
        if inicio==fim{return Err(ErroUproGeom::SegmentoNulo);}
        let d=DistanciaEntreVoxels::medir(inicio,fim).ok_or(ErroUproGeom::Capacidade)?;
        Ok(Self{inicio,fim,espessura,distancia:d})
    }
    pub fn inicio(self)->Voxel{self.inicio}
    pub fn fim(self)->Voxel{self.fim}
    pub fn distancia(self)->DistanciaEntreVoxels{self.distancia}
    pub fn espessura(self)->Espessura{self.espessura}
    /// S216: AABB conservadora EXATA do cilindro de discos planos.
    /// A extensão perpendicular de cada coordenada é
    /// ceil(sqrt(raio²*(||n||²-n_i²)/||n||²)), não raio em todos os
    /// eixos. Conter o cilindro não atribui matéria a toda a caixa.
    pub fn caixa_material(self)->Result<crate::espaco::influencia::Caixa,ErroUproGeom>{
        let n=delta(self.inicio,self.fim);let nn=u128::try_from(dot(n,n)?).map_err(|_|ErroUproGeom::Capacidade)?;
        let mut e=[0i64;3];
        for i in 0..3{
            let qi=n[i].unsigned_abs().checked_pow(2).ok_or(ErroUproGeom::Capacidade)?;
            let num=self.espessura.raio2_pm2.checked_mul(nn.checked_sub(qi).ok_or(ErroUproGeom::Capacidade)?).ok_or(ErroUproGeom::Capacidade)?;
            let c=num/nn+u128::from(num%nn!=0);e[i]=i64::try_from(raiz_inteira_teto(c)).map_err(|_|ErroUproGeom::Capacidade)?;
        }
        let (a,b)=(self.inicio,self.fim);
        let lo=Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)).deslocar(-e[0],-e[1],-e[2]).ok_or(ErroUproGeom::Capacidade)?;
        let hi=Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z)).deslocar(e[0],e[1],e[2]).ok_or(ErroUproGeom::Capacidade)?;
        crate::espaco::influencia::Caixa::nova(lo,hi).map_err(|_|ErroUproGeom::Capacidade)
    }
    /// S191: caixa de centros inteiros certamente fora do cilindro.
    /// Limites de projeções e produto vetorial; overflow conservador
    /// devolve false (refinar ou consultar voxel).
    pub(crate) fn caixa_fora(self,a:Voxel,b:Voxel)->bool{
        let f=(||->Option<bool>{
            let n=delta(self.inicio,self.fim);let nn=dot(n,n).ok()?;
            let a=delta(self.inicio,a);let b=delta(self.inicio,b);
            // S231: um passo primitivo contém no máximo quatro
            // planos inteiros. A menor norma² em cada plano/caixa
            // é resolvida exatamente, sem intervalo frouxo de cruzes.
            if n.iter().all(|x|x.abs()<=1){
                let lo=std::array::from_fn(|i|a[i].min(b[i]));let hi=std::array::from_fn(|i|a[i].max(b[i]));
                let normal=n.map(|x|x as i8);let lim=self.espessura.raio2_pm2.checked_mul(nn as u128)?;
                for h in 0..=nn{
                    if let Some(p)=crate::medidas::proximo_plano_primitivo(normal,lo,hi,[0;3],h){
                        let d=u128::try_from(dot(p,p).ok()?).ok()?;
                        if d.checked_mul(nn as u128)?.checked_sub((h as u128).pow(2))?<=lim{return Some(false);}
                    }
                }return Some(true);
            }
            let lo=std::array::from_fn::<_,3,_>(|i|a[i].min(b[i]));let hi=std::array::from_fn::<_,3,_>(|i|a[i].max(b[i]));
            let intervalo=|coef:[i128;3]|->Option<(i128,i128)>{
                let(mut l,mut h)=(0i128,0i128);for i in 0..3{let a=lo[i].checked_mul(coef[i])?;let b=hi[i].checked_mul(coef[i])?;l=l.checked_add(a.min(b))?;h=h.checked_add(a.max(b))?;}Some((l,h))
            };
            let (hlo,hhi)=intervalo(n)?;if hhi<0||hlo>nn{return Some(true);}
            let mut p=0u128;for k in [[0,n[2],-n[1]],[-n[2],0,n[0]],[n[1],-n[0],0]]{
                let(l,h)=intervalo(k)?;let m=if l<=0&&h>=0{0}else{l.unsigned_abs().min(h.unsigned_abs())};
                p=p.checked_add(m.checked_pow(2)?)?;
            }
            Some(p>self.espessura.raio2_pm2.checked_mul(u128::try_from(nn).ok()?)?)
        })();f.unwrap_or(false)
    }
    /// S231: se nem os planos do passo primitivo têm um centro
    /// na esfera, a caixa não pode conter uma colisão soma/axônio.
    /// Para segmento não primitivo, não oferece essa prova.
    pub(crate) fn plano_sem_esfera(self,c:Voxel,raio:i64,a:Voxel,b:Voxel)->bool{
        let n=delta(self.inicio,self.fim);if n.iter().any(|x|x.abs()>1){return false;}
        let nn=match dot(n,n){Ok(v)=>v,Err(_)=>return false};
        let a=delta(self.inicio,a);let b=delta(self.inicio,b);let alvo=delta(self.inicio,c);
        let lo=std::array::from_fn(|i|a[i].min(b[i]));let hi=std::array::from_fn(|i|a[i].max(b[i]));let normal=n.map(|x|x as i8);
        for h in 0..=nn{
            if let Some(p)=crate::medidas::proximo_plano_primitivo(normal,lo,hi,alvo,h){
                let d=std::array::from_fn(|i|p[i]-alvo[i]);
                let Ok(d)=dot(d,d)else{return false;};
                if d<=i128::from(raio).pow(2){return false;}
            }
        }true
    }
    /// Pertença do CENTRO de voxel ao cilindro fechado. Projeção axial
    /// 0<=h<=N e distância perpendicular ao quadrado <= raio².
    /// Não enumerar matéria; a célula inteira terá propriedade exclusiva
    /// somente após verificação conjunta de ocupação do Sdom.
    /// Se intermediários excedem capacidade, não classificar como livre.
    pub fn contem(self,p:Voxel)->Result<bool,ErroUproGeom>{
        let r=i128::try_from(raiz_inteira_teto(self.espessura.raio2_pm2)).map_err(|_|ErroUproGeom::Capacidade)?;
        for (a,b,v) in [(self.inicio.x,self.fim.x,p.x),(self.inicio.y,self.fim.y,p.y),(self.inicio.z,self.fim.z,p.z)]{
            let v=i128::from(v);
            if v<i128::from(a.min(b))-r||v>i128::from(a.max(b))+r{return Ok(false);}
        }
        let n=delta(self.inicio,self.fim);let w=delta(self.inicio,p);
        let nn=dot(n,n)?;let h=dot(w,n)?;
        if h<0||h>nn{return Ok(false);}
        let limite=self.espessura.raio2_pm2.checked_mul(u128::try_from(nn).map_err(|_|ErroUproGeom::Capacidade)?).ok_or(ErroUproGeom::Capacidade)?;
        // Identidade exata |n×w|² = |n|²|w|²−(n·w)². Calcular o
        // produto vetorial evita overflow por CANCELAMENTO quando
        // se consulta perto do eixo de uma Cpro de dezenas de mm.
        let mut p2=0u128;
        for (a,b) in [(1,2),(2,0),(0,1)]{
            let q=n[a].checked_mul(w[b]).and_then(|x|n[b].checked_mul(w[a]).and_then(|y|x.checked_sub(y))).ok_or(ErroUproGeom::Capacidade)?.unsigned_abs();
            let Some(q2)=q.checked_mul(q)else{return Ok(false);}; // excede u128 e portanto limite finito
            if q2>limite{return Ok(false);}
            let Some(s)=p2.checked_add(q2)else{return Ok(false);};
            if s>limite{return Ok(false);}p2=s;
        }
        Ok(true)
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RamoGeometricoCandidato{origem:u64,ramo:u64,espessura:Espessura,pontos:Vec<Voxel>,trechos:Vec<TrechoUpro>}
impl RamoGeometricoCandidato{
    pub fn nova(origem:u64,ramo:u64,espessura:Espessura,pontos:Vec<Voxel>)->Result<Self,ErroUproGeom>{
        if pontos.len()<2{return Err(ErroUproGeom::TrajetoriaVazia);}
        let mut trechos=Vec::new();
        for x in pontos.windows(2){trechos.push(TrechoUpro::novo(x[0],x[1],espessura)?);}
        Ok(Self{origem,ramo,espessura,pontos,trechos})
    }
    /// Proposta de geometria, SEM ocupar material no universo.
    /// Cada trecho permanece com a espessura do ramo; a bifurcação
    /// produz novos ramos com identidades e espessuras próprias.
    pub fn estender_candidato(&self,fim:Voxel)->Result<Self,ErroUproGeom>{
        let mut pontos=self.pontos.clone();pontos.push(fim);Self::nova(self.origem,self.ramo,self.espessura,pontos)
    }
    pub fn origem(&self)->u64{self.origem}
    pub fn ramo(&self)->u64{self.ramo}
    pub fn pontos(&self)->&[Voxel]{&self.pontos}
    pub fn trechos(&self)->&[TrechoUpro]{&self.trechos}
    pub fn espessura(&self)->Espessura{self.espessura}
    pub fn partes_em(&self,p:Voxel)->Result<Vec<usize>,ErroUproGeom>{
        let mut r=vec![];for (i,t) in self.trechos.iter().enumerate(){if t.contem(p)?{r.push(i);}}Ok(r)
    }
    pub fn registro(&self)->String{
        use std::fmt::Write;
        let mut s=format!("UPRO_RAMO_CANDIDATO/1\t{}\t{}\t{}\n",self.origem,self.ramo,self.espessura.raio2_pm2);
        for p in &self.pontos{writeln!(s,"{}\t{}\t{}",p.x,p.y,p.z).unwrap();}s
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::fmt::Write;
    #[test]
    fn s231_guarda_primitiva_exata_contra_enumeracao(){
        let a=Voxel::novo(0,0,0);let e=Espessura{raio2_pm2:25};let mut n=0;
        for dx in -1..=1{for dy in -1..=1{for dz in -1..=1{if [dx,dy,dz]!=[0;3]{
            let t=TrechoUpro::novo(a,Voxel::novo(dx,dy,dz),e).unwrap();
            for x in -6..6{for y in -6..6{for z in -6..6{
                let l=Voxel::novo(x,y,z);let h=Voxel::novo(x+1,y+1,z+1);let mut existe=false;
                for x in x..=x+1{for y in y..=y+1{for z in z..=z+1{existe|=t.contem(Voxel::novo(x,y,z)).unwrap();}}}
                assert_eq!(t.caixa_fora(l,h),!existe);n+=1;
            }}}
        }}}}
        println!("S231 {} caixas de passos primitivos: afastamento exato equivalente à enumeração",n);
    }
    #[test]
    fn s216_caixa_justa_cilindro_contem_todos_voxels(){
        let e=Espessura{raio2_pm2:25};let a=Voxel::novo(0,0,0);let mut n=0;
        for x in -1..=1{for y in -1..=1{for z in -1..=1{if [x,y,z]!=[0;3]{
            let t=TrechoUpro::novo(a,Voxel::novo(3*x,3*y,3*z),e).unwrap();
            let b=t.caixa_material().unwrap();let(l,h)=(b.min(),b.max());
            for x in -10..=10{for y in -10..=10{for z in -10..=10{
                let p=Voxel::novo(x,y,z);if t.contem(p).unwrap(){assert!((l.x..=h.x).contains(&x)&&(l.y..=h.y).contains(&y)&&(l.z..=h.z).contains(&z));n+=1;}
            }}}
        }}}}
        let t=TrechoUpro::novo(a,Voxel::novo(0,1,0),Espessura::inicial()).unwrap();let b=t.caixa_material().unwrap();assert_eq!((b.min().y,b.max().y),(0,1));
        println!("S216 {} voxels de cilindros de referência contidos na caixa justa; eixo axial sem cápsula",n);
    }
    #[test]
    fn area_conservada_ate_piso_sem_raiz_arredondada(){
        let mut e=Espessura::inicial();
        for esperado in [160_000_000_000,80_000_000_000,40_000_000_000,20_000_000_000,10_000_000_000,10_000_000_000]{
            assert_eq!(e.raio2_pm2(),esperado);
            let (a,b)=e.bifurcar().unwrap();assert_eq!(a,b);
            if e.raio2_pm2()>10_000_000_000{assert_eq!(2*a.raio2_pm2(),e.raio2_pm2());}
            e=a;
        }
    }
    #[test]
    fn trajeto_explicito_e_continuidade_em_voxel_do_no(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(3_000_000,0,0);let c=Voxel::novo(3_000_000,4_000_000,0);
        let r=RamoGeometricoCandidato::nova(7,8,Espessura::inicial(),vec![a,b]).unwrap();
        let s=r.estender_candidato(c).unwrap();
        assert_eq!(s.partes_em(b).unwrap(),vec![0,1]); // mesmo ramo, não duas origens.
        assert_eq!(r.pontos(),&[a,b]);assert_eq!(s.pontos(),&[a,b,c]);
        assert_eq!(s.origem(),7);assert_eq!(s.ramo(),8);assert_eq!(s.trechos()[0].distancia().quadrado_pm2(),9_000_000_000_000);
        assert_eq!(s.trechos()[1].distancia().quadrado_pm2(),16_000_000_000_000);
        assert_eq!(s.estender_candidato(c),Err(ErroUproGeom::SegmentoNulo));
    }
    #[test]
    fn cilindros_em_orientacoes_e_raios2(){
        let a=Voxel::novo(-1,2,3);
        let mut trace=String::from("UPRO_GEOMETRIA_REF/1\n");let mut total=0;
        let mut e=Espessura::inicial();
        for _ in 0..6{
            for n in [[3_000_000,0,0],[3_000_001,2_000_001,4_000_007],[-4_000_000,3_000_000,1_000_000]]{
                let b=a.deslocar(n[0],n[1],n[2]).unwrap();let t=TrechoUpro::novo(a,b,e).unwrap();
                for k in -1..=11{
                    let q=a.deslocar(n[0]*k/10,n[1]*k/10,n[2]*k/10).unwrap();
                    for offset in [0,99_999,100_000,100_001,199_999,200_000,200_001,282_842,282_843,399_999,400_000,400_001,500_000]{
                        let p=q.deslocar(offset,0,0).unwrap();
                        let sim=t.contem(p).unwrap();
                        writeln!(trace,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",a.x,a.y,a.z,b.x,b.y,b.z,p.x,p.y,p.z,e.raio2_pm2(),u8::from(sim)).unwrap();total+=1;
                    }
                }
            }
            e=e.bifurcar().unwrap().0;
        }
        assert_eq!(total,3042);
        if let Ok(path)=std::env::var("UPRO_GEOMETRIA_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S125 consultas_cilindro={}",total);
    }
}
