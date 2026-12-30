//! S304: guarda de referência do VOLUME curvo contra matéria real.
//! A região nova exclui exclusivamente o disco da junção inicial;
//! qualquer outro ingresso no próprio corpo é colisão. Sem mudar
//! a propriedade do disco existente. Orçamento/refino não libera.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva,espaco::influencia::Caixa};
use super::{upro_arco_certificado::{ArcoMaterialCert,ErroArcoCert,MateriaArco},upro_geometria::{TrechoUpro,ErroUproGeom,Espessura},
    malha_snapshot_indice::{FonteMaterialUstr,ErroFonteMaterial},ustr_ocupacao::{caixa_fora_soma,caixa_fora_frusto,OcupacaoCandidata},
    ustr_morfologia::{Extremidade,ErroForma},ustr_material_rede::USTR_FRONTEIRA_INICIAL};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroGuardaCurva{Curva(ErroArcoCert),Geometria(ErroUproGeom),Material(ErroFonteMaterial),Forma(ErroForma),Capacidade,Plano}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuardaCurva{Livre,Colisao{voxel:Voxel},Indeterminada}
/// Primeiro caso de referência é um plano de dois eixos físicos
/// assinados. S300 cobre orientação racional; ainda não a trajetória.
#[derive(Clone,Copy,Debug)]
pub struct PlanoEixos{origem:Voxel,eixos:[(usize,i8);3]}
impl PlanoEixos{
    pub fn novo(origem:Voxel,eixos:[(usize,i8);3])->Result<Self,ErroGuardaCurva>{
        if eixos.iter().any(|&(i,s)|i>=3||![-1,1].contains(&s))||
           eixos[0].0==eixos[1].0||eixos[0].0==eixos[2].0||eixos[1].0==eixos[2].0{return Err(ErroGuardaCurva::Plano);}
        Ok(Self{origem,eixos})
    }
    fn local(&self,p:Voxel)->Result<[i64;3],ErroGuardaCurva>{
        let d=[p.x.checked_sub(self.origem.x),p.y.checked_sub(self.origem.y),p.z.checked_sub(self.origem.z)];let mut v=[0;3];
        for (j,&(i,s)) in self.eixos.iter().enumerate(){v[j]=d[i].and_then(|x|x.checked_mul(i64::from(s))).ok_or(ErroGuardaCurva::Capacidade)?;}Ok(v)
    }
    fn mundo(&self,p:[i64;3])->Result<Voxel,ErroGuardaCurva>{
        let mut d=[0i64;3];for(j,&(i,s))in self.eixos.iter().enumerate(){d[i]=p[j].checked_mul(i64::from(s)).ok_or(ErroGuardaCurva::Capacidade)?;}
        self.origem.deslocar(d[0],d[1],d[2]).ok_or(ErroGuardaCurva::Capacidade)
    }
    fn caixa(&self,l:Voxel,h:Voxel)->Result<([i64;3],[i64;3]),ErroGuardaCurva>{
        let a=self.local(l)?;let b=self.local(h)?;
        Ok((std::array::from_fn(|i|a[i].min(b[i])),std::array::from_fn(|i|a[i].max(b[i]))))
    }
}
fn caixa_total(a:&ArcoMaterialCert,p:&PlanoEixos,e:Espessura)->Result<Option<(Voxel,Voxel)>,ErroGuardaCurva>{
    let (l,h)=a.envolvente_local(e,true).map_err(ErroGuardaCurva::Curva)?;
    if (0..3).any(|i|l[i]>h[i]){return Ok(None);}
    let x=p.mundo(l)?;let y=p.mundo(h)?;
    Ok(Some((Voxel::novo(x.x.min(y.x),x.y.min(y.y),x.z.min(y.z)),Voxel::novo(x.x.max(y.x),x.y.max(y.y),x.z.max(y.z)))))
}
fn inter_caixas(l:Voxel,h:Voxel,c:Caixa)->Option<(Voxel,Voxel)>{
    let a=c.min();let b=c.max();let l=Voxel::novo(l.x.max(a.x),l.y.max(a.y),l.z.max(a.z));
    let h=Voxel::novo(h.x.min(b.x),h.y.min(b.y),h.z.min(b.z));if l.x>h.x||l.y>h.y||l.z>h.z{None}else{Some((l,h))}
}
/// Busca exaustiva por caixas conservadoras. O fornecedor de outros
/// materiais deve classificar ponto e provar caixas fora. Nunca
/// ignorar qualquer Upro por identidade: somente o disco inicial
/// compartilhado está excluído da MATÉRIA NOVA do arco.
fn buscar<F,G>(a:&ArcoMaterialCert,plano:&PlanoEixos,lim:(Voxel,Voxel),max:u64,fora:F,ponto:G)->Result<(GuardaCurva,u64),ErroGuardaCurva>
where F:Fn(Voxel,Voxel)->bool,G:Fn(Voxel)->Result<MateriaArco,ErroGuardaCurva>{
    use MateriaArco::*;
    let mut pilha=vec![lim];let mut n=0;let mut inc=false;
    while let Some((l,h))=pilha.pop(){
        if n>=max{return Ok((GuardaCurva::Indeterminada,n));}n+=1;
        if fora(l,h){continue;}
        let (lo,hi)=plano.caixa(l,h)?;
        let cls=a.caixa_local(lo,hi,true).map_err(ErroGuardaCurva::Curva)?;
        if cls==Fora{continue;}
        let v=[l.x,l.y,l.z];let z=[h.x,h.y,h.z];let d=std::array::from_fn::<_,3,_>(|i|z[i].abs_diff(v[i]));
        let m=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(v[i])+i128::from(d[i]/2)).unwrap());
        let q=Voxel::novo(m[0],m[1],m[2]);let b=ponto(q)?;
        let a1=if cls==Dentro{Dentro}else{let w=plano.local(q)?;a.caixa_local(w,w,true).map_err(ErroGuardaCurva::Curva)?};
        if a1==Dentro&&b==Dentro{return Ok((GuardaCurva::Colisao{voxel:q},n));}
        if l==h{if a1!=Fora&&b!=Fora{inc=true;}continue;}
        let k=(0..3).max_by_key(|&i|d[i]).unwrap();
        let(mut he,mut ld)=(z,v);he[k]=m[k];ld[k]=m[k]+1;
        let v=|p:[i64;3]|Voxel::novo(p[0],p[1],p[2]);pilha.push((v(ld),h));pilha.push((l,v(he)));
    }
    Ok((if inc{GuardaCurva::Indeterminada}else{GuardaCurva::Livre},n))
}
pub fn curva_contra_cilindro(a:&ArcoMaterialCert,plano:&PlanoEixos,e:Espessura,b:TrechoUpro,max:u64)->Result<(GuardaCurva,u64),ErroGuardaCurva>{
    let Some((l,h))=caixa_total(a,plano,e)?else{return Ok((GuardaCurva::Livre,0));};
    let Some(lim)=inter_caixas(l,h,b.caixa_material().map_err(ErroGuardaCurva::Geometria)?)else{return Ok((GuardaCurva::Livre,0));};
    buscar(a,plano,lim,max,|l,h|b.caixa_fora(l,h),|p|Ok(if b.contem(p).map_err(ErroGuardaCurva::Geometria)?{MateriaArco::Dentro}else{MateriaArco::Fora}))
}
pub fn curva_contra_ustr(a:&ArcoMaterialCert,plano:&PlanoEixos,e:Espessura,m:&impl FonteMaterialUstr,lado:UtrdAuditiva,max:u64)->Result<(GuardaCurva,u64,Option<u64>),ErroGuardaCurva>{
    let Some(lim)=caixa_total(a,plano,e)?else{return Ok((GuardaCurva::Livre,0,None));};
    let r=i64::try_from(crate::medidas::raiz_inteira_teto(e.raio2_pm2())).map_err(|_|ErroGuardaCurva::Capacidade)?.checked_add(1).ok_or(ErroGuardaCurva::Capacidade)?;
    let mut n=0;let mut inc=None;
    let delta=|a:Voxel,b:Voxel|[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)];
    for (id,f) in m.formas_relevantes(lado,plano.origem,r).map_err(ErroGuardaCurva::Material)?{
        let centro=f.centro();
        let ns=f.prolongamentos().iter().map(|p|match p.extremidade{
            Extremidade::Livre{ponta}=>delta(centro,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(centro,vizinho)
        }).collect::<Vec<_>>();
        let(g,k)=buscar(a,plano,lim,max.saturating_sub(n),
            |l,h|caixa_fora_soma(centro,l,h)&&ns.iter().all(|&v|caixa_fora_frusto(centro,v,l,h)),
            |p|{
                let(s,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroGuardaCurva::Forma)?;
                Ok(if s==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro){MateriaArco::Dentro}
                    else if s==OcupacaoCandidata::Indeterminado||ps.iter().any(|x|x.1==OcupacaoCandidata::Indeterminado){MateriaArco::Refinar}
                    else{MateriaArco::Fora})
            })?;
        n+=k;
        match g{GuardaCurva::Colisao{..}=>return Ok((g,n,Some(id))),GuardaCurva::Indeterminada=>inc=Some(id),_=>{}}
    }
    Ok((if inc.is_some(){GuardaCurva::Indeterminada}else{GuardaCurva::Livre},n,inc))
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{upro_tateamento::EscalaAngular,upro_crescimento_tempo::FS_PM_BASAL};
    #[test]
    fn s304_juncao_sem_interpenetrar_materia(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let a=ArcoMaterialCert::novo(esc,0,1,e,FS_PM_BASAL,FS_PM_BASAL,128).unwrap();
        let v=Voxel::novo;let plano=PlanoEixos::novo(v(0,0,0),[(0,1),(1,1),(2,1)]).unwrap();
        let anterior=TrechoUpro::novo(v(-1_000_000,0,0),v(0,0,0),e).unwrap();
        assert_eq!(curva_contra_cilindro(&a,&plano,e,anterior,100).unwrap().0,GuardaCurva::Livre);
        let outro=TrechoUpro::novo(v(1,-100000,0),v(2,-100000,0),e).unwrap();
        let(g,n)=curva_contra_cilindro(&a,&plano,e,outro,1000).unwrap();
        let GuardaCurva::Colisao{voxel}=g else{panic!("{g:?}")};
        assert!(outro.contem(voxel).unwrap());let p=plano.local(voxel).unwrap();assert_eq!(a.caixa_local(p,p,true).unwrap(),MateriaArco::Dentro);
        println!("S304 junção disco livre; interpenetração de trecho próprio ou alheio certificada {:?} em {} caixas",voxel,n);
    }
    #[test]
    fn s306_envolvente_de_materia_nova(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let a=ArcoMaterialCert::novo(esc,0,1,e,FS_PM_BASAL,FS_PM_BASAL,128).unwrap();
        let(l,h)=a.envolvente_local(e,true).unwrap();
        assert_eq!(l[0],1);assert!(h[0]<=2);
        let mut n=0;let mut dentro=0;
        for x in -3..=3{for y in [-400001,-400000,-100000,0,100000,400000,400001]{for z in [-400001,-1,0,1,400001]{
            let p=[x,y,z];if a.caixa_local(p,p,true).unwrap()==MateriaArco::Dentro{
                assert!((0..3).all(|i|p[i]>=l[i]&&p[i]<=h[i]));dentro+=1;
            }n+=1;
        }}}
        println!("S306 envolvente {:?}..{:?}, {} centros testados, {} dentro, nenhuma perda",l,h,n,dentro);
    }
    #[test]
    fn s304_ponto_real_antes_do_desvio(){
        use super::super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let a=ArcoMaterialCert::novo(esc,0,1,e,FS_PM_BASAL,FS_PM_BASAL,128).unwrap();
        // Último ponto axial real antes do contorno em S293, Upro1495.
        let p=Voxel::novo(-5576482585,6483410815,-68535427);
        for d in [[(1,-1),(0,1),(2,1)],[(1,-1),(0,-1),(2,1)],[(1,-1),(2,1),(0,1)],[(1,-1),(2,-1),(0,1)]]{
            let plano=PlanoEixos::novo(p,d).unwrap();
            let(g,n,id)=curva_contra_ustr(&a,&plano,e,&ix,UtrdAuditiva::Esquerda,5000).unwrap();
            println!("S304 ponto real S293: plano={:?} proposta angular1 resultado={g:?} caixas={n} ustr={id:?}",d);
            if let GuardaCurva::Colisao{voxel}=g{
                let w=plano.local(voxel).unwrap();assert_eq!(a.caixa_local(w,w,true).unwrap(),MateriaArco::Dentro);
                assert!(!ix.material_em(UtrdAuditiva::Esquerda,voxel).unwrap().certos.is_empty());
            }
        }
    }
}
