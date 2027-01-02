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
fn uint_ocupa_raio(c:Voxel,p:Voxel,ru:i128)->bool{
    let d=delta(c,p);d.iter().all(|x|x.abs()<=ru)&&dot(d,d)<=ru*ru
}
#[cfg(test)]
fn uint_ocupa(c:Voxel,p:Voxel)->bool{uint_ocupa_raio(c,p,RU)}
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
/// S590: prova suficiente de afastamento contínuo em coordenadas
/// axiais (z,rho); a rotação do disco não altera a distância mínima.
/// Os intervalos cobrem a base e a ponta algébricas; o frusto verdadeiro
/// está dentro de cada cilindro de raio superior usado na subdivisão.
/// Só `true` prova disjunção de voxels; false não prova colisão.
fn perfil_fora_esfera(zlo:i128,zhi:i128,rho_lo:i128,blo:i128,bhi:i128,elo:i128,ehi:i128,rb:i128,rt:i128,r:i128,max:u64)->Option<bool>{
    if blo>bhi||elo>ehi||bhi>=elo||rb<rt||rt<0||r<0||zlo>zhi||rho_lo<0{return None;}
    let den=ehi.checked_sub(blo)?;let dif=rb.checked_sub(rt)?;let r2=r.checked_mul(r)?;
    let mut fila=vec![(blo,ehi)];let mut n=0u64;
    while let Some((l,h))=fila.pop(){
        if n>=max{return Some(false);}n+=1;
        let t=l.checked_sub(bhi)?.max(0).min(den);
        let sup=rb.checked_sub(dif.checked_mul(t)?.div_euclid(den))?;
        let dz=zlo.checked_sub(h)?.max(l.checked_sub(zhi)?).max(0);
        let dr=rho_lo.checked_sub(sup)?.max(0);
        let d2=dz.checked_mul(dz)?.checked_add(dr.checked_mul(dr)?)?;
        if d2>r2{continue;}
        if h-l<=1{return Some(false);}
        let m=l+(h-l)/2;fila.push((m,h));fila.push((l,m));
    }
    Some(true)
}
fn frusto_fora_esfera_axial(a:Voxel,c:Voxel,n:[i128;3],ru:i128)->bool{
    let f=||->Option<bool>{
        use crate::medidas::raiz_limites_escalada;
        let bits=8u32;let s=1i128<<bits;
        let raiz=|x:i128|->Option<(i128,i128)>{let (l,h)=raiz_limites_escalada(u128::try_from(x).ok()?,bits)?;Some((i128::try_from(l).ok()?,i128::try_from(h).ok()?))};
        let d=delta(a,c);
        if n.iter().any(|x|x.abs()>2*AL)||d.iter().any(|x|x.abs()>AL+ru){return None;}
        let nn=dot(n,n);let h=dot(d,n);let pp=nn.checked_mul(dot(d,d))?.checked_sub(h.checked_mul(h)?)?;
        let (nl,nu)=raiz(nn)?;if nl<=0{return None;}
        let (bl,bh)=raiz(RS*RS-RB*RB)?;let (pl,_)=raiz(pp)?;
        let x=h.checked_mul(s)?.checked_mul(s)?;
        let zl=x.div_euclid(nl).min(x.div_euclid(nu));
        let zh=x.div_euclid(nl).max(x.div_euclid(nu)).checked_add(1)?;
        let rho=pl.checked_mul(s)?.div_euclid(nu);
        let rt=i128::from(super::parametros::USTR_PROTUBERANCIA_PONTA_DIAM_PM/2);
        perfil_fora_esfera(zl,zh,rho,bl,bh,nl/2,(nu+1)/2,RB*s,rt*s,ru*s,4096)
    };
    f().unwrap_or(false)
}
#[cfg(test)]
#[test]
fn s590_perfil_axial_oraculo(){
    // Frusto pequeno de z=3..13, raio linear 7..2.
    // Sempre que a prova disser livre, nenhum ponto de uma
    // malha fina independente do sólido contínuo pode intersectar.
    let mut n=0usize;
    for z in -4i128..=24{for rho in 0i128..=18{for r in 1i128..=5{
        let livre=perfil_fora_esfera(z*20,z*20,rho*20,60,60,260,260,140,40,r*20,4096).unwrap();
        if livre{
            n+=1;
            for a in 60i128..=260{let rr=(280-(a-60))/2;
                for q in 0..=rr{
                    assert!((a-z*20).pow(2)+(q-rho*20).pow(2)>(r*20).pow(2));
                }
            }
        }
    }}}
    assert!(n>0);
    println!("S590 {n} provas de afastamento, nenhum conflito no oráculo pequeno");
}
/// S593: sondas inteiras perto do ponto mais próximo da lateral
/// do frusto afunilado. Aritmética intervalar aqui orienta a busca,
/// não classifica matéria. Somente os classificadores exatos
/// esfera/frusto podem transformar uma sonda em testemunho.
fn sondas_lateral_frusto(a:Voxel,c:Voxel,n:[i128;3])->Option<Vec<Voxel>>{
    use crate::medidas::raiz_limites_escalada;
    let s=256i128;let d=delta(a,c);
    if d.iter().any(|x|x.abs()>AL+RU)||n.iter().any(|x|x.abs()>2*AL){return None;}
    let nn=dot(n,n);if nn<=0{return None;}let h=dot(d,n);
    let (nl,nu)=raiz_limites_escalada(u128::try_from(nn).ok()?,8)?;
    let (bl,bh)=raiz_limites_escalada(u128::try_from(RS*RS-RB*RB).ok()?,8)?;
    let rv=std::array::from_fn::<_,3,_>(|i|d[i]*s-(h*n[i]*s).div_euclid(nn));
    let rr=dot(rv,rv);
    if rr==0{return Some(vec![]);}
    let (rl,rh)=raiz_limites_escalada(rr as u128,0)?;
    let rt=i128::from(super::parametros::USTR_PROTUBERANCIA_PONTA_DIAM_PM/2)*s;
    let rb=RB*s;let mut out=vec![];
    for nl in [nl,nu]{
        let nl=i128::try_from(nl).ok()?;if nl==0{return None;}
        let z=h.checked_mul(s)?.checked_mul(s)?.div_euclid(nl);
        for b in [bl,bh]{
            let b=i128::try_from(b).ok()?;let e=nl/2;let dz=e-b;let dr=rt-rb;
            if dz<=0{return None;}
            for r in [rl,rh]{
                let r=i128::try_from(r).ok()?;if r<=0{return None;}
                let den=dz*dz+dr*dr;
                let num=((z-b)*dz+(r-rb)*dr).clamp(0,den);
                let zz=b+(num*dz).div_euclid(den);let rad=rb+(num*dr).div_euclid(den);
                // A lateral arredondada pode cair de qualquer lado.
                // Experimentar alguns pontos na direção interna e
                // vizinhanças, sempre certificar material integral.
                for interno in [0i128,s,2*s,4*s]{
                    let zz=zz.clamp(b+interno.min(dz/2),e-interno.min(dz/2));
                    let rad=(rad-interno).max(0);
                    let q=std::array::from_fn::<_,3,_>(|i|coords(a)[i]+(zz*n[i]).div_euclid(nl)+(rad*rv[i]).div_euclid(r*s));
                    out.extend(vizinhanca(q));
                }
            }
        }
    }
    out.sort_unstable_by_key(|p|(p.x,p.y,p.z));out.dedup();Some(out)
}
fn colisao_forma_raio(f:&FormaUstr,c:Voxel,ru:i128)->Result<(Option<(ParteUstr,Voxel)>,bool),ErroVolume>{
    let a=f.centro();let d=delta(a,c);
    if d.iter().any(|x|x.abs()>AL+ru)||dot(d,d)>(AL+ru)*(AL+ru){return Ok((None,false));}
    let mut inc=false;
    if dot(d,d)<=(RS+ru)*(RS+ru){
        // Ponto ponderado entre centros + pequena vizinhança, depois
        // pertença EXATA ao voxel de ambas as esferas. Não usar ponto
        // fracionário como célula material.
        let base=std::array::from_fn::<_,3,_>(|i|coords(a)[i]+(d[i]*RS).div_euclid(RS+ru));
        for v in vizinhanca(base){
            if uint_ocupa_raio(c,v,ru)&&classificar_soma(a,v)==OcupacaoCandidata::Dentro{return Ok((Some((ParteUstr::Soma,v)),false));}
        }
        inc=true;
    }
    let w=d.map(|x|2*x);
    let ocupa=|p:&super::ustr_morfologia::Prolongamento,v:Voxel|->Result<bool,ErroVolume>{
        if !uint_ocupa_raio(c,v,ru){return Ok(false);}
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
        if num>4*(ru+RB)*(ru+RB)*den{continue;}
        if std::env::var_os("V21_S590_AXIAL_FRUSTO").is_some()&&frusto_fora_esfera_axial(a,c,n,ru){continue;}
        // Mesmo testemunho axial anterior, mesmo classificador
        // da identidade relevante, sem recalcular 13 outros frustos.
        let base=std::array::from_fn::<_,3,_>(|i|coords(a)[i]+(n[i]*h).div_euclid(2*nn));
        for v in vizinhanca(base){
            if ocupa(p,v)?{return Ok((Some((ParteUstr::Prolongamento(p.id),v)),false));}
        }
        if std::env::var_os("V21_S593_TESTEMUNHO_FRUSTO").is_some(){
            if let Some(xs)=sondas_lateral_frusto(a,c,n){for v in xs{
                if ocupa(p,v)?{return Ok((Some((ParteUstr::Prolongamento(p.id),v)),false));}
            }}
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
        if d2>ru*ru{
            if let Some((_,sup))=crate::medidas::raiz_limites_escalada(d2 as u128,0){
                if let Ok(sup)=i128::try_from(sup){
                    if sup>0{
                        let q=std::array::from_fn::<_,3,_>(|i|cc[i]-(d[i]*ru)/sup);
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
fn colisao_forma(f:&FormaUstr,c:Voxel)->Result<(Option<(ParteUstr,Voxel)>,bool),ErroVolume>{
    colisao_forma_raio(f,c,RU)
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
fn caixa_fora_uint(c:Voxel,l:Voxel,h:Voxel,ru:i128)->bool{
    let d=delta(c,Voxel::novo(c.x.clamp(l.x,h.x),c.y.clamp(l.y,h.y),c.z.clamp(l.z,h.z)));
    d.iter().any(|x|x.abs()>ru)||dot(d,d)>ru*ru
}
/// S782: filtro necessário da lente de duas esferas, em inteiros.
/// R=ra+rb, d=b-a, p relativo a a. Somar as desigualdades
/// |p|²<=ra² e |p-d|²<=rb² com pesos rb/R e ra/R.
/// Resulta |R*p-ra*d|²<=ra*rb*(R²-|d|²).
/// Caixa que não encontra esta esfera racional não encontra a lente.
/// Nunca autoriza colisão, nunca substitui os predicados originais.
/// Overflow/valor não representável: não podar.
struct LenteDiscreta{origem:Voxel,den:i128,num:[i128;3],lim:i128}
impl LenteDiscreta{
    fn nova(a:Voxel,b:Voxel,ra:i128,rb:i128)->Option<Self>{
        if ra<=0||rb<=0{return None;}
        let den=ra.checked_add(rb)?;let d=delta(a,b);
        if d.iter().any(|x|x.abs()>den){return Some(Self{origem:a,den,num:[0;3],lim:-1});}
        let dd=d.into_iter().try_fold(0i128,|s,x|s.checked_add(x.checked_mul(x)?))?;
        let dif=den.checked_mul(den)?.checked_sub(dd)?;
        if dif<0{return Some(Self{origem:a,den,num:[0;3],lim:-1});}
        let lim=ra.checked_mul(rb)?.checked_mul(dif)?;
        let mut num=[0;3];for i in 0..3{num[i]=ra.checked_mul(d[i])?;}
        Some(Self{origem:a,den,num,lim})
    }
    fn fora(&self,l:Voxel,h:Voxel)->bool{
        if self.lim<0{return true;}
        let calc=(||->Option<bool>{
            let a=delta(self.origem,l);let b=delta(self.origem,h);
            let mut z=0i128;
            for i in 0..3{
                let lo=self.den.checked_mul(a[i].min(b[i]))?;
                let hi=self.den.checked_mul(a[i].max(b[i]))?;
                let q=self.num[i].checked_sub(self.num[i].clamp(lo,hi))?;
                z=z.checked_add(q.checked_mul(q)?)?;
            }
            Some(z>self.lim)
        })();
        calc.unwrap_or(false)
    }
}
fn refino_intersecao<F,G>(c:Voxel,a:Voxel,raio:i128,ru:i128,mut fora:F,mut classificar:G,max:u64)
    ->Result<(Option<Voxel>,bool),ErroVolume>
where F:FnMut(Voxel,Voxel)->bool,G:FnMut(Voxel)->Result<OcupacaoCandidata,ErroVolume>{
    let aa=coords(a);let cc=coords(c);
    let lo=std::array::from_fn::<_,3,_>(|i|(aa[i]-raio).max(cc[i]-ru).max(i128::from(i64::MIN)));
    let hi=std::array::from_fn::<_,3,_>(|i|(aa[i]+raio).min(cc[i]+ru).min(i128::from(i64::MAX)));
    if (0..3).any(|i|lo[i]>hi[i]){return Ok((None,false));}
    let p=|q:[i128;3]|->Result<Voxel,ErroVolume>{Ok(Voxel::novo(
        i64::try_from(q[0]).map_err(|_|ErroVolume::Limite)?,
        i64::try_from(q[1]).map_err(|_|ErroVolume::Limite)?,
        i64::try_from(q[2]).map_err(|_|ErroVolume::Limite)?))};
    let mut fila=vec![(lo,hi)];let mut caixas=0;let mut inc=false;
    while let Some((l,h))=fila.pop(){
        if caixas>=max{return Ok((None,true));}caixas+=1;
        if caixa_fora_uint(c,p(l)?,p(h)?,ru)||fora(p(l)?,p(h)?){continue;}
        let m=std::array::from_fn::<_,3,_>(|i|l[i]+(h[i]-l[i])/2);
        let q=p(m)?;
        if uint_ocupa_raio(c,q,ru){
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
fn colisao_forma_refinada_raio(f:&FormaUstr,c:Voxel,ru:i128,max:u64)->Result<(Option<(ParteUstr,Voxel)>,bool),ErroVolume>{
    use super::ustr_ocupacao::{caixa_fora_soma,caixa_fora_frusto,classificar_frusto,classificar_frusto_livre};
    let (w,inc)=colisao_forma_raio(f,c,ru)?;
    if w.is_some()||!inc||max==0{return Ok((w,inc));}
    let a=f.centro();
    let lente=LenteDiscreta::nova(a,c,RS,ru);
    let (w,mut pendente)=refino_intersecao(c,a,RS,ru,|l,h|caixa_fora_soma(a,l,h)||lente.as_ref().is_some_and(|v|v.fora(l,h)),|q|Ok(classificar_soma(a,q)),max)?;
    if let Some(w)=w{return Ok((Some((ParteUstr::Soma,w)),false));}
    // Cápsula externa é filtro barato e seguro já usado em S120.
    let t=delta(a,c).map(|v|2*v);
    for p in f.prolongamentos(){
        let n=eixo(a,p.extremidade);let (num,den,_)=segmento(t,n);
        if num>4*(ru+RB)*(ru+RB)*den{continue;}
        if std::env::var_os("V21_S590_AXIAL_FRUSTO").is_some()&&frusto_fora_esfera_axial(a,c,n,ru){continue;}
        let (w,inc)=refino_intersecao(c,a,AL,ru,|l,h|caixa_fora_frusto(a,n,l,h),|q|{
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
fn colisao_forma_refinada(f:&FormaUstr,c:Voxel,max:u64)->Result<(Option<(ParteUstr,Voxel)>,bool),ErroVolume>{
    colisao_forma_refinada_raio(f,c,RU,max)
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

/// S438: ler esfera de raio variável contra as mesmas formas
/// Ustr. Não criar matéria, mover, nem autorizar crescimento.
/// A escala é pm e a esfera madura preserva a regra de 15µm.
/// Raio inválido não vira volume livre.
pub(crate) fn consultar_volume_uint_raio(mapa:&MapaFormasCandidato,centro:Voxel,raio_pm:u64,max:u64)->Result<VolumeCandidato,ErroVolume>{
    if raio_pm==0||i128::from(raio_pm)>RU{return Err(ErroVolume::Limite);}
    consultar_esfera_auxiliar(mapa,centro,raio_pm,max)
}
// S441: esfera auxiliar só para PROVA de disjunção de corpos
// menores; o raio de uma Uint efetiva continua limitado a RU.
pub(super) fn consultar_esfera_auxiliar(mapa:&MapaFormasCandidato,centro:Voxel,raio_pm:u64,max:u64)->Result<VolumeCandidato,ErroVolume>{
    let ru=i128::from(raio_pm);
    if ru==0||ru>2*RU{return Err(ErroVolume::Limite);}
    let mut pendentes=vec![];
    for id in mapa.ids(){
        let f=mapa.forma(id).ok_or(ErroVolume::Limite)?;
        let (col,inc)=colisao_forma_refinada_raio(f,centro,ru,max)?;
        if let Some((parte,voxel))=col{return Ok(VolumeCandidato::ColisaoCertificada{ustr:id,parte,voxel});}
        if inc{pendentes.push(id);}
    }
    Ok(if pendentes.is_empty(){VolumeCandidato::LivreQuantoAsUstrsCandidatas}else{VolumeCandidato::Indeterminado{ustrs:pendentes}})
}
/// S439: prova suficiente de que o CORPO INTEIRO permanece
/// separado de Ustrs estáticas para todo o segmento Bézier cúbico.
/// O fecho convexo dos quatro controles contém o percurso; a
/// caixa dos controles contém também os centros arredondados
/// a voxel inteiro (as fronteiras da caixa são inteiras).
/// A esfera envolvente contém cada esfera efetiva de raio <=
/// raio_max; sua colisão NÃO prova colisão da curva verdadeira.
/// Sem decidir o percurso, o relógio, a elasticidade ou a
/// constituição. Pendência requer subdividir/verificar, nunca
/// autoriza uma passagem. Certificado apenas da matéria Ustr.
#[cfg(feature="certificacao-numerica")]
pub(crate) fn varredura_uint_ustr(mapa:&MapaFormasCandidato,controles:[Voxel;4],raio_max:u64,max:u64)
    ->Result<bool,ErroVolume>{
    if raio_max==0||i128::from(raio_max)>RU{return Err(ErroVolume::Limite);}
    let ps=controles.map(coords);
    let a=std::array::from_fn::<_,3,_>(|i|ps.iter().map(|p|p[i]).min().unwrap());
    let b=std::array::from_fn::<_,3,_>(|i|ps.iter().map(|p|p[i]).max().unwrap());
    let mid=std::array::from_fn::<_,3,_>(|i|a[i]+(b[i]-a[i])/2);
    let c=Voxel::novo(i64::try_from(mid[0]).map_err(|_|ErroVolume::Limite)?,i64::try_from(mid[1]).map_err(|_|ErroVolume::Limite)?,i64::try_from(mid[2]).map_err(|_|ErroVolume::Limite)?);
    let d=std::array::from_fn::<_,3,_>(|i|(mid[i]-a[i]).max(b[i]-mid[i]));
    // A prova opcional usa apenas a faixa segura do crivo S438.
    // Se a envolvente ultrapassa o raio suportado, não decide.
    let margem=RU-i128::from(raio_max);
    if d.iter().any(|&x|x>margem){return Ok(false);}
    let d2=dot(d,d);
    let Some((_,sup))=crate::medidas::raiz_limites_escalada(d2 as u128,0)else{return Ok(false);};
    let r=u128::from(raio_max).checked_add(sup).ok_or(ErroVolume::Limite)?;
    if r>RU as u128{return Ok(false);}
    Ok(consultar_volume_uint_raio(mapa,c,r as u64,max)?==VolumeCandidato::LivreQuantoAsUstrsCandidatas)
}

/// S441: de Casteljau exato com denominador comum. A cada
/// subdivisão por 1/2 multiplica-se o denominador por 8.
/// Não arredonda o ponto de junção nem controles intermediários.
#[cfg(feature="certificacao-numerica")]
fn dividir_bezier_diadico(p:[[i128;3];4])->([[i128;3];4],[[i128;3];4]){
    let a=std::array::from_fn::<_,3,_>(|i|8*p[0][i]);
    let b=std::array::from_fn::<_,3,_>(|i|4*(p[0][i]+p[1][i]));
    let c=std::array::from_fn::<_,3,_>(|i|2*(p[0][i]+2*p[1][i]+p[2][i]));
    let d=std::array::from_fn::<_,3,_>(|i|p[0][i]+3*p[1][i]+3*p[2][i]+p[3][i]);
    let e=std::array::from_fn::<_,3,_>(|i|2*(p[1][i]+2*p[2][i]+p[3][i]));
    let f=std::array::from_fn::<_,3,_>(|i|4*(p[2][i]+p[3][i]));
    let g=std::array::from_fn::<_,3,_>(|i|8*p[3][i]);
    ([a,b,c,d],[d,e,f,g])
}
/// A caixa inteira (floor/ceil) contém os centros quantizados
/// da subcurva racional. A esfera auxiliar não é matéria nem
/// aumenta o tamanho físico da Uint. Só uma prova Livre do
/// superconjunto conclui o intervalo. A alternativa é refinar.
/// O teto de profundidade é orçamento/segurança aritmética:
/// nunca uma tolerância de colisão. I64*8^18 cabe em i128.
#[cfg(feature="certificacao-numerica")]
pub(crate) fn varredura_uint_subdividida(mapa:&MapaFormasCandidato,controles:[Voxel;4],raio_max:u64,max_caixas:u64,max_material:u64)
    ->Result<(bool,u64),ErroVolume>{
    varrer_bezier_com(controles,raio_max,max_caixas,max_material,|c,r,m|{
        Ok(consultar_esfera_auxiliar(mapa,c,r,m)?==VolumeCandidato::LivreQuantoAsUstrsCandidatas)
    },|e|e)
}
/// S442: mesmo algoritmo de envolventes, mas o crivo da
/// esfera auxiliar pode exigir TODAS as classes de matéria
/// relevantes. Nenhuma classe pode ser omitida por equivalência
/// presumida. O chamador comprova estabilidade no intervalo.
#[cfg(feature="certificacao-numerica")]
pub(super) fn varrer_bezier_com<E,F,G>(controles:[Voxel;4],raio_max:u64,max_caixas:u64,max_material:u64,
    mut crivo:F,erro:G)->Result<(bool,u64),E>
where F:FnMut(Voxel,u64,u64)->Result<bool,E>,G:Fn(ErroVolume)->E{
    if raio_max==0||i128::from(raio_max)>RU{return Err(erro(ErroVolume::Limite));}
    let mut fila=vec![(controles.map(coords),1i128,0u8)];
    let mut n=0;
    while let Some((p,den,depth))=fila.pop(){
        if n>=max_caixas{return Ok((false,n));}n+=1;
        let a=std::array::from_fn::<_,3,_>(|i|p.iter().map(|p|p[i]).min().unwrap().div_euclid(den));
        let b=std::array::from_fn::<_,3,_>(|i|{let x=p.iter().map(|p|p[i]).max().unwrap();x.div_euclid(den)+(if x.rem_euclid(den)>0{1}else{0})});
        let mid=std::array::from_fn::<_,3,_>(|i|a[i]+(b[i]-a[i])/2);
        let c=Voxel::novo(i64::try_from(mid[0]).map_err(|_|erro(ErroVolume::Limite))?,i64::try_from(mid[1]).map_err(|_|erro(ErroVolume::Limite))?,i64::try_from(mid[2]).map_err(|_|erro(ErroVolume::Limite))?);
        let d=std::array::from_fn::<_,3,_>(|i|(mid[i]-a[i]).max(b[i]-mid[i]));
        let margem=2*RU-i128::from(raio_max);
        if d.iter().all(|&x|x<=margem){
            let d2=dot(d,d);
            if let Some((_,sup))=crate::medidas::raiz_limites_escalada(d2 as u128,0){
                if let Some(r)=u128::from(raio_max).checked_add(sup){
                    if r<=(2*RU) as u128&&crivo(c,r as u64,max_material)?{continue;}
                }
            }
        }
        if depth>=18||a==b{return Ok((false,n));}
        let (l,r)=dividir_bezier_diadico(p);let den=den*8;
        fila.push((r,den,depth+1));fila.push((l,den,depth+1));
    }
    Ok((true,n))
}

/// S445: partição material de uma esfera materna e uma
/// semente diferenciada CONTIDA nela. É uma proposta de
/// transferência de voxel, não uma Uint publicada. A mãe
/// perde exatamente o conjunto S, e a semente recebe S;
/// o volume da união não muda. Não reduzir a esfera materna
/// pelo diâmetro equivalente contínuo (isso removeria outros
/// voxels). Ainda não move a semente nem repõe a cavidade.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct SementeMaterialCandidata{
    mae:Voxel,raio_mae:u64,centro:Voxel,raio:u64,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum PropriedadeSemente{Exterior,Materna,Semente}
fn esfera_inteira(c:Voxel,p:Voxel,r:u64)->bool{
    let d=[c.x.abs_diff(p.x),c.y.abs_diff(p.y),c.z.abs_diff(p.z)];
    if d.iter().any(|&x|x>r){return false;}
    d.iter().try_fold(0u128,|n,&x|n.checked_add(u128::from(x).pow(2))).is_some_and(|s|s<=u128::from(r).pow(2))
}
impl SementeMaterialCandidata{
    fn nova(mae:Voxel,raio_mae:u64,centro:Voxel,raio:u64)->Option<Self>{
        if raio==0||raio>=raio_mae||!esfera_inteira(mae,centro,raio_mae-raio){return None;}
        Some(Self{mae,raio_mae,centro,raio})
    }
    pub(crate) fn propriedade(&self,p:Voxel)->PropriedadeSemente{
        if esfera_inteira(self.centro,p,self.raio){PropriedadeSemente::Semente}
        else if esfera_inteira(self.mae,p,self.raio_mae){PropriedadeSemente::Materna}
        else{PropriedadeSemente::Exterior}
    }
}
/// S445: antes de admitir a partição do soma, excluir também
/// qualquer interseção com os prolongamentos MATERNAIS. São
/// trilhos que não podem perder voxels por uma reetiquetagem do
/// soma. Ainda requer crivo de outras Ustrs/Upros e agenda
/// real; aqui não ocupa, não altera registro de forma e não
/// ignora objeto dentro de outra forma. Orçamento/pêndencia
/// nunca autoriza transferência.
pub(crate) fn certificar_semente_soma(f:&FormaUstr,centro:Voxel,raio:u64,max:u64)
    ->Result<Option<SementeMaterialCandidata>,ErroVolume>{
    let Some(s)=SementeMaterialCandidata::nova(f.centro(),RS as u64,centro,raio)else{return Ok(None);};
    if !esfera_livre_trilhos_maternos(f,centro,raio,max)?{return Ok(None);}
    Ok(Some(s))
}
/// S448: guarda a matéria dos prolongamentos da mãe
/// independentemente de seu soma, que é a própria matéria a
/// deformar. Usada APENAS para envolvente de deformação,
/// jamais para autorizar uma esfera atravessando o soma.
pub(super) fn esfera_livre_trilhos_maternos(f:&FormaUstr,centro:Voxel,raio:u64,max:u64)->Result<bool,ErroVolume>{
    use super::ustr_ocupacao::{caixa_fora_frusto,classificar_frusto,classificar_frusto_livre};
    if raio==0||i128::from(raio)>2*RU{return Err(ErroVolume::Limite);}
    let a=f.centro();let ru=i128::from(raio);let t=delta(a,centro).map(|v|2*v);
    for p in f.prolongamentos(){
        let n=eixo(a,p.extremidade);
        let(num,den,_)=segmento(t,n);
        if num>4*(ru+RB)*(ru+RB)*den{continue;}
        let(w,inc)=refino_intersecao(centro,a,AL,ru,|l,h|caixa_fora_frusto(a,n,l,h),|q|{
            match p.extremidade{
                Extremidade::Livre{ponta}=>classificar_frusto_livre(a,ponta,q),
                Extremidade::ContatoCandidato{vizinho}=>classificar_frusto(a,vizinho,q,USTR_FRONTEIRA_INICIAL)
            }.map_err(|e|ErroVolume::Forma(ErroForma::Geometria(e)))
        },max)?;
        if w.is_some()||inc{return Ok(false);}
    }
    Ok(true)
}


/// S447: testemunha analítica para uma família CANDIDATA de
/// extrusão por colunas. Um deslocamento integral de matéria
/// contígua empurra a fronteira para fora e recua a fronteira
/// oposta, em vez de uma esfera filha atravessar matéria parada.
/// Ao longo do eixo local, da coluna original [-m,m], a
/// transformação x->x+k produz [-m+k,m+k]. O broto ocupa a
/// parte exterior [m+1,m+k], mãe [-m+k,m]. Igual perda/ganho
/// por bijeção, sem furar cavidade ou duplicar voxels.
/// Não é lei elástica, não autoriza deformação dos 14 trilhos,
/// nem desloca a Uint. A geometria esférica desprendida e
/// o movimento geral (orientação não axial) são etapas distintas.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct ColunaBrotamentoCandidata{m:i64,k:i64,capacidade:i64}
impl ColunaBrotamentoCandidata{
    pub(crate) fn nova(r_mae:i64,r_semente:i64,y:i64,z:i64,avanço:i64)->Option<Self>{
        if r_semente<=0||r_mae<=r_semente||r_mae>RS as i64||avanço<0{return None;}
        let d=i128::from(y).checked_mul(i128::from(y))?.checked_add(i128::from(z).checked_mul(i128::from(z))?)?;
        let rs=i128::from(r_semente).pow(2);let rm=i128::from(r_mae).pow(2);
        if d>rs{return None;}
        let raiz=|q:i128|{let(mut l,mut h)=(0i64,r_mae);while l<h{let a=l+(h-l+1)/2;if i128::from(a).pow(2)<=q{l=a;}else{h=a-1;}}l};
        let m=raiz(rm-d);let capacidade=2*raiz(rs-d)+1;
        let k=avanço.min(capacidade);
        if k>2*m+1{return None;}
        Some(Self{m,k,capacidade})
    }
    pub(crate) fn propriedade(&self,x:i64)->PropriedadeSemente{
        if x>self.m&&x<=self.m+self.k{PropriedadeSemente::Semente}
        else if x>=-self.m+self.k&&x<=self.m{PropriedadeSemente::Materna}
        else{PropriedadeSemente::Exterior}
    }
    /// Bijeção de matéria na coluna: x não atravessa material
    /// intacto porque todas as posições desta coluna se deslocam
    /// simultaneamente. Guardas de vizinhos/trilhos ainda externas.
    pub(crate) fn mapear(&self,x:i64)->Option<i64>{
        (-self.m..=self.m).contains(&x).then(||x+self.k)
    }
    pub(crate) fn transferidos(&self)->u64{self.k as u64}
    pub(crate) fn capacidade(&self)->u64{self.capacidade as u64}
}
/// Relógio candidato: cota linear de reposição de uma quantidade
/// INTEIRA e previamente certificada de voxels em 60 s simulados.
/// Não é autorização de criar matéria, não escolhe fonte nem
/// local; colisão ou incerteza de relógio retêm ação. Contagem
/// relativa, independente do movimento da filha.
pub(crate) const RECUPERACAO_MATERNA_FS:u128=super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos();
pub(crate) fn cota_reposicao_linear(deficit:u128,decorrido:u128)->Option<u128>{
    if decorrido>=RECUPERACAO_MATERNA_FS{return Some(deficit);}
    // Dividir antes de multiplicar evita overflow mesmo em u128
    // extremo, preservando floor(deficit*t/D) exatamente.
    let d=RECUPERACAO_MATERNA_FS;
    let a=(deficit/d).checked_mul(decorrido)?;
    let b=(deficit%d).checked_mul(decorrido)?/d;
    a.checked_add(b)
}


/// S450: coluna discreta na direção primitiva (1,1,0).
/// Cada ponto local é (t,t+d,z), com (d,z) identificando a
/// coluna univocamente. Permutar/refletir eixos dá as doze
/// direções diagonais observadas em S446, sem rotação de
/// float ou mudança na contagem da esfera. A translação de
/// todos os voxels da coluna por k passos antes de separar
/// o broto conserva a matéria, mas ainda não é uma lei
/// temporal/elástica nem prova de desprendimento esférico.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct ColunaDiagonalCandidata{lo:i64,hi:i64,k:i64,capacidade:i64}
fn intervalo_coluna_diagonal(r:i64,d:i64,z:i64)->Option<(i64,i64)>{
    if r<0||r>RS as i64||d.abs_diff(0)>2*r as u64||z.abs_diff(0)>r as u64{return None;}
    let q=2*(i128::from(r).pow(2)-i128::from(z).pow(2))-i128::from(d).pow(2);
    if q<0{return None;}
    let h=crate::medidas::raiz_inteira(q as u128) as i64;
    // ||(t,t+d,z)||²<=r² iff |2t+d|<=floor(sqrt(q)).
    let lo=-((h+d).div_euclid(2));
    let hi=(h-d).div_euclid(2);
    (lo<=hi).then_some((lo,hi))
}
impl ColunaDiagonalCandidata{
    pub(crate) fn nova(r_mae:i64,r_semente:i64,d:i64,z:i64,progresso:i64)->Option<Self>{
        if r_semente<=0||r_semente>=r_mae||progresso<0{return None;}
        let(slo,shi)=intervalo_coluna_diagonal(r_semente,d,z)?;
        let(lo,hi)=intervalo_coluna_diagonal(r_mae,d,z)?;
        let capacidade=shi-slo+1;let k=capacidade.min(progresso);
        if k>hi-lo+1{return None;}
        Some(Self{lo,hi,k,capacidade})
    }
    pub(crate) fn propriedade(&self,t:i64)->PropriedadeSemente{
        if t>self.hi&&t<=self.hi+self.k{PropriedadeSemente::Semente}
        else if t>=self.lo+self.k&&t<=self.hi{PropriedadeSemente::Materna}
        else{PropriedadeSemente::Exterior}
    }
    pub(crate) fn mapear(&self,t:i64)->Option<i64>{(self.lo..=self.hi).contains(&t).then(||t+self.k)}
    pub(crate) fn transferidos(&self)->u64{self.k as u64}
    pub(crate) fn capacidade(&self)->u64{self.capacidade as u64}
    /// Limite da extensão axial (pm) sobre a fronteira mãe:
    /// no máximo 2r+sqrt(2) < 2r+2. Toda coluna da semente
    /// fica a distância perpendicular <=r. Portanto um
    /// segmento central até R+2r+2 em cada sentido, com raio
    /// r, envolve toda matéria deslocada em todo k. Para
    /// extremidades discretas arredondadas usar margem
    /// conservadora separada. Não infere ausência real.
    pub(crate) fn extensao_eixo_max_pm(r_mae:u64,r_semente:u64)->Option<u64>{
        r_mae.checked_add(r_semente.checked_mul(2)?)?.checked_add(2)
    }
}


/// S453: candidata de reacomodação do broto diagonal já
/// formado em uma esfera livre de 1µm. NÃO considera a
/// esfera pronta dentro da mãe: todas as colunas da filha
/// estão no exterior durante esta fase. Bijeção por coluna;
/// exige prova adicional de conectividade face a face e
/// dinâmica antes de qualquer publicação.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct ColunaReformaCandidata{mae_lo:i64,mae_hi:i64,filha_lo:i64,filha_hi:i64,alvo_lo:i64,alvo_hi:i64}
impl ColunaReformaCandidata{
    pub(crate) fn centro_externo(rm:i64,rs:i64)->Option<i64>{
        if rm<=rs||rs<=0||rm>RS as i64{return None;}
        let d=u128::try_from(rm.checked_add(rs)?.checked_add(1)?).ok()?;
        let q=d.checked_mul(d)?;
        i64::try_from(crate::medidas::raiz_inteira_teto(q/2+u128::from(q%2!=0))).ok()
    }
    pub(crate) fn nova(rm:i64,rs:i64,d:i64,z:i64,progresso:i64)->Option<Self>{
        if progresso<0{return None;}
        let c=ColunaDiagonalCandidata::nova(rm,rs,d,z,i64::MAX)?;
        let (a,b)=intervalo_coluna_diagonal(rs,d,z)?;
        let centro=Self::centro_externo(rm,rs)?;
        let (alvo_lo,alvo_hi)=(a+centro,b+centro);
        // A esfera totalmente externa precisa ficar adiante
        // da fronteira de TODAS as colunas da mãe.
        if alvo_lo<=c.hi{return None;}
        let inicio=c.hi+1;
        let dist=alvo_lo-inicio;
        let k=progresso.min(dist.abs())*dist.signum();
        let filha_lo=inicio+k;
        Some(Self{mae_lo:c.lo+c.k,mae_hi:c.hi,filha_lo,filha_hi:filha_lo+c.k-1,alvo_lo,alvo_hi})
    }
    pub(crate) fn propriedade(&self,t:i64)->PropriedadeSemente{
        if (self.filha_lo..=self.filha_hi).contains(&t){PropriedadeSemente::Semente}
        else if (self.mae_lo..=self.mae_hi).contains(&t){PropriedadeSemente::Materna}
        else{PropriedadeSemente::Exterior}
    }
    pub(crate) fn esferica_coluna(&self)->bool{(self.filha_lo,self.filha_hi)==(self.alvo_lo,self.alvo_hi)}
}


/// S455: alternativa à reforma por colunas fragmentável.
/// Uma semente exterior cresce por camadas de distância L1
/// desde um voxel de contato. Um caminho Manhattan de menor
/// comprimento entre raiz e qualquer voxel da esfera pode
/// primeiro reduzir |coord-centro| e depois aumentar: cada
/// parte permanece na esfera e no orçamento L1. Logo a
/// porção exterior é conexa FACE A FACE para todo progresso,
/// não somente ao final. O débito é uma cópia congruente no
/// soma oposto, mesma contagem sem enumerar voxels. A lei de
/// transporte dentro do soma ainda precisa ser demonstrada.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct BrotoCapasCandidato{
    mae:Voxel,rm:u64,centro:Voxel,rs:u64,raiz:Voxel,doadora:Voxel,
}
impl BrotoCapasCandidato{
    pub(super) fn nova(mae:Voxel,rm:u64,centro:Voxel,rs:u64,raiz:Voxel,face_mae:Voxel,doadora:Voxel)->Option<Self>{
        if rs==0||rs>=rm||rm>RS as u64||!esfera_inteira(centro,raiz,rs)||!esfera_inteira(mae,face_mae,rm){return None;}
        let d=crate::medidas::DistanciaEntreVoxels::medir(mae,centro)?.quadrado_pm2();
        if !esferas_disjuntas_certificadas(mae,rm,centro,rs,300_000).ok()?||!esfera_inteira(mae,doadora,rm-rs){return None;}
        let _=d;
        let face=crate::adam::pcrt::dispersao::FaceMaterial::nova(face_mae,raiz).ok()?;
        if esfera_inteira(doadora,face.corpo,rs){return None;} // o débito não corta a face de saída
        Some(Self{mae,rm,centro,rs,raiz,doadora})
    }
    /// A translação conserva cada camada L1 do débito. Se a
    /// primeira matéria removida não tem face exterior original,
    /// a regra criaria um vazio interno. Não autorizar nem
    /// presumir que uma cavidade é redução de volume superficial.
    pub(super) fn raiz_debito(&self)->Option<Voxel>{
        let d=delta(self.centro,self.raiz);
        self.doadora.deslocar(i64::try_from(d[0]).ok()?,i64::try_from(d[1]).ok()?,i64::try_from(d[2]).ok()?)
    }
    pub(super) fn debito_aberto(&self)->Option<(Voxel,Voxel)>{
        let p=self.raiz_debito()?;
        if !self.debito(p,0)||!esfera_inteira(self.mae,p,self.rm){return None;}
        for d in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
            let q=p.deslocar(d[0],d[1],d[2])?;
            if !esfera_inteira(self.mae,q,self.rm){return Some((p,q));}
        }None
    }
    fn ocupa_filha(&self,p:Voxel,passo:u128)->bool{
        esfera_inteira(self.centro,p,self.rs)&&crate::medidas::DistanciaEntreVoxels::medir(self.raiz,p).is_some_and(|d|d.ortogonal_pm()<=passo)
    }
    fn debito(&self,p:Voxel,passo:u128)->bool{
        if !esfera_inteira(self.doadora,p,self.rs){return false;}
        let d=delta(self.doadora,p);
        let q=(||self.centro.deslocar(i64::try_from(d[0]).ok()?,i64::try_from(d[1]).ok()?,i64::try_from(d[2]).ok()?))();
        q.is_some_and(|q|self.ocupa_filha(q,passo))
    }
    pub(crate) fn propriedade(&self,p:Voxel,passo:u128)->PropriedadeSemente{
        if self.ocupa_filha(p,passo){PropriedadeSemente::Semente}
        else if esfera_inteira(self.mae,p,self.rm)&&!self.debito(p,passo){PropriedadeSemente::Materna}
        else{PropriedadeSemente::Exterior}
    }
}
/// Testemunho local de contato inicial na diadema diagonal.
/// Não escolher posição aleatória nem afirmar inexistência
/// se a vizinhança não produzir testemunho. Dois corpos
/// inteiros disjuntos por distância estrita; face vizinha
/// comprova contato geométrico na grade.
pub(crate) fn testemunhar_face_broto(mae:Voxel,rm:u64,centro:Voxel,rs:u64)->Option<(Voxel,Voxel)>{
    if rs==0||rs>=rm||rm>RS as u64{return None;}
    let d=delta(mae,centro);if d.iter().any(|x|x.abs()>i128::from(rm+rs+2)){return None;}
    if dot(d,d)<=i128::from(rm+rs).pow(2){return None;}
    let a=coords(mae);
    let q=std::array::from_fn::<_,3,_>(|k|a[k]+(d[k]*i128::from(rm)).div_euclid(i128::from(rm+rs)));
    for x in -8i128..=8{for y in -8i128..=8{for z in -8i128..=8{
        let p=Voxel::novo(i64::try_from(q[0]+x).ok()?,i64::try_from(q[1]+y).ok()?,i64::try_from(q[2]+z).ok()?);
        if !esfera_inteira(mae,p,rm){continue;}
        for dir in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
            if let Some(v)=p.deslocar(dir[0],dir[1],dir[2]){if esfera_inteira(centro,v,rs){return Some((p,v));}}
        }
    }}}
    None
}


/// S460: em centros coplanares com dois eixos ativos, qualquer
/// interseção 3D projeta em z=0 sem aumentar distâncias.
/// Coordenadas t=x+y, d=x-y (mesma paridade) dão intervalos
/// inteiros exatos. Na tangência, poucas camadas t precisam
/// ser visitadas; não confundir orçamento de caixas com vazio.
fn intersecao_planar_diagonal(a:Voxel,ra:u64,b:Voxel,rb:u64,max:u64)->Option<(Option<Voxel>,bool)>{
    let dd=delta(a,b);
    let ix=dd.iter().enumerate().filter(|(_,x)|**x!=0).map(|(i,_)|i).collect::<Vec<_>>();
    if ix.len()!=2{return None;}
    let (i,j)=(ix[0],ix[1]);let (p,q)=(dd[i].abs(),dd[j].abs());
    let (r,s)=(i128::from(ra),i128::from(rb));
    let (r2,s2)=(2*r*r,2*s*s);let (t0,d0)=(p+q,p-q);
    let raiz=|n:i128|{let k=crate::medidas::raiz_inteira_teto(n as u128) as i128;if k*k>n{k-1}else{k}};
    let (rt,st)=(raiz(r2),raiz(s2));
    let (lo,hi)=((-rt).max(t0-st),rt.min(t0+st));
    if lo>hi{return Some((None,false));}
    if hi-lo+1>i128::from(max){return None;}
    for t in lo..=hi{
        let u=raiz(r2-t*t);let w=raiz(s2-(t-t0)*(t-t0));
        let mut l=(-u).max(d0-w);let h=u.min(d0+w);
        if (l-t).rem_euclid(2)!=0{l+=1;}
        if l>h{continue;}
        let mut x=[0i64;3];x[i]=i64::try_from((t+l)/2*dd[i].signum()).ok()?;
        x[j]=i64::try_from((t-l)/2*dd[j].signum()).ok()?;
        let v=a.deslocar(x[0],x[1],x[2])?;
        if esfera_inteira(a,v,ra)&&esfera_inteira(b,v,rb){return Some((Some(v),false));}
        return None;
    }
    Some((None,false))
}
/// S789: projeções inteiras de duas esferas nominais em planos
/// perpendiculares à menor componente da separação. Se um
/// testemunho está fora do intervalo dos centros nesse eixo,
/// projetá-lo ao extremo diminui ambas distâncias. A lente
/// racional limita a faixa de planos e a soma t dos outros
/// eixos. Cada t requer uma diferença d com paridade correta.
/// Não inferir propriedade materna a partir da esfera nominal.
#[cfg(test)]
fn intersecao_fatias_s789(a:Voxel,ra:u64,b:Voxel,rb:u64,max:u64)->Result<(Option<Voxel>,bool),ErroVolume>{
    if ra==0||rb==0||ra>RS as u64||rb>RS as u64{return Err(ErroVolume::Limite);}
    let d=delta(a,b);let r=i128::from(ra);let s=i128::from(rb);let den=r+s;
    if d.iter().any(|x|x.abs()>den)||dot(d,d)>den*den{return Ok((None,false));}
    let lim=r*s*(den*den-dot(d,d));
    let k=(0..3).min_by_key(|&i|d[i].abs()).unwrap();
    let e=(0..3).filter(|&i|i!=k).collect::<Vec<_>>();let (i,j)=(e[0],e[1]);
    let (p,q,c)=(d[i].abs(),d[j].abs(),d[k].abs());
    let sinal=|x:i128|if x<0{-1}else{1};
    let raiz=|n:i128|{let a=crate::medidas::raiz_inteira_teto(n as u128) as i128;if a*a>n{a-1}else{a}};
    let ceil=|n:i128|-(-n).div_euclid(den);
    let z0=raiz(lim);
    let lo=0.max(ceil(r*c-z0));let hi=c.min((r*c+z0).div_euclid(den));
    let mut vistos=0u64;let (t0,d0)=(p+q,p-q);
    for z in lo..=hi{
        if vistos>=max{return Ok((None,true));}vistos+=1;
        let r2=2*(r*r-z*z);let s2=2*(s*s-(z-c)*(z-c));
        if r2<0||s2<0{continue;}
        let (rt,st)=(raiz(r2),raiz(s2));
        let res=lim-(den*z-r*c).pow(2);if res<0{continue;}
        let lt=raiz(2*res);
        let tl=(-rt).max(t0-st).max(ceil(r*t0-lt));
        let th=rt.min(t0+st).min((r*t0+lt).div_euclid(den));
        for t in tl..=th{
            if vistos>=max{return Ok((None,true));}vistos+=1;
            let (u,w)=(raiz(r2-t*t),raiz(s2-(t-t0)*(t-t0)));
            let mut l=(-u).max(d0-w);let h=u.min(d0+w);
            if (l-t).rem_euclid(2)!=0{l+=1;}
            if l>h{continue;}
            let mut xyz=[0i64;3];
            xyz[k]=i64::try_from(z*sinal(d[k])).map_err(|_|ErroVolume::Limite)?;
            xyz[i]=i64::try_from((t+l)/2*sinal(d[i])).map_err(|_|ErroVolume::Limite)?;
            xyz[j]=i64::try_from((t-l)/2*sinal(d[j])).map_err(|_|ErroVolume::Limite)?;
            let v=a.deslocar(xyz[0],xyz[1],xyz[2]).ok_or(ErroVolume::Limite)?;
            if !esfera_inteira(a,v,ra)||!esfera_inteira(b,v,rb){return Err(ErroVolume::Limite);}
            return Ok((Some(v),false));
        }
    }
    Ok((None,false))
}
#[test]
fn s789_fatias_contra_oraculo(){
    let a=Voxel::novo(11,-17,23);let mut casos=0u64;
    for ra in 1..=5u64{for rb in 1..=5u64{for x in -7..=7i64{for y in -7..=7i64{for z in -7..=7i64{
        let b=a.deslocar(x,y,z).unwrap();let r=ra as i64;let mut existe=false;
        for i in -r..=r{for j in -r..=r{for k in -r..=r{
            let p=a.deslocar(i,j,k).unwrap();
            existe|=esfera_inteira(a,p,ra)&&esfera_inteira(b,p,rb);
        }}}
        let(w,pendente)=intersecao_fatias_s789(a,ra,b,rb,300000).unwrap();
        assert!(!pendente);assert_eq!(w.is_some(),existe,"{ra} {rb} {b:?}");
        if let Some(p)=w{assert!(esfera_inteira(a,p,ra)&&esfera_inteira(b,p,rb));}
        casos+=1;
    }}}}}
    assert_eq!(casos,25*15u64.pow(3));
    println!("S789 {casos} geometrias inteiras contra enumeração independente");
}
/// S790: oráculo sem poda da lente. Para cada coordenada
/// inteira do intervalo no eixo menor, examina TODO intervalo
/// t admitido pelas duas projeções e a paridade do outro eixo.
/// Empregado só na auditoria dos casos reais do S789.
#[cfg(test)]
fn intersecao_fatias_s790_sem_lente(a:Voxel,ra:u64,b:Voxel,rb:u64,max:u64)->Result<(Option<Voxel>,bool),ErroVolume>{
    if ra==0||rb==0||ra>RS as u64||rb>RS as u64{return Err(ErroVolume::Limite);}
    let d=delta(a,b);let(r,s)=(i128::from(ra),i128::from(rb));let den=r+s;
    if d.iter().any(|v|v.abs()>den)||dot(d,d)>den*den{return Ok((None,false));}
    let k=(0..3).min_by_key(|&i|d[i].abs()).unwrap();
    let e=(0..3).filter(|&i|i!=k).collect::<Vec<_>>();let(i,j)=(e[0],e[1]);
    let(p,q,c)=(d[i].abs(),d[j].abs(),d[k].abs());
    let (t0,d0)=(p+q,p-q);
    let raiz=|n:i128|{let a=crate::medidas::raiz_inteira_teto(n as u128) as i128;if a*a>n{a-1}else{a}};
    let sg=|x:i128|if x<0{-1}else{1};
    let mut vistos=0u64;
    for z in 0..=c{
        if vistos>=max{return Ok((None,true));}vistos+=1;
        let(r2,s2)=(2*(r*r-z*z),2*(s*s-(z-c).pow(2)));
        if r2<0||s2<0{continue;}
        let (rt,st)=(raiz(r2),raiz(s2));
        for t in (-rt).max(t0-st)..=rt.min(t0+st){
            if vistos>=max{return Ok((None,true));}vistos+=1;
            let (u,w)=(raiz(r2-t*t),raiz(s2-(t-t0).pow(2)));
            let mut l=(-u).max(d0-w);let h=u.min(d0+w);
            if (l-t).rem_euclid(2)!=0{l+=1;}
            if l>h{continue;}
            let mut xyz=[0i64;3];
            xyz[k]=i64::try_from(z*sg(d[k])).map_err(|_|ErroVolume::Limite)?;
            xyz[i]=i64::try_from((t+l)/2*sg(d[i])).map_err(|_|ErroVolume::Limite)?;
            xyz[j]=i64::try_from((t-l)/2*sg(d[j])).map_err(|_|ErroVolume::Limite)?;
            let v=a.deslocar(xyz[0],xyz[1],xyz[2]).ok_or(ErroVolume::Limite)?;
            if !esfera_inteira(a,v,ra)||!esfera_inteira(b,v,rb){return Err(ErroVolume::Limite);}
            return Ok((Some(v),false));
        }
    }
    Ok((None,false))
}
fn intersecao_duas_esferas(a:Voxel,ra:u64,b:Voxel,rb:u64,max:u64)->Result<(Option<Voxel>,bool),ErroVolume>{
    if ra==0||rb==0||ra>RS as u64||rb>RS as u64{return Err(ErroVolume::Limite);}
    let d=delta(a,b);let total=i128::from(ra+rb);
    if d.iter().any(|x|x.abs()>total)||dot(d,d)>total*total{return Ok((None,false));}
    if let Some(r)=intersecao_planar_diagonal(a,ra,b,rb,max){return Ok(r);}
    // S792: antes de buscar testemunho na lente 3D,tentar
    // uma prova de DISJUNÇÃO por fatias no caso quase plano.
    // Só retornar cedo ausência exata de todo voxel; um
    // possível testemunho conserva seleção antiga.
    #[cfg(test)]
    if std::env::var_os("V21_S792_FATIAS_PREVIA").is_some()&&d.iter().all(|&v|v!=0)&&d.iter().map(|v|v.abs()).min().is_some_and(|v|v<=4096){
        let pre=intersecao_fatias_s789(a,ra,b,rb,max)?;
        if pre==(None,false){
            if std::env::var_os("V21_S790_ORACULO_REAL").is_some(){
                let o=intersecao_fatias_s790_sem_lente(a,ra,b,rb,10_000_000)?;
                assert_eq!(o,(None,false),"S792 prova prévia de disjunção divergente");
            }
            return Ok(pre);
        }
    }
    let ac=coords(a);let m=std::array::from_fn::<_,3,_>(|i|ac[i]+d[i]*i128::from(ra)/total);
    for p in vizinhanca(m){
        if esfera_inteira(a,p,ra)&&esfera_inteira(b,p,rb){return Ok((Some(p),false));}
    }
    let lente=LenteDiscreta::nova(a,b,i128::from(ra),i128::from(rb));
    let out=refino_intersecao(b,a,i128::from(ra),i128::from(rb),
        |l,h|caixa_fora_uint(a,l,h,i128::from(ra))||lente.as_ref().is_some_and(|v|v.fora(l,h)),
        |p|Ok(if esfera_inteira(a,p,ra){OcupacaoCandidata::Dentro}else{OcupacaoCandidata::Fora}),max)?;
    #[cfg(test)]
    if out==(None,true)&&std::env::var_os("V21_S789_FATIAS").is_some(){
        let novo=intersecao_fatias_s789(a,ra,b,rb,max)?;
        if std::env::var_os("V21_S790_ORACULO_REAL").is_some(){
            let oraculo=intersecao_fatias_s790_sem_lente(a,ra,b,rb,10_000_000)?;
            assert!(!novo.1&&!oraculo.1,"S790 oráculo ou candidato pendente");
            assert_eq!(novo.0.is_some(),oraculo.0.is_some(),"S790 poda da lente divergente");
            println!("S790 geometria real conferida sem poda: {a:?} r{ra} / {b:?} r{rb} -> {oraculo:?}");
        }
        println!("S789 nominal pendente: {a:?} r{ra} / {b:?} r{rb} -> {novo:?}");
        return Ok(novo);
    }
    Ok(out)
}
fn esferas_disjuntas_certificadas(a:Voxel,ra:u64,b:Voxel,rb:u64,max:u64)->Result<bool,ErroVolume>{
    let(w,inc)=intersecao_duas_esferas(a,ra,b,rb,max)?;Ok(w.is_none()&&!inc)
}
/// S457: em 1pm uma aproximação contínua pode não compartilhar
/// nenhum voxel. Provar disjunção discreta primeiro. Para cada
/// normal axial, a interseção da esfera filha transladada por
/// -normal com a esfera mãe é uma testemunha da face contato.
/// Se houver pendência e nenhum testemunho, não emitir prova.
pub(crate) fn testemunhar_face_broto_refinada(mae:Voxel,rm:u64,centro:Voxel,rs:u64,max:u64)
    ->Result<Option<(Voxel,Voxel)>,ErroVolume>{
    if !esferas_disjuntas_certificadas(mae,rm,centro,rs,max)?{return Ok(None);}
    for dir in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
        let b=centro.deslocar(-dir[0],-dir[1],-dir[2]).ok_or(ErroVolume::Limite)?;
        let(w,_)=intersecao_duas_esferas(mae,rm,b,rs,max)?;
        if let Some(p)=w{
            let q=p.deslocar(dir[0],dir[1],dir[2]).ok_or(ErroVolume::Limite)?;
            if esfera_inteira(mae,p,rm)&&esfera_inteira(centro,q,rs)&&!esfera_inteira(mae,q,rm)&&!esfera_inteira(centro,p,rs){
                return Ok(Some((p,q)));
            }else{return Err(ErroVolume::Limite);}
        }
    }
    Ok(None)
}


/// S470: a primeira face externa da filha deve corresponder
/// a uma primeira retirada na superfície materna oposta.
/// Examina o conjunto inteiro de testemunhos coplanares na
/// faixa de tangência (paridade t,d), não só o primeiro
/// testemunho S460. Cada doador continua inteiramente interno;
/// nenhuma tolerância de contato nem buraco interno inicial.
/// Ainda candidato de débito geográfico, não fluxo material.
pub(super) fn broto_diagonal_debito_aberto(mae:Voxel,s:[i64;3],max:u64)->Option<(Voxel,Voxel,Voxel,Voxel,Voxel)>{
    let eixos=s.iter().enumerate().filter(|(_,x)|**x!=0).map(|(i,_)|i).collect::<Vec<_>>();
    if eixos.len()!=2||s.iter().any(|&x|!(-1..=1).contains(&x)){return None;}
    let(i,j)=(eixos[0],eixos[1]);let rm=4_000_000u64;let rs=500_000u64;
    let raiz=|n:i128|{let k=crate::medidas::raiz_inteira_teto(n as u128) as i128;if k*k>n{k-1}else{k}};
    let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
    let mut visitados=0;
    for(u,w)in[(0,0),(-1,0),(0,-1),(1,-1),(-1,1),(-1,-1)]{
        let mut p=s.map(|x|x*k);p[i]+=s[i]*u;p[j]+=s[j]*w;
        let centro=mae.deslocar(p[0],p[1],p[2])?;
        if !esferas_disjuntas_certificadas(mae,rm,centro,rs,300000).ok()?{continue;}
        for eixo in [i,j]{
            // Reduzir centro da filha em um quantum ao longo
            // da normal externa, para obter a face de contato.
            let mut q=p;q[eixo]-=s[eixo];
            let (a,b)=(i128::from(q[i]*s[i]),i128::from(q[j]*s[j]));
            let(t0,d0)=(a+b,a-b);
            let(r2,s2)=(2*i128::from(rm).pow(2),2*i128::from(rs).pow(2));
            let(lo,hi)=((-raiz(r2)).max(t0-raiz(s2)),raiz(r2).min(t0+raiz(s2)));
            for t in lo..=hi{
                let h=raiz(r2-t*t);let g=raiz(s2-(t-t0)*(t-t0));
                let mut d=(-h).max(d0-g);let fim=h.min(d0+g);if (d-t).rem_euclid(2)!=0{d+=1;}
                while d<=fim{
                    visitados+=1;if visitados>max{return None;}
                    let mut xyz=[0i64;3];xyz[i]=i64::try_from((t+d)/2).ok()?*s[i];xyz[j]=i64::try_from((t-d)/2).ok()?*s[j];d+=2;
                    let face=mae.deslocar(xyz[0],xyz[1],xyz[2])?;xyz[eixo]+=s[eixo];
                    let r=mae.deslocar(xyz[0],xyz[1],xyz[2])?;
                    if !esfera_inteira(mae,face,rm)||!esfera_inteira(centro,r,rs)||esfera_inteira(mae,r,rm){continue;}
                    let off=delta(centro,r);
                    for (du,dw) in [(0,0),(1,0),(0,1),(1,-1),(-1,1),(0,-1),(-1,0)]{
                        let mut dd=s.map(|x|-2_474_873*x);dd[i]-=s[i]*du;dd[j]-=s[j]*dw;
                        let doadora=mae.deslocar(dd[0],dd[1],dd[2])?;
                        if !esfera_inteira(mae,doadora,rm-rs){continue;}
                        let deb=doadora.deslocar(i64::try_from(off[0]).ok()?,i64::try_from(off[1]).ok()?,i64::try_from(off[2]).ok()?)?;
                        if !esfera_inteira(doadora,deb,rs)||!esfera_inteira(mae,deb,rm){continue;}
                        let Some(ext)=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]].into_iter().filter_map(|d|deb.deslocar(d[0],d[1],d[2])).find(|&e|!esfera_inteira(mae,e,rm))else{continue;};
                        let b=BrotoCapasCandidato::nova(mae,rm,centro,rs,r,face,doadora)?;
                        if b.debito_aberto()==Some((deb,ext)){return Some((centro,face,r,doadora,deb));}
                    }
                }
            }
        }
    }
    None
}


/// S472: relógio de camadas do broto. A L1 máxima numa
/// esfera discreta é a maior soma assinada de 3 coordenadas
/// cuja distribuição equilibrada cabe no raio, somada à
/// distância L1 centro-raiz. Sem estimar por volume contínuo.
/// A primeira camada ocupa no primeiro quantum correspondente
/// e a última precisamente em 120s; antes da primeira, nada
/// nasce. É um relógio CANDIDATO de formação, não liberação
/// automática de matéria, migração ou desprendimento.
fn max_l1_esfera(r:u64)->Option<u128>{
    let r=u128::from(r);let r2=r.checked_mul(r)?;let n=r2.checked_mul(3)?;
    let k=crate::medidas::raiz_inteira_teto(n);let mut t=if k.checked_mul(k)?>n{k-1}else{k};
    loop{
        let q=t/3;let m=t%3;
        if (3-m)*q*q+m*(q+1)*(q+1)<=r2{return Some(t);}
        t=t.checked_sub(1)?;
    }
}
pub(super) struct RelogioBrotoCandidato{inicio:crate::Instante,camadas:u128}
impl RelogioBrotoCandidato{
    pub(super) fn novo(inicio:crate::Instante,centro:Voxel,raiz:Voxel,r:u64)->Option<Self>{
        if r==0||r>500_000||!esfera_inteira(centro,raiz,r){return None;}
        let d=crate::medidas::DistanciaEntreVoxels::medir(centro,raiz)?.ortogonal_pm();
        let camadas=max_l1_esfera(r)?.checked_add(d)?.checked_add(1)?;
        inicio.somar(super::parametros::UINT_FORMACAO_BROTO)?;
        Some(Self{inicio,camadas})
    }
    pub(super) fn fim(&self)->crate::Instante{self.inicio.somar(super::parametros::UINT_FORMACAO_BROTO).unwrap()}
    pub(super) fn chegada_camada(&self,k:u128)->Option<crate::Instante>{
        if k>=self.camadas{return None;}let dt=super::parametros::UINT_FORMACAO_BROTO.femtossegundos();
        let n=(k+1).checked_mul(dt)?;let q=n/self.camadas+u128::from(n%self.camadas!=0);
        self.inicio.somar(crate::Duracao::de_femtossegundos(q))
    }
    pub(super) fn passo_em(&self,t:crate::Instante)->Option<u128>{
        let dt=super::parametros::UINT_FORMACAO_BROTO.femtossegundos();
        let e=t.femtossegundos().checked_sub(self.inicio.femtossegundos())?.min(dt);
        (e.checked_mul(self.camadas)?/dt).checked_sub(1)
    }
}


/// S473: retirar na superfície da mãe, por coluna, a
/// MESMA quantidade de voxels que a camada da filha ocupa.
/// A mãe não perde uma esfera interna. Cada coluna afetada
/// conserva o intervalo do centro x=0 para o lado oposto.
/// Isto é uma hipótese de deformação/ocupação, não trajetória
/// microscópica das partículas nem autorização de revezamento.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct BrotoRetiradaSuperficial{
    mae:Voxel,rm:i128,centro:Voxel,rs:i128,raiz:Voxel,face:Voxel,eixo:usize,sg:i128,doador:Voxel,
}
impl BrotoRetiradaSuperficial{
    fn proj(&self,p:Voxel)->[i128;3]{let a=delta(self.mae,p);[a[self.eixo]*self.sg,a[(self.eixo+1)%3],a[(self.eixo+2)%3]]}
    fn raiz_i(n:i128)->i128{let k=crate::medidas::raiz_inteira_teto(n as u128)as i128;if k*k>n{k-1}else{k}}
    pub(super) fn nova(mae:Voxel,rm:u64,centro:Voxel,rs:u64,raiz:Voxel,face:Voxel,doador:Voxel,eixo:usize)->Option<Self>{
        if eixo>=3||rs==0||rs>=rm||rm>RS as u64||!esfera_inteira(mae,face,rm)||!esfera_inteira(centro,raiz,rs)||!esferas_disjuntas_certificadas(mae,rm,centro,rs,300000).ok()?{return None;}
        crate::adam::pcrt::dispersao::FaceMaterial::nova(face,raiz).ok()?;
        let sg=delta(mae,centro)[eixo].signum();if sg==0{return None;}
        let s=Self{mae,rm:i128::from(rm),centro,rs:i128::from(rs),raiz,face,eixo,sg,doador};
        let d=s.proj(doador);
        // Para toda coluna do quadrado transversal da semente
        // há pelo menos 2r+1 voxels no semieixo antes de x=0.
        // Nenhuma camada pode retirar mais que isso.
        let a=s.rm*s.rm-(d[1].abs()+s.rs).pow(2)-(d[2].abs()+s.rs).pow(2);
        if a<0||Self::raiz_i(a)<2*s.rs+1{return None;}
        // Região de retirada fica no semiespaço oposto;
        // verificar a face inicial não pertence a ele.
        if s.proj(face)[0]<0{return None;}
        Some(s)
    }
    fn mundo(&self,p:[i128;3])->Option<Voxel>{
        let mut d=[0i64;3];d[self.eixo]=i64::try_from(p[0]*self.sg).ok()?;d[(self.eixo+1)%3]=i64::try_from(p[1]).ok()?;d[(self.eixo+2)%3]=i64::try_from(p[2]).ok()?;self.mae.deslocar(d[0],d[1],d[2])
    }
    /// S697: caixas das alterações possíveis sobre a matéria
    /// nominal, não a caixa de todo o soma. Inclui também a face
    /// materna que sustenta a raiz. Servem somente para PROVA
    /// prospectiva de dois brotos na mesma mãe; ainda não
    /// modificam cadastro, consulta ou os relógios.
    fn caixas_mutacao_e_apoio(&self)->Option<[crate::espaco::influencia::Caixa;3]>{
        use crate::espaco::influencia::Caixa;
        let d=self.proj(self.doador);
        let (yl,yh,zl,zh)=(d[1]-self.rs,d[1]+self.rs,d[2]-self.rs,d[2]+self.rs);
        let minabs=|a:i128,b:i128|if a<=0&&b>=0{0}else{a.abs().min(b.abs())};
        let a=self.rm*self.rm-minabs(yl,yh).pow(2)-minabs(zl,zh).pow(2);
        let b=self.rm*self.rm-yl.abs().max(yh.abs()).pow(2)-zl.abs().max(zh.abs()).pow(2);
        if a<0||b<0{return None;}
        let (xl,xh)=(-Self::raiz_i(a),-Self::raiz_i(b)+2*self.rs);
        if xl>xh||xh>=0{return None;}
        let l=self.mundo([xl,yl,zl])?;let h=self.mundo([xh,yh,zh])?;
        let debito=Caixa::nova(Voxel::novo(l.x.min(h.x),l.y.min(h.y),l.z.min(h.z)),Voxel::novo(l.x.max(h.x),l.y.max(h.y),l.z.max(h.z))).ok()?;
        let semente=Caixa::ponto(self.centro).expandir(u128::try_from(self.rs).ok()?).ok()?;
        Some([debito,semente,Caixa::ponto(self.face)])
    }
    /// Crivo conservador da retirada COMPLETA, portanto também
    /// de toda retirada parcial. O retângulo transversal pode
    /// conter colunas vazias; subdividir não muda matéria.
    /// A esfera auxiliar contém o bloco de x,y,z de todos os
    /// voxels a retirar. Falha/orçamento não significa colisão.
    pub(super) fn certificar_trilhos(&self,f:&FormaUstr,max_blocos:u64,max_malha:u64)->Result<(bool,u64),ErroVolume>{
        if f.centro()!=self.mae{return Err(ErroVolume::Limite);}
        let d=self.proj(self.doador);
        let mut fila=vec![(d[1]-self.rs,d[1]+self.rs,d[2]-self.rs,d[2]+self.rs)];let mut n=0u64;
        let minabs=|a:i128,b:i128|if a<=0&&b>=0{0}else{a.abs().min(b.abs())};
        while let Some((yl,yh,zl,zh))=fila.pop(){
            if n>=max_blocos{return Ok((false,n));}n+=1;
            let y0=minabs(yl-d[1],yh-d[1]);let z0=minabs(zl-d[2],zh-d[2]);
            let h2=self.rs*self.rs-y0*y0-z0*z0;
            if h2<0{continue;}let len=2*Self::raiz_i(h2)+1;
            let hmax=Self::raiz_i(self.rm*self.rm-minabs(yl,yh).pow(2)-minabs(zl,zh).pow(2));
            let hmin=Self::raiz_i(self.rm*self.rm-yl.abs().max(yh.abs()).pow(2)-zl.abs().max(zh.abs()).pow(2));
            let (xl,xh)=(-hmax,-hmin+len-1);
            let mid=[xl+(xh-xl)/2,yl+(yh-yl)/2,zl+(zh-zl)/2];
            let c=self.mundo(mid).ok_or(ErroVolume::Limite)?;
            let r2=[(xl,xh),(yl,yh),(zl,zh)].into_iter().enumerate().map(|(i,(a,b))|((mid[i]-a).abs().max((b-mid[i]).abs())as u128).pow(2)).sum::<u128>();
            let r=u64::try_from(crate::medidas::raiz_inteira_teto(r2)).map_err(|_|ErroVolume::Limite)?.max(1);
            if esfera_livre_trilhos_maternos(f,c,r,max_malha)?{continue;}
            if yl==yh&&zl==zh{return Ok((false,n));}
            if yh-yl>=zh-zl{let m=yl+(yh-yl)/2;fila.push((yl,m,zl,zh));fila.push((m+1,yh,zl,zh));}
            else{let m=zl+(zh-zl)/2;fila.push((yl,yh,zl,m));fila.push((yl,yh,m+1,zh));}
        }Ok((true,n))
    }
    /// S609: retirada completa (superconjunto de toda camada)
    /// não cruza a cadeia-testemunho do trilho dentro do soma.
    /// A cadeia de S115 primeiro remove passos de sinal oposto;
    /// depois permanece a <2pm da reta corrigida. A reta original
    /// expandida por (opp+2) por eixo contém ambas as etapas.
    /// Uma interseção de caixas é só indeterminação, nunca colisão.
    #[cfg(feature="certificacao-numerica")]
    fn certificar_debito_fora_trilho(&self,terminal:Voxel,opp:u128,max_blocos:u64)->Option<(bool,u64)>{
        let d=self.proj(self.doador);let z=self.proj(terminal);let margem=i128::try_from(opp.checked_add(2)?).ok()?;
        let minabs=|a:i128,b:i128|if a<=0&&b>=0{0}else{a.abs().min(b.abs())};
        // Interseção de segmento [0,z] com caixa dilatada, por
        // recorte racional exato. Denominadores positivos.
        let cruza=|l:[i128;3],h:[i128;3]|->bool{
            let mut lo=(0i128,1i128);let mut hi=(1i128,1i128);
            let menor=|x:(i128,i128),y:(i128,i128)|x.0*y.1<y.0*x.1;
            for i in 0..3{
                let a=l[i]-margem;let b=h[i]+margem;let v=z[i];
                if v==0{if a>0||b<0{return false;}continue;}
                let (x,y)=if v>0{((a,v),(b,v))}else{((-b,-v),(-a,-v))};
                if menor(lo,x){lo=x;}if menor(y,hi){hi=y;}
                if menor(hi,lo){return false;}
            }true
        };
        let mut fila=vec![(d[1]-self.rs,d[1]+self.rs,d[2]-self.rs,d[2]+self.rs)];let mut n=0u64;
        while let Some((yl,yh,zl,zh))=fila.pop(){
            if n>=max_blocos{return Some((false,n));}n+=1;
            let h2=self.rs*self.rs-minabs(yl-d[1],yh-d[1]).pow(2)-minabs(zl-d[2],zh-d[2]).pow(2);
            if h2<0{continue;}let len=2*Self::raiz_i(h2)+1;
            let a=self.rm*self.rm-minabs(yl,yh).pow(2)-minabs(zl,zh).pow(2);
            let b=self.rm*self.rm-yl.abs().max(yh.abs()).pow(2)-zl.abs().max(zh.abs()).pow(2);
            if a<0||b<0{return None;}let (xl,xh)=(-Self::raiz_i(a),-Self::raiz_i(b)+len-1);
            if !cruza([xl,yl,zl],[xh,yh,zh]){continue;}
            if yl==yh&&zl==zh{return Some((false,n));}
            if yh-yl>=zh-zl{let m=yl+(yh-yl)/2;fila.push((yl,m,zl,zh));fila.push((m+1,yh,zl,zh));}
            else{let m=zl+(zh-zl)/2;fila.push((yl,yh,zl,m));fila.push((yl,yh,m+1,zh));}
        }
        Some((true,n))
    }
    fn conta_coluna_filha(&self,y:i128,z:i128,passo:u128)->i128{
        let c=self.proj(self.centro);let r=self.proj(self.raiz);
        let h=self.rs*self.rs-(y-c[1]).pow(2)-(z-c[2]).pow(2);
        if h<0{return 0;}
        let p=passo.min(i128::MAX as u128)as i128;
        let Some(k)=p.checked_sub((y-r[1]).abs()).and_then(|p|p.checked_sub((z-r[2]).abs()))else{return 0;};
        if k<0{return 0;}
        let h=Self::raiz_i(h);let lo=(c[0]-h).max(r[0].saturating_sub(k));let hi=(c[0]+h).min(r[0].saturating_add(k));(hi-lo+1).max(0)
    }
    fn propriedade(&self,p:Voxel,passo:Option<u128>)->PropriedadeSemente{
        let [x,y,z]=self.proj(p);let c=self.proj(self.centro);let d=self.proj(self.doador);
        if let Some(k)=passo{
            if esfera_inteira(self.centro,p,self.rs as u64)&&crate::medidas::DistanciaEntreVoxels::medir(self.raiz,p).is_some_and(|d|d.ortogonal_pm()<=k){return PropriedadeSemente::Semente;}
            if x<0&&esfera_inteira(self.mae,p,self.rm as u64){
                let h=Self::raiz_i(self.rm*self.rm-y*y-z*z);
                let n=self.conta_coluna_filha(y-d[1]+c[1],z-d[2]+c[2],k);
                if x< -h+n{return PropriedadeSemente::Exterior;}
            }
        }
        if esfera_inteira(self.mae,p,self.rm as u64){PropriedadeSemente::Materna}else{PropriedadeSemente::Exterior}
    }
}


/// S477: registro geométrico/temporal candidato sem converter
/// o instante dependente de nascimento em ponto arbitrário.
/// Todas as células da filha só crescem; todas as células
/// retiradas da mãe só diminuem na fase do broto. Se as duas
/// extremidades do limite temporal dão mesma propriedade, a
/// propriedade é invariante. Caso contrário, refinar as bases
/// ANTES de qualquer interação com a matéria.
#[cfg_attr(test,derive(Clone))]
pub(super) struct BrotoDependenteCandidato{
    forma:BrotoRetiradaSuperficial,
    camadas:u128,
    inicio:crate::adam::pcrt::intervalo_causal::TempoDependente,
}
impl BrotoDependenteCandidato{
    pub(super) fn novo(forma:BrotoRetiradaSuperficial,inicio:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<Self>{
        let r=RelogioBrotoCandidato::novo(crate::Instante::ZERO,forma.centro,forma.raiz,forma.rs as u64)?;
        Some(Self{forma,camadas:r.camadas,inicio})
    }
    fn passo(&self,e:i128)->Option<u128>{
        if e<0{return None;}
        let dt=super::parametros::UINT_FORMACAO_BROTO.femtossegundos();
        ((e as u128).min(dt).checked_mul(self.camadas)?/dt).checked_sub(1)
    }
    pub(super) fn propriedade_em<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        agora:crate::adam::pcrt::intervalo_causal::TempoDependente,p:Voxel)
        ->Result<Option<PropriedadeSemente>,crate::adam::pcrt::intervalo_causal::ErroIntervalo>{
        let(l,h)=a.diferenca_limites(self.inicio,agora)?;
        let x=self.forma.propriedade(p,self.passo(l));let y=self.forma.propriedade(p,self.passo(h));Ok((x==y).then_some(x))
    }
    pub(super) fn primeira(&self)->Result<crate::adam::pcrt::intervalo_causal::TempoDependente,crate::adam::pcrt::intervalo_causal::ErroIntervalo>{
        let dt=super::parametros::UINT_FORMACAO_BROTO.femtossegundos();
        let q=dt/self.camadas+u128::from(dt%self.camadas!=0);self.inicio.somar(crate::Duracao::de_femtossegundos(q))
    }
    pub(super) fn fim(&self)->Result<crate::adam::pcrt::intervalo_causal::TempoDependente,crate::adam::pcrt::intervalo_causal::ErroIntervalo>{
        self.inicio.somar(super::parametros::UINT_FORMACAO_BROTO)
    }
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
    fn s457_contato_diagonal_por_intersecao_transladada(){
        let o=Voxel::novo(0,0,0);
        let mut pequenos=0;
        for rm in 2i64..=6{for rs in 1i64..rm{for x in rm..=rm+rs+1{for y in -rs-1..=rs+1{
            let c=Voxel::novo(x,y,0);let mut overlap=false;let mut face=false;
            for i in -rm..=rm{for j in -rm..=rm{for k in -rm..=rm{
                let p=Voxel::novo(i,j,k);if !esfera_inteira(o,p,rm as u64){continue;}
                overlap|=esfera_inteira(c,p,rs as u64);
                for d in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
                    face|=esfera_inteira(c,p.deslocar(d[0],d[1],d[2]).unwrap(),rs as u64);
                }
            }}}
            let v=testemunhar_face_broto_refinada(o,rm as u64,c,rs as u64,10000).unwrap();
            assert_eq!(v.is_some(),!overlap&&face);pequenos+=1;
        }}}}
        let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
        let mut result=vec![];
        for x in -1i64..=1{for y in -1i64..=1{for z in -1i64..=1{
            let s=[x,y,z];let a=s.iter().enumerate().filter(|(_,v)|**v!=0).map(|(i,_)|i).collect::<Vec<_>>();
            if a.len()!=2{continue;}
            let mut ok=None;
            for (u,v) in [(0,0),(-1,0),(0,-1),(1,-1),(-1,1),(-1,-1)]{
                let mut pp=s.map(|q|q*k);pp[a[0]]+=s[a[0]]*u;pp[a[1]]+=s[a[1]]*v;
                let p=Voxel::novo(pp[0],pp[1],pp[2]);
                if let Some((f,r))=testemunhar_face_broto_refinada(o,4_000_000,p,500_000,300_000).unwrap(){
                    let d=Voxel::novo(-2_474_873*x,-2_474_873*y,-2_474_873*z);
                    let b=BrotoCapasCandidato::nova(o,4_000_000,p,500_000,r,f,d).unwrap();
                    assert_eq!(b.propriedade(r,0),PropriedadeSemente::Semente);
                    assert_eq!(b.propriedade(f,0),PropriedadeSemente::Materna);
                    ok=Some((p,f,r));break;
                }
            }
            if let Some(q)=ok{result.push(q);}
        }}}
        println!("S457 {pequenos} contatos cotejados por varredura; {}/12 testemunhos diagonais em escala real, candidatos={result:?}; não movimento",result.len());
    }


    #[test]
    fn s477_materia_broto_relogio_dependente(){
        use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
        let o=Voxel::novo(0,0,0);let dt=crate::Duracao::de_femtossegundos;
        let t=crate::Instante::de_femtossegundos;
        let td=|b,a|TempoDependente{base:BaseTemporal(b),atraso:dt(a)};
        let r=Voxel::novo(9,0,0);let f=Voxel::novo(8,0,0);
        let forma=BrotoRetiradaSuperficial::nova(o,8,Voxel::novo(10,0,0),1,r,f,Voxel::novo(-7,0,0),0).unwrap();
        let b=BrotoDependenteCandidato::novo(forma,td(0,0)).unwrap();
        let mut a=AgendaDependente::<u64>::nova();let hi=1_000_000_000_000_000_000u128;
        a.base(BaseTemporal(0),IntervaloInstante::novo(t(10),t(hi)).unwrap()).unwrap();
        let fim=b.fim().unwrap();
        let q=super::super::parametros::UINT_FORMACAO_BROTO.femtossegundos();
        assert_eq!(a.diferenca_limites(td(0,0),fim).unwrap(),(q as i128,q as i128));
        let first=(q+b.camadas-1)/b.camadas;
        let deb=Voxel::novo(-8,0,0);
        for (k,pa,pd) in [(first-1,PropriedadeSemente::Exterior,PropriedadeSemente::Materna),(first,PropriedadeSemente::Semente,PropriedadeSemente::Exterior)]{
            assert_eq!(b.propriedade_em(&a,td(0,k),r).unwrap(),Some(pa));assert_eq!(b.propriedade_em(&a,td(0,k),deb).unwrap(),Some(pd));
        }
        a.base(BaseTemporal(1),IntervaloInstante::novo(t(first+9),t(hi+first+1)).unwrap()).unwrap();
        assert_eq!(b.propriedade_em(&a,td(1,0),r).unwrap(),None);
        assert_eq!(b.propriedade_em(&a,td(1,0),deb).unwrap(),None);
        assert_eq!(b.propriedade_em(&a,td(1,0),o).unwrap(),Some(PropriedadeSemente::Materna));
        assert!(a.correlacionar(BaseTemporal(0),BaseTemporal(1),dt(first)).unwrap());
        assert_eq!(b.propriedade_em(&a,td(1,0),r).unwrap(),Some(PropriedadeSemente::Semente));
        assert_eq!(b.propriedade_em(&a,td(1,0),deb).unwrap(),Some(PropriedadeSemente::Exterior));
        println!("S477 propriedade dependente: simultaneidade pela base e face; refino quando camada pode mudar, sem publicar matéria");
    }
    #[test]
    fn s473_retirada_surface_conserva_conexao(){
        use std::collections::{BTreeSet,VecDeque};
        let o=Voxel::novo(0,0,0);let mut controles=0;
        let conexo=|set:&BTreeSet<(i64,i64,i64)>|{
            let Some(&a)=set.iter().next()else{return true;};let mut seen=BTreeSet::from([a]);let mut q=VecDeque::from([a]);
            while let Some((x,y,z))=q.pop_front(){for(a,b,c)in[(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
                let p=(x+a,y+b,z+c);if set.contains(&p)&&seen.insert(p){q.push_back(p);}
            }}seen.len()==set.len()
        };
        for rs in 1..=4i64{
            let rm=8*rs;let p=Voxel::novo(rm+rs+1,0,0);let f=Voxel::novo(rm,0,0);let r=Voxel::novo(rm+1,0,0);
            for dy in [0,rm/2,-rm/2]{
                let d=Voxel::novo(-rm+rs,dy,0);let b=BrotoRetiradaSuperficial::nova(o,rm as u64,p,rs as u64,r,f,d,0).unwrap();
                for k in 0..=4*rs{
                    let(mut orig,mut m,mut filho)=(0usize,BTreeSet::new(),BTreeSet::new());
                    for x in -rm..=rm+2*rs+1{for y in -rm..=rm{for z in -rm..=rm{
                        let q=Voxel::novo(x,y,z);orig+=usize::from(esfera_inteira(o,q,rm as u64));
                        match b.propriedade(q,Some(k as u128)){PropriedadeSemente::Materna=>{m.insert((x,y,z));},PropriedadeSemente::Semente=>{filho.insert((x,y,z));},_=>{}}
                    }}}
                    assert_eq!(orig,m.len()+filho.len());assert!(m.is_disjoint(&filho)&&conexo(&m)&&conexo(&filho));
                    assert!(m.contains(&(rm,0,0))&&filho.contains(&(rm+1,0,0)));
                    for &(x,y,z) in &m{if x<0{assert!(m.contains(&(x+1,y,z)));}else if x>0{assert!(m.contains(&(x-1,y,z)));}}
                    controles+=1;
                }
            }
        }
        let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
        let p=Voxel::novo(k-1,k,0);let(f,r)=testemunhar_face_broto_refinada(o,4_000_000,p,500_000,300000).unwrap().unwrap();
        let d=Voxel::novo(-2_474_873,-2_474_873,0);
        let b=BrotoRetiradaSuperficial::nova(o,4_000_000,p,500_000,r,f,d,0).unwrap();
        assert_eq!(b.propriedade(r,Some(0)),PropriedadeSemente::Semente);assert_eq!(b.propriedade(f,Some(0)),PropriedadeSemente::Materna);
        assert_eq!(b.propriedade(r,None),PropriedadeSemente::Exterior);
        println!("S473 {controles} controles: retirada sempre da superfície, contagem e conectividade preservadas; candidato não é fluxo real");
    }
    #[test]
    fn s472_relogio_broto_camadas_exatas(){
        let o=Voxel::novo(0,0,0);let mut n=0u64;
        for r in 1..=12i64{
            let mut max=0u128;for x in -r..=r{for y in -r..=r{for z in -r..=r{
                if x*x+y*y+z*z<=r*r{max=max.max((x.abs()+y.abs()+z.abs())as u128);}
            }}}assert_eq!(max_l1_esfera(r as u64),Some(max));
            let root=Voxel::novo(r,0,0);let rel=RelogioBrotoCandidato::novo(crate::Instante::de_femtossegundos(7),o,root,r as u64).unwrap();
            assert_eq!(rel.passo_em(crate::Instante::de_femtossegundos(7)),None);
            for k in 0..rel.camadas{let t=rel.chegada_camada(k).unwrap();assert_eq!(rel.passo_em(t),Some(k));
                let antes=crate::Instante::de_femtossegundos(t.femtossegundos()-1);assert_eq!(rel.passo_em(antes),k.checked_sub(1));n+=1;}
            assert_eq!(rel.chegada_camada(rel.camadas-1),Some(rel.fim()));
        }
        let t=crate::Instante::de_femtossegundos(1u128<<70);
        let r=RelogioBrotoCandidato::novo(t,o,Voxel::novo(500_000,0,0),500_000).unwrap();
        assert_eq!(r.fim().femtossegundos()-t.femtossegundos(),120_000_000_000_000_000);
        assert_eq!(r.passo_em(r.fim()),Some(r.camadas-1));
        assert_eq!(super::super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos(),60_000_000_000_000_000);
        println!("S472 {n} fronteiras de camada conferidas, 120s de formação, 60s recuperação independente; sem matéria publicada");
    }
    #[test]
    fn s470_buscar_face_com_debito_aberto(){
        let o=Voxel::novo(0,0,0);let mut xs=vec![];
        for x in -1..=1{for y in -1..=1{for z in -1..=1{
            let d=[x,y,z];if d.into_iter().filter(|&v|v!=0).count()!=2{continue;}
            if let Some((p,f,r,de,deb))=broto_diagonal_debito_aberto(o,d,100000){
                let b=BrotoCapasCandidato::nova(o,4_000_000,p,500_000,r,f,de).unwrap();
                assert_eq!(b.raiz_debito(),Some(deb));assert!(b.debito_aberto().is_some());
                assert_eq!(b.propriedade(deb,0),PropriedadeSemente::Exterior);
                assert_eq!(b.propriedade(r,0),PropriedadeSemente::Semente);xs.push((d,p,f,r,de,deb));
            }
        }}}
        println!("S470 {}/12 testemunhos de broto e retirada superficial compatíveis, não fluxo: {:?}",xs.len(),xs);
    }
    #[test]
    fn s469_debito_superficial_nao_cavidade(){
        let o=Voxel::novo(0,0,0);
        let mut controles=0;
        for r in 1i64..=5{
            let rm=8*r;let c=Voxel::novo(rm+r+1,0,0);let raiz=Voxel::novo(rm+1,0,0);let face=Voxel::novo(rm,0,0);
            for gap in 0..=2{
                let d=Voxel::novo(-rm+r+gap,0,0);
                let b=BrotoCapasCandidato::nova(o,rm as u64,c,r as u64,raiz,face,d).unwrap();
                assert_eq!(b.debito_aberto().is_some(),gap==0);controles+=1;
            }
        }
        let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
        let mut total=0;let mut abertas=0;
        for x in -1i64..=1{for y in -1i64..=1{for z in -1i64..=1{
            let s=[x,y,z];let a=s.iter().enumerate().filter(|(_,v)|**v!=0).map(|(i,_)|i).collect::<Vec<_>>();
            if a.len()!=2{continue;}
            for (u,v) in [(0,0),(-1,0),(0,-1),(1,-1),(-1,1),(-1,-1)]{
                let mut pp=s.map(|q|q*k);pp[a[0]]+=s[a[0]]*u;pp[a[1]]+=s[a[1]]*v;
                let p=Voxel::novo(pp[0],pp[1],pp[2]);
                if let Some((f,r))=testemunhar_face_broto_refinada(o,4_000_000,p,500_000,300_000).unwrap(){
                    let d=Voxel::novo(-2_474_873*x,-2_474_873*y,-2_474_873*z);
                    let b=BrotoCapasCandidato::nova(o,4_000_000,p,500_000,r,f,d).unwrap();total+=1;
                    if b.debito_aberto().is_some(){abertas+=1;}break;
                }
            }
        }}}
        assert_eq!(total,12);
        println!("S469 {controles} controles superfície/cavidade; {abertas}/{total} débitos iniciais abertos ao exterior; não autoriza fluxo nem prova conectividade materna");
    }
    #[test]
    fn s460_contato_diagonal_por_projecao_exata(){
        let o=Voxel::novo(0,0,0);
        let mut pequenos=0;
        for rm in 2i64..=6{for rs in 1i64..rm{for x in rm..=rm+rs+1{for y in -rs-1..=rs+1{
            let c=Voxel::novo(x,y,0);let mut overlap=false;let mut face=false;
            for i in -rm..=rm{for j in -rm..=rm{for k in -rm..=rm{
                let p=Voxel::novo(i,j,k);if !esfera_inteira(o,p,rm as u64){continue;}
                overlap|=esfera_inteira(c,p,rs as u64);
                for d in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
                    face|=esfera_inteira(c,p.deslocar(d[0],d[1],d[2]).unwrap(),rs as u64);
                }
            }}}
            let v=testemunhar_face_broto_refinada(o,rm as u64,c,rs as u64,10000).unwrap();
            assert_eq!(v.is_some(),!overlap&&face);pequenos+=1;
        }}}}
        let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
        let mut result=vec![];
        for x in -1i64..=1{for y in -1i64..=1{for z in -1i64..=1{
            let s=[x,y,z];let a=s.iter().enumerate().filter(|(_,v)|**v!=0).map(|(i,_)|i).collect::<Vec<_>>();
            if a.len()!=2{continue;}
            let mut ok=None;
            for (u,v) in [(0,0),(-1,0),(0,-1),(1,-1),(-1,1),(-1,-1)]{
                let mut pp=s.map(|q|q*k);pp[a[0]]+=s[a[0]]*u;pp[a[1]]+=s[a[1]]*v;
                let p=Voxel::novo(pp[0],pp[1],pp[2]);
                if let Some((f,r))=testemunhar_face_broto_refinada(o,4_000_000,p,500_000,300_000).unwrap(){
                    let d=Voxel::novo(-2_474_873*x,-2_474_873*y,-2_474_873*z);
                    let b=BrotoCapasCandidato::nova(o,4_000_000,p,500_000,r,f,d).unwrap();
                    assert_eq!(b.propriedade(r,0),PropriedadeSemente::Semente);
                    assert_eq!(b.propriedade(f,0),PropriedadeSemente::Materna);
                    ok=Some((p,f,r));break;
                }
            }
            if let Some(q)=ok{result.push(q);}
        }}}
        assert_eq!(result.len(),12,"tangência por faces deve ser decidida nas diagonais");
        println!("S460 {pequenos} contatos cotejados por varredura; {}/12 testemunhos diagonais em escala real, candidatos={result:?}; não movimento",result.len());
    }

    #[test]
    fn s455_broto_capas_conexo_e_debito_congruente(){
        use std::collections::{BTreeSet,VecDeque};
        let o=Voxel::novo(0,0,0);let mut n=0;let mut falhas_mae=0;let mut caso_falha=None;
        // Controle axial de escalas pequenas com face exata,
        // variar raio, raiz e progresso. O caminho de prova
        // vale também nas diagonais.
        for r in 1i64..=4{let rm=8*r;let c=Voxel::novo(rm+r+1,0,0);
            let d=Voxel::novo(-rm+r,0,0);
            let f=Voxel::novo(rm,0,0);let raiz=Voxel::novo(rm+1,0,0);
            let b=BrotoCapasCandidato::nova(o,rm as u64,c,r as u64,raiz,f,d).unwrap();
            for passo in 0..=4*r as u128{
                let mut mae=BTreeSet::new();let mut filha=BTreeSet::new();let mut original=0u64;
                for x in -rm-1..=rm+2*r+2{for y in -rm-1..=rm+1{for z in -rm-1..=rm+1{
                    let p=Voxel::novo(x,y,z);original+=u64::from(esfera_inteira(o,p,rm as u64));
                    match b.propriedade(p,passo){PropriedadeSemente::Materna=>{mae.insert((x,y,z));},
                        PropriedadeSemente::Semente=>{filha.insert((x,y,z));},_=>{}}
                }}}
                assert_eq!(mae.len() as u64+filha.len() as u64,original);
                assert!(mae.is_disjoint(&filha));
                let conexa=|xs:&BTreeSet<(i64,i64,i64)>,p:(i64,i64,i64)|{
                    let mut visto=BTreeSet::from([p]);let mut fila=VecDeque::from([p]);
                    while let Some((a,b,c))=fila.pop_front(){
                        for(x,y,z)in[(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
                            let q=(a+x,b+y,c+z);if xs.contains(&q)&&visto.insert(q){fila.push_back(q);}
                        }
                    }visto.len()==xs.len()
                };
                assert!(conexa(&filha,(raiz.x,raiz.y,raiz.z)));
                assert!(mae.contains(&(f.x,f.y,f.z))); // ainda em contato
                if !conexa(&mae,(0,0,0)){falhas_mae+=1;if caso_falha.is_none(){caso_falha=Some((rm,r,passo));}}
                n+=1;
            }
        }
        // Contato geométrico na escala real, 12 diagonais.
        // Não exigir sucesso sem prova; registrar testemunhos
        // obtidos e apenas recusar candidato não comprovado.
        let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
        let mut faces=0;
        for x in -1i64..=1{for y in -1i64..=1{for z in -1i64..=1{
            if [x,y,z].into_iter().filter(|&q|q!=0).count()!=2{continue;}
            let c=Voxel::novo(k*x,k*y,k*z);
            if let Some((f,p))=testemunhar_face_broto(o,4_000_000,c,500_000){
                let d=Voxel::novo(-2_474_873*x,-2_474_873*y,-2_474_873*z);
                let b=BrotoCapasCandidato::nova(o,4_000_000,c,500_000,p,f,d).unwrap();
                assert_eq!(b.propriedade(p,0),PropriedadeSemente::Semente);
                assert_eq!(b.propriedade(f,0),PropriedadeSemente::Materna);
                faces+=1;
            }
        }}}
        println!("S455 {n} formas: semente sempre conexa, contagem conservada; mãe desconexa {falhas_mae} testemunho={caso_falha:?}; faces diagonais reais {faces}/12 (geométricas, não execução)");
    }

    #[test]
    fn s453_reforma_externa_conserva_volume_e_investiga_contiguidade(){
        use std::collections::{BTreeSet,VecDeque};
        let conectado=|xs:&BTreeSet<(i64,i64,i64)>|{
            let Some(&o)=xs.iter().next()else{return false;};
            let mut vistos=BTreeSet::from([o]);let mut fila=VecDeque::from([o]);
            while let Some((x,y,z))=fila.pop_front(){
                for(a,b,c)in[(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
                    let p=(x+a,y+b,z+c);if xs.contains(&p)&&vistos.insert(p){fila.push_back(p);}
                }
            }
            vistos.len()==xs.len()
        };
        let(mut revisados,mut desconectados,mut primeiro)=(0u64,0u64,None);
        for rm in 3i64..=9{for rs in 1i64..rm{
            let centro=ColunaReformaCandidata::centro_externo(rm,rs).unwrap();
            let(mut original,mut esfera)=(0u64,0u64);
            for x in -rm..=rm{for y in -rm..=rm{for z in -rm..=rm{
                let q=x*x+y*y+z*z;original+=u64::from(q<=rm*rm);esfera+=u64::from(q<=rs*rs);
            }}}
            for k in 0..=2*rm+2{
                let(mut mae,mut filha)=(BTreeSet::new(),BTreeSet::new());
                let mut finalizada=true;
                for d in -2*rm..=2*rm{for z in -rm..=rm{
                    let c=ColunaReformaCandidata::nova(rm,rs,d,z,k);
                    if let Some(c)=c{finalizada&=c.esferica_coluna();}
                    for t in -rm-1..=centro+rm+1{
                        let p=(t,t+d,z);
                        let prop=c.map_or(if t*t+(t+d)*(t+d)+z*z<=rm*rm{PropriedadeSemente::Materna}else{PropriedadeSemente::Exterior},|c|c.propriedade(t));
                        match prop{
                            PropriedadeSemente::Materna=>{assert!(mae.insert(p));},
                            PropriedadeSemente::Semente=>{assert!(filha.insert(p));},
                            PropriedadeSemente::Exterior=>{}
                        }
                    }
                }}
                assert!(mae.is_disjoint(&filha));assert_eq!(mae.len() as u64+filha.len() as u64,original);assert_eq!(filha.len() as u64,esfera);
                // Sem prometer conectividade pelo volume.
                if !conectado(&filha)||!conectado(&mae){
                    desconectados+=1;if primeiro.is_none(){primeiro=Some((rm,rs,k,conectado(&mae),conectado(&filha)));}
                }
                if finalizada{
                    for &(x,y,z) in &filha{assert!((x-centro).pow(2)+(y-centro).pow(2)+z*z<=rs*rs);}
                    assert!(conectado(&filha)); // esfera discreta
                }
                if k==2*rm+2{assert!(finalizada);}
                revisados+=1;
            }
        }}
        // Cálculo de escala real em inteiros, sem atribuir
        // equivalência automática aos controles pequenos.
        let k=ColunaReformaCandidata::centro_externo(4_000_000,500_000).unwrap();
        assert!(2*i128::from(k).pow(2)>4_500_000i128.pow(2));
        for (d,z) in [(0,0),(707106,0),(0,500000),(424264,400000)]{
            let c=ColunaReformaCandidata::nova(4_000_000,500_000,d,z,1_000_010).unwrap();
            assert!(c.esferica_coluna());assert!(c.filha_lo>c.mae_hi);
        }
        println!("S453 {revisados} formas de reforma externa conservam contagem; conectividade não comprovada em {desconectados} controles pequenos, primeira falha={primeiro:?}; NÃO liberar se houver fragmentação");
    }

    #[test]
    fn s450_extrusao_diagonal_conserva_contagem_e_envolvente(){
        let mut n=0u64;
        for rm in 2i64..=7{for rs in 1i64..rm{for k in 0..=2*rs+1{
            let(mut original,mut mae,mut broto,mut esfera)=(0u64,0u64,0u64,0u64);
            for d in -2*rm..=2*rm{for z in -rm..=rm{
                let col=ColunaDiagonalCandidata::nova(rm,rs,d,z,k);
                let mut mov=std::collections::BTreeSet::new();
                for t in -rm..=rm{
                    let q=t*t+(t+d)*(t+d)+z*z;
                    if q<=rm*rm{original+=1;let a=col.map_or(t,|c|c.mapear(t).unwrap());assert!(mov.insert(a));}
                    esfera+=u64::from(q<=rs*rs);
                }
                for t in -rm-1..=rm+2*rs+2{
                    let q=t*t+(t+d)*(t+d)+z*z;
                    let prop=col.map_or(if q<=rm*rm{PropriedadeSemente::Materna}else{PropriedadeSemente::Exterior},|c|c.propriedade(t));
                    assert_eq!(prop!=PropriedadeSemente::Exterior,mov.contains(&t));
                    mae+=u64::from(prop==PropriedadeSemente::Materna);broto+=u64::from(prop==PropriedadeSemente::Semente);n+=1;
                    if col.is_some()&&prop!=PropriedadeSemente::Exterior{
                        // Distância perpendicular²=(d²+2z²)/2.
                        assert!(d*d+2*z*z<=2*rs*rs);
                        let lim=ColunaDiagonalCandidata::extensao_eixo_max_pm(rm as u64,rs as u64).unwrap() as i64;
                        assert!((2*t+d).pow(2)<=2*lim*lim);
                    }
                }
            }}
            assert_eq!(original,mae+broto);
            assert!(broto<=esfera);
            if k==2*rs+1{assert_eq!(broto,esfera);}
        }}}
        // Escala real: não contar ~10^18 voxels para decidir
        // uma propriedade. Prova geral por coluna, amostras
        // de borda e centro conferidas.
        for (d,z) in [(0,0),(707106,0),(0,500000),(424264,400000)]{
            let c=ColunaDiagonalCandidata::nova(4_000_000,500_000,d,z,1_000_001).unwrap();
            assert_eq!(c.transferidos(),c.capacidade());
            assert_eq!(c.propriedade(c.hi+1),PropriedadeSemente::Semente);
            assert_eq!(c.propriedade(c.lo+c.k-1),PropriedadeSemente::Exterior);
        }
        assert_eq!(ColunaDiagonalCandidata::extensao_eixo_max_pm(4_000_000,500_000),Some(5_000_002));
        println!("S450 {n} voxels cotejados: colunas diagonais conservam volume e limite de cilindro do material deslocado; sem executar deformação");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s448_envolvente_materna_preserva_trilhos(){
        let f=forma(Voxel::novo(0,0,0));
        let o=f.centro();let r=500_000u64;
        assert!(!esfera_livre_trilhos_maternos(&f,Voxel::novo(4_500_000,0,0),r,10000).unwrap());
        let a=Voxel::novo(-3_181_990,-3_181_990,0);
        let b=Voxel::novo(3_181_990,3_181_990,0);
        let v=varrer_bezier_com([a,a,b,b],r,1024,100000,|c,r,m|esfera_livre_trilhos_maternos(&f,c,r,m),|e|e).unwrap();
        assert!(v.0);
        let c=Voxel::novo(4_500_010,0,0);
        let neg=varrer_bezier_com([o,o,c,c],r,1024,100000,|c,r,m|esfera_livre_trilhos_maternos(&f,c,r,m),|e|e).unwrap();
        assert!(!neg.0);
        println!("S448 controle de envolvente: diagonal livre {v:?}, eixo que toca trilho recusado {neg:?}");
    }

    #[test]
    fn s447_extrusao_colunas_conservacao_e_reposicao_independente(){
        let mut n=0u64;
        for rm in 2i64..=9{for rs in 1i64..rm{for step in 0..=2*rs+1{
            let(mut original,mut mae,mut broto,mut esfera)=(0u64,0u64,0u64,0u64);
            for y in -rm..=rm{for z in -rm..=rm{
                let col=ColunaBrotamentoCandidata::nova(rm,rs,y,z,step);
                let mut mov=std::collections::BTreeSet::new();
                for x in -rm..=rm{
                    if x*x+y*y+z*z<=rm*rm{
                        original+=1;
                        if let Some(c)=col{assert!(mov.insert(c.mapear(x).unwrap()));}else{assert!(mov.insert(x));}
                    }
                    esfera+=u64::from(x*x+y*y+z*z<=rs*rs);
                }
                for x in -rm-1..=rm+2*rs+2{
                    let prop=col.map_or(if x*x+y*y+z*z<=rm*rm{PropriedadeSemente::Materna}else{PropriedadeSemente::Exterior},|c|c.propriedade(x));
                    assert_eq!(prop!=PropriedadeSemente::Exterior,mov.contains(&x));
                    mae+=u64::from(prop==PropriedadeSemente::Materna);
                    broto+=u64::from(prop==PropriedadeSemente::Semente);n+=1;
                }
            }}
            assert_eq!(original,mae+broto);assert!(broto<=esfera);
            if step==2*rs+1{assert_eq!(broto,esfera);}
        }}}
        // Colunas instrumentais em escala física; NÃO escolher
        // orientação nem afirmar que esses trilhos reais liberam.
        for (y,z) in [(0,0),(499_999,0),(500_000,0),(300_000,400_000)]{
            let c=ColunaBrotamentoCandidata::nova(4_000_000,500_000,y,z,1_000_001).unwrap();
            assert_eq!(c.transferidos(),c.capacidade());
            assert_eq!(c.propriedade(c.m),PropriedadeSemente::Materna);
            assert_eq!(c.propriedade(c.m+1),PropriedadeSemente::Semente);
        }
        let d=RECUPERACAO_MATERNA_FS;
        for v in [0u128,1,101,1_000_000_000_000_000_000,u128::MAX]{
            assert_eq!(cota_reposicao_linear(v,0),Some(0));
            assert_eq!(cota_reposicao_linear(v,d/2),Some(v/2));
            assert_eq!(cota_reposicao_linear(v,d),Some(v));
            assert_eq!(cota_reposicao_linear(v,d+1),Some(v));
            if v>0{assert!(cota_reposicao_linear(v,d-1).unwrap()<v);}
        }
        println!("S447 {n} voxels cotejados: extrusão conserva matéria por coluna e contagem final da esfera; orçamento relativo de 60s exato, sem autorizar deformação/reposição");
    }

    #[test]
    fn s445_particao_semente_sem_dupla_propriedade(){
        let o=Voxel::novo(0,0,0);let mut n=0;
        for r in 2i64..=8{for s in 1i64..r{
            let k=r-s;
            let seed=SementeMaterialCandidata::nova(o,r as u64,Voxel::novo(k,0,0),s as u64).unwrap();
            let(mut original,mut mae,mut filha)=(0u64,0u64,0u64);
            for x in -r-1..=r+1{for y in -r-1..=r+1{for z in -r-1..=r+1{
                let p=Voxel::novo(x,y,z);let m=x*x+y*y+z*z<=r*r;
                let f=(x-k)*(x-k)+y*y+z*z<=s*s;
                assert!(!f||m);original+=u64::from(m);
                let x=seed.propriedade(p);
                assert_eq!(x,if f{PropriedadeSemente::Semente}else if m{PropriedadeSemente::Materna}else{PropriedadeSemente::Exterior});
                mae+=u64::from(x==PropriedadeSemente::Materna);filha+=u64::from(x==PropriedadeSemente::Semente);
                n+=1;
            }}}
            assert_eq!(original,mae+filha);
            assert!(SementeMaterialCandidata::nova(o,r as u64,Voxel::novo(k+1,0,0),s as u64).is_none());
        }}
        let f=forma(o);let p=Voxel::novo(2_474_873,2_474_873,0);
        let q=certificar_semente_soma(&f,p,500_000,10000).unwrap().expect("semente 1µm no soma 8µm, fora dos trilhos");
        assert_eq!(q.propriedade(p),PropriedadeSemente::Semente);
        assert_eq!(q.propriedade(o),PropriedadeSemente::Materna);
        assert!(certificar_semente_soma(&f,Voxel::novo(3_500_000,0,0),500_000,100_000).unwrap().is_none());
        assert!(certificar_semente_soma(&f,Voxel::novo(3_500_001,0,0),500_000,100_000).unwrap().is_none());
        println!("S445 {n} voxels da partição cotejados por varredura; origem materna 1µm sem dupla propriedade e trilhos protegidos");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s441_bezier_subdivisao_e_esfera_auxiliar(){
        let f=forma(Voxel::novo(0,0,0));let mapa=MapaFormasCandidato::novo(vec![(7,f)],25_000_000,1000).unwrap();
        let ps=[Voxel::novo(40_000_000,0,-1),Voxel::novo(48_000_001,2_000_003,0),
                Voxel::novo(61_000_003,-2_000_001,1),Voxel::novo(70_000_001,0,2)];
        // Uma Uint de tamanho maduro não aumenta de raio,
        // mesmo que a esfera auxiliar seja maior.
        assert_eq!(consultar_volume_uint_raio(&mapa,ps[0],RU as u64+1,100),Err(ErroVolume::Limite));
        assert!(!varredura_uint_ustr(&mapa,ps,RU as u64,512).unwrap());
        assert_eq!(varredura_uint_subdividida(&mapa,ps,RU as u64,0,512).unwrap(),(false,0));
        let (livre,n)=varredura_uint_subdividida(&mapa,ps,RU as u64,100,512).unwrap();
        assert!(livre&&n>1);
        // Comparar de Casteljau com a expressão Bernstein
        // original para vários parâmetros racionais exatos.
        let (l,r)=dividir_bezier_diadico(ps.map(coords));
        let b=|p:[[i128;3];4],i:i128,den:i128|{let j=den-i;let w=[j*j*j,3*j*j*i,3*j*i*i,i*i*i];
            std::array::from_fn::<_,3,_>(|k|(0..4).map(|n|p[n][k]*w[n]).sum::<i128>())};
        let mut ncomp=0;
        for i in 0..=64i128{
            assert_eq!(b(l,i,64),b(ps.map(coords),i,128));
            assert_eq!(b(r,i,64),b(ps.map(coords),64+i,128));ncomp+=2;
        }
        // Extremos livres, meio ocupado: nunca aceitar.
        let a=Voxel::novo(10_000_000,-2_000_000,0);let c=Voxel::novo(10_000_000,2_000_000,0);
        assert!(!varredura_uint_subdividida(&mapa,[a,a,c,c],500_000,1000,512).unwrap().0);
        println!("S441 {ncomp} cotejos Bernstein exatos de subcurvas, {n} caixas para corpo maduro móvel, cruzamento não liberado");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s439_varredura_bezier_nao_e_teste_das_extremidades(){
        let f=forma(Voxel::novo(0,0,0));let mapa=MapaFormasCandidato::novo(vec![(7,f)],25_000_000,1000).unwrap();
        let a=Voxel::novo(10_000_000,-2_000_000,0);let b=Voxel::novo(10_000_000,2_000_000,0);
        let c=Voxel::novo(10_000_000,0,0);
        let r=500_000;
        for p in [a,b]{assert_eq!(consultar_volume_uint_raio(&mapa,p,r,512).unwrap(),VolumeCandidato::LivreQuantoAsUstrsCandidatas);}
        assert!(matches!(consultar_volume_uint_raio(&mapa,c,r,512).unwrap(),VolumeCandidato::ColisaoCertificada{..}));
        assert!(!varredura_uint_ustr(&mapa,[a,a,b,b],r,512).unwrap());
        // Percurso curvo livre, raios variando até 1µm. A
        // prova não depende de amostra. O controle adicional
        // coteja 257 centros por Bernstein racional arredondado.
        let ps=[Voxel::novo(30_000_000,-1_000_000,0),Voxel::novo(31_000_000,-500_000,1_000_000),
                Voxel::novo(31_000_000,500_000,-1_000_000),Voxel::novo(30_000_000,1_000_000,0)];
        assert!(varredura_uint_ustr(&mapa,ps,1_000_000,512).unwrap());
        for i in 0..=256i128{
            let j=256-i;let w=[j*j*j,3*j*j*i,3*j*i*i,i*i*i];let den=256i128.pow(3);
            let qs=ps.map(coords);let x=std::array::from_fn::<_,3,_>(|k|i64::try_from((0..4).map(|n|qs[n][k]*w[n]).sum::<i128>().div_euclid(den)).unwrap());
            let r=500_000+u64::try_from(i*500_000/256).unwrap();
            assert_eq!(consultar_volume_uint_raio(&mapa,Voxel::novo(x[0],x[1],x[2]),r,512).unwrap(),VolumeCandidato::LivreQuantoAsUstrsCandidatas);
        }
        // Envelope de curva grande ou de raio maduro móvel
        // pode ser inconclusivo; isso jamais libera o caminho.
        assert!(!varredura_uint_ustr(&mapa,ps,RU as u64,0).unwrap());
        println!("S439 corpo Bézier inteiro certificado por envolvente, 257 centros de controle conferidos, extremos livres não bastam, sem simular movimento");
    }

    #[test]
    fn s438_raio_variavel_do_corpo_sem_criar_materia(){
        let f=forma(Voxel::novo(0,0,0));let mapa=MapaFormasCandidato::novo(vec![(7,f.clone())],25_000_000,1000).unwrap();
        let mut n=0;
        for x in [0,4_000_000,4_500_000,5_000_000,10_000_000,20_000_000,28_600_000]{
            for y in [0,200_000,500_000,1_000_000,2_000_000,7_600_000]{
                let c=Voxel::novo(x,y,0);
                for raio in [500_000u64,1_000_000,3_000_000,RU as u64]{
                    let v=consultar_volume_uint_raio(&mapa,c,raio,512).unwrap();
                    if raio==RU as u64{assert_eq!(v,consultar_volume_uint_refinado(&mapa,c,512).unwrap());}
                    if let VolumeCandidato::ColisaoCertificada{parte,voxel,..}=v{
                        assert!(uint_ocupa_raio(c,voxel,i128::from(raio)));
                        let (ss,ps)=f.material(voxel,USTR_FRONTEIRA_INICIAL).unwrap();
                        assert!(match parte{ParteUstr::Soma=>ss==OcupacaoCandidata::Dentro,
                            ParteUstr::Prolongamento(id)=>ps.contains(&(id,OcupacaoCandidata::Dentro))});
                    }
                    n+=1;
                }
            }
        }
        let c=Voxel::novo(10_000_000,2_000_000,0);
        assert_eq!(consultar_volume_uint_raio(&mapa,c,500_000,512).unwrap(),VolumeCandidato::LivreQuantoAsUstrsCandidatas);
        assert!(matches!(consultar_volume_uint_raio(&mapa,c,RU as u64,512).unwrap(),VolumeCandidato::ColisaoCertificada{..}));
        assert_eq!(consultar_volume_uint_raio(&mapa,c,0,512),Err(ErroVolume::Limite));
        assert_eq!(consultar_volume_uint_raio(&mapa,c,RU as u64+1,512),Err(ErroVolume::Limite));
        println!("S438 {n} consultas de raios variáveis, raio maduro reproduz decisão e testemunha, todos conflitos conferidos no material original; semente não é esfera pronta");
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

/// S490: registro material da fase de brotamento. Identidade do
/// broto não é Uint constituída. A consulta substitui APENAS a
/// ocupação somática materna; prolongamentos/terceiros permanecem
/// efetivos. Não transformar refino ou conflito em ausência.
#[cfg_attr(test,derive(Clone))]
pub(super) struct RegistroBrotamentoMaterial{
    mae:u64,broto:u64,geometria:BrotoDependenteCandidato,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) enum ConsultaBrotamentoMaterial{
    Definida{ustrs:super::ustr_material_rede::ConsultaMaterial,broto:Option<u64>},
    Refinar,Conflito,FasePosteriorPendente,
}
impl RegistroBrotamentoMaterial{
    /// Recebe somente uma geometria cuja admissão causal e crivo
    /// dinâmico sejam certificados pelo Motor. Não escolhe destino.
    pub(super) fn novo(mae:u64,broto:u64,geometria:BrotoDependenteCandidato)->Self{Self{mae,broto,geometria}}
    pub(super) fn consultar<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        agora:crate::adam::pcrt::intervalo_causal::TempoDependente,p:Voxel,mut estatico:super::ustr_material_rede::ConsultaMaterial)
        ->Result<ConsultaBrotamentoMaterial,crate::adam::pcrt::intervalo_causal::ErroIntervalo>{
        use ConsultaBrotamentoMaterial::*;
        let (_,h)=a.diferenca_limites(self.geometria.inicio,agora)?;
        let f=&self.geometria.forma;
        let relevante=esfera_inteira(f.mae,p,f.rm as u64)||esfera_inteira(f.centro,p,f.rs as u64);
        if !relevante{return Ok(Definida{ustrs:estatico,broto:None});}
        if h>super::parametros::UINT_FORMACAO_BROTO.femtossegundos()as i128{return Ok(FasePosteriorPendente);}
        let Some(prop)=self.geometria.propriedade_em(a,agora,p)?else{return Ok(Refinar);};
        let soma_original=esfera_inteira(f.mae,p,f.rm as u64);
        if soma_original{
            let mut achou=false;
            for v in &mut estatico.certos{if v.unidade==self.mae&&v.soma{achou=true;v.soma=prop==PropriedadeSemente::Materna;}}
            if !achou{return Ok(Refinar);}
            // A retirada não altera voxels dos trilhos, mesmo que
            // uma consulta geométrica conservadora tenha dúvida.
            if prop==PropriedadeSemente::Exterior&&estatico.certos.iter().any(|v|v.unidade==self.mae&&!v.prolongamentos.is_empty()){return Ok(Conflito);}
            if prop==PropriedadeSemente::Exterior&&estatico.indeterminados.iter().any(|v|v.unidade==self.mae){return Ok(Refinar);}
            estatico.certos.retain(|v|v.soma||!v.prolongamentos.is_empty());
        }
        let broto=if prop==PropriedadeSemente::Semente{
            if !estatico.certos.is_empty(){return Ok(Conflito);}
            if !estatico.indeterminados.is_empty(){return Ok(Refinar);}
            Some(self.broto)
        }else{None};
        Ok(Definida{ustrs:estatico,broto})
    }
    pub(super) fn primeira(&self)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{self.geometria.primeira().ok()}
    pub(super) fn centro(&self)->Voxel{self.geometria.forma.centro}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn provar_trilho_preservado(&self,forma:&FormaUstr,id:u8,terminal:Voxel,max:u64)->Option<(bool,u64)>{
        super::ustr_trilho_material::certificar(forma,id,terminal).ok()?;
        if forma.centro()!=self.mae_centro(){return None;}
        let p=forma.prolongamentos().iter().find(|p|p.id==id)?;
        let c=forma.centro();let d=delta(c,terminal);let n=match p.extremidade{Extremidade::Livre{ponta}=>delta(c,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)};
        let opp=d.iter().zip(n).filter(|(x,y)|**x* *y<0).map(|(x,_)|x.unsigned_abs()).sum::<u128>();
        self.geometria.forma.certificar_debito_fora_trilho(terminal,opp,max)
    }
    pub(super) fn raiz(&self)->Voxel{self.geometria.forma.raiz}
    pub(super) fn eixo(&self)->usize{self.geometria.forma.eixo}
    pub(super) fn identidade_broto(&self)->u64{self.broto}
    pub(super) fn mae_id(&self)->u64{self.mae}
    pub(super) fn envolvente(&self)->Option<crate::espaco::influencia::Caixa>{crate::espaco::influencia::Caixa::ponto(self.mae_centro()).expandir(6_000_000).ok()}
    pub(super) fn caixas_mutacao_e_apoio(&self)->Option<[crate::espaco::influencia::Caixa;3]>{self.geometria.forma.caixas_mutacao_e_apoio()}
    /// S699: somente mesma mãe, com domínios mutáveis e apoios
    /// disjuntos e nem sequer faces vizinhas. A envolvente global
    /// permanece para TODAS as guardas temporais de interação.
    pub(super) fn mutacoes_independentes_mesma_mae(&self,b:&Self)->Option<bool>{
        if self.mae_id()!=b.mae_id()||self.mae_centro()!=b.mae_centro(){return Some(false);}
        let a=self.caixas_mutacao_e_apoio()?;let z=b.caixas_mutacao_e_apoio()?;
        Some(a.iter().all(|&x|z.iter().all(|&y|x.distancia_minima_pm(y)>1)))
    }
    pub(super) fn mae_centro(&self)->Voxel{self.geometria.forma.mae}
    pub(super) fn quantidade_camadas(&self)->u128{self.geometria.camadas}
    pub(super) fn camada(&self,k:u128)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{let n=self.geometria.camadas;if k>=n{return None;}let a=super::parametros::UINT_FORMACAO_BROTO.femtossegundos().checked_mul(k+1)?;let dt=a/n+u128::from(a%n!=0);self.geometria.inicio.somar(crate::Duracao::de_femtossegundos(dt)).ok()}
    pub(super) fn semente_inteira_em(&self,c:crate::espaco::influencia::Caixa)->bool{let p=self.centro();let r=self.geometria.forma.rs;let a=c.min();let b=c.max();[p.x,p.y,p.z].into_iter().zip([a.x,a.y,a.z]).zip([b.x,b.y,b.z]).all(|((x,l),h)|i128::from(x)-r>=i128::from(l)&&i128::from(x)+r<=i128::from(h))}
    /// S514: separação física comprovada de um candidato a
    /// centro já deslocado. Usa o soma ORIGINAL como superconjunto
    /// do soma debitado: disjunção de todos os seis vizinhos exclui
    /// qualquer face de contato e independe de restaurar o débito.
    /// Não prova ausência de prolongamentos/terceiros nem a varredura
    /// do movimento; essas guardas são distintas e obrigatórias.
    pub(super) fn certificar_separacao_soma(&self,centro:Voxel,raio:u64,max:u64)->Result<bool,ErroVolume>{
        let f=&self.geometria.forma;
        if raio==0||raio>RU as u64{return Err(ErroVolume::Limite);}
        if !esferas_disjuntas_certificadas(f.mae,f.rm as u64,centro,raio,max)?{return Ok(false);}
        for d in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
            let p=centro.deslocar(d[0],d[1],d[2]).ok_or(ErroVolume::Limite)?;
            if !esferas_disjuntas_certificadas(f.mae,f.rm as u64,p,raio,max)?{return Ok(false);}
        }
        Ok(true)
    }
    /// S522: para o PRIMEIRO passo local da semente, prova
    /// que cada ponto do soma original fica sempre mais longe
    /// do centro móvel. Logo o contato original não se converte
    /// em invasão nem em um ponto fracionário da varredura.
    /// O soma debitado é subconjunto do original. A prova não
    /// abrange trilhos, Upros, outros brotos nem a escolha do rumo.
    pub(super) fn certificar_saida_soma(&self,destino:Voxel,max:u64)->Result<bool,ErroVolume>{
        let f=&self.geometria.forma;let a=f.centro;let d=delta(a,destino);
        if d==[0;3]||d.iter().any(|x|x.abs()>1){return Ok(false);}
        let r=delta(f.mae,a);let proj=r[0]*d[0]+r[1]*d[1]+r[2]*d[2];
        let ns=d.iter().map(|x|x*x).sum::<i128>();
        if proj<=0||proj*proj<=f.rm*f.rm*ns{return Ok(false);}
        if !esferas_disjuntas_certificadas(f.mae,f.rm as u64,a,f.rs as u64,max)?{return Ok(false);}
        self.certificar_separacao_soma(destino,f.rs as u64,max)
    }
    /// S561: extensão da prova radial S522 para passos
    /// posteriores, com o MAIOR raio do lote. Cada voxel do
    /// soma original satisfaz distância monotonicamente
    /// crescente ao centro móvel quando sua projeção radial é
    /// positiva. A disjunção inicial é discreta, não distância
    /// contínua arredondada. Recuperações só repõem subconjuntos
    /// desse soma; trilhos e demais corpos seguem consultados.
    pub(super) fn certificar_afastamento_soma(&self,a:Voxel,b:Voxel,raio:u64,max:u64)->Result<bool,ErroVolume>{
        let f=&self.geometria.forma;let d=delta(a,b);
        if raio==0||raio>RS as u64||d==[0;3]||d.iter().any(|x|x.abs()>1){return Ok(false);}
        let r=delta(f.mae,a);let proj=dot(r,d);let ns=dot(d,d);
        if proj<=0||proj.checked_mul(proj).ok_or(ErroVolume::Limite)?<=f.rm.checked_mul(f.rm).and_then(|x|x.checked_mul(ns)).ok_or(ErroVolume::Limite)?{return Ok(false);}
        // Para todo p no soma, (a-p).d>0. Logo, se o maior
        // raio não contém p em a, nenhum centro sobre a
        // trajetória até b o contém. Não é uma prova de
        // exposição terminal nem de face de contato posterior.
        esferas_disjuntas_certificadas(f.mae,f.rm as u64,a,raio,max)
    }
    /// S780: união dos voxels das duas esferas de raio inteiro
    /// cobre exatamente a varredura discreta de um passo unitário.
    /// Se a distância ao ponto é mínima no interior, o extremo
    /// mais próximo aumenta o quadrado em <= |d|²/4 <= 3/4.
    /// Como o quadrado no extremo e raio² são INTEIROS, não
    /// pode surgir um voxel interior ausente dos dois extremos.
    /// Provar disjunção dos dois extremos com o soma NOMINAL
    /// (superconjunto de recuperação); não exclui outros corpos.
    pub(super) fn certificar_varredura_soma_local(&self,a:Voxel,b:Voxel,raio:u64,max:u64)->Result<bool,ErroVolume>{
        let f=&self.geometria.forma;let d=delta(a,b);
        if raio==0||raio>RS as u64||d.iter().any(|x|x.abs()>1){return Ok(false);}
        let inicial=esferas_disjuntas_certificadas(f.mae,f.rm as u64,a,raio,max)?;
        // S783: no centro imóvel a esfera varrida é a própria
        // esfera de maior raio, não requer projeção radial.
        Ok(inicial&&(a==b||esferas_disjuntas_certificadas(f.mae,f.rm as u64,b,raio,max)?))
    }
    pub(super) fn raio_semente(&self)->u64{self.geometria.forma.rs as u64}
    pub(super) fn fim_formacao(&self)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{self.geometria.fim().ok()}
    pub(super) fn checkpoint(&self)->Vec<u8>{
        let f=&self.geometria.forma;let mut b=b"V21BRT01".to_vec();
        for n in [self.mae,self.broto,f.rm as u64,f.rs as u64,f.eixo as u64]{b.extend(n.to_le_bytes());}
        for p in [f.mae,f.centro,f.raiz,f.face,f.doador]{for x in [p.x,p.y,p.z]{b.extend(x.to_le_bytes());}}
        b.extend(self.geometria.inicio.base.0.to_le_bytes());b.extend(self.geometria.inicio.atraso.femtossegundos().to_le_bytes());b
    }
    pub(super) fn restaurar_checkpoint(d:&[u8])->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::{BaseTemporal,TempoDependente};use super::ustr_encaminhamento::LeitorSinal;
        let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21BRT01"{return None;}
        let mae=l.u64()?;let broto=l.u64()?;let rm=l.u64()?;let rs=l.u64()?;let eixo=usize::try_from(l.u64()?).ok()?;
        let voxel=|l:&mut LeitorSinal<'_>|->Option<Voxel>{Some(Voxel::novo(l.i64()?,l.i64()?,l.i64()?))};
        let f=BrotoRetiradaSuperficial::nova(voxel(&mut l)?,rm,voxel(&mut l)?,rs,voxel(&mut l)?,voxel(&mut l)?,voxel(&mut l)?,eixo)?;
        let inicio=TempoDependente{base:BaseTemporal(l.u64()?),atraso:crate::Duracao::de_femtossegundos(u128::from_le_bytes(l.ler(16)?.try_into().ok()?))};
        let r=Self::novo(mae,broto,BrotoDependenteCandidato::novo(f,inicio)?);
        (l.fim()&&r.checkpoint()==d).then_some(r)
    }
}
#[test]
fn s490_material_broto_em_consulta_regional(){
        if std::env::var_os("V21_MALHA_SNAPSHOT_LEITURA").is_none(){return;}
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    use super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata};
    use ConsultaBrotamentoMaterial::*;
    let path=std::env::var("V21_MALHA_SNAPSHOT_LEITURA").unwrap();let m=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
    let mae=240057;let o=m.snapshot().centro(mae).unwrap();
    // Um dos 24 testemunhos S475, controle explícito da interface,
    // não escolha de posição da primeira Uint.
    let p=Voxel::novo(-5534586847,5845502362,-106757470);
    let raiz=Voxel::novo(-5534232769,5845855390,-106757470);
    let face=Voxel::novo(-5534232768,5845855390,-106757470);
    let d=Voxel::novo(-5528929994,5851159216,-106757470);
    let f=BrotoRetiradaSuperficial::nova(o,4_000_000,p,500_000,raiz,face,d,0).unwrap();
    assert!(f.certificar_trilhos(&m.snapshot().forma(mae).unwrap(),100000,100000).unwrap().0);
    let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let mut a=AgendaDependente::<u64>::nova();let inicio=TempoDependente{base:BaseTemporal(0),atraso:dt(0)};
    a.base(inicio.base,IntervaloInstante::novo(t(5),t(10000000)).unwrap()).unwrap();
    let b=RegistroBrotamentoMaterial::novo(mae,123,BrotoDependenteCandidato::novo(f,inicio).unwrap());
    let raw=b.checkpoint();let b=RegistroBrotamentoMaterial::restaurar_checkpoint(&raw).unwrap();
    let primeiro=b.geometria.primeira().unwrap();let fim=b.geometria.fim().unwrap();
    let consulta=|p,t|b.consultar(&a,t,p,m.material_local(p).unwrap()).unwrap();
    assert!(matches!(consulta(raiz,inicio),Definida{broto:None,..}));
    assert!(matches!(consulta(raiz,primeiro),Definida{broto:Some(123),..}));
    assert!(matches!(consulta(p,fim),Definida{broto:Some(123),..}));
    assert!(matches!(consulta(face,primeiro),Definida{broto:None,ustrs}if ustrs.unico().unwrap().unidade==mae));
    // Mesma primeira camada: calcular a coluna do débito, não
    // remover toda a esfera ou apagar um prolongamento.
    let [_,y,z]=f.proj(raiz);let c=f.proj(f.centro);let d=f.proj(f.doador);let yy=y-c[1]+d[1];let zz=z-c[2]+d[2];
    let h=BrotoRetiradaSuperficial::raiz_i(f.rm*f.rm-yy*yy-zz*zz);let deb=f.mundo([-h,yy,zz]).unwrap();
    assert!(matches!(consulta(deb,inicio),Definida{ustrs,broto:None}if ustrs.unico().unwrap().unidade==mae));
    assert!(matches!(consulta(deb,primeiro),Definida{ustrs,broto:None}if ustrs.certos.is_empty()&&ustrs.indeterminados.is_empty()));
    assert!(matches!(consulta(raiz,fim.somar(dt(1)).unwrap()),FasePosteriorPendente));
    println!("S490 consulta material regional: primeira camada, débito e superfície, sem dupla propriedade; fase posterior não autorizada");
}

/// S499: reposição SOMENTE dos voxels efetivamente debitados
/// da soma, em camadas inversas e face-conexas. A taxa nominal
/// termina em 60s de reposição desimpedida; não restaura volume
/// com sobreposição de matéria e não depende do destino da filha.
#[cfg_attr(test,derive(Clone))]
pub(super) struct RecuperacaoMaterna{
    broto:RegistroBrotamentoMaterial,
    inicio:crate::adam::pcrt::intervalo_causal::TempoDependente,
    epoca:crate::adam::pcrt::intervalo_causal::TempoDependente,
    base:u128,recuperadas:u128,pausada:bool,
}
impl RecuperacaoMaterna{
    /// A prova de desprendimento físico pertence ao consumidor
    /// da agenda. Antes do fim de formação nem mesmo a hipótese
    /// de recuperação é admissível.
    pub(super) fn nova<E:Copy+Eq>(broto:RegistroBrotamentoMaterial,
        inicio:crate::adam::pcrt::intervalo_causal::TempoDependente,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>)->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if !matches!(a.ordem(broto.geometria.fim().ok()?,inicio).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
        Some(Self{broto,inicio,epoca:inicio,base:0,recuperadas:0,pausada:false})
    }
    pub(super) fn quantidade_camadas(&self)->u128{self.broto.geometria.camadas}
    pub(super) fn limite_proposto<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<u128>{
        if self.pausada{return Some(self.recuperadas);}
        let (l,h)=a.diferenca_limites(self.epoca,t).ok()?;let dt=super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos();let n=self.quantidade_camadas();
        let q=|x:i128|x.max(0).try_into().ok().and_then(|x:u128|x.min(dt).checked_mul(n)).and_then(|x|self.base.checked_add(x/dt)).map(|x|x.min(n));
        let x=q(l)?;let y=q(h)?;(x==y&&x>=self.recuperadas).then_some(x)
    }
    pub(super) fn materna_na_camada(&self,p:Voxel,recuperadas:u128)->Option<bool>{
        let f=&self.broto.geometria.forma;if recuperadas>self.quantidade_camadas(){return None;}
        if !esfera_inteira(f.mae,p,f.rm as u64){return Some(false);}
        let restante=self.quantidade_camadas()-recuperadas;
        Some(f.propriedade(p,restante.checked_sub(1))==PropriedadeSemente::Materna)
    }
    /// Aceite requer prova de matéria livre em TODO o volume
    /// reposto no período (inclusive Upros/filha/outros brotos).
    /// Guardar quantidade não é prova de espaço nem fonte de
    /// matéria; o motor ainda precisa fornecer a guarda física.
    pub(super) fn confirmar<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente,
        alvo:u128,guarda:impl FnOnce(&Self,u128,u128)->bool)->bool{
        if self.pausada||self.limite_proposto(a,t)!=Some(alvo)||!guarda(self,self.recuperadas,alvo){return false;}self.recuperadas=alvo;true
    }
    /// S524: instante de reposição da próxima camada nominal.
    /// Se bloqueada, nenhum saldo de tempo se converte em matéria.
    pub(super) fn proxima(&self)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{
        let n=self.quantidade_camadas();if self.pausada||self.recuperadas>=n{return None;}
        let k=self.recuperadas.checked_sub(self.base)?.checked_add(1)?;
        let z=k.checked_mul(super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos())?;
        self.epoca.somar(crate::Duracao::de_femtossegundos(z/n+u128::from(z%n!=0))).ok()
    }
    pub(super) fn pausar<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->bool{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let Some(p)=self.proxima()else{return false;};
        if a.ordem(p,t).ok()!=Some(OrdemProvada::MesmoQuantum){return false;}
        self.epoca=t;self.base=self.recuperadas;self.pausada=true;true
    }
    pub(super) fn retomar<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->bool{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if !self.pausada||!matches!(a.ordem(self.epoca,t).ok(),Some(OrdemProvada::Antes|OrdemProvada::MesmoQuantum)){return false;}
        self.epoca=t;self.base=self.recuperadas;self.pausada=false;true
    }
    pub(super) fn materna(&self,p:Voxel)->Option<bool>{self.materna_na_camada(p,self.recuperadas)}
    pub(super) fn checkpoint(&self)->Vec<u8>{
        use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::put_t;
        let mut b=b"V21REC02".to_vec();let x=self.broto.checkpoint();b.extend((x.len()as u64).to_le_bytes());b.extend(x);put_t(&mut b,self.inicio);put_t(&mut b,self.epoca);b.extend(self.base.to_le_bytes());b.extend(self.recuperadas.to_le_bytes());b.push(u8::from(self.pausada));b
    }
    pub(super) fn restaurar_checkpoint<E:Copy+Eq>(d:&[u8],a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::get_t;
        let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21REC02"{return None;}
        let n=usize::try_from(l.u64()?).ok()?;let broto=RegistroBrotamentoMaterial::restaurar_checkpoint(l.ler(n)?)?;
        let inicio=get_t(&mut l)?;let epoca=get_t(&mut l)?;let base=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let recuperadas=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let pausada=match l.u8()?{0=>false,1=>true,_=>return None};let mut r=Self::nova(broto,inicio,a)?;
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if !l.fim()||base>recuperadas||recuperadas>r.quantidade_camadas()||pausada&&base!=recuperadas||!matches!(a.ordem(inicio,epoca).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
        r.epoca=epoca;r.base=base;r.recuperadas=recuperadas;r.pausada=pausada;Some(r)
    }
}
#[test]
fn s499_recuperacao_materna(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    let o=Voxel::novo(0,0,0);let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let base=BaseTemporal(0);let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(t(100),t(900000000000)).unwrap()).unwrap();
    let ini=TempoDependente{base,atraso:dt(0)};
    let f=BrotoRetiradaSuperficial::nova(o,8,Voxel::novo(10,0,0),1,Voxel::novo(9,0,0),Voxel::novo(8,0,0),Voxel::novo(-7,0,0),0).unwrap();
    let broto=RegistroBrotamentoMaterial::novo(1,2,BrotoDependenteCandidato::novo(f,ini).unwrap());
    let fim=broto.geometria.fim().unwrap();let mut r=RecuperacaoMaterna::nova(broto,fim,&a).unwrap();let n=r.quantidade_camadas();
    let fim_rec=fim.somar(super::parametros::USTR_RECUPERACAO_VOLUME).unwrap();
    assert_eq!(r.limite_proposto(&a,fim),Some(0));assert_eq!(r.limite_proposto(&a,fim_rec),Some(n));
    let mut cont=vec![];let mut ganho=0;let mut anterior=std::collections::BTreeSet::new();
    for k in 0..=n{let mut m=std::collections::BTreeSet::new();
        for x in -10..=12{for y in -8..=8{for z in -8..=8{let p=Voxel::novo(x,y,z);if r.materna_na_camada(p,k).unwrap(){assert!(esfera_inteira(o,p,8));m.insert((x,y,z));}}}}
        if k>0{assert!(anterior.is_subset(&m));ganho+=m.len()-anterior.len();for &(x,y,z) in m.difference(&anterior){assert!([(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)].into_iter().any(|(a,b,c)|m.contains(&(x+a,y+b,z+c))));}}
        cont.push(m.len());anterior=m;
    }
    assert_eq!(ganho,7);assert_eq!(cont.last().unwrap()-cont[0],7);
    assert!(!r.confirmar(&a,fim_rec,n,|_,_,_|false));assert!(!r.materna(Voxel::novo(-8,0,0)).unwrap());
    assert!(r.confirmar(&a,fim_rec,n,|_,x,y|x==0&&y==n));
    assert!(r.materna(Voxel::novo(-8,0,0)).unwrap());let d=r.checkpoint();let rr=RecuperacaoMaterna::restaurar_checkpoint(&d,&a).unwrap();assert_eq!(rr.checkpoint(),d);
    println!("S499 recuperação materna nominal 60s, repõe os 7 voxels debitados do controle, guarda física obrigatória");
}

/// S508: registro ÚNICO de brotos em formação. Cada um
/// tem relógio próprio e camada efetiva, não modelo global
/// pré-preenchido. A prova suficiente de envolventes disjuntas
/// não transforma sobreposição de CAIXAS em colisão física:
/// nesse caso conservar proposta para refinamento local.
#[derive(Default)]
#[cfg_attr(test,derive(Clone))]
pub(super) struct BrotosEmCurso{estados:std::collections::BTreeMap<u64,(RegistroBrotamentoMaterial,u128)>,#[cfg(feature="certificacao-numerica")] cotas:Option<CotasBrotosNoCorte>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ErroCadastroBroto{Identidade,RefinarVolume,Capacidade,Causalidade}
impl BrotosEmCurso{
    pub(super) fn novo()->Self{Self::default()}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn cotas(&self)->Option<&CotasBrotosNoCorte>{self.cotas.as_ref()}
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn publicar_cotas<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,c:CotasBrotosNoCorte,guarda:impl FnOnce(&CotasBrotosNoCorte)->bool)->Option<()> {
        if !c.revalidar(self,a)||!guarda(&c){return None;}
        if let Some(old)=&self.cotas{
            use crate::adam::pcrt::intervalo_causal::OrdemProvada;
            if a.ordem(old.corte,c.corte).ok()?!=OrdemProvada::Antes||old.cotas.len()!=c.cotas.len(){return None;}
            for (&(id,l,h),&(j,lo,hi)) in old.cotas.iter().zip(&c.cotas){if id!=j||lo<l||hi<h{return None;}}
        }
        for &(id,l,_) in &c.cotas{self.estados.get_mut(&id)?.1=l;}
        self.cotas=Some(c);Some(())
    }
    /// S634: resolver cotas somente quando todas as próximas
    /// camadas estão provadamente depois da fronteira física.
    /// A publicação monotônica continua a exigir a prova anterior.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn publicar_cotas_exatas<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,c:CotasBrotosNoCorte)->Option<()>{
        if !c.referencias.is_empty()||c.cotas.iter().any(|&(_,l,h)|l!=h){return None;}
        self.publicar_cotas(a,c,|_|true)?;
        self.cotas=None;Some(())
    }
    pub(super) fn vazio(&self)->bool{self.estados.is_empty()}
    pub(super) fn quantidade(&self)->usize{self.estados.len()}
    pub(super) fn get(&self,id:u64)->Option<&RegistroBrotamentoMaterial>{self.estados.get(&id).map(|x|&x.0)}
    pub(super) fn camada(&self,id:u64)->Option<u128>{self.estados.get(&id).map(|x|x.1)}
    pub(super) fn iter(&self)->impl Iterator<Item=(u64,&RegistroBrotamentoMaterial,u128)>{self.estados.iter().map(|(&id,(r,k))|(id,r,*k))}
    fn separadas(a:crate::espaco::influencia::Caixa,b:crate::espaco::influencia::Caixa)->bool{
        let x=a.min();let y=a.max();let z=b.min();let w=b.max();
        y.x<z.x||w.x<x.x||y.y<z.y||w.y<x.y||y.z<z.z||w.z<x.z
    }
    pub(super) fn admitir(&mut self,b:RegistroBrotamentoMaterial)->Result<(),(ErroCadastroBroto,RegistroBrotamentoMaterial)>{
        #[cfg(feature="certificacao-numerica")]
        if self.cotas.is_some(){return Err((ErroCadastroBroto::Causalidade,b));}
        let id=b.identidade_broto();if self.estados.contains_key(&id){return Err((ErroCadastroBroto::Identidade,b));}
        let Some(c)=b.envolvente()else{return Err((ErroCadastroBroto::Capacidade,b));};
        for (_,r,_) in self.iter(){
            if !r.envolvente().is_some_and(|x|Self::separadas(c,x))&&r.mutacoes_independentes_mesma_mae(&b)!=Some(true){return Err((ErroCadastroBroto::RefinarVolume,b));}
        }
        self.estados.insert(id,(b,0));Ok(())
    }
    /// Transação de cadastro com prefixos completos anteriores
    /// certificados pelo Motor. Toda condição falível é conferida
    /// antes da alteração: nem cadastro parcial nem camada perdida.
    pub(super) fn admitir_com_prefixos(&mut self,b:RegistroBrotamentoMaterial,prefixos:&[(u64,u128)])
        ->Result<(),(ErroCadastroBroto,RegistroBrotamentoMaterial)>{
        if prefixos.len()!=self.estados.len(){return Err((ErroCadastroBroto::Causalidade,b));}
        let mut vistos=std::collections::BTreeSet::new();
        for &(id,k) in prefixos{
            let Some((r,atual))=self.estados.get(&id)else{return Err((ErroCadastroBroto::Identidade,b));};
            if !vistos.insert(id)||k<*atual||r.camada(k).is_none(){return Err((ErroCadastroBroto::Causalidade,b));}
        }
        self.admitir(b)?;
        for &(id,k) in prefixos{self.estados.get_mut(&id).expect("prefixo previamente validado").1=k;}
        Ok(())
    }
    /// Somente o Motor pode provar a guarda causal/material
    /// do prefixo. O registro nunca avança autonomamente.
    pub(super) fn publicar_prefixo(&mut self,id:u64,k:u128)->Result<(),ErroCadastroBroto>{
        #[cfg(feature="certificacao-numerica")]
        if self.cotas.is_some(){return Err(ErroCadastroBroto::Causalidade);}
        let (b,atual)=self.estados.get_mut(&id).ok_or(ErroCadastroBroto::Identidade)?;
        if k<*atual||b.camada(k).is_none(){return Err(ErroCadastroBroto::Causalidade);}*atual=k;Ok(())
    }
    pub(super) fn publicar_prefixos_conjuntos(&mut self,prefixos:&[(u64,u128)])->Result<(),ErroCadastroBroto>{
        #[cfg(feature="certificacao-numerica")]
        if self.cotas.is_some(){return Err(ErroCadastroBroto::Causalidade);}
        if prefixos.len()!=self.estados.len(){return Err(ErroCadastroBroto::Causalidade);}
        let mut vistos=std::collections::BTreeSet::new();
        for &(id,k) in prefixos{let (r,atual)=self.estados.get(&id).ok_or(ErroCadastroBroto::Identidade)?;
            if !vistos.insert(id)||k<*atual||r.camada(k).is_none(){return Err(ErroCadastroBroto::Causalidade);}
        }
        for &(id,k) in prefixos{self.estados.get_mut(&id).expect("prefixo previamente validado").1=k;}
        Ok(())
    }
    /// S568: última camada é uma fronteira própria. Um lote
    /// simultâneo contém TODAS as próximas camadas no mesmo
    /// quantum. Não atravessar camadas anteriores ainda pendentes
    /// nem escolher ordem entre dois brotos sobrepostos no tempo.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn propor_lote_ultima_camada<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<Vec<(u64,u128)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let mut out=vec![];let mut fim=false;
        for (id,r,k) in self.iter(){
            if a.ordem(r.camada(k)?,t).ok()?!=OrdemProvada::Antes{return None;}
            let prox=k.checked_add(1)?;let tempo=r.camada(prox)?;
            match a.ordem(tempo,t).ok()?{
                OrdemProvada::Depois=>out.push((id,k)),
                OrdemProvada::MesmoQuantum=>{
                    out.push((id,prox));
                    if prox.checked_add(1)?==r.quantidade_camadas(){fim=true;}
                }
                _=>return None,
            }
        }
        fim.then_some(out)
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn publicar_lote_ultima_camada<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,prova:impl FnOnce(&Self,&[(u64,u128)])->bool)->Option<Vec<(u64,u128)>>{
        let ps=self.propor_lote_ultima_camada(a,t)?;if !prova(self,&ps){return None;}
        self.publicar_prefixos_conjuntos(&ps).ok()?;Some(ps)
    }
    /// S652: prefixos de formações ainda não completas antes de
    /// uma fronteira de sementes desprendidas. Não atravessar fim,
    /// empate ou camada cuja precedência ainda seja indeterminada.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn propor_prefixos_antes_corte<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<Vec<(u64,u128)>>{
        self.propor_prefixos_antes_corte_com_concluidos(a,t,&[])
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn propor_prefixos_antes_corte_com_concluidos<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)])->Option<Vec<(u64,u128)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.cotas().is_some(){return None;}
        let mut ps=Vec::new();let mut n=0;
        for (id,r,k) in self.iter(){
            if k.checked_add(1)?==r.quantidade_camadas(){
                let mut v=concluidos.iter().filter(|(j,_)|*j==id);let (_,limite)=v.next()?;
                if v.next().is_some()||a.ordem(r.fim_formacao()?,t).ok()?!=OrdemProvada::Antes||a.ordem(t,*limite).ok()?!=OrdemProvada::Antes{return None;}
                n+=1;ps.push((id,k));continue;
            }
            if a.ordem(r.camada(k)?,t).ok()?!=OrdemProvada::Antes||a.ordem(t,r.fim_formacao()?).ok()?!=OrdemProvada::Antes{return None;}
            let (mut lo,mut hi)=(k,r.quantidade_camadas().checked_sub(1)?);
            while lo<hi{
                let mid=lo+(hi-lo+1)/2;
                if a.ordem(r.camada(mid)?,t).ok()?==OrdemProvada::Antes{lo=mid;}else{hi=mid-1;}
            }
            if a.ordem(t,r.camada(lo.checked_add(1)?)?).ok()?!=OrdemProvada::Antes{return None;}
            ps.push((id,lo));
        }
        if n!=concluidos.len(){return None;}Some(ps)
    }
    /// S648: um broto já completou a última camada. Enquanto
    /// sua velocidade parte de zero, outras formações continuam.
    /// Escolher somente prefixos estritamente anteriores à saída;
    /// fronteira coincidente/indeterminada exige outro consumidor.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn propor_prefixos_desprendimento<E:Copy+Eq>(&self,id:u64,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<Vec<(u64,u128)>>{
        self.propor_prefixos_desprendimento_com_concluidos(id,a,t,&[])
    }
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn propor_prefixos_desprendimento_com_concluidos<E:Copy+Eq>(&self,id:u64,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)])->Option<Vec<(u64,u128)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.cotas().is_some(){return None;}
        let b=self.get(id)?;let k=self.camada(id)?;
        if k.checked_add(1)?!=b.quantidade_camadas()||a.ordem(b.fim_formacao()?,t).ok()?!=OrdemProvada::Antes{return None;}
        let mut ps=Vec::new();let mut n=0usize;
        for (j,r,k) in self.iter(){
            if j==id{ps.push((j,k));continue;}
            if k.checked_add(1)?==r.quantidade_camadas(){
                let mut candidatos=concluidos.iter().filter(|(i,_)|*i==j);let (_,mov)=candidatos.next()?;
                if candidatos.next().is_some()||a.ordem(r.fim_formacao()?,t).ok()?!=OrdemProvada::Antes||a.ordem(t,*mov).ok()?!=OrdemProvada::Antes{return None;}
                n+=1;ps.push((j,k));continue;
            }
            if a.ordem(r.camada(k)?,t).ok()?!=OrdemProvada::Antes||a.ordem(t,r.fim_formacao()?).ok()?!=OrdemProvada::Antes{return None;}
            let (mut lo,mut hi)=(k,r.quantidade_camadas().checked_sub(1)?);
            while lo<hi{
                let mid=lo+(hi-lo+1)/2;
                if a.ordem(r.camada(mid)?,t).ok()?==OrdemProvada::Antes{lo=mid;}else{hi=mid-1;}
            }
            if a.ordem(t,r.camada(lo.checked_add(1)?)?).ok()?!=OrdemProvada::Antes{return None;}
            ps.push((j,lo));
        }
        if n!=concluidos.len(){return None;}Some(ps)
    }
    /// Consulta a união da matéria nos brotos efetivos; cada
    /// ponto pode pertencer no máximo a uma envolvente admitida.
    /// A geometria futura não é matéria, mesmo se conhecida.
    pub(super) fn consultar<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,p:Voxel,estatico:super::ustr_material_rede::ConsultaMaterial)->Option<ConsultaBrotamentoMaterial>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let dentro=|c:crate::espaco::influencia::Caixa|{let x=c.min();let y=c.max();(x.x..=y.x).contains(&p.x)&&(x.y..=y.y).contains(&p.y)&&(x.z..=y.z).contains(&p.z)};
        let mut hits=Vec::new();
        for (_,b,k) in self.iter(){if dentro(b.envolvente()?){hits.push((b,k));}}
        if hits.is_empty(){return Some(ConsultaBrotamentoMaterial::Definida{ustrs:estatico,broto:None});}
        for &(b,k) in &hits{
            let limite=b.camada(k)?;
            #[cfg(feature="certificacao-numerica")]
            let limite=self.cotas.as_ref().map_or(limite,|c|c.corte);
            if !matches!(a.ordem(t,limite).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){
                // S700: uma consulta na primeira camada da
                // segunda filha pode ficar ESTRITAMENTE entre
                // as camadas publicadas e próximas da primeira.
                // Exigir próximo quantum posterior, não publicar
                // camada ausente nem ultrapassar cota explícita.
                #[cfg(feature="certificacao-numerica")]
                let sem_cotas=self.cotas.is_none();
                #[cfg(not(feature="certificacao-numerica"))]
                let sem_cotas=true;
                let ok=hits.len()>1&&sem_cotas&&k.checked_add(1).and_then(|j|b.camada(j))
                    .is_some_and(|prox|a.ordem(t,prox).ok()==Some(OrdemProvada::Antes));
                if !ok{return None;}
            }
        }
        if hits.len()==1{return hits[0].0.consultar(a,t,p,estatico).ok();}
        // As envolventes só podem se sobrepor por uma mesma mãe
        // com prova de mutações independentes. Nenhuma ordem de ID
        // escolhe propriedade; cada ponto pertence a no máximo um
        // domínio que altera a matéria nominal. Sem resolver a fase
        // posterior, nem uma consulta à mãe compartilhada é liberada.
        for i in 0..hits.len(){for j in i+1..hits.len(){
            if hits[i].0.mutacoes_independentes_mesma_mae(hits[j].0)!=Some(true){return Some(ConsultaBrotamentoMaterial::Conflito);}
        }}
        for &(b,_) in &hits{
            let (_,h)=a.diferenca_limites(b.geometria.inicio,t).ok()?;
            if h>super::parametros::UINT_FORMACAO_BROTO.femtossegundos()as i128{return Some(ConsultaBrotamentoMaterial::FasePosteriorPendente);}
        }
        let mut mutador=None;
        for &(b,_) in &hits{
            let cx=b.caixas_mutacao_e_apoio()?;
            if dentro(cx[0])||dentro(cx[1]){
                if mutador.replace(b).is_some(){return Some(ConsultaBrotamentoMaterial::Conflito);}
            }
        }
        if let Some(b)=mutador{b.consultar(a,t,p,estatico).ok()}else{Some(ConsultaBrotamentoMaterial::Definida{ustrs:estatico,broto:None})}
    }
    pub(super) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        let mut b=b"V21BRM01".to_vec();
        #[cfg(feature="certificacao-numerica")]
        if self.cotas.is_some(){b=b"V21BRM02".to_vec();}b.extend((self.estados.len()as u64).to_le_bytes());
        for (_,r,k) in self.iter(){let d=r.checkpoint();if b.len().checked_add(24)?.checked_add(d.len())?>max{return None;}b.extend((d.len()as u64).to_le_bytes());b.extend(d);b.extend(k.to_le_bytes());}
        #[cfg(feature="certificacao-numerica")]
        if let Some(c)=&self.cotas{let d=c.checkpoint();b.extend((d.len()as u64).to_le_bytes());b.extend(d);}
        (b.len()<=max).then_some(b)
    }
    pub(super) fn restaurar_checkpoint(d:&[u8],max:usize,max_n:u64)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        if d.len()>max{return None;}let mut l=LeitorSinal::novo(d);let v=l.ler(8)?;if v!=b"V21BRM01"&&v!=b"V21BRM02"{return None;}#[cfg(not(feature="certificacao-numerica"))] if v!=b"V21BRM01"{return None;}let n=l.u64()?;if n>max_n{return None;}
        let mut m=Self::novo();for _ in 0..n{let k=usize::try_from(l.u64()?).ok()?;if k>max{return None;}let r=RegistroBrotamentoMaterial::restaurar_checkpoint(l.ler(k)?)?;let id=r.identidade_broto();
            let camada=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);m.admitir(r).ok()?;m.publicar_prefixo(id,camada).ok()?;}
        #[cfg(feature="certificacao-numerica")]
        if v==b"V21BRM02"{let n=usize::try_from(l.u64()?).ok()?;let c=CotasBrotosNoCorte::ler(l.ler(n)?,&m)?;m.cotas=Some(c);}
        if !l.fim()||m.checkpoint(max)?.as_slice()!=d{return None;}Some(m)
    }
}

/// S604: descrição explícita de matéria no corte dependente.
/// A cota inferior contabiliza somente camadas estritamente
/// anteriores; a superior inclui iguais e indeterminadas.
/// NÃO é estado exato, nem autorização de publicar a camada
/// inferior como se fosse toda a matéria efetiva no corte.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct CotasBrotosNoCorte{
    pub(super) corte:crate::adam::pcrt::intervalo_causal::TempoDependente,
    pub(super) cotas:Vec<(u64,u128,u128)>,
    pub(super) referencias:Vec<crate::adam::pcrt::intervalo_causal::TempoDependente>,
}
#[cfg(feature="certificacao-numerica")]
impl CotasBrotosNoCorte{
    pub(super) fn propor<E:Copy+Eq>(bs:&BrotosEmCurso,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        corte:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let mut cotas=vec![];
        for (id,r,k) in bs.iter(){
            if a.ordem(r.camada(k)?,corte).ok()?!=OrdemProvada::Antes{return None;}
            if a.ordem(corte,r.fim_formacao()?).ok()?!=OrdemProvada::Antes{return None;}
            let ultimo=r.quantidade_camadas().checked_sub(1)?;
            let buscar=|estrito:bool|->Option<u128>{
                let(mut l,mut h)=(k,ultimo);
                while l<h{let m=l+(h-l+1)/2;let x=a.ordem(r.camada(m)?,corte).ok()?;
                    let valido=if estrito{x==OrdemProvada::Antes}else{x!=OrdemProvada::Depois};
                    if valido{l=m;}else{h=m-1;}
                }Some(l)
            };
            let inf=buscar(true)?;let sup=buscar(false)?;
            if inf>sup||sup>=ultimo{return None;}
            cotas.push((id,inf,sup));
        }
        Some(Self{corte,cotas,referencias:vec![]})
    }
    pub(super) fn propor_lote<E:Copy+Eq>(bs:&BrotosEmCurso,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        corte:crate::adam::pcrt::intervalo_causal::TempoDependente,referencias:&[crate::adam::pcrt::intervalo_causal::TempoDependente])->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if referencias.len()!=2||a.ordem(referencias[0],referencias[1]).ok()?!=OrdemProvada::Indeterminada{return None;}
        if referencias.iter().any(|&r|a.ordem(r,corte).ok()!=Some(OrdemProvada::Antes)){return None;}
        let mut x=Self::propor(bs,a,corte)?;x.referencias=referencias.to_vec();Some(x)
    }
    /// S629: limite de cálculo posterior a várias referências
    /// reais; não diz que seus efeitos são simultâneos ou ordenados.
    /// A lista canônica de referências não substitui o inventário
    /// físico de cada emissão, expiração e visita.
    pub(super) fn propor_trecho<E:Copy+Eq>(bs:&BrotosEmCurso,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        corte:crate::adam::pcrt::intervalo_causal::TempoDependente,referencias:&[crate::adam::pcrt::intervalo_causal::TempoDependente])->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if referencias.len()<3||referencias.windows(2).any(|w|(w[0].base,w[0].atraso)>=(w[1].base,w[1].atraso))||
            referencias.iter().any(|&r|a.ordem(r,corte).ok()!=Some(OrdemProvada::Antes)){return None;}
        let mut x=Self::propor(bs,a,corte)?;x.referencias=referencias.to_vec();Some(x)
    }
    pub(super) fn revalidar<E:Copy+Eq>(&self,bs:&BrotosEmCurso,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>)->bool{
        let novo=if self.referencias.is_empty(){Self::propor(bs,a,self.corte)}else if self.referencias.len()==2{Self::propor_lote(bs,a,self.corte,&self.referencias)}else{Self::propor_trecho(bs,a,self.corte,&self.referencias)};
        novo.as_ref()==Some(self)
    }
    pub(super) fn checkpoint(&self)->Vec<u8>{
        use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::put_t;
        let mut b=if self.referencias.is_empty(){b"V21COT01".to_vec()}else if self.referencias.len()==2{b"V21COT02".to_vec()}else{b"V21COT03".to_vec()};put_t(&mut b,self.corte);b.extend((self.cotas.len()as u64).to_le_bytes());
        for &(id,l,h) in &self.cotas{b.extend(id.to_le_bytes());b.extend(l.to_le_bytes());b.extend(h.to_le_bytes());}
        if !self.referencias.is_empty(){b.extend((self.referencias.len()as u64).to_le_bytes());for &r in &self.referencias{put_t(&mut b,r);}}b
    }
    fn ler(d:&[u8],bs:&BrotosEmCurso)->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::get_t;
        use super::ustr_encaminhamento::LeitorSinal;
        let mut l=LeitorSinal::novo(d);let v=l.ler(8)?;if v!=b"V21COT01"&&v!=b"V21COT02"&&v!=b"V21COT03"{return None;}let corte=get_t(&mut l)?;
        let n=l.u64()?;if n!=bs.quantidade()as u64{return None;}
        let mut cotas=vec![];for _ in 0..n{let id=l.u64()?;let a=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let b=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);
            if a>b||b>=bs.get(id)?.quantidade_camadas()-1||bs.camada(id)?!=a||cotas.last().is_some_and(|&(j,_,_)|j>=id){return None;}cotas.push((id,a,b));}
        let mut referencias=vec![];if v!=b"V21COT01"{let nr=l.u64()?;if (v==b"V21COT02"&&nr!=2)||(v==b"V21COT03"&&(nr<3||nr>d.len()as u64/24)){return None;}for _ in 0..nr{referencias.push(get_t(&mut l)?);}if v==b"V21COT03"&&referencias.windows(2).any(|w|(w[0].base,w[0].atraso)>=(w[1].base,w[1].atraso)){return None;}}
        if !l.fim(){return None;}let x=Self{corte,cotas,referencias};if x.checkpoint()!=d{return None;}Some(x)
    }
    pub(super) fn restaurar<E:Copy+Eq>(d:&[u8],bs:&BrotosEmCurso,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>)->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::get_t;
        use super::ustr_encaminhamento::LeitorSinal;
        let mut l=LeitorSinal::novo(d);let v=l.ler(8)?;if v!=b"V21COT01"&&v!=b"V21COT02"&&v!=b"V21COT03"{return None;}let corte=get_t(&mut l)?;
        let n=l.u64()?;if n!=bs.quantidade()as u64{return None;}
        for _ in 0..n{l.ler(40)?;}
        let x=if v==b"V21COT01"{Self::propor(bs,a,corte)?}else if v==b"V21COT02"{if l.u64()?!=2{return None;}let refs=[get_t(&mut l)?,get_t(&mut l)?];Self::propor_lote(bs,a,corte,&refs)?}else{let nr=l.u64()?;if nr<3||nr>d.len()as u64/24{return None;}let mut refs=vec![];for _ in 0..nr{refs.push(get_t(&mut l)?);}Self::propor_trecho(bs,a,corte,&refs)?};
        if !l.fim()||x.checkpoint()!=d{return None;}Some(x)
    }
}

#[test]
fn s508_cadastro_brotos_sem_teto(){
    use crate::adam::pcrt::intervalo_causal::{TempoDependente,BaseTemporal};
    let t=TempoDependente{base:BaseTemporal(0),atraso:crate::Duracao::de_femtossegundos(0)};
    let novo=|id,x:i64|{let o=Voxel::novo(x,0,0);let f=BrotoRetiradaSuperficial::nova(o,8,Voxel::novo(x+10,0,0),1,Voxel::novo(x+9,0,0),Voxel::novo(x+8,0,0),Voxel::novo(x-7,0,0),0).unwrap();RegistroBrotamentoMaterial::novo(id,id,BrotoDependenteCandidato::novo(f,t).unwrap())};
    let mut x=BrotosEmCurso::novo();
    for id in 0..33{x.admitir(novo(id,id as i64*13_000_000)).ok().unwrap();}
    assert_eq!(x.quantidade(),33);x.publicar_prefixo(1,1).unwrap();
    assert!(matches!(x.admitir(novo(34,1)),Err((ErroCadastroBroto::RefinarVolume,_))));
    assert_eq!(x.quantidade(),33);let d=x.checkpoint(1<<20).unwrap();let y=BrotosEmCurso::restaurar_checkpoint(&d,1<<20,100).unwrap();
    assert_eq!(d,y.checkpoint(1<<20).unwrap());assert_eq!(y.camada(1),Some(1));assert_eq!(y.camada(2),Some(0));
    println!("S508 cadastro sem teto artificial, 33 brotos instrumentalmente disjuntos, refinamento requerido em envolvente sobreposta");
}

#[test]
fn s514_separacao_voxel_face_soma(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    let o=Voxel::novo(0,0,0);let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let base=BaseTemporal(0);let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(t(100),t(900000000000)).unwrap()).unwrap();
    let ini=TempoDependente{base,atraso:dt(0)};
    let f=BrotoRetiradaSuperficial::nova(o,8,Voxel::novo(10,0,0),1,Voxel::novo(9,0,0),Voxel::novo(8,0,0),Voxel::novo(-7,0,0),0).unwrap();
    let br=RegistroBrotamentoMaterial::novo(1,2,BrotoDependenteCandidato::novo(f,ini).unwrap());
    assert!(!br.certificar_separacao_soma(br.centro(),1,10000).unwrap());
    assert!(!br.certificar_separacao_soma(Voxel::novo(8,0,0),1,10000).unwrap());
    assert!(br.certificar_separacao_soma(Voxel::novo(11,0,0),1,10000).unwrap());
    assert!(br.certificar_saida_soma(Voxel::novo(11,0,0),10000).unwrap());
    assert!(!br.certificar_saida_soma(Voxel::novo(9,0,0),10000).unwrap());
    assert!(!br.certificar_saida_soma(Voxel::novo(12,0,0),10000).unwrap());
    // Mesmo centro livre para r=1, ao crescer para r=2 volta
    // a tocar a mãe. Nem maturidade nem separação são permanentes.
    assert!(!br.certificar_separacao_soma(Voxel::novo(11,0,0),2,10000).unwrap());
    let mut direcoes=0;let mut passos=0;
    for x in -1i64..=1{for y in -1i64..=1{for z in -1i64..=1{
        let dir=[x,y,z];if dir.into_iter().filter(|&x|x!=0).count()!=2{continue;}
        // Empregar a geometria vigente S475, não o antigo
        // modelo de débito aberto S470 (rejeitado depois).
        let eixos=dir.iter().enumerate().filter(|(_,x)|**x!=0).map(|(i,_)|i).collect::<Vec<_>>();
        let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
        let d=o.deslocar(-x*2_474_873,-y*2_474_873,-z*2_474_873).unwrap();
        let mut geo=None;
        for (u,w) in [(0,0),(-1,0),(0,-1),(1,-1),(-1,1),(-1,-1)]{
            let mut p=dir.map(|x|x*k);p[eixos[0]]+=dir[eixos[0]]*u;p[eixos[1]]+=dir[eixos[1]]*w;
            let c=o.deslocar(p[0],p[1],p[2]).unwrap();
            let Some((face,raiz))=testemunhar_face_broto_refinada(o,4_000_000,c,500_000,300000).unwrap()else{continue;};
            let eixo=[raiz.x!=face.x,raiz.y!=face.y,raiz.z!=face.z].into_iter().position(|x|x).unwrap();
            if let Some(f)=BrotoRetiradaSuperficial::nova(o,4_000_000,c,500_000,raiz,face,d,eixo){geo=Some((c,f));break;}
        }
        let (c,f)=geo.expect("geometria S475");
        let b=RegistroBrotamentoMaterial::novo(1,2,BrotoDependenteCandidato::novo(f,ini).unwrap());
        assert!(!b.certificar_separacao_soma(c,500_000,300000).unwrap());
        // A primeira posição de prova é somente uma testemunha,
        // não o caminho real, que ainda precisa ser testado.
        let mut separou=false;
        for k in 1..=4{
            let centro=c.deslocar(x*k,y*k,z*k).unwrap();
            if b.certificar_separacao_soma(centro,500_000,300000).unwrap(){passos+=k;separou=true;break;}
        }
        assert!(separou);direcoes+=1;
    }}}
    assert_eq!(direcoes,12);
    println!("S514 separação discreta de soma: {direcoes} direções, {passos} passos testemunhados; crescimento e varredura ainda exigem guardas");
}

#[test]
fn s524_recuperacao_sem_backlog(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    let o=Voxel::novo(0,0,0);let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let base=BaseTemporal(0);let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(t(100),t(900000000000)).unwrap()).unwrap();
    let ini=TempoDependente{base,atraso:dt(0)};
    let f=BrotoRetiradaSuperficial::nova(o,8,Voxel::novo(10,0,0),1,Voxel::novo(9,0,0),Voxel::novo(8,0,0),Voxel::novo(-7,0,0),0).unwrap();
    let b=RegistroBrotamentoMaterial::novo(1,2,BrotoDependenteCandidato::novo(f,ini).unwrap());
    let fim=b.fim_formacao().unwrap();let mut r=RecuperacaoMaterna::nova(b,fim,&a).unwrap();
    let primeira=r.proxima().unwrap();let antes=primeira.atraso.femtossegundos()-fim.atraso.femtossegundos();
    assert_eq!(r.limite_proposto(&a,primeira),Some(1));
    assert!(!r.confirmar(&a,primeira,1,|_,_,_|false));assert!(r.pausar(&a,primeira));
    let livre=primeira.somar(super::parametros::USTR_RECUPERACAO_VOLUME).unwrap();
    let debitado=Voxel::novo(-8,0,0);
    assert!(!r.materna(debitado).unwrap());assert_eq!(r.limite_proposto(&a,livre),Some(0));assert!(r.proxima().is_none());
    let raw=r.checkpoint();let mut r=RecuperacaoMaterna::restaurar_checkpoint(&raw,&a).unwrap();assert_eq!(r.checkpoint(),raw);
    assert!(r.retomar(&a,livre));let p=r.proxima().unwrap();assert_eq!(p.atraso.femtossegundos()-livre.atraso.femtossegundos(),antes);
    assert_eq!(r.limite_proposto(&a,livre),Some(0));assert_eq!(r.limite_proposto(&a,p),Some(1));
    assert!(r.confirmar(&a,p,1,|_,_,_|true));
    assert_eq!(r.recuperadas,1);
    let n=r.quantidade_camadas();let final_rec=livre.somar(super::parametros::USTR_RECUPERACAO_VOLUME).unwrap();
    assert_eq!(r.limite_proposto(&a,final_rec),Some(n));
    assert!(r.confirmar(&a,final_rec,n,|_,_,_|true));assert!(r.materna(debitado).unwrap());assert!(r.proxima().is_none());
    println!("S524 recuperação materna bloqueada: sem reposição na espera, reinício da próxima camada e checkpoint preservados");
}

 
/// S526: fronteira de matéria no primeiro desprendimento.
/// É uma transição proposta e validável, não um integrador
/// funcional. Preserva o débito da mãe e substitui a esfera
/// antiga pela esfera efetivamente deslocada. O segmento suave
/// inteiro permanece, não reinicia a aceleração a cada voxel.
/// Não libera a fase antes da última camada e da prova de
/// toda a varredura material pelo consumidor da agenda comum.
/// S554: candidato à próxima fronteira das três dinâmicas
/// pós-desprendimento. Uma única proposta conjunta, sem decidir
/// colisão pela ordem arbitrária dos relógios.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct FrentePosBroto{
    pub(super) tempo:crate::adam::pcrt::intervalo_causal::TempoDependente,
    pub(super) recuperadas:u128,
    pub(super) passos:u64,
    pub(super) raio:u64,
    pub(super) centro:Voxel,
}
#[cfg(feature="certificacao-numerica")]
#[cfg_attr(test,derive(Clone))]
pub(super) struct PosBrotoMaterial{
    recuperacao:RecuperacaoMaterna,
    migracao:super::uint_material_candidato::MigracaoSuaveUint,
    expansao:super::uint_material_candidato::RelogioExpansaoUint,
    publicado:crate::adam::pcrt::intervalo_causal::TempoDependente,
}
#[cfg(feature="certificacao-numerica")]
impl PosBrotoMaterial{
    pub(super) fn novo<E:Copy+Eq>(b:RegistroBrotamentoMaterial,camada:u128,
        mut mig:super::uint_material_candidato::MigracaoSuaveUint,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,max:u64,
        guarda:impl FnOnce(Voxel,Voxel,u64)->bool)->Option<Self>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if camada.checked_add(1)?!=b.quantidade_camadas()||mig.passos_confirmados()!=0||mig.centro()?!=b.centro()||
            !matches!(a.ordem(b.fim_formacao()?,mig.tempo_passo(0)?).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||
            a.ordem(mig.tempo_passo(1)?,t).ok()?!=OrdemProvada::MesmoQuantum{return None;}
        let c=b.centro();let destino=mig.centro_no_passo(1)?;let raio=b.raio_semente();
        if raio!=super::parametros::UINT_SEMENTE_DIAMETRO_PM as u64/2||
            !b.certificar_saida_soma(destino,max).ok()?{return None;}
        if !mig.confirmar(a,t,1,|_,l,h|l==0&&h==1&&guarda(c,destino,raio)){return None;}
        let recuperacao=RecuperacaoMaterna::nova(b,t,a)?;
        Some(Self{recuperacao,migracao:mig,expansao:super::uint_material_candidato::RelogioExpansaoUint::novo(t),publicado:t})
    }
    pub(super) fn consultar_atual<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,p:Voxel,mut estatico:super::ustr_material_rede::ConsultaMaterial)
        ->Option<ConsultaBrotamentoMaterial>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use ConsultaBrotamentoMaterial::*;
        // Não revelar posição presumida futura nem retroprojetar.
        if a.ordem(self.publicado,t).ok()?!=OrdemProvada::MesmoQuantum{return Some(FasePosteriorPendente);}
        let b=&self.recuperacao.broto;let f=&b.geometria.forma;
        if esfera_inteira(f.mae,p,f.rm as u64){
            if estatico.indeterminados.iter().any(|v|v.unidade==b.mae){return Some(Refinar);}
            let mut achou=false;let materna=self.recuperacao.materna(p)?;
            for v in &mut estatico.certos{if v.unidade==b.mae&&v.soma{
                achou=true;v.soma=materna;if !materna&&!v.prolongamentos.is_empty(){return Some(Conflito);}
            }}
            if !achou{return Some(Refinar);}
            estatico.certos.retain(|v|v.soma||!v.prolongamentos.is_empty());
        }
        let filha=if esfera_inteira(self.migracao.centro()?,p,self.expansao.raio()){
            if !estatico.certos.is_empty(){return Some(Conflito);}
            if !estatico.indeterminados.is_empty(){return Some(Refinar);}
            Some(b.broto)
        }else{None};
        Some(Definida{ustrs:estatico,broto:filha})
    }
    fn envolvente_corpos(&self,f:Option<FrentePosBroto>)->Option<crate::espaco::influencia::Caixa>{
        use crate::espaco::influencia::Caixa;
        let (c,r,_)=self.estado_fisico()?;let f0=Caixa::ponto(c).expandir(r as u128).ok()?;
        let mae=Caixa::ponto(self.broto_original().mae_centro()).expandir(self.broto_original().geometria.forma.rm as u128).ok()?;
        let unir=|a:Caixa,b:Caixa|Caixa::nova(
            Voxel::novo(a.min().x.min(b.min().x),a.min().y.min(b.min().y),a.min().z.min(b.min().z)),
            Voxel::novo(a.max().x.max(b.max().x),a.max().y.max(b.max().y),a.max().z.max(b.max().z))).ok();
        let u=unir(f0,mae)?;
        if let Some(f)=f{unir(u,Caixa::ponto(f.centro).expandir(f.raio as u128).ok()?)}else{Some(u)}
    }
    /// S704: domínio mutável pós-desprendimento (o débito
    /// materno continua exclusivo); candidata varredura é a
    /// união da caixa de esfera atual e proposta, não do soma.
    /// Apoio conservado por cautela. Só sonda prospectiva.
    fn dominios_pos_mutaveis(&self,f:Option<FrentePosBroto>)->Option<[crate::espaco::influencia::Caixa;3]>{
        use crate::espaco::influencia::Caixa;
        let [debito,_,apoio]=self.broto_original().caixas_mutacao_e_apoio()?;
        let (c,r,_)=self.estado_fisico()?;
        let a=Caixa::ponto(c).expandir(r as u128).ok()?;
        let esfera=if let Some(f)=f{
            let b=Caixa::ponto(f.centro).expandir(f.raio as u128).ok()?;
            Caixa::nova(Voxel::novo(a.min().x.min(b.min().x),a.min().y.min(b.min().y),a.min().z.min(b.min().z)),
                Voxel::novo(a.max().x.max(b.max().x),a.max().y.max(b.max().y),a.max().z.max(b.max().z))).ok()?
        }else{a};
        Some([debito,esfera,apoio])
    }
    fn dominios_independentes_de_ativo(&self,b:&RegistroBrotamentoMaterial,f:Option<FrentePosBroto>)->Option<bool>{
        if self.broto_original().mae_id()!=b.mae_id()||self.broto_original().mae_centro()!=b.mae_centro(){return Some(false);}
        let a=self.dominios_pos_mutaveis(f)?;let z=b.caixas_mutacao_e_apoio()?;
        Some(a.iter().all(|&x|z.iter().all(|&y|x.distancia_minima_pm(y)>1)))
    }
    pub(super) fn broto_original(&self)->&RegistroBrotamentoMaterial{&self.recuperacao.broto}
    pub(super) fn envolvente_atual(&self)->Option<crate::espaco::influencia::Caixa>{self.envolvente_corpos(None)}
    /// S663: inclui estado anterior, próxima esfera e soma
    /// materno nominal. Usada apenas para excluir interações;
    /// não certifica liberdade material de todo o paralelepípedo.
    pub(super) fn envolvente_varrida(&self,f:FrentePosBroto)->Option<crate::espaco::influencia::Caixa>{self.envolvente_corpos(Some(f))}
    /// S664: superset histórico da formação e percurso radial
    /// monotônico confirmado. Se houver futuro replanejamento,
    /// conservar a união histórica; não presumir matéria na caixa.
    pub(super) fn envolvente_historica_radial(&self)->Option<crate::espaco::influencia::Caixa>{
        use crate::espaco::influencia::Caixa;
        let (_,r,_)=self.estado_fisico()?;let origem=self.broto_original().centro();
        if self.migracao.centro_no_passo(0)?!=origem{return None;}
        let a=self.broto_original().envolvente()?;
        let b=self.migracao.caixa_percurso_ate(self.migracao.passos_confirmados(),u128::from(r))?;
        Caixa::nova(Voxel::novo(a.min().x.min(b.min().x),a.min().y.min(b.min().y),a.min().z.min(b.min().z)),
            Voxel::novo(a.max().x.max(b.max().x),a.max().y.max(b.max().y),a.max().z.max(b.max().z))).ok()
    }
    /// S741: superconjunto de toda migração radial candidata
    /// inclusive o raio maduro e soma original. Não ocupa o
    /// destino; apenas exclui interferência concorrente.
    pub(super) fn envolvente_migracao_candidata_total(&self)->Option<crate::espaco::influencia::Caixa>{
        use crate::espaco::influencia::Caixa;
        let origem=self.broto_original().centro();
        if self.migracao.centro_no_passo(0)?!=origem{return None;}
        let a=self.broto_original().envolvente()?;
        let b=self.migracao.caixa_percurso_ate(self.migracao.total_passos(),u128::try_from(super::parametros::UINT_DIAMETRO_PM/2).ok()?)?;
        Caixa::nova(Voxel::novo(a.min().x.min(b.min().x),a.min().y.min(b.min().y),a.min().z.min(b.min().z)),Voxel::novo(a.max().x.max(b.max().x),a.max().y.max(b.max().y),a.max().z.max(b.max().z))).ok()
    }
    /// S794: envolvente prospectiva, NÃO publica matéria.
    /// O raio inclui todo crescimento possível (inclusive
    /// eventual retomada da pausa) e 1pm de margem de contato.
    #[cfg(test)]
    pub(super) fn s794_envolvente_ate<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<(Voxel,u64,u64,crate::espaco::influencia::Caixa)>{
        use crate::espaco::influencia::Caixa;
        let (c,r,_)=self.estado_fisico()?;
        let (lo,hi)=a.diferenca_limites(self.publicado,t).ok()?;
        if lo<0||hi<lo{return None;}
        let dt=u128::try_from(hi).ok()?;
        let taxa=super::parametros::UINT_EXPANSAO_RAIO_FS_PM;
        let teto=(u128::from(r).checked_add(dt/taxa+u128::from(dt%taxa!=0))?).min((super::parametros::UINT_DIAMETRO_PM/2) as u128).checked_add(1)?;
        let k=self.migracao.limite_proposto(a,t)?;
        let percurso=self.migracao.caixa_percurso_ate(k,0)?;
        let (l,h)=(percurso.min(),percurso.max());
        // A soma das diferenças absolutas é cota superior
        // da distância euclidiana de todo centro permitido.
        let deslocamento=[c.x.abs_diff(l.x).max(c.x.abs_diff(h.x)),c.y.abs_diff(l.y).max(c.y.abs_diff(h.y)),c.z.abs_diff(l.z).max(c.z.abs_diff(h.z))].into_iter().try_fold(0u128,|x,y|x.checked_add(u128::from(y)))?;
        let raio=u64::try_from(teto.checked_add(deslocamento)?).ok()?;
        let caixa=Caixa::ponto(c).expandir(u128::from(raio)).ok()?;
        Some((c,raio,k,caixa))
    }
    #[cfg(test)]
    pub(super) fn s794_fim_migracao(&self)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{
        self.migracao.tempo_passo(self.migracao.total_passos())
    }
    pub(super) fn estado_fisico(&self)->Option<(Voxel,u64,u128)>{Some((self.migracao.centro()?,self.expansao.raio(),self.recuperacao.recuperadas))}
    pub(super) fn tempo_publicado(&self)->crate::adam::pcrt::intervalo_causal::TempoDependente{self.publicado}
    /// S660: a mesma matéria certificada pode ser lida num corte
    /// de OUTRA unidade, estritamente antes da próxima fronteira.
    /// Nunca antecipa deslocamento, expansão ou recuperação.
    pub(super) fn estado_fisico_no_corte<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<(Voxel,u64,u128)>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        match a.ordem(self.publicado,t).ok()?{
            OrdemProvada::MesmoQuantum=>self.estado_fisico(),
            OrdemProvada::Antes=>{
                if a.ordem(t,self.proxima_frente(a)?.tempo).ok()?==OrdemProvada::Antes{self.estado_fisico()}else{None}
            },
            _=>None,
        }
    }
    /// A recusa de uma envolvente não é impedimento. Só um
    /// voxel pertencente à esfera filha proposta E à matéria
    /// efetiva da mãe (considerando débito e recuperação) é
    /// testemunha positiva de colisão. Ausência de testemunha
    /// aqui NÃO prova estado livre.
    #[cfg(test)]
    pub(super) fn s782_sondar_lente_nominal(&self,f:FrentePosBroto,max:u64)->Result<(Option<Voxel>,bool),ErroVolume>{
        let m=&self.recuperacao.broto.geometria.forma;
        intersecao_duas_esferas(m.mae,m.rm as u64,f.centro,f.raio,max)
    }
    #[cfg(test)]
    pub(super) fn s809_testemunha_valida(&self,f:FrentePosBroto,p:Voxel)->bool{
        f.recuperadas>=self.recuperacao.recuperadas&&f.recuperadas<=self.recuperacao.quantidade_camadas()&&
            esfera_inteira(f.centro,p,f.raio)&&self.recuperacao.materna_na_camada(p,f.recuperadas)==Some(true)
    }
    pub(super) fn testemunha_materna(&self,f:FrentePosBroto,max:u64)->Option<Voxel>{
        let b=&self.recuperacao.broto;let m=&b.geometria.forma;
        if f.recuperadas<self.recuperacao.recuperadas||f.recuperadas>self.recuperacao.quantidade_camadas(){return None;}
        let (p,_)=intersecao_duas_esferas(m.mae,m.rm as u64,f.centro,f.raio,max).ok()?;
        #[cfg(test)]
        if std::env::var_os("V21_S789_FATIAS").is_some(){
            if let Some(p)=p{if !self.recuperacao.materna_na_camada(p,f.recuperadas)?{println!("S789 nominal {p:?} não pertence à mãe efetiva; sem afirmar liberdade");}}
        }
        let p=p?;
        (esfera_inteira(f.centro,p,f.raio)&&self.recuperacao.materna_na_camada(p,f.recuperadas)?).then_some(p)
    }
    /// Sonda espacial da próxima expansão pausada, no centro e
    /// volume atualmente publicados. Não é evento nem confirma
    /// matéria: o consumidor prova liberação para reiniciar relógio.
    pub(super) fn sonda_expansao_pausada(&self)->Option<FrentePosBroto>{
        if !self.expansao.pausada(){return None;}
        Some(FrentePosBroto{tempo:self.publicado,recuperadas:self.recuperacao.recuperadas,passos:self.migracao.passos_confirmados(),
            raio:self.expansao.raio().checked_add(1)?,centro:self.migracao.centro()?})
    }
    /// Continuação dos relógios ativos. Colisão ou
    /// precedência desconhecida mantém o estado anterior; a
    /// agenda consumidor deve decidir a matéria, inclusive
    /// outras unidades, em todo o intervalo varrido.
    pub(super) fn proxima_frente<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>)->Option<FrentePosBroto>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let ts=[self.recuperacao.proxima(),self.migracao.tempo_passo(self.migracao.passos_confirmados().checked_add(1)?),self.expansao.proximo()];
        let mut t=None;
        for x in ts.into_iter().flatten(){
            if a.ordem(self.publicado,x).ok()?!=OrdemProvada::Antes{return None;}
            if let Some(y)=t{match a.ordem(x,y).ok()?{
                OrdemProvada::Antes=>t=Some(x),OrdemProvada::Depois|OrdemProvada::MesmoQuantum=>{},_=>return None,
            }}else{t=Some(x);}
        }
        let t=t?;
        let r=self.recuperacao.limite_proposto(a,t)?;let m=self.migracao.limite_proposto(a,t)?;let e=self.expansao.limite_proposto(a,t)?;
        if r>self.recuperacao.recuperadas.checked_add(1)?||m>self.migracao.passos_confirmados().checked_add(1)?||e>self.expansao.raio().checked_add(1)?||
            (r==self.recuperacao.recuperadas&&m==self.migracao.passos_confirmados()&&e==self.expansao.raio()){return None;}
        Some(FrentePosBroto{tempo:t,recuperadas:r,passos:m,raio:e,centro:self.migracao.centro_no_passo(m)?})
    }
    pub(super) fn confirmar_frente<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        f:FrentePosBroto,guarda:impl FnOnce(&Self,FrentePosBroto)->bool)->bool{
        if self.proxima_frente(a)!=Some(f)||!guarda(self,f){return false;}
        // A guarda conjunta é a única autoridade material. Ensaiar
        // todas mudanças em cópias, sem publicar estado parcial.
        let Some(mut rec)=RecuperacaoMaterna::restaurar_checkpoint(&self.recuperacao.checkpoint(),a)else{return false;};
        let mut mig=self.migracao;let mut exp=self.expansao;
        if f.recuperadas!=rec.recuperadas&&!rec.confirmar(a,f.tempo,f.recuperadas,|_,_,_|true){return false;}
        if f.passos!=mig.passos_confirmados()&&!mig.confirmar(a,f.tempo,f.passos,|_,_,_|true){return false;}
        if f.raio!=exp.raio()&&!exp.confirmar(a,f.tempo,f.raio,|_,_|true){return false;}
        self.recuperacao=rec;self.migracao=mig;self.expansao=exp;self.publicado=f.tempo;true
    }
    /// S738: lote de fronteiras próprias, centro imóvel. O alvo
    /// precisa ser fronteira efetiva de um relógio, não prazo
    /// arbitrário. O consumidor prova ausência de qualquer
    /// interação no intervalo, inclusive contatos no raio final.
    pub(super) fn propor_lote_estatico<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<FrentePosBroto>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if a.ordem(self.publicado,t).ok()?!=OrdemProvada::Antes{return None;}
        let (c,r,n)=self.estado_fisico()?;
        let passos=self.migracao.passos_confirmados();
        if let Some(x)=self.migracao.tempo_passo(passos.checked_add(1)?){if a.ordem(t,x).ok()?!=OrdemProvada::Antes{return None;}}
        if self.migracao.limite_proposto(a,t)!=Some(passos){return None;}
        let rec=self.recuperacao.limite_proposto(a,t)?;let raio=self.expansao.limite_proposto(a,t)?;
        if rec==n&&raio==r{return None;}
        let mut fronteira=false;
        if rec>n{
            let k=rec.checked_sub(self.recuperacao.base)?;
            let z=k.checked_mul(super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos())?;let tot=self.recuperacao.quantidade_camadas();if tot==0{return None;}
            let x=self.recuperacao.epoca.somar(crate::Duracao::de_femtossegundos(z/tot+u128::from(z%tot!=0))).ok()?;
            fronteira|=a.ordem(t,x).ok()?==OrdemProvada::MesmoQuantum;
        }
        if raio>r{
            let n=raio.checked_sub(r)?.checked_sub(1)?;let dt=u128::from(n).checked_mul(super::parametros::UINT_EXPANSAO_RAIO_FS_PM)?;
            let x=self.expansao.proximo()?.somar(crate::Duracao::de_femtossegundos(dt)).ok()?;
            fronteira|=a.ordem(t,x).ok()?==OrdemProvada::MesmoQuantum;
        }
        fronteira.then_some(FrentePosBroto{tempo:t,recuperadas:rec,passos,raio,centro:c})
    }

    /// S745: obter a última fronteira física própria até o corte comum.
    /// Não atribuir a uma filha o instante da outra.
    pub(super) fn proxima_migracao(&self)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{
        self.migracao.tempo_passo(self.migracao.passos_confirmados().checked_add(1)?)
    }
    pub(super) fn proxima_expansao(&self)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{
        self.expansao.proximo()
    }
    pub(super) fn propor_lote_estatico_ate<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<FrentePosBroto>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let (_,r,n)=self.estado_fisico()?;let passos=self.migracao.passos_confirmados();
        if self.migracao.limite_proposto(a,t)!=Some(passos){return None;}
        if let Some(x)=self.migracao.tempo_passo(passos.checked_add(1)?){if a.ordem(t,x).ok()?!=OrdemProvada::Antes{return None;}}
        let rec=self.recuperacao.limite_proposto(a,t)?;let raio=self.expansao.limite_proposto(a,t)?;
        let mut ultimo=None;
        if rec>n{
            let k=rec.checked_sub(self.recuperacao.base)?;
            let z=k.checked_mul(super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos())?;
            let tot=self.recuperacao.quantidade_camadas();if tot==0{return None;}
            ultimo=Some(self.recuperacao.epoca.somar(crate::Duracao::de_femtossegundos(z/tot+u128::from(z%tot!=0))).ok()?);
        }
        if raio>r{
            let k=raio.checked_sub(r)?.checked_sub(1)?;let dt=u128::from(k).checked_mul(super::parametros::UINT_EXPANSAO_RAIO_FS_PM)?;
            let x=self.expansao.proximo()?.somar(crate::Duracao::de_femtossegundos(dt)).ok()?;
            ultimo=Some(if let Some(y)=ultimo{match a.ordem(x,y).ok()?{OrdemProvada::Depois=>x,OrdemProvada::Antes|OrdemProvada::MesmoQuantum=>y,_=>return None}}else{x});
        }
        let x=ultimo?;
        if !matches!(a.ordem(x,t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
        let f=self.propor_lote_estatico(a,x)?;
        if (f.recuperadas,f.raio)!=(rec,raio){return None;}
        Some(f)
    }

    pub(super) fn confirmar_lote_estatico<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        f:FrentePosBroto,guarda:impl FnOnce(&Self,FrentePosBroto)->bool)->bool{
        if self.propor_lote_estatico(a,f.tempo)!=Some(f)||!guarda(self,f){return false;}
        let Some(mut rec)=RecuperacaoMaterna::restaurar_checkpoint(&self.recuperacao.checkpoint(),a)else{return false;};
        let mut exp=self.expansao;
        if f.recuperadas!=rec.recuperadas&&!rec.confirmar(a,f.tempo,f.recuperadas,|_,_,_|true){return false;}
        if f.raio!=exp.raio()&&!exp.confirmar(a,f.tempo,f.raio,|_,_|true){return false;}
        self.recuperacao=rec;self.expansao=exp;self.publicado=f.tempo;true
    }

    /// S603: escolher a ÚLTIMA fronteira de recuperação antes
    /// de uma fronteira independente. O limite externo é a
    /// primeira interação possível, nunca um prazo arbitrário.
    /// A proposta não publica matéria nem autoriza o salto.
    pub(super) fn propor_lote_recuperacao<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        limite_externo:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<FrentePosBroto>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if !self.expansao.pausada()||self.recuperacao.pausada{return None;}
        let s=self.sonda_expansao_pausada()?;self.testemunha_materna(s,300000)?;
        let m=self.migracao.tempo_passo(self.migracao.passos_confirmados().checked_add(1)?);
        let n=self.recuperacao.quantidade_camadas();if n==0{return None;}
        let tempo=|k:u128|{let z=k.checked_sub(self.recuperacao.base)?.checked_mul(super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos())?;
            self.recuperacao.epoca.somar(crate::Duracao::de_femtossegundos(z/n+u128::from(z%n!=0))).ok()};
        let (mut lo,mut hi)=(self.recuperacao.recuperadas,n);
        while lo<hi{
            let mid=lo+(hi-lo+1)/2;let t=tempo(mid)?;
            let livre=a.ordem(t,limite_externo).ok()?==OrdemProvada::Antes&&
                m.is_none_or(|p|a.ordem(t,p).ok()==Some(OrdemProvada::Antes));
            if livre{lo=mid;}else{hi=mid-1;}
        }
        if lo<=self.recuperacao.recuperadas{return None;}
        let t=tempo(lo)?;
        if a.ordem(self.publicado,t).ok()?!=OrdemProvada::Antes{return None;}
        Some(FrentePosBroto{tempo:t,recuperadas:lo,passos:self.migracao.passos_confirmados(),raio:self.expansao.raio(),centro:self.migracao.centro()?})
    }

    /// S601: lote de recuperação isolada. A filha está imóvel,
    /// expansão pausada por testemunha ainda ocupada pela mãe.
    /// Como a matéria recuperada só cresce, essa testemunha não
    /// desaparece no bloco. Não atravessar fronteira de migração,
    /// nem confirmar sem guarda de todo o volume e intervalo.
    /// Consumidor deve excluir TODAS interações externas no bloco.
    pub(super) fn confirmar_lote_recuperacao<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        f:FrentePosBroto,guarda:impl FnOnce(&Self,FrentePosBroto)->bool)->bool{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if a.ordem(self.publicado,f.tempo).ok()!=Some(OrdemProvada::Antes)||
            !self.expansao.pausada()||self.recuperacao.pausada||f.recuperadas<=self.recuperacao.recuperadas||
            self.recuperacao.limite_proposto(a,f.tempo)!=Some(f.recuperadas)||
            f.passos!=self.migracao.passos_confirmados()||f.raio!=self.expansao.raio()||
            Some(f.centro)!=self.migracao.centro(){return false;}
        if let Some(p)=self.migracao.tempo_passo(self.migracao.passos_confirmados().saturating_add(1)){
            if a.ordem(f.tempo,p).ok()!=Some(OrdemProvada::Antes){return false;}
        }
        let Some(k)=f.recuperadas.checked_sub(self.recuperacao.base)else{return false;};
        let Some(z)=k.checked_mul(super::parametros::USTR_RECUPERACAO_VOLUME.femtossegundos())else{return false;};
        let n=self.recuperacao.quantidade_camadas();if n==0{return false;}
        let Ok(t)=self.recuperacao.epoca.somar(crate::Duracao::de_femtossegundos(z/n+u128::from(z%n!=0)))else{return false;};
        if a.ordem(t,f.tempo).ok()!=Some(OrdemProvada::MesmoQuantum){return false;}
        let Some(sonda)=self.sonda_expansao_pausada()else{return false;};
        if self.testemunha_materna(sonda,300000).is_none()||!guarda(self,f){return false;}
        let Some(mut rec)=RecuperacaoMaterna::restaurar_checkpoint(&self.recuperacao.checkpoint(),a)else{return false;};
        if !rec.confirmar(a,f.tempo,f.recuperadas,|_,_,_|true){return false;}
        self.recuperacao=rec;self.publicado=f.tempo;true
    }

    /// S558: somente impedimento físico comprovado de UMA
    /// fronteira isolada permite pausar. Se há movimentos
    /// simultâneos, avaliar todos juntos; não inferir bloqueio de
    /// uma simples recusa de certificação. A migração não recebe
    /// pausa/reinício arbitrário (precisa novo trecho certificado).
    pub(super) fn pausar_frente_unica<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        f:FrentePosBroto,impedimento:impl FnOnce(&Self,FrentePosBroto)->bool)->bool{
        if self.proxima_frente(a)!=Some(f)||f.passos!=self.migracao.passos_confirmados(){return false;}
        let rec=f.recuperadas!=self.recuperacao.recuperadas;let exp=f.raio!=self.expansao.raio();
        if rec==exp||!impedimento(self,f){return false;}
        if rec{if !self.recuperacao.pausar(a,f.tempo){return false;}}
        else if !self.expansao.pausar(a,f.tempo){return false;}
        self.publicado=f.tempo;true
    }
    /// Retomada física da(s) dinâmica(s) pausada(s) sem recuperar
    /// atraso. Nenhum outro relógio pode vencer antes ou no mesmo
    /// quantum; nesse caso exige consumidor de lote simultâneo.
    pub(super) fn retomar_relogios<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,rec:bool,exp:bool,
        livre:impl FnOnce(&Self,bool,bool)->bool)->bool{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if (!rec&&!exp)||(rec&&!self.recuperacao.pausada)||(exp&&!self.expansao.pausada())||
            !matches!(a.ordem(self.publicado,t).ok(),Some(OrdemProvada::Antes|OrdemProvada::MesmoQuantum)){return false;}
        let Some(k)=self.migracao.passos_confirmados().checked_add(1)else{return false;};
        for p in [self.recuperacao.proxima(),self.migracao.tempo_passo(k),self.expansao.proximo()].into_iter().flatten(){
            if a.ordem(t,p).ok()!=Some(OrdemProvada::Antes){return false;}
        }
        if !livre(self,rec,exp){return false;}
        let Some(mut r)=RecuperacaoMaterna::restaurar_checkpoint(&self.recuperacao.checkpoint(),a)else{return false;};
        let mut e=self.expansao;
        if rec&&!r.retomar(a,t){return false;}if exp&&!e.retomar(a,t){return false;}
        self.recuperacao=r;self.expansao=e;self.publicado=t;true
    }
    pub(super) fn checkpoint(&self)->Vec<u8>{
        use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::put_t;
        let mut b=if self.recuperacao.epoca!=self.recuperacao.inicio||self.expansao.epoca()!=self.recuperacao.inicio{b"V21POS03".to_vec()}else if self.publicado==self.recuperacao.inicio{b"V21POS01".to_vec()}else{b"V21POS02".to_vec()};for x in [self.recuperacao.checkpoint(),self.migracao.checkpoint(),self.expansao.checkpoint()]{b.extend((x.len()as u64).to_le_bytes());b.extend(x);}
        put_t(&mut b,self.publicado);b
    }
    pub(super) fn restaurar_checkpoint<E:Copy+Eq>(raw:&[u8],a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;use crate::adam::pcrt::intervalo_causal::{OrdemProvada,checkpoint_intervalos::get_t};
        let mut l=LeitorSinal::novo(raw);let v=l.ler(8)?;let inicial=v==b"V21POS01";let pausas=v==b"V21POS03";if !inicial&&!pausas&&v!=b"V21POS02"{return None;}
        let n=usize::try_from(l.u64()?).ok()?;let rec=RecuperacaoMaterna::restaurar_checkpoint(l.ler(n)?,a)?;
        let n=usize::try_from(l.u64()?).ok()?;let mig=super::uint_material_candidato::MigracaoSuaveUint::restaurar_checkpoint(l.ler(n)?)?;
        let n=usize::try_from(l.u64()?).ok()?;let exp=super::uint_material_candidato::RelogioExpansaoUint::restaurar_checkpoint(l.ler(n)?)?;
        let t=get_t(&mut l)?;
        // POS01 conserva o formato inaugural. POS02 valida a
        // continuidade dos três relógios sem pausa, não substitui
        // a certificação material do registro anterior.
        if !l.fim()||(!pausas&&(rec.pausada||rec.epoca!=rec.inicio||rec.base!=0))||mig.passos_confirmados()<1||
            mig.centro_no_passo(0)?!=rec.broto.centro()||
            a.ordem(mig.tempo_passo(1)?,rec.inicio).ok()?!=OrdemProvada::MesmoQuantum||
            !matches!(a.ordem(rec.broto.fim_formacao()?,mig.tempo_passo(0)?).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||
            !rec.broto.certificar_saida_soma(mig.centro_no_passo(1)?,300000).ok()?{return None;}
        let mut ex=super::uint_material_candidato::RelogioExpansaoUint::novo(rec.inicio);
        if inicial{
            if rec.inicio!=t||rec.recuperadas!=0||mig.passos_confirmados()!=1||exp!=ex{return None;}
        }else if pausas{
            if a.ordem(rec.inicio,t).ok()?!=OrdemProvada::Antes||
                !matches!(a.ordem(rec.inicio,exp.epoca()).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||
                !matches!(a.ordem(exp.epoca(),t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||
                !matches!(a.ordem(rec.epoca,t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||
                rec.limite_proposto(a,t)?!=rec.recuperadas||mig.limite_proposto(a,t)?!=mig.passos_confirmados()||exp.limite_proposto(a,t)?!=exp.raio(){return None;}
            for p in [rec.proxima(),mig.tempo_passo(mig.passos_confirmados().checked_add(1)?),exp.proximo()].into_iter().flatten(){if a.ordem(t,p).ok()?!=OrdemProvada::Antes{return None;}}
        }else{
            if a.ordem(rec.inicio,t).ok()?!=OrdemProvada::Antes||
                rec.limite_proposto(a,t)?!=rec.recuperadas||
                mig.limite_proposto(a,t)?!=mig.passos_confirmados()||
                !ex.confirmar(a,t,exp.raio(),|_,_|true)||ex!=exp{return None;}
        }
        let r=Self{recuperacao:rec,migracao:mig,expansao:exp,publicado:t};
        (r.checkpoint()==raw).then_some(r)
    }
}
/// S565: inventário das sementes que deixaram a soma. A
/// identidade continua a mesma. A transação só retira o broto
/// em formação se o candidato efetivamente desprendido estiver
/// pronto e todas guardas forem provadas. Não é Uint madura,
/// adesão ou representação; o motor ainda precisa consumir
/// o quantum real do desprendimento na agenda comum.
#[cfg(feature="certificacao-numerica")]
#[derive(Default)]
#[cfg_attr(test,derive(Clone))]
pub(super) struct BrotosDesprendidos{estados:std::collections::BTreeMap<u64,PosBrotoMaterial>}
#[cfg(feature="certificacao-numerica")]
impl BrotosDesprendidos{
    pub(super) fn novo()->Self{Self::default()}
    pub(super) fn quantidade(&self)->usize{self.estados.len()}
    pub(super) fn get(&self,id:u64)->Option<&PosBrotoMaterial>{self.estados.get(&id)}
    pub(super) fn iter(&self)->impl Iterator<Item=(u64,&PosBrotoMaterial)>{self.estados.iter().map(|(&id,r)|(id,r))}
    /// S708: reduzir apenas o teste de exclusão de matéria
    /// entre uma pós-formação e uma irmã ainda ativa. A caixa
    /// ampla continua para terceiros, duas pós-formações e relógios.
    fn livres_formacao(&self,ativos:&BrotosEmCurso,id:u64,r:&RegistroBrotamentoMaterial)->bool{
        let Some(caixa)=r.envolvente()else{return false;};
        ativos.iter().filter(|(i,_,_)|*i!=id).all(|(_,b,_)|
            b.envolvente().is_some_and(|c|BrotosEmCurso::separadas(c,caixa))||r.mutacoes_independentes_mesma_mae(b)==Some(true))&&
        self.estados.iter().filter(|(i,_)|**i!=id).all(|(_,b)|b.envolvente_corpos(None).is_some_and(|c|BrotosEmCurso::separadas(c,caixa)))
    }
    fn livres_pos(&self,ativos:&BrotosEmCurso,id:u64,r:&PosBrotoMaterial,f:Option<FrentePosBroto>)->bool{
        let Some(caixa)=r.envolvente_corpos(f)else{return false;};
        ativos.iter().filter(|(i,_,_)|*i!=id).all(|(_,b,_)|
            b.envolvente().is_some_and(|c|BrotosEmCurso::separadas(c,caixa))||r.dominios_independentes_de_ativo(b,f)==Some(true))&&
        self.estados.iter().filter(|(i,_)|**i!=id).all(|(_,b)|b.envolvente_corpos(None).is_some_and(|c|BrotosEmCurso::separadas(c,caixa)))
    }
    pub(super) fn desprender<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,id:u64,
        mig:super::uint_material_candidato::MigracaoSuaveUint,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente,max:u64,
        guarda:impl FnOnce(Voxel,Voxel,u64)->bool)->Option<()>{
        if self.estados.contains_key(&id)||ativos.cotas().is_some(){return None;}
        let r=ativos.get(id)?;let k=ativos.camada(id)?;
        let c=RegistroBrotamentoMaterial::restaurar_checkpoint(&r.checkpoint())?;
        let candidato=PosBrotoMaterial::novo(c,k,mig,a,t,max,guarda)?;
        if !self.livres_formacao(ativos,id,r)||!self.livres_pos(ativos,id,&candidato,None){return None;}
        // Tudo verificado antes de mudar os inventários;
        // nunca duas propriedades simultâneas do mesmo id.
        ativos.estados.remove(&id)?;
        self.estados.insert(id,candidato);Some(())
    }
    /// Transação de saída e camadas simultâneas anteriores.
    /// Os crivos externos (matéria real e todas interações)
    /// são de responsabilidade do consumidor do motor. O lote
    /// não afirma que as outras camadas ocorrem no mesmo instante.
    pub(super) fn desprender_com_prefixos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,id:u64,
        mig:super::uint_material_candidato::MigracaoSuaveUint,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente,max:u64,
        max_checkpoint:usize,max_n:u64,externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        prova:impl FnOnce(&[(u64,u128)])->bool,
        guarda:impl FnOnce(Voxel,Voxel,u64)->bool)->Option<Vec<(u64,u128)>>{
        self.desprender_com_prefixos_concluidos(ativos,id,mig,a,t,max,max_checkpoint,max_n,externos,&[],prova,guarda)
    }
    pub(super) fn desprender_com_prefixos_concluidos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,id:u64,
        mig:super::uint_material_candidato::MigracaoSuaveUint,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente,max:u64,
        max_checkpoint:usize,max_n:u64,externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        prova:impl FnOnce(&[(u64,u128)])->bool,
        guarda:impl FnOnce(Voxel,Voxel,u64)->bool)->Option<Vec<(u64,u128)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if externos.iter().any(|&x|a.ordem(t,x).ok()!=Some(OrdemProvada::Antes)){return None;}
        let ps=ativos.propor_prefixos_desprendimento_com_concluidos(id,a,t,concluidos)?;
        if !prova(&ps){return None;}
        let mut aa=BrotosEmCurso::restaurar_checkpoint(&ativos.checkpoint(max_checkpoint)?,max_checkpoint,max_n)?;
        let mut dd=Self::restaurar_checkpoint(&self.checkpoint(max_checkpoint)?,&aa,a,max_checkpoint,max_n)?;
        aa.publicar_prefixos_conjuntos(&ps).ok()?;
        dd.desprender(&mut aa,id,mig,a,t,max,guarda)?;
        *ativos=aa;*self=dd;Some(ps)
    }
    pub(super) fn confirmar_frente<E:Copy+Eq>(&mut self,ativos:&BrotosEmCurso,id:u64,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        f:FrentePosBroto,guarda:impl FnOnce(&PosBrotoMaterial,FrentePosBroto)->bool)->bool{
        let Some(r)=self.get(id)else{return false;};
        if ativos.get(id).is_some()||!self.livres_pos(ativos,id,r,Some(f)){return false;}
        self.estados.get_mut(&id).expect("estado verificado").confirmar_frente(a,f,guarda)
    }
    /// S651: consulta material numa fronteira global já consumida.
    /// Nenhum corpo é projetado para além de sua próxima fronteira.
    /// A posição e os raios são os publicados, não a curva futura.
    pub(super) fn consultar_no_corte<E:Copy+Eq>(&self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,p:Voxel,
        estatico:super::ustr_material_rede::ConsultaMaterial)->Option<ConsultaBrotamentoMaterial>{
        self.consultar_no_corte_com_concluidos(ativos,a,t,p,estatico,&[])
    }
    pub(super) fn consultar_no_corte_com_concluidos<E:Copy+Eq>(&self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        t:crate::adam::pcrt::intervalo_causal::TempoDependente,p:Voxel,
        estatico:super::ustr_material_rede::ConsultaMaterial,
        concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)])->Option<ConsultaBrotamentoMaterial>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        use ConsultaBrotamentoMaterial::*;
        if ativos.cotas().is_some(){return Some(Refinar);}
        let dentro=|c:crate::espaco::influencia::Caixa|{let x=c.min();let y=c.max();(x.x..=y.x).contains(&p.x)&&(x.y..=y.y).contains(&p.y)&&(x.z..=y.z).contains(&p.z)};
        let mut hits_ativos=Vec::new();let mut hits_pos=Vec::new();
        let mut completos=0usize;
        for (id,r,k) in ativos.iter(){
            let atual=r.camada(k)?;
            match a.ordem(atual,t).ok()?{
                OrdemProvada::MesmoQuantum=>{},
                OrdemProvada::Antes=>{
                    if k.checked_add(1)?==r.quantidade_camadas(){
                        let mut cs=concluidos.iter().filter(|(j,_)|*j==id);
                        let Some((_,lim))=cs.next()else{return Some(FasePosteriorPendente);};
                        if cs.next().is_some()||a.ordem(t,*lim).ok()!=Some(OrdemProvada::Antes){return Some(FasePosteriorPendente);}
                        completos+=1;
                    }else if !r.camada(k.checked_add(1)?).is_some_and(|prox|a.ordem(t,prox).ok()==Some(OrdemProvada::Antes)){return Some(FasePosteriorPendente);}
                },
                OrdemProvada::Indeterminada=>return Some(Refinar),
                OrdemProvada::Depois=>return Some(FasePosteriorPendente),
            }
            if dentro(r.envolvente()?){hits_ativos.push(r);}
        }
        if completos!=concluidos.len(){return Some(Refinar);}
        for (_,r) in self.iter(){
            let atual=r.tempo_publicado();
            match a.ordem(atual,t).ok()?{
                OrdemProvada::MesmoQuantum=>{},
                OrdemProvada::Antes=>{
                    if !r.proxima_frente(a).is_some_and(|f|a.ordem(t,f.tempo).ok()==Some(OrdemProvada::Antes)){return Some(FasePosteriorPendente);}
                },
                OrdemProvada::Indeterminada=>return Some(Refinar),
                OrdemProvada::Depois=>return Some(FasePosteriorPendente),
            }
            if dentro(r.envolvente_corpos(None)?){hits_pos.push(r);}
        }
        // S706: a envolvente comum da mãe não é matéria mutável.
        // Manter todas as guardas de relógio acima; só compor a
        // consulta de uma pós-formação com irmãs ativas quando cada
        // par possui domínios exclusivos certificados. Duas filhas
        // desprendidas ainda exigem prova própria.
        if hits_ativos.len()+hits_pos.len()>1{
            if hits_pos.len()!=1||hits_ativos.is_empty(){return Some(Conflito);}
            let r=hits_pos[0];
            for (i,b) in hits_ativos.iter().enumerate(){
                if r.dominios_independentes_de_ativo(b,None)!=Some(true){return Some(Conflito);}
                if hits_ativos.iter().skip(i+1).any(|c|b.mutacoes_independentes_mesma_mae(c)!=Some(true)){return Some(Conflito);}
            }
            hits_ativos.retain(|b|b.caixas_mutacao_e_apoio().is_some_and(|d|d.into_iter().any(dentro)));
            if !r.dominios_pos_mutaveis(None)?.into_iter().any(dentro){hits_pos.clear();}
        }
        match (hits_ativos.as_slice(),hits_pos.as_slice()){
            ([r],[])=>{
                // Uma semente completa já tem todos os voxels da
                // formação, conservados até a cota estrita de saída.
                // Ler o instante físico de fim, não estender relógio.
                let tr=if concluidos.iter().any(|(id,_)|*id==r.identidade_broto()){r.fim_formacao()?}else{t};
                r.consultar(a,tr,p,estatico).ok()
            },
            ([],[r])=>r.consultar_atual(a,r.tempo_publicado(),p,estatico),
            ([],[])=>Some(Definida{ustrs:estatico,broto:None}),
            _=>Some(Conflito),
        }
    }
    /// S646: fronteira global das sementes já desprendidas. Não
    /// impõe ordem por id nem atravessa uma camada ativa, chegada,
    /// dispersão ou outra fronteira fornecida pelo Motor.
    pub(super) fn proximo_lote_pos<E:Copy+Eq>(&self,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente])->Option<Vec<(u64,FrentePosBroto)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let mut candidatos=Vec::new();let mut primeiro=None;
        for (&id,r) in &self.estados{
            let f=r.proxima_frente(a)?;
            if let Some(t)=primeiro{match a.ordem(f.tempo,t).ok()?{
                OrdemProvada::Antes=>primeiro=Some(f.tempo),
                OrdemProvada::Depois|OrdemProvada::MesmoQuantum=>{},
                _=>return None,
            }}else{primeiro=Some(f.tempo);}
            candidatos.push((id,f));
        }
        let t=primeiro?;
        for &x in externos{if a.ordem(t,x).ok()?!=OrdemProvada::Antes{return None;}}
        let mut lote=Vec::new();
        for (id,f) in candidatos{match a.ordem(t,f.tempo).ok()?{
            OrdemProvada::MesmoQuantum=>lote.push((id,f)),
            OrdemProvada::Antes=>{},_=>return None,
        }}
        (!lote.is_empty()).then_some(lote)
    }
    pub(super) fn proximo_lote<E:Copy+Eq>(&self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente])->Option<Vec<(u64,FrentePosBroto)>>{
        self.proximo_lote_com_concluidos(ativos,a,externos,&[])
    }
    pub(super) fn proximo_lote_com_concluidos<E:Copy+Eq>(&self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)])->Option<Vec<(u64,FrentePosBroto)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if ativos.cotas().is_some(){return None;}
        let lote=self.proximo_lote_pos(a,externos)?;let t=lote.first()?.1.tempo;
        if concluidos.is_empty(){
            for (_,r,k) in ativos.iter(){let prox=r.camada(k.checked_add(1)?)?;if a.ordem(t,prox).ok()?!=OrdemProvada::Antes{return None;}}
        }else{
            let ps=ativos.propor_prefixos_antes_corte_com_concluidos(a,t,concluidos)?;
            if ps.iter().any(|&(id,k)|ativos.camada(id)!=Some(k)){return None;}
        }
        Some(lote)
    }
    /// S652: calcular o lote candidato das sementes desprendidas
    /// e todos prefixos estritamente anteriores de formações.
    /// Avançar ambos apenas após as provas materiais completas.
    pub(super) fn confirmar_lote_com_prefixos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        lote:&[(u64,FrentePosBroto)],max_checkpoint:usize,max_n:u64,
        prova:impl FnOnce(&[(u64,u128)])->bool,
        guarda:impl FnMut(u64,&PosBrotoMaterial,FrentePosBroto)->bool)->Option<Vec<(u64,u128)>>{
        self.confirmar_lote_com_prefixos_concluidos(ativos,a,externos,&[],lote,max_checkpoint,max_n,prova,guarda)
    }
    /// S801: transação em cópias estruturais do inventário
    /// já validado no escopo material exclusivo. As geometrias
    /// originais são imutáveis; só relógios e prefixos mudam.
    /// Comparar representação canônica antes de usar a cópia,
    /// revalidar exclusividade e limites mesmo no caminho rápido.
    fn copiar_transacao_s801<E:Copy+Eq>(&self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,max:usize,max_n:u64,clonar:bool)->Option<(BrotosEmCurso,Self)>{
        let ba=ativos.checkpoint(max)?;let bd=self.checkpoint(max)?;
        #[cfg(test)]
        if clonar{
            if ativos.cotas().is_some()||u64::try_from(ativos.quantidade()).ok()?>max_n||u64::try_from(self.quantidade()).ok()?>max_n{return None;}
            let aa=ativos.clone();let dd=self.clone();
            if aa.checkpoint(max)?!=ba||dd.checkpoint(max)?!=bd{return None;}
            for (id,r) in dd.iter(){if aa.get(id).is_some()||!dd.livres_pos(&aa,id,r,None){return None;}}
            println!("S801 cópia transacional exata");
            return Some((aa,dd));
        }
        let _=clonar;
        let aa=BrotosEmCurso::restaurar_checkpoint(&ba,max,max_n)?;
        let dd=Self::restaurar_checkpoint(&bd,&aa,a,max,max_n)?;
        Some((aa,dd))
    }
    pub(super) fn confirmar_lote_com_prefixos_concluidos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        lote:&[(u64,FrentePosBroto)],max_checkpoint:usize,max_n:u64,
        prova:impl FnOnce(&[(u64,u128)])->bool,
        guarda:impl FnMut(u64,&PosBrotoMaterial,FrentePosBroto)->bool)->Option<Vec<(u64,u128)>>{
        self.confirmar_lote_com_prefixos_concluidos_s801(ativos,a,externos,concluidos,lote,max_checkpoint,max_n,false,prova,guarda)
    }
    pub(super) fn confirmar_lote_com_prefixos_concluidos_s801<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        lote:&[(u64,FrentePosBroto)],max_checkpoint:usize,max_n:u64,
        clonar:bool,        prova:impl FnOnce(&[(u64,u128)])->bool,
        guarda:impl FnMut(u64,&PosBrotoMaterial,FrentePosBroto)->bool)->Option<Vec<(u64,u128)>>{
        if self.proximo_lote_pos(a,externos)?.as_slice()!=lote{return None;}
        let t=lote.first()?.1.tempo;let ps=ativos.propor_prefixos_antes_corte_com_concluidos(a,t,concluidos)?;
        if !prova(&ps){return None;}
        let (mut aa,mut dd)=self.copiar_transacao_s801(ativos,a,max_checkpoint,max_n,clonar)?;
        aa.publicar_prefixos_conjuntos(&ps).ok()?;
        dd.confirmar_lote_concluidos(&aa,a,externos,concluidos,lote,guarda)?;
        *ativos=aa;*self=dd;Some(ps)
    }
    /// S654: uma expansão isolada pode ser pausada somente por
    /// testemunha voxel positiva da própria mãe. A recusa genérica
    /// de varredura nunca significa colisão. A camada de crescimento
    /// não é materializada e os outros prefixos anteriores não somem.
    pub(super) fn pausar_expansao_materna_com_prefixos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        id:u64,f:FrentePosBroto,max:u64,max_checkpoint:usize,max_n:u64,
        prova:impl FnOnce(&[(u64,u128)])->bool)->Option<(Voxel,Vec<(u64,u128)>)>{
        self.pausar_expansao_materna_com_prefixos_concluidos(ativos,a,externos,&[],id,f,max,max_checkpoint,max_n,prova)
    }
    pub(super) fn pausar_expansao_materna_com_prefixos_concluidos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        id:u64,f:FrentePosBroto,max:u64,max_checkpoint:usize,max_n:u64,
        prova:impl FnOnce(&[(u64,u128)])->bool)->Option<(Voxel,Vec<(u64,u128)>)>{
        self.pausar_expansao_materna_com_prefixos_concluidos_s801(ativos,a,externos,concluidos,id,f,max,max_checkpoint,max_n,false,prova)
    }
    pub(super) fn pausar_expansao_materna_com_prefixos_concluidos_s801<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        id:u64,f:FrentePosBroto,max:u64,max_checkpoint:usize,max_n:u64,
        clonar:bool,        prova:impl FnOnce(&[(u64,u128)])->bool)->Option<(Voxel,Vec<(u64,u128)>)>{
        if self.proximo_lote_pos(a,externos)?.as_slice()!=[(id,f)]{return None;}
        let r=self.get(id)?;let (centro,raio,rec)=r.estado_fisico()?;
        if f.centro!=centro||f.raio!=raio.checked_add(1)?||f.recuperadas!=rec{return None;}
        let voxel=r.testemunha_materna(f,max)?;
        let ps=ativos.propor_prefixos_antes_corte_com_concluidos(a,f.tempo,concluidos)?;
        if !prova(&ps){return None;}
        let (mut aa,mut dd)=self.copiar_transacao_s801(ativos,a,max_checkpoint,max_n,clonar)?;
        aa.publicar_prefixos_conjuntos(&ps).ok()?;
        let r=dd.estados.get_mut(&id)?;
        if !r.pausar_frente_unica(a,f,|z,x|z.testemunha_materna(x,max)==Some(voxel)){return None;}
        *ativos=aa;*self=dd;Some((voxel,ps))
    }
    /// S738: transação de bloco de recuperação e expansão imóveis,
    /// preserva todos prefixos ativos e a exclusividade material.
    pub(super) fn confirmar_lote_estatico_com_prefixos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],id:u64,f:FrentePosBroto,max_checkpoint:usize,max_n:u64,
        prova:impl FnOnce(&[(u64,u128)])->bool,guarda:impl FnOnce(&PosBrotoMaterial,FrentePosBroto)->bool)->Option<Vec<(u64,u128)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.quantidade()!=1||externos.iter().any(|&x|a.ordem(f.tempo,x).ok()!=Some(OrdemProvada::Antes)){return None;}
        let r=self.get(id)?;if r.propor_lote_estatico(a,f.tempo)!=Some(f)||!self.livres_pos(ativos,id,r,Some(f))||!guarda(r,f){return None;}
        let ps=ativos.propor_prefixos_antes_corte_com_concluidos(a,f.tempo,concluidos)?;
        if !prova(&ps){return None;}
        let mut aa=BrotosEmCurso::restaurar_checkpoint(&ativos.checkpoint(max_checkpoint)?,max_checkpoint,max_n)?;
        let mut dd=Self::restaurar_checkpoint(&self.checkpoint(max_checkpoint)?,&aa,a,max_checkpoint,max_n)?;
        aa.publicar_prefixos_conjuntos(&ps).ok()?;
        let r=dd.estados.get_mut(&id)?;if !r.confirmar_lote_estatico(a,f,|_,_|true){return None;}
        *ativos=aa;*self=dd;Some(ps)
    }
    /// S745: transação de dois blocos imóveis em corte comum,
    /// guardando cada relógio próprio e excluindo envolventes concorrentes.
    pub(super) fn confirmar_lotes_estaticos_duplos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],t:crate::adam::pcrt::intervalo_causal::TempoDependente,
        fs:&[(u64,FrentePosBroto)],max_checkpoint:usize,max_n:u64,
        prova:impl FnOnce(&[(u64,u128)])->bool,guarda:impl FnMut(u64,FrentePosBroto)->bool)->Option<Vec<(u64,u128)>>{
        if self.quantidade()!=2{return None;}
        self.confirmar_lotes_estaticos_multiplos(ativos,a,externos,concluidos,t,fs,max_checkpoint,max_n,prova,guarda)
    }
    pub(super) fn confirmar_lotes_estaticos_multiplos<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],t:crate::adam::pcrt::intervalo_causal::TempoDependente,
        fs:&[(u64,FrentePosBroto)],max_checkpoint:usize,max_n:u64,
        prova:impl FnOnce(&[(u64,u128)])->bool,mut guarda:impl FnMut(u64,FrentePosBroto)->bool)->Option<Vec<(u64,u128)>>{
        self.confirmar_lotes_estaticos_multiplos_s801(ativos,a,externos,concluidos,t,fs,max_checkpoint,max_n,false,prova,guarda)
    }
    pub(super) fn confirmar_lotes_estaticos_multiplos_s801<E:Copy+Eq>(&mut self,ativos:&mut BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],t:crate::adam::pcrt::intervalo_causal::TempoDependente,
        fs:&[(u64,FrentePosBroto)],max_checkpoint:usize,max_n:u64,
        clonar:bool,        prova:impl FnOnce(&[(u64,u128)])->bool,mut guarda:impl FnMut(u64,FrentePosBroto)->bool)->Option<Vec<(u64,u128)>>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if self.quantidade()<2||fs.len()!=self.quantidade()||fs.iter().enumerate().any(|(i,(id,_))|fs.iter().skip(i+1).any(|(j,_)|id==j))||
           externos.iter().any(|&x|a.ordem(t,x).ok()!=Some(OrdemProvada::Antes)){return None;}
        let mut caixas=vec![];let mut no_corte=0;
        for &(id,f) in fs{
            let r=self.get(id)?;
            if r.propor_lote_estatico_ate(a,t)!=Some(f)||!self.livres_pos(ativos,id,r,Some(f))||!guarda(id,f){return None;}
            let c=r.envolvente_corpos(Some(f))?;
            if caixas.iter().any(|&x|!BrotosEmCurso::separadas(x,c)){return None;}caixas.push(c);
            if a.ordem(f.tempo,t).ok()?==OrdemProvada::MesmoQuantum{no_corte+=1;if f.tempo!=t{return None;}}
        }
        if no_corte!=1{return None;}
        let ps=ativos.propor_prefixos_antes_corte_com_concluidos(a,t,concluidos)?;
        if !prova(&ps){return None;}
        let (mut aa,mut dd)=self.copiar_transacao_s801(ativos,a,max_checkpoint,max_n,clonar)?;
        aa.publicar_prefixos_conjuntos(&ps).ok()?;
        for &(id,f) in fs{
            let r=dd.estados.get_mut(&id)?;if !r.confirmar_lote_estatico(a,f,|_,_|true){return None;}
            r.estado_fisico_no_corte(a,t)?;
        }
        *ativos=aa;*self=dd;Some(ps)
    }

    /// S657: reavaliar uma expansão pausada no corte já
    /// publicado. Livre é uma prova positiva do consumidor,
    /// não a ausência de uma testemunha de colisão.
    pub(super) fn retomar_expansao_no_corte<E:Copy+Eq>(&mut self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        id:u64,t:crate::adam::pcrt::intervalo_causal::TempoDependente,
        livre:impl FnOnce(&PosBrotoMaterial,FrentePosBroto)->bool)->Option<()>{
        self.retomar_expansao_no_corte_com_concluidos(ativos,a,externos,&[],id,t,livre)
    }
    pub(super) fn retomar_expansao_no_corte_com_concluidos<E:Copy+Eq>(&mut self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        id:u64,t:crate::adam::pcrt::intervalo_causal::TempoDependente,
        livre:impl FnOnce(&PosBrotoMaterial,FrentePosBroto)->bool)->Option<()>{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if ativos.cotas().is_some()||externos.iter().any(|&x|a.ordem(t,x).ok()!=Some(OrdemProvada::Antes)){return None;}
        if concluidos.is_empty(){
            for (_,r,k) in ativos.iter(){
                if !matches!(a.ordem(r.camada(k)?,t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum)||
                   a.ordem(t,r.camada(k.checked_add(1)?)?).ok()?!=OrdemProvada::Antes{return None;}
            }
        }else{
            let ps=ativos.propor_prefixos_antes_corte_com_concluidos(a,t,concluidos)?;
            if ps.iter().any(|&(id,k)|ativos.camada(id)!=Some(k)){return None;}
        }
        for (j,r) in self.iter(){
            if !matches!(a.ordem(r.tempo_publicado(),t).ok()?,OrdemProvada::Antes|OrdemProvada::MesmoQuantum){return None;}
            if j!=id&&!r.proxima_frente(a).is_some_and(|x|a.ordem(t,x.tempo).ok()==Some(OrdemProvada::Antes)){return None;}
        }
        let r=self.get(id)?;let mut f=r.sonda_expansao_pausada()?;f.tempo=t;
        if !self.livres_pos(ativos,id,r,Some(f))||!livre(r,f){return None;}
        let mut novo=PosBrotoMaterial::restaurar_checkpoint(&r.checkpoint(),a)?;
        if !novo.retomar_relogios(a,t,false,true,|_,_,_|true){return None;}
        self.estados.insert(id,novo);Some(())
    }
    /// Toda a matéria de cada varredura do lote precisa ser
    /// externa disjunta. Só depois de provar TODAS as propostas
    /// troca-se o inventário; uma recusa nunca publica metade.
    pub(super) fn confirmar_lote<E:Copy+Eq>(&mut self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],
        lote:&[(u64,FrentePosBroto)],
        mut guarda:impl FnMut(u64,&PosBrotoMaterial,FrentePosBroto)->bool)->Option<()>{
        self.confirmar_lote_concluidos(ativos,a,externos,&[],lote,guarda)
    }
    pub(super) fn confirmar_lote_concluidos<E:Copy+Eq>(&mut self,ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,
        externos:&[crate::adam::pcrt::intervalo_causal::TempoDependente],concluidos:&[(u64,crate::adam::pcrt::intervalo_causal::TempoDependente)],
        lote:&[(u64,FrentePosBroto)],
        mut guarda:impl FnMut(u64,&PosBrotoMaterial,FrentePosBroto)->bool)->Option<()>{
        if self.proximo_lote_com_concluidos(ativos,a,externos,concluidos)?.as_slice()!=lote{return None;}
        let mut caixas=Vec::new();let mut atualizados=Vec::new();
        for &(id,f) in lote{
            let estado=self.get(id)?;let c=estado.envolvente_corpos(Some(f))?;
            if !self.livres_pos(ativos,id,estado,Some(f))||caixas.iter().any(|&x|!BrotosEmCurso::separadas(x,c))||
                !guarda(id,estado,f){return None;}
            let mut novo=PosBrotoMaterial::restaurar_checkpoint(&estado.checkpoint(),a)?;
            if !novo.confirmar_frente(a,f,|_,_|true){return None;}
            caixas.push(c);atualizados.push((id,novo));
        }
        for (id,novo) in atualizados{self.estados.insert(id,novo);}
        Some(())
    }
    pub(super) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        let mut b=b"V21BRP01".to_vec();b.extend((self.estados.len()as u64).to_le_bytes());
        for (&id,r) in &self.estados{
            if r.broto_original().identidade_broto()!=id{return None;}
            let x=r.checkpoint();if b.len().checked_add(x.len())?.checked_add(8)?>max{return None;}
            b.extend((x.len()as u64).to_le_bytes());b.extend(x);
        }
        (b.len()<=max).then_some(b)
    }
    pub(super) fn restaurar_checkpoint<E:Copy+Eq>(raw:&[u8],ativos:&BrotosEmCurso,
        a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,max:usize,max_n:u64)->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;
        if raw.len()>max{return None;}let mut l=LeitorSinal::novo(raw);if l.ler(8)?!=b"V21BRP01"{return None;}
        let n=l.u64()?;if n>max_n{return None;}let mut r=Self::novo();
        for _ in 0..n{
            let len=usize::try_from(l.u64()?).ok()?;let x=PosBrotoMaterial::restaurar_checkpoint(l.ler(len)?,a)?;
            let id=x.broto_original().identidade_broto();
            if ativos.get(id).is_some()||r.estados.contains_key(&id)||!r.livres_pos(ativos,id,&x,None){return None;}
            r.estados.insert(id,x);
        }
        if !l.fim()||r.checkpoint(max)?.as_slice()!=raw{return None;}Some(r)
    }
}
#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s568_ultima_camada_lote_conjunto(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,IntervaloInstante,TempoDependente};
    let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let mut a=AgendaDependente::<u64>::nova();let base=BaseTemporal(0);let outra=BaseTemporal(1);
    a.base(base,IntervaloInstante::novo(t(1),t(100)).unwrap()).unwrap();
    a.base(outra,IntervaloInstante::novo(t(1),t(100)).unwrap()).unwrap();
    let novo=|id,x:i64,base|{
        let o=Voxel::novo(x,0,0);let f=BrotoRetiradaSuperficial::nova(o,8,Voxel::novo(x+10,0,0),1,Voxel::novo(x+9,0,0),Voxel::novo(x+8,0,0),Voxel::novo(x-7,0,0),0).unwrap();
        RegistroBrotamentoMaterial::novo(id,id,BrotoDependenteCandidato::novo(f,TempoDependente{base,atraso:dt(0)}).unwrap())
    };
    let mut r=BrotosEmCurso::novo();let b=novo(0,0,base);let n=b.quantidade_camadas();let fim=b.fim_formacao().unwrap();assert!(n>=2);
    r.admitir(b).ok().unwrap();r.admitir(novo(1,13_000_000,base)).ok().unwrap();
    // A guarda não pode saltar as camadas anteriores.
    if n>2{assert!(r.propor_lote_ultima_camada(&a,fim).is_none());}
    r.publicar_prefixos_conjuntos(&[(0,n-2),(1,n-2)]).unwrap();
    let ps=r.propor_lote_ultima_camada(&a,fim).unwrap();assert_eq!(ps,vec![(0,n-1),(1,n-1)]);
    let before=r.checkpoint(1<<20).unwrap();
    assert!(r.publicar_lote_ultima_camada(&a,fim,|_,_|false).is_none());assert_eq!(r.checkpoint(1<<20).unwrap(),before);
    assert_eq!(r.publicar_lote_ultima_camada(&a,fim,|_,x|x==ps.as_slice()),Some(ps));
    assert!(r.publicar_lote_ultima_camada(&a,fim,|_,_|true).is_none());
    let mut indef=BrotosEmCurso::novo();indef.admitir(novo(0,0,base)).ok().unwrap();indef.admitir(novo(1,13_000_000,outra)).ok().unwrap();indef.publicar_prefixos_conjuntos(&[(0,n-2),(1,n-2)]).unwrap();
    assert!(indef.propor_lote_ultima_camada(&a,fim).is_none());
    println!("S568 última camada simultânea: guardas de prefixo, ordem dependente, ausência de publicação parcial e replay");
}
#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s526_pos_broto_consulta_materia(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    use super::{ustr_material_rede::{ConsultaMaterial,Atribuicao},uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal};
    use ConsultaBrotamentoMaterial::*;
    let o=Voxel::novo(0,0,0);let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let base=BaseTemporal(0);let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(t(1),t(10000000)).unwrap()).unwrap();let ini=TempoDependente{base,atraso:dt(0)};
    let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2)as i64;
    let mut geo=None;
    for (u,w) in [(0,0),(-1,0),(0,-1),(1,-1),(-1,1),(-1,-1)]{
        let c=Voxel::novo(k+u,k+w,0);
        if let Some((p,r))=testemunhar_face_broto_refinada(o,4_000_000,c,500_000,300000).unwrap(){
            if let Some(f)=BrotoRetiradaSuperficial::nova(o,4_000_000,c,500_000,r,p,Voxel::novo(-2_474_873,-2_474_873,0),0){
                geo=Some(f);break;
            }
        }
    }
    let f=geo.unwrap();let b=RegistroBrotamentoMaterial::novo(1,2,BrotoDependenteCandidato::novo(f,ini).unwrap());
    let raw=b.checkpoint();let n=b.quantidade_camadas();let c=b.centro();let fim=b.fim_formacao().unwrap();
    let mig=MigracaoSuaveUint::nova(fim,c,DirecaoLocal::nova([1,1,0]).unwrap(),100).unwrap();let p=mig.tempo_passo(1).unwrap();
    let novo=|camada,ok|PosBrotoMaterial::novo(RegistroBrotamentoMaterial::restaurar_checkpoint(&raw).unwrap(),camada,mig,&a,p,300000,|_,_,_|ok);
    assert!(novo(n-2,true).is_none());assert!(novo(n-1,false).is_none());let r=novo(n-1,true).expect("controle de fase");
    let d=r.migracao.centro().unwrap();assert_eq!(d,c.deslocar(1,1,0).unwrap());assert_eq!(r.migracao.passos_confirmados(),1);
    let vazio=||ConsultaMaterial{certos:vec![],indeterminados:vec![]};
    let fr=c.deslocar(-500_000,0,0).unwrap();let lead=d.deslocar(500_000,0,0).unwrap();
    assert!(matches!(r.consultar_atual(&a,p,fr,vazio()),Some(Definida{broto:None,..})));
    assert!(matches!(r.consultar_atual(&a,p,lead,vazio()),Some(Definida{broto:Some(2),..})));
    let f=&r.recuperacao.broto.geometria.forma;
    let y=f.proj(f.doador)[1];let z=f.proj(f.doador)[2];let h=BrotoRetiradaSuperficial::raiz_i(f.rm*f.rm-y*y-z*z);let deb=f.mundo([-h,y,z]).unwrap();
    assert!(!r.recuperacao.materna(deb).unwrap());
    let materna=ConsultaMaterial{certos:vec![Atribuicao{unidade:1,soma:true,prolongamentos:vec![]}],indeterminados:vec![]};
    assert!(matches!(r.consultar_atual(&a,p,deb,materna),Some(Definida{ustrs,broto:None})if ustrs.certos.is_empty()));
    assert!(matches!(r.consultar_atual(&a,p.somar(dt(1)).unwrap(),lead,vazio()),Some(FasePosteriorPendente)));
    let estado=r.estado_fisico().unwrap();
    let hist=r.envolvente_historica_radial().unwrap();
    let contem=|a:crate::espaco::influencia::Caixa,b:crate::espaco::influencia::Caixa|a.min().x<=b.min().x&&a.min().y<=b.min().y&&a.min().z<=b.min().z&&a.max().x>=b.max().x&&a.max().y>=b.max().y&&a.max().z>=b.max().z;
    assert!(contem(hist,r.envolvente_atual().unwrap())&&contem(hist,r.broto_original().envolvente().unwrap()));
    assert_eq!(r.estado_fisico_no_corte(&a,p),Some(estado));
    let antes=p.somar(dt(1)).unwrap();let prox=r.proxima_frente(&a).unwrap().tempo;
    assert_eq!(a.ordem(antes,prox).unwrap(),crate::adam::pcrt::intervalo_causal::OrdemProvada::Antes);
    assert_eq!(r.estado_fisico_no_corte(&a,antes),Some(estado));
    assert!(r.estado_fisico_no_corte(&a,prox).is_none());
    assert!(r.estado_fisico_no_corte(&a,ini).is_none());
    println!("S660 corpo preservado em corte alheio entre frentes; passado e próxima fronteira não aplicada recusados");
    let raw=r.checkpoint();let rr=PosBrotoMaterial::restaurar_checkpoint(&raw,&a).unwrap();assert_eq!(rr.checkpoint(),raw);
    assert_eq!(rr.estado_fisico_no_corte(&a,antes),Some(estado));
    // S554: controles da agenda conjunta, sem alegar que a
    // guarda instrumental é um certificado da matéria regional.
    let mut rr=rr;let mut cont=[0u64;3];
    for _ in 0..24{
        let f=rr.proxima_frente(&a).unwrap();let antes=rr.checkpoint();
        assert!(!rr.confirmar_frente(&a,f,|_,_|false));assert_eq!(rr.checkpoint(),antes);
        let old=(rr.recuperacao.recuperadas,rr.migracao.passos_confirmados(),rr.expansao.raio());
        assert!(rr.confirmar_frente(&a,f,|r,x|r.proxima_frente(&a)==Some(x)));
        cont[0]+=u64::from(f.recuperadas!=old.0);cont[1]+=u64::from(f.passos!=old.1);cont[2]+=u64::from(f.raio!=old.2);
        let raw=rr.checkpoint();assert_eq!(&raw[..8],b"V21POS02");
        rr=PosBrotoMaterial::restaurar_checkpoint(&raw,&a).unwrap();assert_eq!(rr.checkpoint(),raw);
        assert!(contem(rr.envolvente_historica_radial().unwrap(),hist));
        assert!(contem(rr.envolvente_historica_radial().unwrap(),rr.envolvente_atual().unwrap()));
        assert!(!rr.confirmar_frente(&a,f,|_,_|true));assert_eq!(rr.checkpoint(),raw);
    }
    let raw=rr.checkpoint();
    for rec in [true,false]{
        let mut z=PosBrotoMaterial::restaurar_checkpoint(&raw,&a).unwrap();let mut achou=false;
        for _ in 0..48{
            let f=z.proxima_frente(&a).unwrap();
            let unica=f.passos==z.migracao.passos_confirmados()&&if rec{f.recuperadas!=z.recuperacao.recuperadas&&f.raio==z.expansao.raio()}else{f.recuperadas==z.recuperacao.recuperadas&&f.raio!=z.expansao.raio()};
            if !unica{assert!(z.confirmar_frente(&a,f,|_,_|true));continue;}
            let antigo=z.checkpoint();assert!(!z.pausar_frente_unica(&a,f,|_,_|false));assert_eq!(z.checkpoint(),antigo);
            let n=z.recuperacao.recuperadas;let r=z.expansao.raio();
            assert!(z.pausar_frente_unica(&a,f,|_,_|true));let x=z.checkpoint();assert_eq!(&x[..8],b"V21POS03");
            z=PosBrotoMaterial::restaurar_checkpoint(&x,&a).unwrap();assert_eq!(z.checkpoint(),x);
            for _ in 0..4{let p=z.proxima_frente(&a).unwrap();assert!(z.confirmar_frente(&a,p,|_,_|true));if rec{assert_eq!(z.recuperacao.recuperadas,n);}else{assert_eq!(z.expansao.raio(),r);}}
            let t=z.publicado.somar(dt(1)).unwrap();let before=z.checkpoint();
            assert!(!z.retomar_relogios(&a,t,rec,!rec,|_,_,_|false));assert_eq!(z.checkpoint(),before);
            assert!(z.retomar_relogios(&a,t,rec,!rec,|_,_,_|true));
            if rec{assert_eq!(z.recuperacao.limite_proposto(&a,t),Some(n));}else{assert_eq!(z.expansao.limite_proposto(&a,t),Some(r));}
            let x=z.checkpoint();z=PosBrotoMaterial::restaurar_checkpoint(&x,&a).unwrap();assert_eq!(x,z.checkpoint());achou=true;break;
        }
        assert!(achou);
    }
    // S565: transação de inventário da mesma geometria.
    // Este teste NÃO publica a última camada no motor real.
    let mut ativos=BrotosEmCurso::novo();let mut pos=BrotosDesprendidos::novo();
    let original=rr.broto_original().checkpoint();let b=RegistroBrotamentoMaterial::restaurar_checkpoint(&original).unwrap();let fim=b.fim_formacao().unwrap();
    let id=b.identidade_broto();let n=b.quantidade_camadas();let mig=MigracaoSuaveUint::nova(fim,b.centro(),DirecaoLocal::nova([1,1,0]).unwrap(),100).unwrap();let t=mig.tempo_passo(1).unwrap();
    ativos.admitir(b).ok().unwrap();
    let before=ativos.checkpoint(1<<20).unwrap();assert!(pos.desprender(&mut ativos,id,mig,&a,t,300000,|_,_,_|true).is_none());assert_eq!(ativos.checkpoint(1<<20).unwrap(),before);
    ativos.publicar_prefixo(id,n-1).unwrap();let before=ativos.checkpoint(1<<20).unwrap();
    assert!(pos.desprender(&mut ativos,id,mig,&a,t,300000,|_,_,_|false).is_none());assert_eq!(ativos.checkpoint(1<<20).unwrap(),before);
    assert_eq!(pos.quantidade(),0);
    pos.desprender(&mut ativos,id,mig,&a,t,300000,|_,_,_|true).unwrap();
    assert_eq!(ativos.quantidade(),0);assert_eq!(pos.quantidade(),1);assert_eq!(pos.get(id).unwrap().broto_original().checkpoint(),original);
    let f=pos.get(id).unwrap().proxima_frente(&a).unwrap();let x=pos.checkpoint(1<<20).unwrap();
    assert!(!pos.confirmar_frente(&ativos,id,&a,f,|_,_|false));assert_eq!(pos.checkpoint(1<<20).unwrap(),x);
    assert!(pos.confirmar_frente(&ativos,id,&a,f,|_,_|true));let x=pos.checkpoint(1<<20).unwrap();
    let restored=BrotosDesprendidos::restaurar_checkpoint(&x,&ativos,&a,1<<20,100000).unwrap();assert_eq!(restored.checkpoint(1<<20).unwrap(),x);
    let mut outro=BrotosEmCurso::novo();outro.admitir(RegistroBrotamentoMaterial::restaurar_checkpoint(&original).unwrap()).ok().unwrap();
    assert!(BrotosDesprendidos::restaurar_checkpoint(&x,&outro,&a,1<<20,100000).is_none());
    // S646: duas sementes reais da bancada, espacialmente
    // separadas, com relógios da mesma base. Não é nascimento
    // do motor, apenas controle de seleção e publicação conjunta.
    let original=RegistroBrotamentoMaterial::restaurar_checkpoint(&original).unwrap();
    let ini=original.geometria.inicio;let baseforma=original.geometria.forma;
    let deslocar=|p:Voxel|p.deslocar(30_000_000,0,0).unwrap();
    let forma2=BrotoRetiradaSuperficial::nova(deslocar(baseforma.mae),baseforma.rm as u64,deslocar(baseforma.centro),baseforma.rs as u64,
        deslocar(baseforma.raiz),deslocar(baseforma.face),deslocar(baseforma.doador),baseforma.eixo).unwrap();
    let segundo=RegistroBrotamentoMaterial::novo(3,4,BrotoDependenteCandidato::novo(forma2,ini).unwrap());
    let mut ativos=BrotosEmCurso::novo();let mut grupo=BrotosDesprendidos::novo();
    for b in [original,segundo]{
        let id=b.identidade_broto();let n=b.quantidade_camadas();
        let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),b.centro(),DirecaoLocal::nova([1,1,0]).unwrap(),100).unwrap();
        let t=mig.tempo_passo(1).unwrap();ativos.admitir(b).ok().unwrap();ativos.publicar_prefixo(id,n-1).unwrap();
        grupo.desprender(&mut ativos,id,mig,&a,t,300000,|_,_,_|true).unwrap();
    }
    let lote=grupo.proximo_lote(&ativos,&a,&[]).unwrap();assert_eq!(lote.len(),2);
    assert!(grupo.proximo_lote(&ativos,&a,&[lote[0].1.tempo]).is_none());
    let externo=lote[0].1.tempo.somar(dt(1)).unwrap();
    assert_eq!(grupo.proximo_lote(&ativos,&a,&[externo]),Some(lote.clone()));
    let antes=grupo.checkpoint(1<<20).unwrap();
    assert!(grupo.confirmar_lote(&ativos,&a,&[externo],&lote,|id,_,_|id!=4).is_none());
    assert_eq!(grupo.checkpoint(1<<20).unwrap(),antes);
    assert!(grupo.confirmar_lote(&ativos,&a,&[externo],&lote[..1],|_,_,_|true).is_none());
    assert_eq!(grupo.checkpoint(1<<20).unwrap(),antes);
    grupo.confirmar_lote(&ativos,&a,&[externo],&lote,|_,_,_|true).unwrap();
    let depois=grupo.checkpoint(1<<20).unwrap();let restaurado=BrotosDesprendidos::restaurar_checkpoint(&depois,&ativos,&a,1<<20,1000).unwrap();
    assert_eq!(restaurado.checkpoint(1<<20).unwrap(),depois);
    assert_eq!(grupo.proximo_lote(&ativos,&a,&[]),restaurado.proximo_lote(&ativos,&a,&[]));
    println!("S646 duas sementes simultâneas, guarda externa, recusa de lote parcial ou colisão e restauração; sem ordem escolhida por id");
    // S648: a fase de aceleração da primeira semente não congela
    // a segunda formação. Bancada sem agenda sensorial.
    let ini2=ini.somar(dt(1_000_000_000_000_000)).unwrap();
    let b=RegistroBrotamentoMaterial::novo(1,2,BrotoDependenteCandidato::novo(baseforma,ini).unwrap());
    let b2=RegistroBrotamentoMaterial::novo(3,4,BrotoDependenteCandidato::novo(forma2,ini2).unwrap());
    let mut ativos=BrotosEmCurso::novo();let mut pos=BrotosDesprendidos::novo();let n=b.quantidade_camadas();
    let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),b.centro(),DirecaoLocal::nova([1,1,0]).unwrap(),100).unwrap();
    let saida=mig.tempo_passo(1).unwrap();
    ativos.admitir(b).ok().unwrap();ativos.admitir(b2).ok().unwrap();ativos.publicar_prefixo(2,n-1).unwrap();
    let ps=ativos.propor_prefixos_desprendimento(2,&a,saida).unwrap();
    assert_eq!(ps[0],(2,n-1));assert_eq!(ps[1].0,4);assert!(ps[1].1>0&&ps[1].1<ativos.get(4).unwrap().quantidade_camadas()-1);
    let antes=ativos.checkpoint(1<<20).unwrap();let pantes=pos.checkpoint(1<<20).unwrap();
    assert!(pos.desprender_com_prefixos(&mut ativos,2,mig,&a,saida,300000,16<<20,100000,&[saida],|_|true,|_,_,_|true).is_none());
    assert!(pos.desprender_com_prefixos(&mut ativos,2,mig,&a,saida,300000,16<<20,100000,&[],|_|false,|_,_,_|true).is_none());
    assert!(pos.desprender_com_prefixos(&mut ativos,2,mig,&a,saida,300000,16<<20,100000,&[],|_|true,|_,_,_|false).is_none());
    assert_eq!(ativos.checkpoint(1<<20).unwrap(),antes);assert_eq!(pos.checkpoint(1<<20).unwrap(),pantes);
    assert_eq!(pos.desprender_com_prefixos(&mut ativos,2,mig,&a,saida,300000,16<<20,100000,&[],|v|v==ps.as_slice(),|_,_,_|true),Some(ps.clone()));
    assert_eq!(ativos.quantidade(),1);assert_eq!(ativos.camada(4),Some(ps[1].1));assert_eq!(pos.quantidade(),1);
    let xa=ativos.checkpoint(1<<20).unwrap();let xp=pos.checkpoint(1<<20).unwrap();
    let aa=BrotosEmCurso::restaurar_checkpoint(&xa,1<<20,1000).unwrap();
    let pp=BrotosDesprendidos::restaurar_checkpoint(&xp,&aa,&a,1<<20,1000).unwrap();
    assert_eq!(aa.checkpoint(1<<20).unwrap(),xa);assert_eq!(pp.checkpoint(1<<20).unwrap(),xp);
    println!("S648 saída e prefixo concorrente certificados na bancada: outra formação avança até camada {}, sem travar relógio; recusa atômica e restauração",ps[1].1);
    // S651: no corte da saída, matéria da filha já existe no novo
    // centro e o prefixo da outra formação é mantido. Uma consulta
    // no próximo evento antes de publicar não pode prever ocupação.
    let centro=pp.get(2).unwrap().estado_fisico().unwrap().0;
    assert!(matches!(pp.consultar_no_corte(&aa,&a,saida,centro,vazio()),Some(Definida{broto:Some(2),..})));
    let f=pp.get(2).unwrap().proxima_frente(&a).unwrap();
    assert!(matches!(pp.consultar_no_corte(&aa,&a,f.tempo,centro,vazio()),Some(FasePosteriorPendente)|Some(Refinar)));
    let centro2=aa.get(4).unwrap().raiz();
    let esperado=aa.get(4).unwrap().consultar(&a,saida,centro2,vazio()).unwrap();
    assert_eq!(pp.consultar_no_corte(&aa,&a,saida,centro2,vazio()),Some(esperado));
    println!("S651 consulta conjunta no corte: filha desprendida, formação concorrente e recusa de projeção futura");
    // S652: fase pós-saída, duas agendas cooperam. A próxima
    // frente da filha não apaga camadas da segunda formação.
    let mut aa=aa;let mut pp=pp;
    let mut executadas=0usize;let mut prefixos=0usize;
    for _ in 0..24{
        let lote=pp.proximo_lote_pos(&a,&[]).unwrap();let t=lote[0].1.tempo;
        let Some(ps)=aa.propor_prefixos_antes_corte(&a,t)else{break;};
        let xa=aa.checkpoint(1<<20).unwrap();let xp=pp.checkpoint(1<<20).unwrap();
        assert!(pp.confirmar_lote_com_prefixos(&mut aa,&a,&[],&lote,1<<20,1000,|_|false,|_,_,_|true).is_none());
        assert!(pp.confirmar_lote_com_prefixos(&mut aa,&a,&[],&lote,1<<20,1000,|_|true,|_,_,_|false).is_none());
        assert_eq!(aa.checkpoint(1<<20).unwrap(),xa);assert_eq!(pp.checkpoint(1<<20).unwrap(),xp);
        let old=aa.camada(4).unwrap();
        assert_eq!(pp.confirmar_lote_com_prefixos(&mut aa,&a,&[],&lote,1<<20,1000,|v|v==ps.as_slice(),|_,_,_|true),Some(ps));
        if aa.camada(4).unwrap()>old{prefixos+=1;}
        let x=aa.checkpoint(1<<20).unwrap();let y=pp.checkpoint(1<<20).unwrap();
        aa=BrotosEmCurso::restaurar_checkpoint(&x,1<<20,1000).unwrap();
        pp=BrotosDesprendidos::restaurar_checkpoint(&y,&aa,&a,1<<20,1000).unwrap();
        assert_eq!(aa.checkpoint(1<<20).unwrap(),x);assert_eq!(pp.checkpoint(1<<20).unwrap(),y);
        executadas+=1;
    }
    assert!(executadas>0&&prefixos>0);println!("S652 {executadas} fronteiras pós-saída conjuntas, {prefixos} prefixos adicionais; outros relógios, recusas e restauração exatos");
    // S654: a filha deslocou um quantum para fora da mãe e
    // permanece perto dela; não instalar uma Uint madura.
    let b=RegistroBrotamentoMaterial::novo(1,2,BrotoDependenteCandidato::novo(baseforma,ini).unwrap());
    let mut aa=BrotosEmCurso::novo();let mut pp=BrotosDesprendidos::novo();let n=b.quantidade_camadas();
    let mig=MigracaoSuaveUint::nova(b.fim_formacao().unwrap(),b.centro(),DirecaoLocal::nova([1,1,0]).unwrap(),1).unwrap();
    let t=mig.tempo_passo(1).unwrap();aa.admitir(b).ok().unwrap();aa.publicar_prefixo(2,n-1).unwrap();pp.desprender(&mut aa,2,mig,&a,t,300000,|_,_,_|true).unwrap();
    let mut pausou=false;
    for _ in 0..128{
        let lote=pp.proximo_lote_pos(&a,&[]).unwrap();let (id,f)=lote[0];let estado=pp.get(id).unwrap();
        let (c,r,n)=estado.estado_fisico().unwrap();let antes=pp.checkpoint(1<<20).unwrap();
        if f.centro==c&&f.raio==r+1&&f.recuperadas==n{
            if let Some(voxel)=estado.testemunha_materna(f,300000){
                assert!(pp.pausar_expansao_materna_com_prefixos(&mut aa,&a,&[f.tempo],id,f,300000,1<<20,1000,|_|true).is_none());
                assert!(pp.pausar_expansao_materna_com_prefixos(&mut aa,&a,&[],id,f,300000,1<<20,1000,|_|false).is_none());
                assert_eq!(pp.checkpoint(1<<20).unwrap(),antes);
                let (v,_)=pp.pausar_expansao_materna_com_prefixos(&mut aa,&a,&[],id,f,300000,1<<20,1000,|_|true).unwrap();
                assert_eq!(v,voxel);assert_eq!(pp.get(id).unwrap().estado_fisico().unwrap(),(c,r,n));
                let d=pp.checkpoint(1<<20).unwrap();let rr=BrotosDesprendidos::restaurar_checkpoint(&d,&aa,&a,1<<20,1000).unwrap();assert_eq!(rr.checkpoint(1<<20).unwrap(),d);
                assert!(rr.get(id).unwrap().sonda_expansao_pausada().is_some());
                let mut rr=rr;let corte=rr.get(id).unwrap().tempo_publicado();
                assert!(rr.retomar_expansao_no_corte(&aa,&a,&[],id,corte,|z,x|z.testemunha_materna(x,300000).is_none()).is_none());
                assert_eq!(rr.checkpoint(1<<20).unwrap(),d);
                println!("S657 pausa preservada quando a testemunha materna ainda ocupa o voxel; ausência de testemunha não é prova de livre");
                println!("S654 testemunha de colisão positiva {voxel:?}, pausa sem crescer nem perder os relógios");
                pausou=true;break;
            }
        }
        let (id,f)=lote[0];assert!(pp.pausar_expansao_materna_com_prefixos(&mut aa,&a,&[],id,f,300000,1<<20,1000,|_|true).is_none());
        assert_eq!(antes,pp.checkpoint(1<<20).unwrap());
        pp.confirmar_lote_com_prefixos(&mut aa,&a,&[],&lote,1<<20,1000,|_|true,|_,_,_|true).unwrap();
    }
    assert!(pausou,"S654 exige testemunha positiva, não uma colisão presumida");




    println!("S565 transferência atômica do inventário: mesma identidade, sem dupla propriedade, restauração consistente");
    println!("S558 duas pausas isoladas e retomadas auditadas; demais relógios avançam, sem backlog, POS03 byte a byte");
    println!("S554 24 fronteiras conjuntas: reposição/migração/expansão {:?}; recusa atomicamente, restaura relógios e não reexecuta",cont);
    println!("S526 fase inicial pós-desprendimento: antiga ocupação removida, nova semente, débito e relógios preservados; guardas de fase e material obrigatórias");
}

#[cfg(test)]
#[test]
fn s697_caixas_mutacao_e_apoio_da_mesma_mae(){
    use crate::espaco::influencia::Caixa;
    let dentro=|b:Caixa,p:Voxel|{let l=b.min();let h=b.max();(l.x..=h.x).contains(&p.x)&&(l.y..=h.y).contains(&p.y)&&(l.z..=h.z).contains(&p.z)};
    let mut casos=0usize;let mut alteracoes=0usize;let mut disjuntos=0usize;let mut conflitos=0usize;
    for (rm,rs) in [(8i64,1i64),(14,2)]{
        let mut gs=Vec::new();
        for e in 0..3{for sg in [-1i64,1]{
            let p=|x:i64|{let mut v=[0;3];v[e]=sg*x;Voxel::novo(v[0],v[1],v[2])};
            let f=BrotoRetiradaSuperficial::nova(p(0),rm as u64,p(rm+rs+1),rs as u64,p(rm+1),p(rm),p(-rm+1),e).unwrap();
            let cx=f.caixas_mutacao_e_apoio().unwrap();let limite=rm+2*rs+2;
            for x in -limite..=limite{for y in -limite..=limite{for z in -limite..=limite{
                let v=Voxel::novo(x,y,z);let antes=f.propriedade(v,None);
                for k in 0..=u128::try_from(6*rs).unwrap(){
                    let depois=f.propriedade(v,Some(k));
                    if antes!=depois{
                        alteracoes+=1;
                        assert!(dentro(cx[0],v)||dentro(cx[1],v),"S697 voxel modificado fora da prova");
                    }
                }
            }}}
            assert!(dentro(cx[2],f.face));casos+=1;gs.push(cx);
        }}
        for i in 0..gs.len(){for j in i+1..gs.len(){
            if gs[i].iter().all(|&a|gs[j].iter().all(|&b|a.distancia_minima_pm(b)>0)){disjuntos+=1;}else{conflitos+=1;}
        }}
    }
    assert_eq!(casos,12);assert!(alteracoes>0&&disjuntos>0&&conflitos>0);
    println!("S697 {casos} geometrias, {alteracoes} alterações exaustivamente contidas, {disjuntos} pares disjuntos, {conflitos} exigem refinamento; nenhum cadastro");
}

#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s702_recuperacao_composta_mesma_mae(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    use crate::espaco::influencia::Caixa;
    let mae=Voxel::novo(0,0,0);let base=BaseTemporal(0);
    let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(crate::Instante::de_femtossegundos(0),crate::Instante::de_femtossegundos(0)).unwrap()).unwrap();
    let ini=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)};
    let fa=BrotoRetiradaSuperficial::nova(mae,8,Voxel::novo(10,0,0),1,Voxel::novo(9,0,0),Voxel::novo(8,0,0),Voxel::novo(-7,0,0),0).unwrap();
    let fb=BrotoRetiradaSuperficial::nova(mae,8,Voxel::novo(0,10,0),1,Voxel::novo(0,9,0),Voxel::novo(0,8,0),Voxel::novo(0,-7,0),1).unwrap();
    let ba=RegistroBrotamentoMaterial::novo(1,10,BrotoDependenteCandidato::novo(fa,ini).unwrap());
    let bb=RegistroBrotamentoMaterial::novo(1,11,BrotoDependenteCandidato::novo(fb,ini).unwrap());
    assert_eq!(ba.mutacoes_independentes_mesma_mae(&bb),Some(true));
    let da=ba.caixas_mutacao_e_apoio().unwrap()[0];let db=bb.caixas_mutacao_e_apoio().unwrap()[0];
    let ra=RecuperacaoMaterna::nova(ba,bb.fim_formacao().unwrap(),&a).unwrap();
    let n=ra.quantidade_camadas();let nb=bb.quantidade_camadas();
    let dentro=|c:Caixa,p:Voxel|{let l=c.min();let h=c.max();(l.x..=h.x).contains(&p.x)&&(l.y..=h.y).contains(&p.y)&&(l.z..=h.z).contains(&p.z)};
    let mut ensaios=0;
    for ar in 0..=n{for br in 0..=nb{
        let mut nominal=0usize;let mut perd_a=0usize;let mut perd_b=0usize;let mut composta=0usize;let mut filha_b=0usize;
        for x in -12..=12{for y in -12..=12{for z in -12..=12{
            let p=Voxel::novo(x,y,z);
            let materna=esfera_inteira(mae,p,8);
            let mb=bb.geometria.forma.propriedade(p,br.checked_sub(1));
            if mb==PropriedadeSemente::Semente{filha_b+=1;}
            if !materna{continue;}
            nominal+=1;
            let pa=!ra.materna_na_camada(p,ar).unwrap();
            let pb=mb!=PropriedadeSemente::Materna;
            assert!(!pa||dentro(da,p));assert!(!pb||dentro(db,p));assert!(!(pa&&pb),"débitos sobrepostos");
            perd_a+=usize::from(pa);perd_b+=usize::from(pb);
            // A composição por domínio não pode repor matéria
            // ainda debitada pelo outro broto.
            let no_dominio=if dentro(da,p){!pa}else if dentro(db,p){!pb}else{true};
            let referencia=!(pa||pb);assert_eq!(no_dominio,referencia);
            composta+=usize::from(no_dominio);
        }}}
        assert_eq!(nominal-composta,perd_a+perd_b);assert_eq!(perd_b,filha_b);
        if ar==n{assert_eq!(perd_a,0);assert_eq!(nominal-composta,filha_b);}
        ensaios+=1;
    }}
    assert_eq!(ensaios,(n+1)*(nb+1));
    println!("S702 {ensaios} combinações camada formativa/recuperação, mesma mãe, débito exclusivo e matéria conservada; controle prospectivo sem desprendimento publicado");
}

#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s704_varredura_pos_mesma_mae(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    use super::{uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal};
    let mae=Voxel::novo(0,0,0);let base=BaseTemporal(0);
    let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(crate::Instante::ZERO,crate::Instante::ZERO).unwrap()).unwrap();
    let ini=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)};
    let fa=BrotoRetiradaSuperficial::nova(mae,4_000_000,Voxel::novo(4_500_001,0,0),500_000,Voxel::novo(4_000_001,0,0),Voxel::novo(4_000_000,0,0),Voxel::novo(-3_500_000,0,0),0).unwrap();
    let fb=BrotoRetiradaSuperficial::nova(mae,4_000_000,Voxel::novo(0,4_500_001,0),500_000,Voxel::novo(0,4_000_001,0),Voxel::novo(0,4_000_000,0),Voxel::novo(0,-3_500_000,0),1).unwrap();
    let ba=RegistroBrotamentoMaterial::novo(1,10,BrotoDependenteCandidato::novo(fa,ini).unwrap());
    let bb=RegistroBrotamentoMaterial::novo(1,11,BrotoDependenteCandidato::novo(fb,ini).unwrap());
    assert_eq!(ba.mutacoes_independentes_mesma_mae(&bb),Some(true));
    let n=ba.quantidade_camadas();let fim=ba.fim_formacao().unwrap();
    let mig=MigracaoSuaveUint::nova(fim,ba.centro(),DirecaoLocal::nova([1,0,0]).unwrap(),100).unwrap();
    let t=mig.tempo_passo(1).unwrap();
    let mut pos=PosBrotoMaterial::novo(ba,n-1,mig,&a,t,300000,|_,_,_|true).expect("S704 somente configuração de controle");
    assert_eq!(pos.dominios_independentes_de_ativo(&bb,None),Some(true));
    let mut cont=0;
    for _ in 0..24{
        let f=pos.proxima_frente(&a).unwrap();
        assert_eq!(pos.dominios_independentes_de_ativo(&bb,Some(f)),Some(true));
        assert!(pos.confirmar_frente(&a,f,|r,x|r.dominios_independentes_de_ativo(&bb,Some(x))==Some(true)));
        cont+=1;
    }
    let raw=pos.checkpoint();let r=PosBrotoMaterial::restaurar_checkpoint(&raw,&a).unwrap();
    assert_eq!(r.checkpoint(),raw);assert_eq!(r.dominios_independentes_de_ativo(&bb,None),Some(true));
    let mut f=r.proxima_frente(&a).unwrap();f.centro=bb.centro();
    assert_eq!(r.dominios_independentes_de_ativo(&bb,Some(f)),Some(false));
    println!("S704 {cont} frentes prospectivas de uma filha móvel separadas da formação irmã, restauração igual, caminho sobre irmã recusado; sem guarda regional e sem desprendimento real");
}

#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s706_consulta_mista_mesma_mae(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante,OrdemProvada};
    use super::{uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal,ustr_material_rede::{ConsultaMaterial,Atribuicao}};
    use ConsultaBrotamentoMaterial::*;
    let mae=Voxel::novo(0,0,0);let base=BaseTemporal(0);
    let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(crate::Instante::ZERO,crate::Instante::ZERO).unwrap()).unwrap();
    let ini=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)};
    let tardio=ini.somar(crate::Duracao::de_femtossegundos(1_000_000_000_000_000)).unwrap();
    let fa=BrotoRetiradaSuperficial::nova(mae,4_000_000,Voxel::novo(4_500_001,0,0),500_000,Voxel::novo(4_000_001,0,0),Voxel::novo(4_000_000,0,0),Voxel::novo(-3_500_000,0,0),0).unwrap();
    let fb=BrotoRetiradaSuperficial::nova(mae,4_000_000,Voxel::novo(0,4_500_001,0),500_000,Voxel::novo(0,4_000_001,0),Voxel::novo(0,4_000_000,0),Voxel::novo(0,-3_500_000,0),1).unwrap();
    let ba=RegistroBrotamentoMaterial::novo(1,10,BrotoDependenteCandidato::novo(fa,ini).unwrap());
    let bb=RegistroBrotamentoMaterial::novo(1,11,BrotoDependenteCandidato::novo(fb,tardio).unwrap());
    let n=ba.quantidade_camadas();let fim=ba.fim_formacao().unwrap();
    let mig=MigracaoSuaveUint::nova(fim,ba.centro(),DirecaoLocal::nova([1,0,0]).unwrap(),100).unwrap();
    let t=mig.tempo_passo(1).unwrap();
    let pos=PosBrotoMaterial::novo(ba,n-1,mig,&a,t,300000,|_,_,_|true).unwrap();
    assert_eq!(pos.dominios_independentes_de_ativo(&bb,None),Some(true));
    let mut lo=0;let mut hi=bb.quantidade_camadas()-1;
    while lo<hi{
        let mid=lo+(hi-lo+1)/2;
        if matches!(a.ordem(bb.camada(mid).unwrap(),t).unwrap(),OrdemProvada::Antes|OrdemProvada::MesmoQuantum){lo=mid;}else{hi=mid-1;}
    }
    assert_eq!(a.ordem(t,bb.camada(lo+1).unwrap()).unwrap(),OrdemProvada::Antes);
    // Controle explícito dos inventários, ainda não a admissão regional.
    let mut ativos=BrotosEmCurso::novo();ativos.estados.insert(11,(bb,lo));
    let mut posicoes=BrotosDesprendidos::novo();posicoes.estados.insert(10,pos);
    let bb=ativos.get(11).unwrap();let pos=posicoes.get(10).unwrap();
    let estatico=|p|ConsultaMaterial{certos:if esfera_inteira(mae,p,4_000_000){vec![Atribuicao{unidade:1,soma:true,prolongamentos:vec![]}]}else{vec![]},indeterminados:vec![]};
    let c=pos.estado_fisico().unwrap().0;
    let pontos=[c,bb.raiz(),mae,Voxel::novo(-3_999_999,0,0),Voxel::novo(0,-3_999_999,0),Voxel::novo(4_000_000,0,0),Voxel::novo(0,4_000_000,0),Voxel::novo(7_000_000,0,0)];
    for p in pontos{
        let x=pos.consultar_atual(&a,t,p,estatico(p)).unwrap();
        let y=bb.consultar(&a,t,p,estatico(p)).unwrap();
        let nominal=Definida{ustrs:estatico(p),broto:None};
        assert!(x==nominal||y==nominal,"domínios independentes não podem alterar o mesmo voxel");
        let esperado=if x!=nominal{x}else{y};
        assert_eq!(posicoes.consultar_no_corte(&ativos,&a,t,p,estatico(p)),Some(esperado));
    }
    assert!(matches!(posicoes.consultar_no_corte(&ativos,&a,t,c,estatico(c)),Some(Definida{broto:Some(10),..})));
    assert!(matches!(posicoes.consultar_no_corte(&ativos,&a,t,bb.raiz(),estatico(bb.raiz())),Some(Definida{broto:Some(11),..})));
    let f=pos.proxima_frente(&a).unwrap();
    assert!(matches!(posicoes.consultar_no_corte(&ativos,&a,f.tempo,mae,estatico(mae)),Some(FasePosteriorPendente)|Some(Refinar)));
    println!("S706 oito voxels, propriedade das duas filhas distinta, alteração exclusiva dos débitos, recusada consulta na futura fronteira não publicada");
}

#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s708_inventario_mesma_mae_pos_saida(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    use super::{uint_material_candidato::MigracaoSuaveUint,upro_avanco_tempo::DirecaoLocal,ustr_material_rede::ConsultaMaterial};
    use ConsultaBrotamentoMaterial::*;
    let mae=Voxel::novo(0,0,0);let base=BaseTemporal(0);
    let mut a=AgendaDependente::<u64>::nova();a.base(base,IntervaloInstante::novo(crate::Instante::ZERO,crate::Instante::ZERO).unwrap()).unwrap();
    let ini=TempoDependente{base,atraso:crate::Duracao::de_femtossegundos(0)};
    let tardio=ini.somar(crate::Duracao::de_femtossegundos(1_000_000_000_000_000)).unwrap();
    let fa=BrotoRetiradaSuperficial::nova(mae,4_000_000,Voxel::novo(4_500_001,0,0),500_000,Voxel::novo(4_000_001,0,0),Voxel::novo(4_000_000,0,0),Voxel::novo(-3_500_000,0,0),0).unwrap();
    let fb=BrotoRetiradaSuperficial::nova(mae,4_000_000,Voxel::novo(0,4_500_001,0),500_000,Voxel::novo(0,4_000_001,0),Voxel::novo(0,4_000_000,0),Voxel::novo(0,-3_500_000,0),1).unwrap();
    let ba=RegistroBrotamentoMaterial::novo(1,10,BrotoDependenteCandidato::novo(fa,ini).unwrap());
    let bb=RegistroBrotamentoMaterial::novo(1,11,BrotoDependenteCandidato::novo(fb,tardio).unwrap());
    let n=ba.quantidade_camadas();let fim=ba.fim_formacao().unwrap();let bb_raw=bb.checkpoint();
    let mig=MigracaoSuaveUint::nova(fim,ba.centro(),DirecaoLocal::nova([1,0,0]).unwrap(),100).unwrap();
    let t=mig.tempo_passo(1).unwrap();
    let mut ativos=BrotosEmCurso::novo();let mut pos=BrotosDesprendidos::novo();
    assert!(ativos.admitir(ba).is_ok());assert!(ativos.admitir(bb).is_ok());ativos.publicar_prefixo(10,n-1).unwrap();
    let max=1<<20;let nmax=1000;
    let antes=ativos.checkpoint(max).unwrap();let antesp=pos.checkpoint(max).unwrap();
    assert!(pos.desprender_com_prefixos(&mut ativos,10,mig,&a,t,300000,max,nmax,&[],|_|false,|_,_,_|true).is_none());
    assert!(pos.desprender_com_prefixos(&mut ativos,10,mig,&a,t,300000,max,nmax,&[],|_|true,|_,_,_|false).is_none());
    assert_eq!(ativos.checkpoint(max).unwrap(),antes);assert_eq!(pos.checkpoint(max).unwrap(),antesp);
    let ps=ativos.propor_prefixos_desprendimento(10,&a,t).unwrap();
    assert_eq!(pos.desprender_com_prefixos(&mut ativos,10,mig,&a,t,300000,max,nmax,&[],|v|v==ps.as_slice(),|_,_,_|true),Some(ps));
    assert_eq!(ativos.quantidade(),1);assert_eq!(pos.quantidade(),1);
    assert!(ativos.get(10).is_none());assert!(pos.get(11).is_none());assert_eq!(ativos.get(11).unwrap().checkpoint(),bb_raw);
    let mut cont=0;let corte_inicial=ativos.camada(11).unwrap();
    for _ in 0..24{
        let ax=ativos.checkpoint(max).unwrap();let px=pos.checkpoint(max).unwrap();
        ativos=BrotosEmCurso::restaurar_checkpoint(&ax,max,nmax).unwrap();
        pos=BrotosDesprendidos::restaurar_checkpoint(&px,&ativos,&a,max,nmax).unwrap();
        assert_eq!(ativos.checkpoint(max).unwrap(),ax);assert_eq!(pos.checkpoint(max).unwrap(),px);
        let lote=pos.proximo_lote_pos(&a,&[]).unwrap();let corte=lote[0].1.tempo;
        let Some(ps)=ativos.propor_prefixos_antes_corte(&a,corte)else{break;};
        let estado=pos.get(10).unwrap();
        let mut col=lote[0].1;col.centro=ativos.get(11).unwrap().centro();
        assert!(!pos.livres_pos(&ativos,10,estado,Some(col)));
        assert!(pos.confirmar_lote_com_prefixos(&mut ativos,&a,&[],&lote,max,nmax,|_|true,|_,_,_|false).is_none());
        assert_eq!(ativos.checkpoint(max).unwrap(),ax);assert_eq!(pos.checkpoint(max).unwrap(),px);
        assert_eq!(pos.confirmar_lote_com_prefixos(&mut ativos,&a,&[],&lote,max,nmax,|v|v==ps.as_slice(),|_,_,_|true),Some(ps));
        let centro=pos.get(10).unwrap().estado_fisico().unwrap().0;
        assert!(matches!(pos.consultar_no_corte(&ativos,&a,corte,centro,ConsultaMaterial{certos:vec![],indeterminados:vec![]}),Some(Definida{broto:Some(10),..})));
        cont+=1;
    }
    assert!(cont>0);assert!(ativos.camada(11).unwrap()>=corte_inicial);assert_eq!(ativos.get(11).unwrap().checkpoint(),bb_raw);
    println!("S708 transferência controlada de inventário e {cont} frentes; irmã preservada, estado restaurado, guardas falsas sem mutação, sem certificado regional");
}

#[test]
fn s780_uniao_extremos_varredura_unitaria(){
    let mut casos=0u64;
    for dx in -1i128..=1{for dy in -1i128..=1{for dz in -1i128..=1{
        let d=[dx,dy,dz];let ns=dot(d,d);if ns==0{continue;}
        for r in 1i128..=8{for x in -10i128..=10{for y in -10i128..=10{for z in -10i128..=10{
            let p=[x,y,z];let q=[x-dx,y-dy,z-dz];let a=dot(p,p);let b=dot(q,q);let proj=dot(p,d);
            let dentro=if proj<=0{a<=r*r}else if proj>=ns{b<=r*r}else{a*ns-proj*proj<=r*r*ns};
            assert_eq!(dentro,a<=r*r||b<=r*r);
            casos+=1;
        }}}}
    }}}
    assert_eq!(casos,26*8*21u64.pow(3));
}

#[test]
fn s782_lente_discreta_contra_oraculo(){
    let a=Voxel::novo(0,0,0);let mut casos=0u64;
    for ra in 1..=5u64{for rb in 1..=5u64{for x in -7..=7i64{for y in -7..=7i64{for z in -7..=7i64{
        let b=Voxel::novo(x,y,z);let lente=LenteDiscreta::nova(a,b,ra as i128,rb as i128).unwrap();
        let mut existe=false;
        let r=ra as i64;
        for i in -r..=r{for j in -r..=r{for k in -r..=r{
            let p=Voxel::novo(i,j,k);
            if esfera_inteira(a,p,ra)&&esfera_inteira(b,p,rb){
                assert!(!lente.fora(p,p),"lente não pode remover voxel da interseção");
                existe=true;
            }
        }}}
        let (w,inc)=refino_intersecao(b,a,ra as i128,rb as i128,
            |l,h|caixa_fora_uint(a,l,h,ra as i128)||lente.fora(l,h),
            |p|Ok(if esfera_inteira(a,p,ra){OcupacaoCandidata::Dentro}else{OcupacaoCandidata::Fora}),300000).unwrap();
        assert!(!inc);assert_eq!(w.is_some(),existe);
        if let Some(p)=w{assert!(esfera_inteira(a,p,ra)&&esfera_inteira(b,p,rb));}
        casos+=1;
    }}}}}
    assert_eq!(casos,25*15u64.pow(3));
}
