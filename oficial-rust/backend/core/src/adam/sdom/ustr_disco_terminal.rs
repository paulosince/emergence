//! S232: disco terminal de um frusto Ustr em voxels exclusivos.
//! A planeza geométrica pode passar entre centros inteiros. A face
//! material terminal é a face de voxel do prolongamento cujo vizinho
//! alcança/ultrapassa o plano do disco, ou face exposta de voxel cujo
//! centro pertence ao próprio disco. A propriedade não é dividida.
//! Procurar faces implicitamente; exposição EXTERIOR deve ainda
//! considerar TODA a matéria no instante da liberação.
use std::{cmp::Reverse,collections::BinaryHeap};
use crate::{Voxel,adam::pcrt::{disco_terminal::{Exposicao,BuscaFace,FaceMinima},dispersao::{FaceMaterial,ErroDispersao}}};
use super::{ustr_morfologia::{FormaUstr,Extremidade,ErroForma},ustr_ocupacao::{OcupacaoCandidata,caixa_fora_frusto},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,parametros::USTR_PROTUBERANCIA_BASE_DIAM_PM};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroDiscoUstr{Forma(ErroForma),Identidade,Capacidade,Face(ErroDispersao)}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->Option<i128>{a.into_iter().zip(b).try_fold(0i128,|s,(a,b)|s.checked_add(a.checked_mul(b)?))}
fn norm(a:[i128;3])->Option<u128>{u128::try_from(dot(a,a)?).ok()}
fn p(c:Voxel,w:[i128;3])->Result<Voxel,ErroDiscoUstr>{c.deslocar(i64::try_from(w[0]).map_err(|_|ErroDiscoUstr::Capacidade)?,i64::try_from(w[1]).map_err(|_|ErroDiscoUstr::Capacidade)?,i64::try_from(w[2]).map_err(|_|ErroDiscoUstr::Capacidade)?).ok_or(ErroDiscoUstr::Capacidade)}
const FACES:[[i128;3];6]=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DiscoExposto{Existe(FaceMaterial),Ausente,Indeterminado}

pub struct DiscoUstr<'a>{f:&'a FormaUstr,id:u8,n:[i128;3],nn:i128,borda_da_camada:bool}
impl<'a> DiscoUstr<'a>{
    pub fn novo(f:&'a FormaUstr,id:u8)->Result<Self,ErroDiscoUstr>{
        let e=f.prolongamentos().iter().find(|q|q.id==id).ok_or(ErroDiscoUstr::Identidade)?.extremidade;
        let c=f.centro();let n=match e{Extremidade::Livre{ponta}=>delta(c,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)};
        let nn=dot(n,n).ok_or(ErroDiscoUstr::Capacidade)?;if nn==0{return Err(ErroDiscoUstr::Identidade);}Ok(Self{f,id,n,nn,borda_da_camada:false})
    }
    /// S265: convenção alternativa, apenas em auditoria. Um voxel
    /// é da camada terminal se ALGUMA face adjacente avança até o
    /// plano. As demais faces exteriores do MESMO voxel podem ser
    /// parte exposta do bordo. Não acrescenta volume ou comprimento.
    /// A regra inicial continua sendo o padrão até decisão científica.
    pub fn com_borda_da_camada(mut self)->Self{self.borda_da_camada=true;self}
    fn altura_minima(&self,dir:[i128;3])->Result<i128,ErroDiscoUstr>{
        let dh=if self.borda_da_camada{2*self.n.iter().map(|x|x.abs()).max().unwrap_or(0)}
            else{(2*dot(self.n,dir).ok_or(ErroDiscoUstr::Capacidade)?).max(0)};
        Ok(self.nn-dh)
    }
    /// Classifica face de terminal material quanto ao prolongamento
    /// receptor/emissor. Não confere ausência de A ou B no exterior.
    pub fn e_terminal(&self,face:FaceMaterial)->Result<Exposicao,ErroDiscoUstr>{
        FaceMaterial::nova(face.corpo,face.exterior).map_err(ErroDiscoUstr::Face)?;
        let h=2*dot(self.n,delta(self.f.centro(),face.corpo)).ok_or(ErroDiscoUstr::Capacidade)?;
        let dir=delta(face.corpo,face.exterior);
        if h>self.nn||h<self.altura_minima(dir)?{return Ok(Exposicao::Impedida);}
        let(_,ps)=self.f.material(face.corpo,USTR_FRONTEIRA_INICIAL).map_err(ErroDiscoUstr::Forma)?;
        Ok(match ps.iter().find(|x|x.0==self.id).map(|x|x.1){
            Some(OcupacaoCandidata::Dentro)=>Exposicao::Livre,
            Some(OcupacaoCandidata::Indeterminado)=>Exposicao::Indeterminada,_=>Exposicao::Impedida,
        })
    }
    fn limites(&self)->([i128;3],[i128;3]){
        let r=i128::from(USTR_PROTUBERANCIA_BASE_DIAM_PM/2+2);
        (self.n.map(|x|x.div_euclid(2)-r),self.n.map(|x|x.div_euclid(2)+1+r))
    }
    /// S378: caixa externa de todas as faces possíveis do
    /// disco terminal orientado. A caixa não presume que esteja
    /// exposta nem que a emissão seja pontual. Inclui os voxels
    /// externos de todas as seis orientações de face.
    pub(crate) fn caixa_faces_exteriores(&self)->Result<(Voxel,Voxel),ErroDiscoUstr>{
        let (lo,hi)=self.limites();let c=self.f.centro();
        Ok((p(c,lo.map(|x|x-1))?,p(c,hi.map(|x|x+1))?))
    }
    /// Menor distância² a um ponto receptor fixo, se provada, por
    /// busca em caixas. Lower bound do plano terminal mais caixa;
    /// nenhum ponto a priori privilegiado.
    pub fn face_mais_proxima<F>(&self,alvo:Voxel,max:u64,mut exposicao:F)->Result<BuscaFace,ErroDiscoUstr>
    where F:FnMut(FaceMaterial)->Result<Exposicao,ErroDiscoUstr>{
        let a=delta(self.f.centro(),alvo);if a.iter().any(|x|x.unsigned_abs()>100_000_000_000){return Err(ErroDiscoUstr::Capacidade);}
        let(l,h)=self.limites();let mut fila=BinaryHeap::new();
        let mut melhor=None::<FaceMinima>;let mut pendente=None::<u128>;let mut caixas=0;
        let chave=|f:usize,l:[i128;3],h:[i128;3]|->Result<Option<(u128,[i128;3])>,ErroDiscoUstr>{
            let mut hm=0;let mut hx=0;for k in 0..3{let a=2*self.n[k]*l[k];let b=2*self.n[k]*h[k];hm+=a.min(b);hx+=a.max(b);}
            let min=self.altura_minima(FACES[f])?;if hm>self.nn||hx<min{return Ok(None);}
            if caixa_fora_frusto(self.f.centro(),self.n,p(self.f.centro(),l)?,p(self.f.centro(),h)?){return Ok(None);}
            let alvo=std::array::from_fn(|i|a[i]-FACES[f][i]);
            let q=std::array::from_fn(|i|alvo[i].clamp(l[i],h[i]));
            let d1=norm(std::array::from_fn(|i|q[i]-alvo[i])).ok_or(ErroDiscoUstr::Capacidade)?;
            let hp=2*dot(self.n,alvo).ok_or(ErroDiscoUstr::Capacidade)?;
            let delta=(min-hp).max((hp-self.nn).max(0)).max(0);
            let num=delta.unsigned_abs().checked_pow(2).ok_or(ErroDiscoUstr::Capacidade)?;
            let den=4*self.nn as u128;let d2=num/den+u128::from(num%den!=0);
            Ok(Some((d1.max(d2),q)))
        };
        for f in 0..6{if let Some((d,q))=chave(f,l,h)?{fila.push(Reverse((d,f,l,h,q)));}}
        while let Some(Reverse((d,f,l,h,q)))=fila.pop(){
            if melhor.is_some_and(|m|m.distancia2_pm<=d){break;}
            if caixas>=max{pendente=Some(pendente.map_or(d,|x|x.min(d)));break;}caixas+=1;
            // Ponto da caixa e projeção racional no plano como
            // propostas; toda aceitação reclassifica voxel e face.
            let h0=2*dot(self.n,q).ok_or(ErroDiscoUstr::Capacidade)?;
            let projetado=std::array::from_fn(|i|(q[i]+(self.n[i]*(self.nn-h0)).div_euclid(2*self.nn)).clamp(l[i],h[i]));
            let mut candidatos=vec![q,projetado];
            for x in -1..=1{for y in -1..=1{for z in -1..=1{
                let w=[projetado[0]+x,projetado[1]+y,projetado[2]+z];
                if (0..3).all(|i|(l[i]..=h[i]).contains(&w[i])){candidatos.push(w);}
            }}}
            let mut exata=false;let mut inc=false;
            for w in candidatos{
                let corpo=p(self.f.centro(),w)?;let ext=p(self.f.centro(),std::array::from_fn(|i|w[i]+FACES[f][i]))?;
                let face=FaceMaterial::nova(corpo,ext).map_err(ErroDiscoUstr::Face)?;
                let x=self.e_terminal(face)?;
                if x==Exposicao::Impedida{continue;}
                if x==Exposicao::Indeterminada{inc=true;continue;}
                match exposicao(face)?{
                    Exposicao::Livre=>{
                        let d0=norm(delta(alvo,ext)).ok_or(ErroDiscoUstr::Capacidade)?;
                        if melhor.is_none_or(|m|d0<m.distancia2_pm){melhor=Some(FaceMinima{face,distancia2_pm:d0});}
                        if d0==d{exata=true;break;}
                    },Exposicao::Indeterminada=>inc=true,_=>{},
                }
            }
            if exata{continue;}
            if l==h{if inc{pendente=Some(pendente.map_or(d,|x|x.min(d)));}continue;}
            let k=(0..3).max_by_key(|&i|h[i]-l[i]).unwrap();let mid=l[k]+(h[k]-l[k])/2;
            let(mut he,mut ld)=(h,l);he[k]=mid;ld[k]=mid+1;
            for(l,h)in [(l,he),(ld,h)]{if let Some((d,q))=chave(f,l,h)?{
                if melhor.is_none_or(|m|d<m.distancia2_pm){fila.push(Reverse((d,f,l,h,q)));}
            }}
        }
        Ok(BuscaFace{melhor,provada:pendente.is_none_or(|x|melhor.is_some_and(|m|x>=m.distancia2_pm)),caixas,menor_pendente:pendente})
    }
    /// S263: para criar um único pacote do disco, basta PROVAR que
    /// alguma face terminal está exposta. O testemunho não é a
    /// fonte pontual do pacote: todo disco permanece sua geometria.
    /// Amostras só podem provar existência. Ausência exige busca
    /// completa. Útil antes de pesquisar receptores concretos.
    pub fn testar_exposicao<F,G>(&self,max:u64,mut exposicao:F,exterior_ocupado:G)->Result<DiscoExposto,ErroDiscoUstr>
    where F:FnMut(FaceMaterial)->Result<Exposicao,ErroDiscoUstr>,G:Fn(Voxel,Voxel)->Result<bool,ErroDiscoUstr>{
        let k=(0..3).max_by_key(|&k|self.n[k].unsigned_abs()).unwrap();
        let u=[(k+1)%3,(k+2)%3];let sg=self.n[k].signum();let coef=2*self.n[k].abs();
        let ceil=|n:i128|n.div_euclid(coef)+i128::from(n.rem_euclid(coef)!=0);
        let (lo,hi)=self.limites();
        let (zk0,zk1)=((sg*lo[k]).min(sg*hi[k]),(sg*lo[k]).max(sg*hi[k]));
        let c=self.f.centro();let centro=self.n.map(|x|x.div_euclid(2));
        // Malha de propostas sobre o disco terminal de raio 125k pm.
        // Exatamente a mesma verificação de e_terminal valida cada.
        let r=i128::from(super::parametros::USTR_PROTUBERANCIA_PONTA_DIAM_PM/2);
        for f in 0..6{
            let min=self.altura_minima(FACES[f])?;
            for a in -4i128..=4{for b in -4i128..=4{
                let mut q=centro;q[u[0]]+=a*r/4;q[u[1]]+=b*r/4;
                let resto=2*self.n[u[0]]*q[u[0]]+2*self.n[u[1]]*q[u[1]];
                let z0=ceil(min-resto).max(zk0);let z1=(self.nn-resto).div_euclid(coef).min(zk1);
                for z in z0..=z1{
                    q[k]=sg*z;let corpo=p(c,q)?;let ext=p(c,std::array::from_fn(|j|q[j]+FACES[f][j]))?;
                    let face=FaceMaterial::nova(corpo,ext).map_err(ErroDiscoUstr::Face)?;
                    if self.e_terminal(face)?==Exposicao::Livre&&exposicao(face)?==Exposicao::Livre{return Ok(DiscoExposto::Existe(face));}
                }
            }}
        }
        // S380: os discos de duas Ustr conectadas podem ter
        // o interior recoberto e somente faces de borda expostas.
        // A grade anterior de propostas no interior não alcança
        // sistematicamente a borda inteira. Propor vizinhos da
        // transição material em linhas no plano usando os MESMOS
        // testes exatos, sem adotar outra definição de terminal.
        // Bisseção aqui é só busca de testemunho, não prova de
        // ausência (discretização pode quebrar a monotonicidade).
        // S382: o disco quase axial pode ter poucas faces no
        // bordo. Trocar os dois eixos do plano e usar linhas
        // intercaladas mais finas apenas se não houve testemunho.
        for (u,amostras) in [(u,32i128),([u[1],u[0]],256i128),(u,256i128)]{
        for f in 0..6{
            let min=self.altura_minima(FACES[f])?;
            let faces=|x:i128,y:i128|->Result<Vec<FaceMaterial>,ErroDiscoUstr>{
                let mut q=centro;q[u[0]]+=x;q[u[1]]+=y;
                if q[u[0]]<lo[u[0]]||q[u[0]]>hi[u[0]]||q[u[1]]<lo[u[1]]||q[u[1]]>hi[u[1]]{return Ok(vec![]);}
                let resto=2*self.n[u[0]]*q[u[0]]+2*self.n[u[1]]*q[u[1]];
                let z0=ceil(min-resto).max(zk0);let z1=(self.nn-resto).div_euclid(coef).min(zk1);
                let mut out=vec![];
                for z in z0..=z1{
                    q[k]=sg*z;let corpo=p(c,q)?;let ext=p(c,std::array::from_fn(|j|q[j]+FACES[f][j]))?;
                    let face=FaceMaterial::nova(corpo,ext).map_err(ErroDiscoUstr::Face)?;
                    if self.e_terminal(face)?==Exposicao::Livre{out.push(face);}
                }
                Ok(out)
            };
            for a in -amostras..=amostras{
                let x=a*r/amostras;
                for lado in [-1i128,1]{
                    if faces(x,0)?.is_empty(){continue;}
                    let(mut l,mut h)=(0i128,2*r+4);
                    if !faces(x,lado*h)?.is_empty(){continue;}
                    while h-l>1{
                        let m=(l+h)/2;
                        if faces(x,lado*m)?.is_empty(){h=m;}else{l=m;}
                    }
                    for b in (l-4).max(0)..=h+4{
                        for face in faces(x,lado*b)?{
                            if exposicao(face)?==Exposicao::Livre{return Ok(DiscoExposto::Existe(face));}
                        }
                    }
                }
            }
        }
        }
        let ret=self.face_mais_proxima_2d_com_exclusao(p(c,centro)?,max,&mut exposicao,exterior_ocupado)?;
        Ok(if let Some(w)=ret.melhor{DiscoExposto::Existe(w.face)}else if ret.provada{DiscoExposto::Ausente}else{DiscoExposto::Indeterminado})
    }
    /// S250: o plano terminal oblíquo restringe uma coordenada
    /// inteira às outras duas. Para cada orientação de face, a
    /// camada material permitida pela MESMA regra e_terminal tem
    /// largura de no máximo um passo do eixo dominante. Portanto
    /// cada folha 2D tem no máximo dois voxels, sem aproximar a
    /// geometria nem exigir que os centros estejam no plano.
    pub fn face_mais_proxima_2d<F>(&self,alvo:Voxel,max:u64,exposicao:F)->Result<BuscaFace,ErroDiscoUstr>
    where F:FnMut(FaceMaterial)->Result<Exposicao,ErroDiscoUstr>{
        self.face_mais_proxima_2d_com_exclusao(alvo,max,exposicao,|_,_|Ok(false))
    }
    /// Excluir uma caixa de faces apenas se TODA a caixa exterior
    /// for comprovadamente material. Nunca usar um teste amostral
    /// de centro ou proximidade da área de influência.
    pub fn face_mais_proxima_2d_com_exclusao<F,G>(&self,alvo:Voxel,max:u64,mut exposicao:F,exterior_ocupado:G)->Result<BuscaFace,ErroDiscoUstr>
    where F:FnMut(FaceMaterial)->Result<Exposicao,ErroDiscoUstr>,G:Fn(Voxel,Voxel)->Result<bool,ErroDiscoUstr>{
        let a=delta(self.f.centro(),alvo);if a.iter().any(|x|x.unsigned_abs()>100_000_000_000){return Err(ErroDiscoUstr::Capacidade);}
        let (ini,fim)=self.limites();let k=(0..3).max_by_key(|&k|self.n[k].unsigned_abs()).unwrap();
        let u=[(k+1)%3,(k+2)%3];let sg=self.n[k].signum();let coef=2*self.n[k].abs();
        let (zk0,zk1)=((sg*ini[k]).min(sg*fim[k]),(sg*ini[k]).max(sg*fim[k]));
        let ceil=|n:i128|n.div_euclid(coef)+i128::from(n.rem_euclid(coef)!=0);
        let caixa=|f:usize,l:[i128;2],h:[i128;2]|->Result<Option<([i128;3],[i128;3])>,ErroDiscoUstr>{
            let min=self.altura_minima(FACES[f])?;let(mut r0,mut r1)=(0,0);
            for j in 0..2{let a=2*self.n[u[j]]*l[j];let b=2*self.n[u[j]]*h[j];r0+=a.min(b);r1+=a.max(b);}
            let zl=ceil(min-r1).max(zk0);let zh=(self.nn-r0).div_euclid(coef).min(zk1);
            if zl>zh{return Ok(None);}
            let mut lo=[0;3];let mut hi=[0;3];
            for j in 0..2{lo[u[j]]=l[j];hi[u[j]]=h[j];}
            lo[k]=(sg*zl).min(sg*zh);hi[k]=(sg*zl).max(sg*zh);
            if caixa_fora_frusto(self.f.centro(),self.n,p(self.f.centro(),lo)?,p(self.f.centro(),hi)?){return Ok(None);}
            Ok(Some((lo,hi)))
        };
        let chave=|f:usize,l:[i128;2],h:[i128;2]|->Result<Option<u128>,ErroDiscoUstr>{
            let Some((lo,hi))=caixa(f,l,h)?else{return Ok(None);};
            let ext_l=p(self.f.centro(),std::array::from_fn(|i|lo[i]+FACES[f][i]))?;
            let ext_h=p(self.f.centro(),std::array::from_fn(|i|hi[i]+FACES[f][i]))?;
            if exterior_ocupado(ext_l,ext_h)?{return Ok(None);}
            let alvo=std::array::from_fn::<_,3,_>(|i|a[i]-FACES[f][i]);
            let q:[i128;3]=std::array::from_fn(|i|alvo[i].clamp(lo[i],hi[i]));
            let d1=norm(std::array::from_fn(|i|q[i]-alvo[i])).ok_or(ErroDiscoUstr::Capacidade)?;
            let min=self.altura_minima(FACES[f])?;
            let hp=2*dot(self.n,alvo).ok_or(ErroDiscoUstr::Capacidade)?;
            let dl=(min-hp).max(hp-self.nn).max(0).unsigned_abs();
            let num=dl.checked_pow(2).ok_or(ErroDiscoUstr::Capacidade)?;
            let den=4*self.nn as u128;let d2=num/den+u128::from(num%den!=0);
            Ok(Some(d1.max(d2)))
        };
        // O teste 3D fornece só testemunho inicial; não importa
        // seu limite de pendência para a prova 2D independente.
        let mut melhor=self.face_mais_proxima(alvo,max.min(64),&mut exposicao)?.melhor;
        let(mut pendente,mut caixas)=(None::<u128>,0);let mut fila=BinaryHeap::new();
        let l=[ini[u[0]],ini[u[1]]];let h=[fim[u[0]],fim[u[1]]];
        for f in 0..6{if let Some(d)=chave(f,l,h)?{fila.push(Reverse((d,f,l,h)));}}
        while let Some(Reverse((d,f,l,h)))=fila.pop(){
            if melhor.is_some_and(|m|m.distancia2_pm<=d){break;}
            if caixas>=max{pendente=Some(pendente.map_or(d,|x|x.min(d)));break;}caixas+=1;
            if l==h{
                let Some((lo,hi))=caixa(f,l,h)?else{continue;};
                if hi[k]-lo[k]>1{return Err(ErroDiscoUstr::Capacidade);}
                for z in lo[k]..=hi[k]{
                    let mut w=lo;w[k]=z;
                    let corpo=p(self.f.centro(),w)?;
                    let ext=p(self.f.centro(),std::array::from_fn(|i|w[i]+FACES[f][i]))?;
                    let face=FaceMaterial::nova(corpo,ext).map_err(ErroDiscoUstr::Face)?;
                    match self.e_terminal(face)?{
                        Exposicao::Impedida=>continue,
                        Exposicao::Indeterminada=>{pendente=Some(pendente.map_or(d,|x|x.min(d)));continue;},
                        Exposicao::Livre=>{}
                    }
                    match exposicao(face)?{
                        Exposicao::Livre=>{
                            let d0=norm(delta(alvo,ext)).ok_or(ErroDiscoUstr::Capacidade)?;
                            if melhor.is_none_or(|m|d0<m.distancia2_pm){melhor=Some(FaceMinima{face,distancia2_pm:d0});}
                        },Exposicao::Indeterminada=>{pendente=Some(pendente.map_or(d,|x|x.min(d)));},_=>{}
                    }
                }
                continue;
            }
            let j=usize::from(h[1]-l[1]>h[0]-l[0]);let mid=l[j]+(h[j]-l[j])/2;
            let(mut he,mut ld)=(h,l);he[j]=mid;ld[j]=mid+1;
            for(l,h)in [(l,he),(ld,h)]{if let Some(d)=chave(f,l,h)?{if melhor.is_none_or(|m|d<m.distancia2_pm){fila.push(Reverse((d,f,l,h)));}}}
        }
        Ok(BuscaFace{melhor,provada:pendente.is_none_or(|x|melhor.is_some_and(|m|x>=m.distancia2_pm)),caixas,menor_pendente:pendente})
    }

}
/// S253: todo o casco dos centros de canto de uma caixa está dentro
/// de uma mesma parte convexa (soma ou frusto). Isso comprova cada
/// voxel exterior intermediário ocupado, sem inferir nada quando
/// os cantos pertencem a partes distintas ou indeterminadas.
pub fn caixa_exterior_ocupada(formas:&[FormaUstr],lo:Voxel,hi:Voxel)->Result<bool,ErroDiscoUstr>{
    for f in formas{
        let(mut soma,mut ps)=(true,[true;14]);
        for x in [lo.x,hi.x]{for y in [lo.y,hi.y]{for z in [lo.z,hi.z]{
            let (a,b)=f.material(Voxel::novo(x,y,z),USTR_FRONTEIRA_INICIAL).map_err(ErroDiscoUstr::Forma)?;
            soma&=a==OcupacaoCandidata::Dentro;let mut tem=[false;14];
            for (i,x) in b{if x==OcupacaoCandidata::Dentro{tem[i as usize]=true;}}
            for i in 0..14{ps[i]&=tem[i];}
        }}}
        if soma||ps.into_iter().any(|x|x){return Ok(true);}
    }
    Ok(false)
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata,ustr_plano_regional::PlanoRegionalCandidato,
        ustr_transporte_candidato::RegraTempo,ustr_trilhos::PontaRef};
    // S694: antes da primeira recepção, distinguir exclusão geométrica
    // de falta de orçamento. Controle prospectivo sobre discos reais da
    // malha (sem semente/emissão instalada), não evento de Adam.
    #[test]
    fn s694_exclusao_fonte_e_incerteza_na_busca(){
        use crate::espaco::influencia::Caixa;
        let path=std::env::var("V21_MALHA_SNAPSHOT_LEITURA").expect("S694 exige malha verificada");
        let snap=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let mut positivos=0;let mut ausentes=0;let mut pendentes=0;
        for id in [240057,52167]{
            let f=snap.forma(id).unwrap();
            for pr in f.prolongamentos().iter().take(4){
                let d=DiscoUstr::novo(&f,pr.id).unwrap();
                let (lo,hi)=d.caixa_faces_exteriores().unwrap();
                let alvo=hi.deslocar(100_000_000,0,0).unwrap();
                let alcance=2_500_001u128;
                let caixa=Caixa::nova(lo,hi).unwrap();
                assert!(caixa.distancia_minima_pm(Caixa::ponto(alvo))>alcance);
                let prova=d.face_mais_proxima_2d_com_exclusao(alvo,0,
                    |_|Ok(Exposicao::Indeterminada),|l,h|{
                        Ok(Caixa::nova(l,h).map_err(|_|ErroDiscoUstr::Capacidade)?
                            .distancia_minima_pm(Caixa::ponto(alvo))>alcance)
                    }).unwrap();
                assert!(prova.provada&&prova.melhor.is_none());
                ausentes+=1;
                let desconhecido=d.face_mais_proxima_2d_com_exclusao(alvo,0,
                    |_|Ok(Exposicao::Indeterminada),|_,_|Ok(false)).unwrap();
                assert!(!desconhecido.provada&&desconhecido.melhor.is_none());
                pendentes+=1;
                // A geometria terminal (não exposição física) fornece uma
                // face de referência; só esta face é aceita no controle.
                let testemunha=d.face_mais_proxima_2d(alvo,4000,|_|Ok(Exposicao::Livre)).unwrap();
                if let Some(w)=testemunha.melhor{
                    assert_eq!(d.e_terminal(w.face).unwrap(),Exposicao::Livre);
                    let alvo=w.face.exterior;
                    let x=d.face_mais_proxima_2d_com_exclusao(alvo,4000,
                        |q|Ok(if q==w.face{Exposicao::Livre}else{Exposicao::Indeterminada}),
                        |l,h|Ok(Caixa::nova(l,h).map_err(|_|ErroDiscoUstr::Capacidade)?
                            .distancia_minima_pm(Caixa::ponto(alvo))>0)).unwrap();
                    assert!(x.provada);
                    let v=x.melhor.unwrap();
                    assert_eq!(v.distancia2_pm,0);assert_eq!(v.face,w.face);
                    positivos+=1;
                }
            }
        }
        assert_eq!(ausentes,8);assert_eq!(pendentes,8);assert!(positivos>0);
        println!("S694 discos reais: exclusões geométricas={ausentes}, orçamento vazio não conclusivo={pendentes}, testemunhos locais={positivos}; NENHUMA recepção publicada");
    }
    #[test]
    fn s265_confrontar_bordo_da_camada_terminal(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let plano=PlanoRegionalCandidato::novo(ix.snapshot().clone(),RegraTempo::TetoGeometricoDiretoFs);
        let id=234232;let f=ix.snapshot().forma(id).unwrap();let(mut expostos,mut novos,mut pendentes)=(0,0,0);
        for pr in f.prolongamentos(){
            let antigo=DiscoUstr::novo(&f,pr.id).unwrap();
            let novo=DiscoUstr::novo(&f,pr.id).unwrap().com_borda_da_camada();
            let t=plano.trilho(PontaRef{ustr:id,prolongamento:pr.id}).unwrap();
            let fs=ix.formas_para_esfera(t.terminal,USTR_PROTUBERANCIA_BASE_DIAM_PM/2+4).unwrap().into_iter().map(|x|x.1).collect::<Vec<_>>();
            let ext=|face:FaceMaterial|{
                let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
                let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
                if !a.unico().is_some_and(|v|v.unidade==id&&v.prolongamentos.contains(&pr.id)){return Ok(Exposicao::Impedida);}
                if !b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
            };
            let x=novo.testar_exposicao(100000,ext,|lo,hi|caixa_exterior_ocupada(&fs,lo,hi)).unwrap();
            if let DiscoExposto::Existe(face)=x{
                expostos+=1;assert_eq!(novo.e_terminal(face).unwrap(),Exposicao::Livre);
                if antigo.e_terminal(face).unwrap()!=Exposicao::Livre{novos+=1;}
            }else if x==DiscoExposto::Indeterminado{pendentes+=1;}
            println!("S265 camada alternativa Ustr={} ponta={} {:?}",id,pr.id,x);
        }
        println!("S265 alternativa (não adotada): expostos={} testemunhos antes não classificados como terminais={} pendentes={}",expostos,novos,pendentes);
    }
    #[test]
    fn s263_testemunhos_de_exposicao_nas_pontas_da_primeira_ustr(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let plano=PlanoRegionalCandidato::novo(ix.snapshot().clone(),RegraTempo::TetoGeometricoDiretoFs);
        let id=234232;let f=ix.snapshot().forma(id).unwrap();let(mut sim,mut nao,mut inc)=(0,0,0);
        for pr in f.prolongamentos(){
            let d=DiscoUstr::novo(&f,pr.id).unwrap();let t=plano.trilho(PontaRef{ustr:id,prolongamento:pr.id}).unwrap();
            let fs=ix.formas_para_esfera(t.terminal,USTR_PROTUBERANCIA_BASE_DIAM_PM/2+4).unwrap().into_iter().map(|x|x.1).collect::<Vec<_>>();
            let exterior=|face:FaceMaterial|{
                let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
                let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
                if !a.unico().is_some_and(|v|v.unidade==id&&v.prolongamentos.contains(&pr.id)){return Ok(Exposicao::Impedida);}
                if !b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
            };
            let x=d.testar_exposicao(100000,exterior,|lo,hi|caixa_exterior_ocupada(&fs,lo,hi)).unwrap();
            match x{
                DiscoExposto::Existe(face)=>{assert_eq!(d.e_terminal(face).unwrap(),Exposicao::Livre);sim+=1;},
                DiscoExposto::Ausente=>nao+=1,DiscoExposto::Indeterminado=>inc+=1,
            }
            println!("S263 Ustr={} prolongamento={} exposição estática {:?}",id,pr.id,x);
        }
        assert_eq!(sim+nao+inc,14);
        println!("S263 Ustr={} discos expostos={} ausência comprovada={} pendentes={} (somente Ustr estática, não emissão)",id,sim,nao,inc);
    }
    #[test]
    fn s232_superficie_terminal_ustr_sem_emitir_pelo_corpo(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let plano=PlanoRegionalCandidato::novo(ix.snapshot().clone(),RegraTempo::TetoGeometricoDiretoFs);
        let(mut livres,mut contato,mut provas,mut pendentes)=(0,0,0,0);
        for (id,_) in ix.snapshot().centros().step_by(8192).take(8){
            let f=ix.snapshot().forma(id).unwrap();
            for pr in f.prolongamentos(){
                if livres>=4&&contato>=4{break;}
                let livre=matches!(pr.extremidade,Extremidade::Livre{..});
                if (livre&&livres>=4)||(!livre&&contato>=4){continue;}
                let t=plano.trilho(PontaRef{ustr:id,prolongamento:pr.id}).unwrap();
                let disco=DiscoUstr::novo(&f,pr.id).unwrap();
                let alvo=t.terminal.deslocar(1_000_000,0,0).unwrap();
                let mut exterior=|face:FaceMaterial|{
                    let a=ix.material_local(face.corpo).map_err(|_|ErroDiscoUstr::Capacidade)?;
                    let b=ix.material_local(face.exterior).map_err(|_|ErroDiscoUstr::Capacidade)?;
                    if !a.unico().is_some_and(|v|v.unidade==id&&v.prolongamentos.contains(&pr.id)){return Ok(Exposicao::Impedida);}
                    if !b.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
                    Ok(if b.certos.is_empty(){Exposicao::Livre}else{Exposicao::Impedida})
                };
                let x=if std::env::var_os("V21_DISCO_USTR_2D").is_some(){
                    let a=disco.face_mais_proxima(alvo,10000,&mut exterior).unwrap();
                    let b=if std::env::var_os("V21_PROVAR_CAIXA_EXTERIOR").is_some(){
                        let fs=ix.formas_para_esfera(t.terminal,USTR_PROTUBERANCIA_BASE_DIAM_PM/2+4).unwrap().into_iter().map(|x|x.1).collect::<Vec<_>>();
                        disco.face_mais_proxima_2d_com_exclusao(alvo,100000,&mut exterior,|lo,hi|caixa_exterior_ocupada(&fs,lo,hi)).unwrap()
                    }else{disco.face_mais_proxima_2d(alvo,100000,&mut exterior).unwrap()};
                    if a.provada&&b.provada{assert_eq!(a.melhor.map(|x|x.distancia2_pm),b.melhor.map(|x|x.distancia2_pm));}
                    if b.provada{if let Some(x)=a.melhor{assert!(b.melhor.is_some_and(|b|b.distancia2_pm<=x.distancia2_pm));}}
                    println!("S250 Ustr={} prolongamento={} 3D={:?} 2D={:?}",id,pr.id,a,b);
                    b
                }else{disco.face_mais_proxima(alvo,10000,&mut exterior).unwrap()};
                if let Some(v)=x.melhor{assert_eq!(disco.e_terminal(v.face).unwrap(),Exposicao::Livre);assert!(ix.material_local(v.face.exterior).unwrap().certos.is_empty());}
                if x.provada{provas+=1;}else{pendentes+=1;}
                if livre{livres+=1;}else{contato+=1;}
            }
        }
        assert!(livres+contato>0);
        println!("S232 discos livres={} contatos={} busca provada={} pendente={} (exposição quanto à Ustr estática)",livres,contato,provas,pendentes);
    }
}
