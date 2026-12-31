//! S120: certificado conservador de volume de soma Uint contra formas
//! materiais candidatas de Ustr. Não confunde ownership, capacidade e
//! espaço livre. Conflito exige um VOXEL INTEIRO testemunhado como ocupado
//! por ambas as formas; não inferir colisão discreta de mera tangência
//! analítica. Se a prova de afastamento falhar e não houver testemunho,
//! retornar Indeterminado, não permitir nascimento.
use crate::Voxel;
use super::{parametros::{UINT_DIAMETRO_PM,USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_BASE_DIAM_PM,USTR_CREATION_RADIUS_PM},
    ustr_mapa_formas::MapaFormasCandidato,ustr_morfologia::{FormaUstr,Extremidade,ErroForma},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::{classificar_soma,OcupacaoCandidata}};
const RU:i128=(UINT_DIAMETRO_PM/2) as i128;
const RS:i128=(USTR_DIAMETRO_PM/2) as i128;
const RB:i128=(USTR_PROTUBERANCIA_BASE_DIAM_PM/2) as i128;
const AL:i128=USTR_CREATION_RADIUS_PM as i128;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ParteUstr{Soma,Prolongamento(u8)}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum VolumeCandidato{
    LivreQuantoAsUstrsCandidatas,
    ColisaoCertificada{ustr:u64,parte:ParteUstr,voxel:Voxel},
    Indeterminado{ustrs:Vec<u64>},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroVolume{Forma(ErroForma),Limite}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn uint_ocupa(c:Voxel,p:Voxel)->bool{
    let d=delta(c,p);d.iter().all(|x|x.abs()<=RU)&&dot(d,d)<=RU*RU
}
fn vizinhanca(base:[i128;3])->impl Iterator<Item=Voxel>{
    (-1i128..=1).flat_map(move|x|(-1i128..=1).flat_map(move|y|(-1i128..=1).filter_map(move|z|{
        Some(Voxel::novo(i64::try_from(base[0]+x).ok()?,i64::try_from(base[1]+y).ok()?,i64::try_from(base[2]+z).ok()?))
    })))
}
fn coords(c:Voxel)->[i128;3]{[i128::from(c.x),i128::from(c.y),i128::from(c.z)]}
fn eixo(c:Voxel,e:Extremidade)->[i128;3]{
    match e{Extremidade::Livre{ponta}=>delta(c,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)}
}
/// Distância² do centro da Uint (em coordenadas dobradas) ao segmento
/// radial 0..n, como fração numerador/denominador. Projeção exata.
/// A cápsula de raio RB contém todo frusto, inclusive a base; se a
/// esfera de raio RU não alcança nem a cápsula, não há colisão com
/// material discreto daquele frusto. Não usar cápsula para afirmar
/// colisão: procurar testemunho inteiro com o classificador S103/S112.
fn segmento(w:[i128;3],n:[i128;3])->(i128,i128,i128){
    let nn=dot(n,n);let h=dot(w,n);
    if h<=0{(dot(w,w),1,0)}
    else if h>=nn{let d=std::array::from_fn::<_,3,_>(|i|w[i]-n[i]);(dot(d,d),1,nn)}
    else{(dot(w,w)*nn-h*h,nn,h)}
}
fn colisao_forma(f:&FormaUstr,c:Voxel)->Result<(Option<(ParteUstr,Voxel)>,bool),ErroVolume>{
    let a=f.centro();let d=delta(a,c);
    if d.iter().any(|x|x.abs()>AL+RU)||dot(d,d)>(AL+RU)*(AL+RU){return Ok((None,false));}
    let mut inc=false;
    if dot(d,d)<=(RS+RU)*(RS+RU){
        // Ponto ponderado entre centros + pequena vizinhança, depois
        // pertença EXATA ao voxel de ambas as esferas. Não usar ponto
        // fracionário como célula material.
        let base=std::array::from_fn::<_,3,_>(|i|coords(a)[i]+(d[i]*RS).div_euclid(RS+RU));
        for v in vizinhanca(base){
            if uint_ocupa(c,v)&&classificar_soma(a,v)==OcupacaoCandidata::Dentro{return Ok((Some((ParteUstr::Soma,v)),false));}
        }
        inc=true;
    }
    let w=d.map(|x|2*x);
    let ocupa=|p:&super::ustr_morfologia::Prolongamento,v:Voxel|->Result<bool,ErroVolume>{
        if !uint_ocupa(c,v){return Ok(false);}
        use super::ustr_ocupacao::{classificar_frusto,classificar_frusto_livre};
        let r=match p.extremidade{
            Extremidade::Livre{ponta}=>classificar_frusto_livre(a,ponta,v),
            Extremidade::ContatoCandidato{vizinho}=>classificar_frusto(a,vizinho,v,USTR_FRONTEIRA_INICIAL),
        }.map_err(|e|ErroVolume::Forma(ErroForma::Geometria(e)))?;
        Ok(r==OcupacaoCandidata::Dentro)
    };
    let mut radiais=Vec::new();
    for p in f.prolongamentos(){
        let n=eixo(a,p.extremidade);let nn=dot(n,n);
        let (num,den,h)=segmento(w,n);
        if num>4*(RU+RB)*(RU+RB)*den{continue;}
        // Mesmo testemunho axial anterior, mesmo classificador
        // da identidade relevante, sem recalcular 13 outros frustos.
        let base=std::array::from_fn::<_,3,_>(|i|coords(a)[i]+(n[i]*h).div_euclid(2*nn));
        for v in vizinhanca(base){
            if ocupa(p,v)?{return Ok((Some((ParteUstr::Prolongamento(p.id),v)),false));}
        }
        radiais.push((p,base));inc=true;
    }
    // S436: NOVA procura só após a anterior não ter decidido
    // colisão, preservando as testemunhas anteriores da mesma forma.
    // O ponto aproximado é apenas uma sonda; ambos classificadores
    // exatos confirmam todo voxel de interseção radial.
    let cc=coords(c);
    for (p,base) in radiais{
        let d=std::array::from_fn::<_,3,_>(|i|cc[i]-base[i]);
        let d2=dot(d,d);
        if d2>RU*RU{
            if let Some((_,sup))=crate::medidas::raiz_limites_escalada(d2 as u128,0){
                if let Ok(sup)=i128::try_from(sup){
                    if sup>0{
                        let q=std::array::from_fn::<_,3,_>(|i|cc[i]-(d[i]*RU)/sup);
                        for v in vizinhanca(q){
                            if ocupa(p,v)?{return Ok((Some((ParteUstr::Prolongamento(p.id),v)),false));}
                        }
                    }
                }
            }
        }
    }
    Ok((None,inc))
}
/// Verificar todas as formas presentes no mapa candidato. O retorno livre
/// é relativo APENAS às Ustrs incluídas; outros Uints, Upros, fronteiras
/// do Sdom e criação real exigem seus próprios predicados.
pub fn consultar_volume_uint(mapa:&MapaFormasCandidato,centro:Voxel)->Result<VolumeCandidato,ErroVolume>{
    let mut inc=Vec::new();
    for id in mapa.ids(){
        let f=mapa.forma(id).ok_or(ErroVolume::Limite)?;
        let (col,duvida)=colisao_forma(f,centro)?;
        if let Some((parte,voxel))=col{return Ok(VolumeCandidato::ColisaoCertificada{ustr:id,parte,voxel});}
        if duvida{inc.push(id);}
    }
    Ok(if inc.is_empty(){VolumeCandidato::LivreQuantoAsUstrsCandidatas}else{VolumeCandidato::Indeterminado{ustrs:inc}})
}

//// S426: refina uma interseção incerta DEPOIS do predicado
/// conservador S120. A mesma esfera e o mesmo frusto de voxel
/// inteiro: nada nasce por esse teste, orçamento não libera volume.
fn caixa_fora_uint(c:Voxel,l:Voxel,h:Voxel)->bool{
    let d=delta(c,Voxel::novo(c.x.clamp(l.x,h.x),c.y.clamp(l.y,h.y),c.z.clamp(l.z,h.z)));
    d.iter().any(|x|x.abs()>RU)||dot(d,d)>RU*RU
}
fn refino_intersecao<F,G>(c:Voxel,a:Voxel,raio:i128,mut fora:F,mut classificar:G,max:u64)
    ->Result<(Option<Voxel>,bool),ErroVolume>
where F:FnMut(Voxel,Voxel)->bool,G:FnMut(Voxel)->Result<OcupacaoCandidata,ErroVolume>{
    let aa=coords(a);let cc=coords(c);
    let lo=std::array::from_fn::<_,3,_>(|i|(aa[i]-raio).max(cc[i]-RU).max(i128::from(i64::MIN)));
    let hi=std::array::from_fn::<_,3,_>(|i|(aa[i]+raio).min(cc[i]+RU).min(i128::from(i64::MAX)));
    if (0..3).any(|i|lo[i]>hi[i]){return Ok((None,false));}
    let p=|q:[i128;3]|->Result<Voxel,ErroVolume>{Ok(Voxel::novo(
        i64::try_from(q[0]).map_err(|_|ErroVolume::Limite)?,
        i64::try_from(q[1]).map_err(|_|ErroVolume::Limite)?,
        i64::try_from(q[2]).map_err(|_|ErroVolume::Limite)?))};
    let mut fila=vec![(lo,hi)];let mut caixas=0;let mut inc=false;
    while let Some((l,h))=fila.pop(){
        if caixas>=max{return Ok((None,true));}caixas+=1;
        if caixa_fora_uint(c,p(l)?,p(h)?)||fora(p(l)?,p(h)?){continue;}
        let m=std::array::from_fn::<_,3,_>(|i|l[i]+(h[i]-l[i])/2);
        let q=p(m)?;
        if uint_ocupa(c,q){
            match classificar(q)?{
                OcupacaoCandidata::Dentro=>return Ok((Some(q),false)),
                OcupacaoCandidata::Indeterminado if l==h=>inc=true,
                _=>{}
            }
        }
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|h[i]-l[i]).unwrap();
        let(mut h1,mut l2)=(h,l);h1[k]=m[k];l2[k]=m[k]+1;
        fila.push((l2,h));fila.push((l,h1));
    }
    Ok((None,inc))
}
fn colisao_forma_refinada(f:&FormaUstr,c:Voxel,max:u64)->Result<(Option<(ParteUstr,Voxel)>,bool),ErroVolume>{
    use super::ustr_ocupacao::{caixa_fora_soma,caixa_fora_frusto,classificar_frusto,classificar_frusto_livre};
    let (w,inc)=colisao_forma(f,c)?;
    if w.is_some()||!inc||max==0{return Ok((w,inc));}
    let a=f.centro();
    let (w,mut pendente)=refino_intersecao(c,a,RS,|l,h|caixa_fora_soma(a,l,h),|q|Ok(classificar_soma(a,q)),max)?;
    if let Some(w)=w{return Ok((Some((ParteUstr::Soma,w)),false));}
    // Cápsula externa é filtro barato e seguro já usado em S120.
    let t=delta(a,c).map(|v|2*v);
    for p in f.prolongamentos(){
        let n=eixo(a,p.extremidade);let (num,den,_)=segmento(t,n);
        if num>4*(RU+RB)*(RU+RB)*den{continue;}
        let (w,inc)=refino_intersecao(c,a,AL,|l,h|caixa_fora_frusto(a,n,l,h),|q|{
            match p.extremidade{
                Extremidade::Livre{ponta}=>classificar_frusto_livre(a,ponta,q),
                Extremidade::ContatoCandidato{vizinho}=>classificar_frusto(a,vizinho,q,USTR_FRONTEIRA_INICIAL)
            }.map_err(|e|ErroVolume::Forma(ErroForma::Geometria(e)))
        },max)?;
        if let Some(w)=w{return Ok((Some((ParteUstr::Prolongamento(p.id),w)),false));}
        pendente|=inc;
    }
    Ok((None,pendente))
}
/// Candidato de refinamento; só transforma Indeterminado em
/// resultado decidido se houver prova material. Não integrado
/// à pesquisa real até os controles específicos passarem.
pub(crate) fn consultar_volume_uint_refinado(mapa:&MapaFormasCandidato,centro:Voxel,max:u64)->Result<VolumeCandidato,ErroVolume>{
    let mut pendentes=vec![];
    for id in mapa.ids(){
        let f=mapa.forma(id).ok_or(ErroVolume::Limite)?;
        let (col,inc)=colisao_forma_refinada(f,centro,max)?;
        if let Some((parte,voxel))=col{return Ok(VolumeCandidato::ColisaoCertificada{ustr:id,parte,voxel});}
        if inc{pendentes.push(id);}
    }
    Ok(if pendentes.is_empty(){VolumeCandidato::LivreQuantoAsUstrsCandidatas}else{VolumeCandidato::Indeterminado{ustrs:pendentes}})
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_morfologia::Prolongamento;
    fn forma(c:Voxel)->FormaUstr{
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:c.deslocar(v[0],v[1],v[2]).unwrap()}}).collect()).unwrap()
    }
    #[test]
    fn volume_fisico_separado_da_posicao_do_owner(){
        let f=forma(Voxel::novo(0,0,0));let mapa=MapaFormasCandidato::novo(vec![(7,f)],25_000_000,1000).unwrap();
        let c=Voxel::novo(0,0,0);
        assert!(matches!(consultar_volume_uint(&mapa,c).unwrap(),VolumeCandidato::ColisaoCertificada{ustr:7,parte:ParteUstr::Soma,..}));
        let p=Voxel::novo(20_000_000,0,0);
        let VolumeCandidato::ColisaoCertificada{ustr:7,parte:ParteUstr::Prolongamento(0),voxel}=consultar_volume_uint(&mapa,p).unwrap()else{panic!("sem testemunho");};
        assert!(uint_ocupa(p,voxel));assert_eq!(mapa.consultar(voxel).unwrap().unico().unwrap().unidade,7);
        assert_eq!(consultar_volume_uint(&mapa,Voxel::novo(100_000_000,0,0)),Ok(VolumeCandidato::LivreQuantoAsUstrsCandidatas));
        assert_eq!(consultar_volume_uint(&mapa,Voxel::novo(i64::MAX,i64::MIN,0)),Ok(VolumeCandidato::LivreQuantoAsUstrsCandidatas));
        println!("S120 colisao_soma_e_prolongamento_com_voxel_testemunhado");
    }
    #[test]
    fn fronteira_da_capsula_nao_e_afirmacao_de_colisao(){
        let f=forma(Voxel::novo(0,0,0));
        let c=Voxel::novo(21_000_000,7_625_001,0);
        // Um pm além do raio Uint + raio da ponta não basta para provar
        // disjunção da cápsula de RAIO BASE; a forma real pode estar livre.
        let (w,inc)=colisao_forma(&f,c).unwrap();
        assert!(w.is_none()&&inc);
    }

    #[test]
    fn s436_testemunha_radial_sem_presumir_colisao(){
        let f=forma(Voxel::novo(0,0,0));
        // A esfera não toca eixo nem soma; toca a faixa radial do
        // prolongamento em x=10µm. Comprovar pelo material original
        // de TODA forma e pela esfera, não pelo seletor otimizado.
        let mut novos=0;
        for x in [9_000_000,10_000_000,12_000_000,15_000_000]{
            for dy in [10_000,25_000,50_000,100_000]{
                let c=Voxel::novo(x,RU as i64+dy,0);
                let (w,inc)=colisao_forma(&f,c).unwrap();
                let Some((ParteUstr::Prolongamento(id),q))=w else{panic!("sem testemunha radial: {c:?}, {inc}");};
                assert!(uint_ocupa(c,q));
                let (_,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).unwrap();
                assert!(ps.contains(&(id,OcupacaoCandidata::Dentro)));
                novos+=1;
            }
        }
        // Distância fora de toda cápsula continua livre; além
        // do terminal, apenas aproximação externa não autoriza colisão.
        assert_eq!(colisao_forma(&f,Voxel::novo(100_000_000,0,0)).unwrap(),(None,false));
        let c=Voxel::novo(28_600_000,0,0);
        assert_eq!(colisao_forma(&f,c).unwrap(),(None,true));
        println!("S436 {novos} testemunhas de interseção radial verificadas pelo material original e esfera, sem inferir ausência");
    }

    #[test]
    fn s426_refino_da_capsula_por_frusto_real(){
        let f=forma(Voxel::novo(0,0,0));
        // Centro a 7,6 µm após o disco terminal, no eixo:
        // toda esfera fica em x>=21,1µm, além do frusto
        // que acaba em x=21µm. Cápsula externa alcança a
        // esfera, mas nenhum voxel do frusto pode ocupá-la.
        let c=Voxel::novo(28_600_000,0,0);
        assert_eq!(colisao_forma(&f,c).unwrap(),(None,true));
        assert_eq!(colisao_forma_refinada(&f,c,0).unwrap(),(None,true));
        assert_eq!(colisao_forma_refinada(&f,c,100_000).unwrap(),(None,false));
        let m=MapaFormasCandidato::novo(vec![(7,f)],25_000_000,1000).unwrap();
        assert_eq!(consultar_volume_uint_refinado(&m,c,100_000).unwrap(),VolumeCandidato::LivreQuantoAsUstrsCandidatas);
        let p=Voxel::novo(20_000_000,0,0);
        let VolumeCandidato::ColisaoCertificada{voxel,ustr,..}=consultar_volume_uint_refinado(&m,p,100_000).unwrap()else{panic!("colisão perdida");};
        assert_eq!(ustr,7);assert!(uint_ocupa(p,voxel));assert_eq!(m.consultar(voxel).unwrap().unico().unwrap().unidade,7);
        println!("S426: cápsula externa inconclusiva, frusto exato livre além do disco; colisão preservada e orçamento zero não decide");
    }

}
