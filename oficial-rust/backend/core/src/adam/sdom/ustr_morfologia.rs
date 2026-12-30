//! S112: morfologia candidata com 14 prolongamentos, livres ou em
//! direção a um contato candidato. Identidades persistem no rearranjo.
//! Não inventa parceiro para uma ponta livre; não determina sua direção
//! ou comprimento (devem provir da geometria efetivamente constituída).
//! Não altera ocupação autoritativa, territórios ou registro de enlaces.
use crate::Voxel;
use super::{parametros::USTR_PROTUBERANCIAS_N,
    ustr_contato_voxel::Fronteira,ustr_ocupacao::{classificar_soma,classificar_frusto,classificar_frusto_livre,OcupacaoCandidata,ErroOcupacao},
    ustr_prolongamentos::separados};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Extremidade{
    Livre{ponta:Voxel},
    ContatoCandidato{vizinho:Voxel},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Prolongamento{pub id:u8,pub extremidade:Extremidade}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FormaUstr{centro:Voxel,prolongamentos:Vec<Prolongamento>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroForma{Quantidade,Identidade,Geometria(ErroOcupacao),Interferencia,RegistroInvalido}
fn eixo(c:Voxel,e:Extremidade)->[i128;3]{
    let (x,f)=match e{Extremidade::Livre{ponta}=>(ponta,2),Extremidade::ContatoCandidato{vizinho}=>(vizinho,1)};
    [i128::from(x.x)-i128::from(c.x),i128::from(x.y)-i128::from(c.y),i128::from(x.z)-i128::from(c.z)].map(|v|v*f)
}
fn classificar(c:Voxel,e:Extremidade,p:Voxel,f:Fronteira)->Result<OcupacaoCandidata,ErroForma>{
    match e{
        Extremidade::Livre{ponta}=>classificar_frusto_livre(c,ponta,p),
        Extremidade::ContatoCandidato{vizinho}=>classificar_frusto(c,vizinho,p,f),
    }.map_err(ErroForma::Geometria)
}
impl FormaUstr{
    /// Recebe a geometria proposta por outro mecanismo do backend.
    /// Certifica dimensões e exclusão entre frustos fora do soma por
    /// condição angular suficiente; não inventa prolongamentos omitidos.
    pub fn nova(centro:Voxel,mut ps:Vec<Prolongamento>)->Result<Self,ErroForma>{
        if ps.len()!=USTR_PROTUBERANCIAS_N as usize{return Err(ErroForma::Quantidade);}
        ps.sort_by_key(|p|p.id);
        for (i,p) in ps.iter().enumerate(){
            if p.id as usize!=i{return Err(ErroForma::Identidade);}
            classificar(centro,p.extremidade,centro,Fronteira::Vazia)?;
        }
        for (i,p) in ps.iter().enumerate(){for q in &ps[..i]{
            if !separados(eixo(centro,p.extremidade),eixo(centro,q.extremidade)){
                return Err(ErroForma::Interferencia);
            }
        }}
        Ok(Self{centro,prolongamentos:ps})
    }
    pub fn centro(&self)->Voxel{self.centro}
    pub fn prolongamentos(&self)->&[Prolongamento]{&self.prolongamentos}
    /// Uma proposta de rearranjo preserva a identidade e o soma. A forma
    /// anterior permanece íntegra e não há autorização para ocupar voxels
    /// de outra unidade ou desfazer ligações reais.
    pub fn rearranjar_candidato(&self,id:u8,extremidade:Extremidade)->Result<Self,ErroForma>{
        let mut ps=self.prolongamentos.clone();
        let p=ps.get_mut(id as usize).ok_or(ErroForma::Identidade)?;
        p.extremidade=extremidade;
        Self::nova(self.centro,ps)
    }
    pub fn material(&self,p:Voxel,f:Fronteira)->Result<(OcupacaoCandidata,Vec<(u8,OcupacaoCandidata)>),ErroForma>{
        let mut r=Vec::with_capacity(self.prolongamentos.len());
        for t in &self.prolongamentos{r.push((t.id,classificar(self.centro,t.extremidade,p,f)?));}
        Ok((classificar_soma(self.centro,p),r))
    }
    /// Registro da forma candidata: tipos livre/contato nunca intercambiáveis.
    pub fn registro(&self)->String{
        use std::fmt::Write;
        let c=self.centro;let mut s=format!("USTR_FORMA_CANDIDATA/1\t{}\t{}\t{}\n",c.x,c.y,c.z);
        for p in &self.prolongamentos{
            let (t,x)=match p.extremidade{Extremidade::Livre{ponta}=>("L",ponta),Extremidade::ContatoCandidato{vizinho}=>("C",vizinho)};
            writeln!(s,"{}\t{}\t{}\t{}\t{}",t,p.id,x.x,x.y,x.z).unwrap();
        }
        s
    }
    pub fn ler(s:&str)->Result<Self,ErroForma>{
        fn n<T:std::str::FromStr>(s:&str)->Result<T,ErroForma>{s.parse().map_err(|_|ErroForma::RegistroInvalido)}
        let mut l=s.lines();let h:Vec<_>=l.next().ok_or(ErroForma::RegistroInvalido)?.split('\t').collect();
        if h.len()!=4||h[0]!="USTR_FORMA_CANDIDATA/1"{return Err(ErroForma::RegistroInvalido);}
        let c=Voxel::novo(n(h[1])?,n(h[2])?,n(h[3])?);let mut ps=Vec::new();
        for l in l{
            let f:Vec<_>=l.split('\t').collect();if f.len()!=5{return Err(ErroForma::RegistroInvalido);}
            let x=Voxel::novo(n(f[2])?,n(f[3])?,n(f[4])?);
            let e=match f[0]{"L"=>Extremidade::Livre{ponta:x},"C"=>Extremidade::ContatoCandidato{vizinho:x},_=>return Err(ErroForma::RegistroInvalido)};
            ps.push(Prolongamento{id:n(f[1])?,extremidade:e});
        }
        let m=Self::nova(c,ps)?;if m.registro()!=s{return Err(ErroForma::RegistroInvalido);}Ok(m)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    /// Fixture de direções BCC ideal, não algoritmo de constituição.
    fn formas()->Vec<Prolongamento>{
        let mut e=vec![[42_000_000,0,0],[-42_000_000,0,0],[0,42_000_000,0],[0,-42_000_000,0],[0,0,42_000_000],[0,0,-42_000_000]];
        for x in [-21_000_000,21_000_000]{for y in [-21_000_000,21_000_000]{for z in [-21_000_000,21_000_000]{e.push([x,y,z]);}}}
        e.into_iter().enumerate().map(|(i,d)|{
            let extremidade=if i%2==0{Extremidade::Livre{ponta:Voxel::novo(d[0]/2,d[1]/2,d[2]/2)}}else{Extremidade::ContatoCandidato{vizinho:Voxel::novo(d[0],d[1],d[2])}};
            Prolongamento{id:i as u8,extremidade}
        }).collect()
    }
    #[test]
    fn catorze_prolongamentos_independentes_de_quantas_conexoes(){
        let c=Voxel::novo(0,0,0);let ps=formas();
        let f=FormaUstr::nova(c,ps.clone()).unwrap();
        assert_eq!(f.prolongamentos().len(),14);
        assert_eq!(f.prolongamentos().iter().filter(|p|matches!(p.extremidade,Extremidade::Livre{..})).count(),7);
        let r=f.registro();assert_eq!(FormaUstr::ler(&r),Ok(f.clone()));
        let mut rev=ps.clone();rev.reverse();assert_eq!(FormaUstr::nova(c,rev).unwrap().registro(),r);
        let q=Voxel::novo(21_000_000,0,0);
        let (_,r)=f.material(q,Fronteira::Menor).unwrap();
        assert_eq!(r.iter().filter(|(_,k)|*k==OcupacaoCandidata::Dentro).map(|(id,_)|*id).collect::<Vec<_>>(),vec![0]);
        assert_eq!(FormaUstr::nova(c,ps[..13].to_vec()),Err(ErroForma::Quantidade));
        let mut d=ps.clone();d[1].id=0;assert_eq!(FormaUstr::nova(c,d),Err(ErroForma::Identidade));
    }
    #[test]
    fn rearranjo_candidato_preserva_id_e_soma(){
        let c=Voxel::novo(0,0,0);
        let f=FormaUstr::nova(c,formas()).unwrap();
        let r=f.rearranjar_candidato(0,Extremidade::Livre{ponta:Voxel::novo(20_000_000,1_000_000,0)}).unwrap();
        assert_eq!(r.centro(),c);assert_eq!(r.prolongamentos().len(),14);
        assert_eq!(r.prolongamentos()[0].id,f.prolongamentos()[0].id);
        assert_ne!(r.prolongamentos()[0],f.prolongamentos()[0]);
        assert_eq!(r.prolongamentos()[1..],f.prolongamentos()[1..]);
        let c2=f.rearranjar_candidato(0,Extremidade::ContatoCandidato{vizinho:Voxel::novo(42_000_000,0,0)}).unwrap();
        assert_ne!(c2.registro(),f.registro());
        assert_eq!(f.rearranjar_candidato(0,f.prolongamentos()[1].extremidade),Err(ErroForma::Interferencia));
        println!("S112 14 prolongamentos; livres e contatos candidatos preservam identidade");
    }
}
