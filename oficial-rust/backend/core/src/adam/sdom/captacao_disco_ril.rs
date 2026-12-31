//! S237: primeiro instante potencial no soma considerando a
//! superfície receptora inteira e o disco emissor inteiro.
//! A menor demora é soma da difusão característica e trilho físico
//! interno, não menor distância de uma face isolada. Prova ainda
//! relativa à exposição estática informada; caminho temporal S235
//! permanece necessário antes de aceitar recepção efetiva.
use std::{cmp::Reverse,collections::BinaryHeap};
use crate::{Voxel,Instante,espaco::influencia::Caixa,medidas::{raiz_inteira_teto}};
use crate::adam::pcrt::{disco_terminal::{PacoteDiscoUpro,face_mais_proxima,Exposicao,ErroDisco},
    dispersao::{FaceMaterial,RecepcaoPossivel,atraso_caracteristico,ErroDispersao,RAIO_OPERACIONAL_PM}};
use super::{malha_snapshot_indice::{MalhaRegionalIndexada,ErroIndiceMaterial},ustr_morfologia::{FormaUstr,Extremidade,ErroForma},
    ustr_ocupacao::{OcupacaoCandidata,caixa_fora_soma,caixa_fora_frusto},ustr_material_rede::USTR_FRONTEIRA_INICIAL,
    ustr_captacao_material::{certificar,SuperficieUstr,ChegadaAoSomaCertificada},ustr_tempo::{atraso_geometrico_quadrado,ErroAtraso},
    upro_geometria::{TrechoUpro,ErroUproGeom}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroBuscaReceptor{Indice(ErroIndiceMaterial),Forma(ErroForma),Disco(ErroDisco),Dispersao(ErroDispersao),Atraso(ErroAtraso),Upro(ErroUproGeom),Capacidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ReceptorPotencial{pub ustr:u64,pub recepcao:RecepcaoPossivel,pub caminho:ChegadaAoSomaCertificada,pub soma_em:Instante,pub fonte_minima_provada:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct BuscaReceptor{pub melhor:Option<ReceptorPotencial>,pub provada:bool,pub caixas:u64,pub menor_pendente:Option<Instante>}
const FACES:[[i64;3];6]=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
fn xyz(v:Voxel)->[i64;3]{[v.x,v.y,v.z]}
fn v(a:[i64;3])->Voxel{Voxel::novo(a[0],a[1],a[2])}
fn d(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn menor_quadrado(a:Caixa,b:Caixa)->Option<u128>{
    let (al,ah,bl,bh)=(xyz(a.min()),xyz(a.max()),xyz(b.min()),xyz(b.max()));
    (0..3).try_fold(0u128,|s,k|{let d=if ah[k]<bl[k]{ah[k].abs_diff(bl[k])}else if bh[k]<al[k]{bh[k].abs_diff(al[k])}else{0};s.checked_add(u128::from(d).pow(2))})
}
fn avaliar_face(m:&MalhaRegionalIndexada,emissao:PacoteDiscoUpro,f:&FormaUstr,id:u64,q:Voxel,face:FaceMaterial,upros:&[TrechoUpro],max_fonte:u64)->Result<(Option<ReceptorPotencial>,bool),ErroBuscaReceptor>{
    let(s,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).map_err(ErroBuscaReceptor::Forma)?;
    let mut partes=vec![];let mut inc=s==OcupacaoCandidata::Indeterminado;
    if s==OcupacaoCandidata::Dentro{partes.push(SuperficieUstr::Soma);}
    for(id,s)in ps{if s==OcupacaoCandidata::Dentro{partes.push(SuperficieUstr::Prolongamento(id));}else if s==OcupacaoCandidata::Indeterminado{inc=true;}}
    if partes.is_empty(){return Ok((None,inc));}
    let a=m.material_local(q).map_err(ErroBuscaReceptor::Indice)?;let b=m.material_local(face.exterior).map_err(ErroBuscaReceptor::Indice)?;
    if !b.certos.is_empty(){return Ok((None,false));}
    if !b.indeterminados.is_empty()||!a.unico().is_some_and(|a|a.unidade==id){return Ok((None,true));}
    for u in upros{if u.contem(face.exterior).map_err(ErroBuscaReceptor::Upro)?{return Ok((None,false));}}
    let fonte=face_mais_proxima(emissao.disco,face.exterior,max_fonte,|f|{
        let a=m.material_local(f.exterior).map_err(|_|ErroDisco::Capacidade)?;
        if !a.certos.is_empty(){return Ok(Exposicao::Impedida);}
        if !a.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
        for u in upros{if u.contem(f.exterior).map_err(|_|ErroDisco::Capacidade)?{return Ok(Exposicao::Impedida);}}
        Ok(Exposicao::Livre)
    }).map_err(ErroBuscaReceptor::Disco)?;
    let Some(w)=fonte.melhor else{return Ok((None,!fonte.provada));};
    let p=emissao.testemunho_de_face(w.face).map_err(ErroBuscaReceptor::Disco)?;
    let Some(recepcao)=p.propor_recepcao(face).map_err(ErroBuscaReceptor::Dispersao)?else{return Ok((None,!fonte.provada));};
    for parte in partes{
        if let Ok(c)=certificar(f,q,parte){
            let soma_em=recepcao.quantum_caracteristico.somar(c.atraso).ok_or(ErroBuscaReceptor::Capacidade)?;
            return Ok((Some(ReceptorPotencial{ustr:id,recepcao,caminho:c,soma_em,fonte_minima_provada:fonte.provada}),!fonte.provada));
        }
    }
    Ok((None,true))
}

/// Se todos os cantos da caixa exterior ocupam a mesma parte
/// convexa, todos seus centros são matéria. Não inferir o inverso.
fn exterior_todo_material(f:&FormaUstr,l:Voxel,h:Voxel)->Result<bool,ErroBuscaReceptor>{
    let(mut soma,mut ps)=(true,[true;14]);
    for x in [l.x,h.x]{for y in [l.y,h.y]{for z in [l.z,h.z]{
        let(a,b)=f.material(Voxel::novo(x,y,z),USTR_FRONTEIRA_INICIAL).map_err(ErroBuscaReceptor::Forma)?;
        soma&=a==OcupacaoCandidata::Dentro;let mut presentes=[false;14];
        for(i,o)in b{if o==OcupacaoCandidata::Dentro{presentes[i as usize]=true;}}
        for i in 0..14{ps[i]&=presentes[i];}
    }}}
    Ok(soma||ps.into_iter().any(|x|x))
}
/// Limite inferior ao disco de faces exteriores: plano do disco
/// transladado por cada normal de face, e distância radial mínima
/// ao eixo. Não confundir limite contínuo com voxel testemunho.
fn limite_disco(em:PacoteDiscoUpro,c:Caixa)->Result<u128,ErroBuscaReceptor>{
    let n=em.disco.normal.componentes().map(i128::from);let nn=em.disco.normal.norma2();
    let r=raiz_inteira_teto(em.disco.raio2_pm2);let dl=d(em.disco.centro,c.min());let dh=d(em.disco.centro,c.max());
    let mut melhor=u128::MAX;
    for face in FACES{
        let lo=std::array::from_fn::<_,3,_>(|i|dl[i]-i128::from(face[i]));
        let hi=std::array::from_fn::<_,3,_>(|i|dh[i]-i128::from(face[i]));
        let minimo=|co:[i128;3]|->u128{
            let(mut l,mut h)=(0i128,0i128);for i in 0..3{let a=lo[i]*co[i];let b=hi[i]*co[i];l+=a.min(b);h+=a.max(b);}
            if l<=0&&h>=0{0}else{l.unsigned_abs().min(h.unsigned_abs())}
        };
        let h=minimo(n);let cruz=[[0,n[2],-n[1]],[-n[2],0,n[0]],[n[1],-n[0],0]];
        let p2=cruz.into_iter().map(|co|minimo(co).pow(2)).sum::<u128>();
        let q=p2/nn;let teto=raiz_inteira_teto(q);let piso=teto-u128::from(teto*teto>q);
        let rad=piso.saturating_sub(r);let ax=h*h/nn+u128::from(h*h%nn!=0);
        melhor=melhor.min(ax+rad*rad);
    }Ok(melhor)
}

/// S243: limite inferior conjunto (não soma dois mínimos
/// incompatíveis). Todo receptor de superfície tem raio r>=R-1pm
/// pois seu exterior adjacente já não pertence ao soma. Se a
/// distância fonte–centro é >= d0, então d_extracelular >= d0-r-1.
/// Para d_extracelular<=2µm, a derivada do atraso difusivo em r
/// tem módulo <=2*RAIO*25/48, menor que 50e6/3 fs/pm.
/// Logo o limite contínuo é crescente em r após o menor raio
/// admissível. Subtrair 1fs da soma dos tetos conserva o limite.
fn limite_triangulo(d0:u128,rmin:u128)->Result<crate::Duracao,ErroBuscaReceptor>{
    use crate::adam::pcrt::dispersao::{D_NUM_PM2_FS,D_DEN_PM2_FS};
    let (vn,vd)=crate::espaco::influencia::VelocidadeLimite::SINAL_USTR.razao_pm_fs();
    let (vn,vd)=(u128::from(vn),u128::from(vd));
    if vd*6*D_NUM_PM2_FS<=vn*2*RAIO_OPERACIONAL_PM*D_DEN_PM2_FS{return Err(ErroBuscaReceptor::Capacidade);}
    let r=rmin.max(d0.saturating_sub(1+RAIO_OPERACIONAL_PM));
    let d=d0.saturating_sub(r).saturating_sub(1);
    let tg=atraso_geometrico_quadrado(r.checked_mul(r).ok_or(ErroBuscaReceptor::Capacidade)?).map_err(ErroBuscaReceptor::Atraso)?;
    let td=atraso_caracteristico(d*d).map_err(ErroBuscaReceptor::Dispersao)?.ok_or(ErroBuscaReceptor::Capacidade)?;
    Ok(crate::Duracao::de_femtossegundos(tg.femtossegundos().checked_add(td.femtossegundos()).ok_or(ErroBuscaReceptor::Capacidade)?.saturating_sub(1)))
}
pub fn limite_global_soma(em:PacoteDiscoUpro,soma:Voxel)->Result<Instante,ErroBuscaReceptor>{
    let c=Caixa::nova(soma,soma).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let d2=limite_disco(em,c)?;
    let teto=raiz_inteira_teto(d2);let d0=teto-u128::from(teto*teto>d2);
    let rmin=(super::parametros::USTR_DIAMETRO_PM/2-1) as u128;
    em.liberado.somar(limite_triangulo(d0,rmin)?).ok_or(ErroBuscaReceptor::Capacidade)
}

/// S245: escolher testemunhos iniciais da superfície esférica na
/// direção da face emissora mais próxima do centro. As aproximações
/// inteiras são APENAS sementes da busca, nunca um mínimo presumido.
/// Cada candidato é material inteiro, com face adjacente; a prova
/// da exposição, da fonte e do trilho ocorre depois em avaliar_face.
pub fn sementes_radiais(m:&MalhaRegionalIndexada,em:PacoteDiscoUpro,f:&FormaUstr,upros:&[TrechoUpro],max_fonte:u64)->Result<Vec<FaceMaterial>,ErroBuscaReceptor>{
    let soma=f.centro();
    let x=face_mais_proxima(em.disco,soma,max_fonte,|f|{
        let a=m.material_local(f.exterior).map_err(|_|ErroDisco::Capacidade)?;
        if !a.certos.is_empty(){return Ok(Exposicao::Impedida);}
        if !a.indeterminados.is_empty(){return Ok(Exposicao::Indeterminada);}
        for u in upros{if u.contem(f.exterior).map_err(|_|ErroDisco::Capacidade)?{return Ok(Exposicao::Impedida);}}
        Ok(Exposicao::Livre)
    }).map_err(ErroBuscaReceptor::Disco)?;
    let Some(x)=x.melhor else{return Ok(vec![]);};
    let d0=d(soma,x.face.exterior);
    let n=raiz_inteira_teto(d0.into_iter().map(|x|x.unsigned_abs().pow(2)).sum::<u128>()) as i128;
    if n==0{return Ok(vec![]);}
    let r=i128::from(super::parametros::USTR_DIAMETRO_PM/2);let r2=(r*r) as u128;
    let q0=d0.map(|x|x*r/n);
    let mut out=vec![];
    for k in 0..3{
        if d0[k]==0{continue;}
        let sg=d0[k].signum();let a=(k+1)%3;let b=(k+2)%3;
        for da in -2i128..=2{for db in -2i128..=2{
            let mut q=q0;
            q[a]+=da;q[b]+=db;
            let r0=q[a].unsigned_abs().pow(2)+q[b].unsigned_abs().pow(2);if r0>r2{continue;}
            let h=r2-r0;let z=raiz_inteira_teto(h);q[k]=sg*(z-u128::from(z*z>h)) as i128;
            let p=soma.deslocar(q[0] as i64,q[1] as i64,q[2] as i64).ok_or(ErroBuscaReceptor::Capacidade)?;
            let mut dir=[0;3];dir[k]=sg as i64;
            let ext=p.deslocar(dir[0],dir[1],dir[2]).ok_or(ErroBuscaReceptor::Capacidade)?;
            out.push(FaceMaterial::nova(p,ext).map_err(ErroBuscaReceptor::Dispersao)?);
        }}
    }
    Ok(out)
}

/// Ater-se a um receptor Ustr fisicamente localizado. Não eleger
/// "o mais próximo" pela ordem de iteração nem por testemunhos
/// esparsos. Se o orçamento não resolve o limite inferior, manter
/// a pendência no relógio, não afirmar que o receptor não recebe.
pub fn buscar_soma(m:&MalhaRegionalIndexada,emissao:PacoteDiscoUpro,id:u64,upros:&[TrechoUpro],max_caixas:u64,max_fonte:u64,sementes:&[FaceMaterial])->Result<BuscaReceptor,ErroBuscaReceptor>{
    buscar_receptores(m,emissao,id,upros,max_caixas,max_fonte,sementes,None)
}
/// S254: se a superfície do soma já foi pesquisada integralmente,
/// resta EXCLUSIVAMENTE região de prolongamento fora da esfera.
/// O testemunho do soma é limite superior; testar se qualquer
/// outra parte exposta chega antes, sem confundir soma com Ustr toda.
pub fn verificar_prolongamentos(m:&MalhaRegionalIndexada,emissao:PacoteDiscoUpro,id:u64,upros:&[TrechoUpro],max_caixas:u64,max_fonte:u64,soma:BuscaReceptor)->Result<BuscaReceptor,ErroBuscaReceptor>{
    if !soma.provada||!soma.melhor.is_some_and(|w|w.ustr==id&&matches!(w.caminho.parte,SuperficieUstr::Soma)){return Err(ErroBuscaReceptor::Capacidade);}
    buscar_receptores(m,emissao,id,upros,max_caixas,max_fonte,&[],soma.melhor)
}
fn buscar_receptores(m:&MalhaRegionalIndexada,emissao:PacoteDiscoUpro,id:u64,upros:&[TrechoUpro],max_caixas:u64,max_fonte:u64,sementes:&[FaceMaterial],soma_provada:Option<ReceptorPotencial>)->Result<BuscaReceptor,ErroBuscaReceptor>{
    let fonte=emissao.disco.caixa_exterior().map_err(ErroBuscaReceptor::Disco)?;
    buscar_receptores_fonte(m,id,emissao.liberado,fonte,max_caixas,sementes,soma_provada,true,
        |c|limite_disco(emissao,c),|f,q|avaliar_face(m,emissao,f,id,q.corpo,q,upros,max_fonte))
}
/// Mesma prova de toda a superfície receptora, mas fonte e
/// testemunho são contratos. Fonte curva não herda o plano
/// inteiro antigo: só usa limites geométricos que foram provados.
fn buscar_receptores_fonte<L,A>(m:&MalhaRegionalIndexada,id:u64,liberado:Instante,fonte:Caixa,max_caixas:u64,sementes:&[FaceMaterial],soma_provada:Option<ReceptorPotencial>,sondar_internos:bool,limite:L,mut avaliar:A)->Result<BuscaReceptor,ErroBuscaReceptor>
where L:Fn(Caixa)->Result<u128,ErroBuscaReceptor>,A:FnMut(&FormaUstr,FaceMaterial)->Result<(Option<ReceptorPotencial>,bool),ErroBuscaReceptor>{
    let f=m.snapshot().forma(id).map_err(|_|ErroBuscaReceptor::Capacidade)?;let soma=f.centro();
    let raio=i128::from(super::parametros::USTR_DIAMETRO_PM/2);
    let r2=(raio*raio) as u128;let somente_prolong=soma_provada.is_some();
    let c=Caixa::nova(soma,soma).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let d2=limite(c)?;let teto=raiz_inteira_teto(d2);let distancia_centro=teto-u128::from(teto*teto>d2);
    let rmin=if somente_prolong{raio as u128}else{(raio-1) as u128};
    let limite_global=liberado.somar(limite_triangulo(distancia_centro,rmin)?).ok_or(ErroBuscaReceptor::Capacidade)?;
    let busca=fonte.expandir(RAIO_OPERACIONAL_PM+1).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let (l,h)=(xyz(busca.min()),xyz(busca.max()));let s=xyz(soma);
    let ns=f.prolongamentos().iter().map(|p|match p.extremidade{Extremidade::Livre{ponta}=>d(soma,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>d(soma,vizinho)}).collect::<Vec<_>>();
    let chave=|face:usize,l:[i64;3],h:[i64;3]|->Result<Option<(Instante,[i64;3])>,ErroBuscaReceptor>{
        let sem_frusto=ns.iter().all(|&n|caixa_fora_frusto(soma,n,v(l),v(h)));
        if somente_prolong{
            if sem_frusto{return Ok(None);}
            let (dl,dh)=(d(soma,v(l)),d(soma,v(h)));
            let maxr=(0..3).map(|i|dl[i].unsigned_abs().max(dh[i].unsigned_abs()).pow(2)).sum::<u128>();
            if maxr<=r2{return Ok(None);}
        }else if caixa_fora_soma(soma,v(l),v(h))&&sem_frusto{return Ok(None);}
        let ex=FACES[face];let ext=|p:[i64;3]|v(p).deslocar(ex[0],ex[1],ex[2]).ok_or(ErroBuscaReceptor::Capacidade);
        let cx=Caixa::nova(ext(l)?,ext(h)?).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        if exterior_todo_material(&f,cx.min(),cx.max())?{return Ok(None);}
        let d2=menor_quadrado(fonte,cx).ok_or(ErroBuscaReceptor::Capacidade)?.max(limite(cx)?);
        let Some(td)=atraso_caracteristico(d2).map_err(ErroBuscaReceptor::Dispersao)?else{return Ok(None);};
        let q=std::array::from_fn(|i|s[i].clamp(l[i],h[i]));
        // q+face fora do soma implica ||q-soma||² >= R²-2·dot(q-soma,face)
        // (centros inteiros, face de 1pm). Usar maior dot possível
        // como limite, mesmo se a parte candidata for prolongamento.
        let dx=ex.into_iter().enumerate().map(|(i,x)|if x>0{i128::from(h[i])-i128::from(s[i])}else if x<0{i128::from(s[i])-i128::from(l[i])}else{0}).sum::<i128>();
        let rr=i128::from(super::parametros::USTR_DIAMETRO_PM/2);
        let lower=(rr*rr-2*dx).max(0) as u128;
        let d0=d(soma,v(q)).into_iter().map(|x|x.unsigned_abs().pow(2)).sum::<u128>().max(lower).max(if somente_prolong{r2+1}else{0});
        let tg=atraso_geometrico_quadrado(d0).map_err(ErroBuscaReceptor::Atraso)?;
        let t=liberado.somar(td).and_then(|t|t.somar(tg)).ok_or(ErroBuscaReceptor::Capacidade)?;
        Ok(Some((t.max(limite_global),q)))
    };
    let mut fila=BinaryHeap::new();let(mut melhor,mut pendente,mut caixas)=(soma_provada,None::<Instante>,0);
    let(mut folhas_inc,mut menor_folha,mut corte_orcamento)=(0u64,None::<Instante>,None::<Instante>);
    for &q in sementes{
        let (x,_)=avaliar(&f,q)?;
        if let Some(x)=x{if melhor.is_none_or(|m|x.soma_em<m.soma_em){melhor=Some(x);}}
    }
    for face in 0..6{if let Some((t,q))=chave(face,l,h)?{fila.push(Reverse((t,face,l,h,q)));}}
    while let Some(Reverse((t,dir,l,h,q)))=fila.pop(){
        if melhor.is_some_and(|x|x.soma_em<=t){break;}
        if caixas>=max_caixas{corte_orcamento=Some(t);pendente=Some(pendente.map_or(t,|p|p.min(t)));break;}caixas+=1;
        let p=v(q);let ex=FACES[dir];let ext=p.deslocar(ex[0],ex[1],ex[2]).ok_or(ErroBuscaReceptor::Capacidade)?;
        let face=FaceMaterial::nova(p,ext).map_err(ErroBuscaReceptor::Dispersao)?;
        let(x,inc)=if l==h||(!somente_prolong&&(sondar_internos||melhor.is_none())){avaliar(&f,face)?}else{(None,false)};
        if let Some(x)=x{
            if melhor.is_none_or(|a|x.soma_em<a.soma_em){melhor=Some(x);}
            if x.soma_em==t{continue;}
        }
        if l==h{if inc{folhas_inc+=1;menor_folha=Some(menor_folha.map_or(t,|a|a.min(t)));pendente=Some(pendente.map_or(t,|a|a.min(t)));}continue;}
        let k=(0..3).max_by_key(|&i|h[i].abs_diff(l[i])).unwrap();
        let z=i64::try_from(i128::from(l[k])+i128::from(h[k].abs_diff(l[k])/2)).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        let(mut he,mut ld)=(h,l);he[k]=z;ld[k]=z+1;
        for(l,h)in [(l,he),(ld,h)]{if let Some((t,q))=chave(dir,l,h)?{
            if melhor.is_none_or(|x|t<x.soma_em){fila.push(Reverse((t,dir,l,h,q)));}
        }}
    }
    #[cfg(test)]
    if !sondar_internos&&max_caixas>=100000&&std::env::var_os("V21_DIAGNOSTICO_GEOMETRIA").is_some(){
        println!("S359 Ustr={id} centro={:?}, d_centro={}pm, global={:?}, caixas={caixas}, folhas_inc={folhas_inc}, menor_folha={menor_folha:?}, corte={corte_orcamento:?}, melhor={:?}",soma,distancia_centro,limite_global,melhor.map(|x|(x.soma_em,x.recepcao.distancia2_pm,x.recepcao.receptor,x.caminho.parte)));
    }
    Ok(BuscaReceptor{melhor,provada:pendente.is_none_or(|p|melhor.is_some_and(|a|p>=a.soma_em)),caixas,menor_pendente:pendente})
}

/// S360: testemunhos de SUPERFÍCIE dos prolongamentos, próximos
/// do limite difusivo. A amostragem só propõe faces à busca já
/// existente; não exclui ponto, caixa ou receptor. Bisseção é
/// uma conveniência para localizar uma face candidata; a prova
/// de propriedade, exposição e chegada continua em avaliar.
#[cfg(feature="certificacao-numerica")]
fn sementes_frustos_curvos(f:&FormaUstr,fonte:Caixa,cap:&super::upro_pose_curva::LimiteDiscoAnalitico)->Result<Vec<FaceMaterial>,ErroBuscaReceptor>{
    use super::ustr_ocupacao::{classificar_frusto,classificar_frusto_livre};
    let soma=f.centro();let sc=xyz(soma);let (lo,hi)=(xyz(fonte.min()),xyz(fonte.max()));
    let mid=std::array::from_fn::<_,3,_>(|i|i64::try_from((i128::from(lo[i])+i128::from(hi[i]))/2).unwrap());
    let mut alvos=vec![v(mid)];
    for k in 0..3{for z in [lo[k],hi[k]]{let mut a=mid;a[k]=z;alvos.push(v(a));}}
    let raio=super::parametros::USTR_PROTUBERANCIA_BASE_DIAM_PM/2;
    let r_soma=super::parametros::USTR_DIAMETRO_PM/2;
    let d0=cap.distancia2_exterior(soma,soma).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let r0=raiz_inteira_teto(d0).saturating_sub(RAIO_OPERACIONAL_PM+1);
    let ini=r0.saturating_sub((raio as u128)).max((r_soma as u128).saturating_sub((raio as u128)));
    let fim=r0.checked_add(2*(raio as u128)).ok_or(ErroBuscaReceptor::Capacidade)?;
    let mut candidatos=vec![];
    for p in f.prolongamentos(){
        let n=match p.extremidade{Extremidade::Livre{ponta}=>d(soma,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>d(soma,vizinho)};
        let nn=n.iter().map(|x|x.unsigned_abs().pow(2)).sum::<u128>();
        let norm=raiz_inteira_teto(nn) as i128;
        if norm==0{continue;}
        let classe=|q|match p.extremidade{
            Extremidade::Livre{ponta}=>classificar_frusto_livre(soma,ponta,q),
            Extremidade::ContatoCandidato{vizinho}=>classificar_frusto(soma,vizinho,q,USTR_FRONTEIRA_INICIAL)
        }.map_err(|_|ErroBuscaReceptor::Capacidade);
        let mut t=ini;
        while t<=fim&&t<=norm as u128/2{
            let q=std::array::from_fn::<_,3,_>(|j|i64::try_from(i128::from(sc[j])+n[j]*t as i128/norm).unwrap());
            let a=v(q);t+=20_000;
            if classe(a)?!=OcupacaoCandidata::Dentro{continue;}
            // Filtro só das sementes: não modifica a enumeração
            // completa de receptores. Um ponto axial distante
            // mais que raio difusivo+2RB não é semente útil.
            let dc=raiz_inteira_teto(cap.distancia2_exterior(a,a).map_err(|_|ErroBuscaReceptor::Capacidade)?);
            if dc>RAIO_OPERACIONAL_PM+2*(raio as u128){continue;}
            for &alvo in &alvos{
                let w=d(a,alvo);let dot=(0..3).map(|j|w[j]*n[j]).sum::<i128>();
                let perp=std::array::from_fn::<_,3,_>(|j|w[j]-n[j]*dot/(nn as i128));
                let pn=raiz_inteira_teto(perp.iter().map(|x|x.unsigned_abs().pow(2)).sum::<u128>()) as i128;
                if pn==0{continue;}
                let ponto=|r:i128|a.deslocar((perp[0]*r/pn)as i64,(perp[1]*r/pn)as i64,(perp[2]*r/pn)as i64).ok_or(ErroBuscaReceptor::Capacidade);
                let mut x=0i128;let mut y=2*i128::from(raio)+2;
                if classe(ponto(y)?)?!=OcupacaoCandidata::Fora{continue;}
                let mut inc=false;
                while y-x>1{
                    let z=x+(y-x)/2;
                    match classe(ponto(z)?)?{
                        OcupacaoCandidata::Dentro=>x=z,
                        OcupacaoCandidata::Fora=>y=z,
                        OcupacaoCandidata::Indeterminado=>{inc=true;break;}
                    }
                }
                if inc{continue;}
                let corpo=ponto(x)?;
                for dir in FACES{
                    let ext=corpo.deslocar(dir[0],dir[1],dir[2]).ok_or(ErroBuscaReceptor::Capacidade)?;
                    if classe(ext)?!=OcupacaoCandidata::Fora{continue;}
                    let d2=cap.distancia2_exterior(ext,ext).map_err(|_|ErroBuscaReceptor::Capacidade)?;
                    let Some(td)=atraso_caracteristico(d2).map_err(ErroBuscaReceptor::Dispersao)?else{continue;};
                    let r2=d(soma,corpo).into_iter().map(|x|x.unsigned_abs().pow(2)).sum::<u128>();
                    let tg=atraso_geometrico_quadrado(r2).map_err(ErroBuscaReceptor::Atraso)?;
                    let key=td.femtossegundos().checked_add(tg.femtossegundos()).ok_or(ErroBuscaReceptor::Capacidade)?;
                    candidatos.push((key,corpo,ext));
                }
            }
        }
    }
    candidatos.sort_unstable_by_key(|(t,a,b)|(*t,xyz(*a),xyz(*b)));candidatos.dedup();
    // Só melhores testemunhos potenciais; a fila integral abaixo
    // ainda engloba todas as outras faces, inclusive não amostradas.
    candidatos.into_iter().take(24).map(|(_,a,b)|FaceMaterial::nova(a,b).map_err(ErroBuscaReceptor::Dispersao)).collect()
}
/// S324: potencial de captação de uma emissão de cap analítico.
/// Nunca transforma limite superior de testemunho em receptor
/// escolhido; mesmo busca provada ainda exige caminho temporal.
#[cfg(feature="certificacao-numerica")]
pub(super) fn buscar_receptor_curvo(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,sp:super::motor_candidato::SppCurvoPendente,id:u64,max_caixas:u64,max_fonte:u64,sementes:&[FaceMaterial])->Result<BuscaReceptor,ErroBuscaReceptor>{
    use crate::adam::pcrt::dispersao::{PacotePlasticidade,SinalPlasticidade};
    let e=sp.encontro;let fonte=reg.caixa_face_curva(e).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let cap=reg.limite_face_curva(e).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let mut sementes=sementes.to_vec();
    if max_caixas>=20000&&!sementes.is_empty(){
        let f=m.snapshot().forma(id).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        let extras=sementes_frustos_curvos(&f,fonte,&cap)?;
        #[cfg(test)]
        if std::env::var_os("V21_DIAGNOSTICO_GEOMETRIA").is_some(){println!("S360 Ustr={id}, novas sementes de superfície {}",extras.len());}
        sementes.extend(extras);
    }
    buscar_receptores_fonte(m,id,e.instante,fonte,max_caixas,&sementes,None,false,
        |c|Ok(menor_quadrado(fonte,c).ok_or(ErroBuscaReceptor::Capacidade)?.max(cap.distancia2_exterior(c.min(),c.max()).map_err(|_|ErroBuscaReceptor::Capacidade)?)),
        |f,face|{
            let q=face.corpo;
            let(s,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).map_err(ErroBuscaReceptor::Forma)?;
            let mut partes=vec![];let mut inc=s==OcupacaoCandidata::Indeterminado;
            if s==OcupacaoCandidata::Dentro{partes.push(SuperficieUstr::Soma);}
            for(i,x)in ps{if x==OcupacaoCandidata::Dentro{partes.push(SuperficieUstr::Prolongamento(i));}else if x==OcupacaoCandidata::Indeterminado{inc=true;}}
            if partes.is_empty(){return Ok((None,inc));}
            let a=m.material_local(q).map_err(ErroBuscaReceptor::Indice)?;
            let b=m.material_local(face.exterior).map_err(ErroBuscaReceptor::Indice)?;
            if !b.certos.is_empty(){return Ok((None,false));}
            if !b.indeterminados.is_empty()||!a.unico().is_some_and(|a|a.unidade==id){return Ok((None,true));}
            let u=reg.material_historico_misto(face.exterior,e.instante).map_err(|_|ErroBuscaReceptor::Capacidade)?;
            if !u.certos.is_empty(){return Ok((None,false));}
            if !u.refinar.is_empty(){return Ok((None,true));}
            let fonte=reg.buscar_face_curva(m,e,face.exterior,max_fonte).map_err(|_|ErroBuscaReceptor::Capacidade)?;
            #[cfg(test)]
            if std::env::var_os("V21_DIAGNOSTICO_GEOMETRIA").is_some()&&max_caixas>=20000&&sementes.contains(&face){
                println!("S361 semente receptora Ustr={id} corpo={:?}, fonte={:?}, provada={} caixas={}",q,fonte.melhor,fonte.provada,fonte.caixas);
            }
            let Some(w)=fonte.melhor else{return Ok((None,!fonte.provada));};
            let pacote=PacotePlasticidade::novo(SinalPlasticidade::from(sp.sinal),e.incidencia.fonte,e.instante,e.incidencia.magnitude,w.face).map_err(ErroBuscaReceptor::Dispersao)?;
            let Some(recepcao)=pacote.propor_recepcao(face).map_err(ErroBuscaReceptor::Dispersao)?else{return Ok((None,!fonte.provada));};
            let mut melhor=None::<ReceptorPotencial>;
            for parte in partes{
                if let Ok(c)=certificar(f,q,parte){
                    let soma_em=recepcao.quantum_caracteristico.somar(c.atraso).ok_or(ErroBuscaReceptor::Capacidade)?;
                    let p=ReceptorPotencial{ustr:id,recepcao,caminho:c,soma_em,fonte_minima_provada:fonte.provada};
                    if melhor.is_none_or(|x|p.soma_em<x.soma_em){melhor=Some(p);}
                }else{inc=true;}
            }
            Ok((melhor,inc||!fonte.provada))
        })
}

/// S326: enumera TODAS as formas cujo material pode alcançar
/// a caixa de dispersão. Não usa região de influência como meio
/// de transporte e não escolhe a Ustr do contato como destino.
#[cfg(feature="certificacao-numerica")]
pub(super) fn receptores_curvos(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,sp:super::motor_candidato::SppCurvoPendente,max_caixas:u64,max_fonte:u64,sementes:&[(u64,Vec<FaceMaterial>)])->Result<Vec<(u64,BuscaReceptor)>,ErroBuscaReceptor>{
    let caixa=reg.caixa_face_curva(sp.encontro).map_err(|_|ErroBuscaReceptor::Capacidade)?.expandir(RAIO_OPERACIONAL_PM+1).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let mut ret=vec![];
    for (id,_) in m.formas_para_caixa(caixa.min(),caixa.max(),100000).map_err(ErroBuscaReceptor::Indice)?{
        let sementes=sementes.iter().find(|x|x.0==id).map_or(&[][..],|x|x.1.as_slice());
        let b=buscar_receptor_curvo(m,reg,sp,id,max_caixas,max_fonte,sementes)?;
        ret.push((id,b));
    }
    ret.sort_by_key(|x|x.0);Ok(ret)
}

/// S335/S337: o voxel extracelular compartilhado admite acesso
/// no quantum de liberação. Distância positiva exige caminho
/// temporal certificado pela matéria mista e horizonte alcançado;
/// jamais admitir base por uma previsão geométrica estática.
#[cfg(feature="certificacao-numerica")]
pub(super) fn confirmar_curvos_com_limites(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,sp:super::motor_candidato::SppCurvoPendente,agora:Instante,max_caixas:u64,max_fonte:u64,sementes:&[(u64,Vec<FaceMaterial>)])->Result<Option<Vec<RecepcaoInicialComLimite>>,ErroBuscaReceptor>{
    PesquisaCaptacaoCurva::pesquisar(m,reg,sp,max_caixas,max_fonte,sementes)?.confirmar(m,reg,agora)
}
/// S355: a pesquisa potencial depende da matéria HISTÓRICA
/// no quantum de liberação, que não é reescrita pelo crescimento.
/// Reusar a busca da mesma emissão e mesmos parâmetros dentro
/// da mesma malha fixa; acesso temporal sempre revalidado.
#[cfg(feature="certificacao-numerica")]
pub(super) struct PesquisaCaptacaoCurva{
    sp:super::motor_candidato::SppCurvoPendente,max_caixas:u64,max_fonte:u64,
    sementes:Vec<(u64,Vec<FaceMaterial>)>,buscas:Vec<(u64,BuscaReceptor)>,
}
#[cfg(feature="certificacao-numerica")]
impl PesquisaCaptacaoCurva{
    pub(super) fn pesquisar(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,sp:super::motor_candidato::SppCurvoPendente,max_caixas:u64,max_fonte:u64,sementes:&[(u64,Vec<FaceMaterial>)])->Result<Self,ErroBuscaReceptor>{
        let buscas=receptores_curvos(m,reg,sp,max_caixas,max_fonte,sementes)?;
        Ok(Self{sp,max_caixas,max_fonte,sementes:sementes.to_vec(),buscas})
    }
    pub(super) fn mesma(&self,sp:super::motor_candidato::SppCurvoPendente,max_caixas:u64,max_fonte:u64,sementes:&[(u64,Vec<FaceMaterial>)])->bool{
        self.sp==sp&&self.max_caixas==max_caixas&&self.max_fonte==max_fonte&&self.sementes.as_slice()==sementes
    }
    pub(super) fn confirmar(&self,m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,agora:Instante)->Result<Option<Vec<RecepcaoInicialComLimite>>,ErroBuscaReceptor>{
    use crate::adam::pcrt::{intervalo_causal::IntervaloInstante,disco_terminal::Exposicao,dispersao::SinalPlasticidade};
    let sp=self.sp;let e=sp.encontro;let mut ret=vec![];
    for &(id,b) in &self.buscas{
        let Some(w)=b.melhor else{if b.provada{continue;}else{return Ok(None);}};
        let rec=w.recepcao;let f=rec.pacote.face;
        if rec.quantum_caracteristico>agora{return Ok(None);}
        if rec.pacote.sinal!=SinalPlasticidade::from(sp.sinal)||rec.pacote.marca_fonte!=e.incidencia.fonte||rec.pacote.liberado!=e.instante||rec.pacote.magnitude!=e.incidencia.magnitude{return Err(ErroBuscaReceptor::Capacidade);}
        if reg.face_exposta_curva(m,e,f).map_err(|_|ErroBuscaReceptor::Capacidade)?!=Exposicao::Livre{return Ok(None);}
        let corpo=m.material_local(rec.receptor.corpo).map_err(ErroBuscaReceptor::Indice)?;
        let ext=m.material_local(rec.receptor.exterior).map_err(ErroBuscaReceptor::Indice)?;
        if !corpo.unico().is_some_and(|a|a.unidade==id)||!ext.certos.is_empty()||!ext.indeterminados.is_empty(){return Ok(None);}
        let u=reg.material_historico_misto(rec.receptor.exterior,rec.quantum_caracteristico).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        if !u.certos.is_empty()||!u.refinar.is_empty(){return Ok(None);}
        if rec.distancia2_pm==0{
            if rec.quantum_caracteristico!=e.instante||f.exterior!=rec.receptor.exterior{return Err(ErroBuscaReceptor::Capacidade);}
        }else{
            use super::acesso_extracelular_temporal::{certificar_temporal_misto,AcessoTemporal};
            match certificar_temporal_misto(m,reg,rec.pacote,rec.receptor,agora,100_000).map_err(|_|ErroBuscaReceptor::Capacidade)?{
                AcessoTemporal::DiretoCertificado{chegada,..} if chegada==rec.quantum_caracteristico=>{},
                _=>return Ok(None),
            }
        }
        let forma=m.snapshot().forma(id).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        let interno=certificar(&forma,rec.receptor.corpo,w.caminho.parte).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        if interno!=w.caminho||rec.quantum_caracteristico.somar(interno.atraso)!=Some(w.soma_em){return Err(ErroBuscaReceptor::Capacidade);}
        let lower=if b.provada{w.soma_em}else{b.menor_pendente.ok_or(ErroBuscaReceptor::Capacidade)?.min(w.soma_em)};
        let soma=IntervaloInstante::novo(lower,w.soma_em).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        ret.push(RecepcaoInicialComLimite{ustr:id,soma,testemunho:w});
    }
    Ok(Some(ret))
    }
}


/// S239: em cada uma das seis orientações de face do soma esférico,
/// duas coordenadas inteiras determinam a terceira: no raio axial,
/// o último voxel material é floor(sqrt(R²−x²−y²)).
/// Isso pesquisa TODA superfície do soma em 2D, sem varrer o volume.
pub fn buscar_superficie_soma(m:&MalhaRegionalIndexada,emissao:PacoteDiscoUpro,id:u64,upros:&[TrechoUpro],max_caixas:u64,max_fonte:u64,sementes:&[FaceMaterial])->Result<BuscaReceptor,ErroBuscaReceptor>{
    let f=m.snapshot().forma(id).map_err(|_|ErroBuscaReceptor::Capacidade)?;let soma=f.centro();
    let limite_global=limite_global_soma(emissao,soma)?;
    let fonte=emissao.disco.caixa_exterior().map_err(ErroBuscaReceptor::Disco)?;
    let busca=fonte.expandir(RAIO_OPERACIONAL_PM+1).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let r=i128::from(super::parametros::USTR_DIAMETRO_PM/2);let r2=(r*r) as u128;
    let lo=d(soma,busca.min());let hi=d(soma,busca.max());
    let mut melhor=None::<ReceptorPotencial>;let mut pendente=None::<Instante>;let mut caixas=0;
    for &face in sementes{
        let x=avaliar_face(m,emissao,&f,id,face.corpo,face,upros,max_fonte)?.0.filter(|x|matches!(x.caminho.parte,SuperficieUstr::Soma));
        if let Some(x)=x{if melhor.is_none_or(|a|x.soma_em<a.soma_em){melhor=Some(x);}}
    }
    let mut fila=BinaryHeap::new();
    let raiz_piso=|x:u128|{let q=raiz_inteira_teto(x);q-u128::from(q*q>x)};
    let eixo=|face:usize|face/2;let sg=|face:usize|if face%2==0{1i128}else{-1};
    let uv=|face:usize|{let k=eixo(face);[(k+1)%3,(k+2)%3]};
    let p_abs=|l:i128,h:i128|if l<=0&&h>=0{0}else{l.unsigned_abs().min(h.unsigned_abs())};
    let ponto=|face:usize,w:[i128;2]|->Option<Voxel>{
        let q0=w[0].unsigned_abs().pow(2)+w[1].unsigned_abs().pow(2);if q0>r2{return None;}
        let mut q=[0i128;3];let u=uv(face);q[u[0]]=w[0];q[u[1]]=w[1];q[eixo(face)]=sg(face)*raiz_piso(r2-q0) as i128;
        soma.deslocar(q[0] as i64,q[1] as i64,q[2] as i64)
    };
    let chave=|face:usize,l:[i128;2],h:[i128;2]|->Result<Option<(Instante,[i128;2])>,ErroBuscaReceptor>{
        if (0..2).any(|i|l[i]>h[i]){return Ok(None);}
        let smin=p_abs(l[0],h[0]).pow(2)+p_abs(l[1],h[1]).pow(2);
        if smin>r2{return Ok(None);}
        let smax=l[0].unsigned_abs().max(h[0].unsigned_abs()).pow(2)+l[1].unsigned_abs().max(h[1].unsigned_abs()).pow(2);
        let kmax=raiz_piso(r2-smin) as i128;let kmin=raiz_piso(r2.saturating_sub(smax)) as i128;
        let mut a=[0;3];let mut b=[0;3];let u=uv(face);
        a[u[0]]=l[0];a[u[1]]=l[1];b[u[0]]=h[0];b[u[1]]=h[1];
        let k=eixo(face);a[k]=(sg(face)*kmin).min(sg(face)*kmax);b[k]=(sg(face)*kmin).max(sg(face)*kmax);
        // Soma q + face exterior; caixa pode conter todos os
        // centros do recorte (mesmo coordenadas q dependentes).
        a[k]+=sg(face);b[k]+=sg(face);
        let p0=soma.deslocar(a[0] as i64,a[1] as i64,a[2] as i64).ok_or(ErroBuscaReceptor::Capacidade)?;
        let p1=soma.deslocar(b[0] as i64,b[1] as i64,b[2] as i64).ok_or(ErroBuscaReceptor::Capacidade)?;
        let cx=Caixa::nova(p0,p1).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        if exterior_todo_material(&f,p0,p1)?{return Ok(None);}
        let d2=menor_quadrado(fonte,cx).ok_or(ErroBuscaReceptor::Capacidade)?.max(limite_disco(emissao,cx)?);
        let Some(td)=atraso_caracteristico(d2).map_err(ErroBuscaReceptor::Dispersao)?else{return Ok(None);};
        let d0=(smin+(kmin as u128).pow(2)).max(r2.saturating_sub(2*kmax as u128));
        let tg=atraso_geometrico_quadrado(d0).map_err(ErroBuscaReceptor::Atraso)?;
        let t=emissao.liberado.somar(td).and_then(|t|t.somar(tg)).ok_or(ErroBuscaReceptor::Capacidade)?;
        let q=std::array::from_fn(|i|0i128.clamp(l[i],h[i]));
        Ok(Some((t.max(limite_global),q)))
    };
    for face in 0..6{
        let u=uv(face);let l=[lo[u[0]].max(-r),lo[u[1]].max(-r)];let h=[hi[u[0]].min(r),hi[u[1]].min(r)];
        if let Some((t,q))=chave(face,l,h)?{fila.push(Reverse((t,face,l,h,q)));}
    }
    while let Some(Reverse((t,face,l,h,q)))=fila.pop(){
        if melhor.is_some_and(|x|x.soma_em<=t){break;}
        if caixas>=max_caixas{pendente=Some(pendente.map_or(t,|x|x.min(t)));break;}caixas+=1;
        let mut inc=false;
        // S247: sementes já testemunham um limite superior. Nas
        // caixas internas, subdividir não precisa sondar uma face
        // arbitrária (por vezes repetida). Só avaliar a folha; o
        // limite inferior e a cobertura seguem idênticos.
        if l==h{if let Some(p)=ponto(face,q){
            let d=FACES[face];let ex=p.deslocar(d[0],d[1],d[2]).ok_or(ErroBuscaReceptor::Capacidade)?;
            let f0=FaceMaterial::nova(p,ex).map_err(ErroBuscaReceptor::Dispersao)?;
            let(x,i)=avaliar_face(m,emissao,&f,id,p,f0,upros,max_fonte)?;inc=i;
            if let Some(x)=x{
                if melhor.is_none_or(|a|x.soma_em<a.soma_em){melhor=Some(x);}
                if x.soma_em==t{continue;}
            }
        }
        }
        if l==h{if inc{pendente=Some(pendente.map_or(t,|x|x.min(t)));}continue;}
        let k=if h[0]-l[0]>=h[1]-l[1]{0}else{1};let mid=l[k]+(h[k]-l[k])/2;
        let(mut he,mut ld)=(h,l);he[k]=mid;ld[k]=mid+1;
        for(l,h)in [(l,he),(ld,h)]{if let Some((t,q))=chave(face,l,h)?{if melhor.is_none_or(|x|t<x.soma_em){fila.push(Reverse((t,face,l,h,q)));}}}
    }
    Ok(BuscaReceptor{melhor,provada:pendente.is_none_or(|x|melhor.is_some_and(|m|m.soma_em<=x)),caixas,menor_pendente:pendente})
}

/// S246: resultado para CADA Ustr possivelmente alcançável no raio
/// (não escolher uma única mediadora). A matéria de Upro deriva do
/// prefixo efetivo no quantum de liberação; nenhuma geometria de
/// futuro é instalada como obstáculo. O:Sdom ainda não contém Uint.
/// O limite inferior estático permanece otimista se surgirem novos
/// obstáculos. O melhor testemunho só é efetivo após S235 no tempo.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CaptacaoRegionalPendente{
    pub ustr:u64,pub inferior:Instante,pub busca:BuscaReceptor
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCaptacaoRegional{Busca(ErroBuscaReceptor),Ativos(super::upro_avancos_ativos::ErroAtivos),Capacidade}
impl From<ErroBuscaReceptor> for ErroCaptacaoRegional{
    fn from(e:ErroBuscaReceptor)->Self{Self::Busca(e)}
}
pub fn captacoes_emissao_real(m:&MalhaRegionalIndexada,mapa:&super::upro_avancos_ativos::MapaAvancosCandidato,
    emissao:PacoteDiscoUpro,upro:u64,max_caixas:u64,max_fonte:u64)->Result<Vec<CaptacaoRegionalPendente>,ErroCaptacaoRegional>{
    captacoes_emissao_real_completa(m,mapa,emissao,upro,max_caixas,max_fonte,None)
}
/// S255: refinar a busca da emissão REAL com material histórico
/// efetivo, não a geometria reconstruída da bancada S237. O modo
/// completo só pode declarar o mínimo potencial da Ustr inteira
/// depois de integrar as provas de soma e prolongamentos; o passo
/// temporal continua obrigatório antes da entrega física.
pub fn captacoes_emissao_real_completa(m:&MalhaRegionalIndexada,mapa:&super::upro_avancos_ativos::MapaAvancosCandidato,
    emissao:PacoteDiscoUpro,upro:u64,max_caixas:u64,max_fonte:u64,refino:Option<(u64,u64)>)->Result<Vec<CaptacaoRegionalPendente>,ErroCaptacaoRegional>{
    let cx=emissao.disco.caixa_exterior().map_err(ErroBuscaReceptor::Disco)?
        .expandir(RAIO_OPERACIONAL_PM+2).map_err(|_|ErroCaptacaoRegional::Capacidade)?;
    let mat=mapa.segmentos_historicos_em_caixa(cx,emissao.liberado).map_err(ErroCaptacaoRegional::Ativos)?;
    let trechos=mat.iter().map(|s|s.trecho).collect::<Vec<_>>();
    let r=raiz_inteira_teto(emissao.disco.raio2_pm2).checked_add(RAIO_OPERACIONAL_PM+2).ok_or(ErroCaptacaoRegional::Capacidade)?;
    let mut out=vec![];
    for (id,centro) in m.centros_para_esfera(emissao.disco.centro,i64::try_from(r).map_err(|_|ErroCaptacaoRegional::Capacidade)?).map_err(ErroBuscaReceptor::Indice)?{
        let f=m.snapshot().forma(id).map_err(|_|ErroCaptacaoRegional::Capacidade)?;
        let seed=sementes_radiais(m,emissao,&f,&trechos,max_fonte)?;
        let mut busca=if let Some((bs,bp))=refino{
            let soma=buscar_superficie_soma(m,emissao,id,&trechos,bs,max_fonte,&seed)?;
            if soma.provada&&soma.melhor.is_some_and(|x|matches!(x.caminho.parte,SuperficieUstr::Soma)){
                verificar_prolongamentos(m,emissao,id,&trechos,bp,max_fonte,soma)?
            }else{
                // Se somente o soma não teve prova, sua busca não
                // autoriza uma decisão sobre a superfície completa.
                buscar_soma(m,emissao,id,&trechos,max_caixas,max_fonte,&seed)?
            }
        }else{buscar_soma(m,emissao,id,&trechos,max_caixas,max_fonte,&seed)?};
        let inferior=limite_global_soma(emissao,centro)?;
        if let Some(x)=busca.melhor{
            // Exposição e corpo emissor da própria Upro são condições
            // materiais, não basta coordenada no disco geométrico.
            let face=x.recepcao.pacote.face;
            let a=mapa.material_historico(face.corpo,emissao.liberado).map_err(ErroCaptacaoRegional::Ativos)?;
            let b=mapa.material_historico(face.exterior,emissao.liberado).map_err(ErroCaptacaoRegional::Ativos)?;
            if !a.iter().any(|s|s.upro==upro)||!b.is_empty(){
                busca.melhor=None;busca.provada=false;busca.menor_pendente=Some(inferior);
            }
        }
        out.push(CaptacaoRegionalPendente{ustr:id,inferior,busca});
    }
    Ok(out)
}


/// S257: prova da emissão completa somente no contrato de malha
/// inicial fixa, sem Uint. A pesquisa mantém as suas evidências
/// privadas; o chamador não cria um certificado por coordenadas.
pub(super) struct PesquisaCaptacaoInicial{emissao:PacoteDiscoUpro,upro:u64,buscas:Vec<CaptacaoRegionalPendente>}
pub(super) struct CaptacaoInicialCertificada{emissao:PacoteDiscoUpro,upro:u64,recepcoes:Vec<ReceptorPotencial>}
impl CaptacaoInicialCertificada{
    pub(super) fn emissao(&self)->PacoteDiscoUpro{self.emissao}
    pub(super) fn upro(&self)->u64{self.upro}
    pub(super) fn recepcoes(&self)->&[ReceptorPotencial]{&self.recepcoes}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCertificarCaptacao{Busca(ErroCaptacaoRegional),Acesso(super::acesso_extracelular_temporal::ErroAcessoTemporal),Inconsistente}
/// S273: o primeiro instante físico da estação existe exatamente,
/// mas sua determinação pode permanecer em intervalo comprovado.
/// O limite superior é um caminho TEMPORAL real, não um candidato
/// geométrico. O limite inferior inclui toda superfície candidata.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct RecepcaoInicialComLimite{
    pub ustr:u64,pub soma:crate::adam::pcrt::intervalo_causal::IntervaloInstante,
    pub testemunho:ReceptorPotencial,
}
pub(super) struct CaptacaoInicialComLimites{
    pub emissao:PacoteDiscoUpro,pub upro:u64,pub recepcoes:Vec<RecepcaoInicialComLimite>
}
impl PesquisaCaptacaoInicial{
    pub(super) fn pesquisar(m:&MalhaRegionalIndexada,mapa:&super::upro_avancos_ativos::MapaAvancosCandidato,
        emissao:PacoteDiscoUpro,upro:u64,refino:(u64,u64))->Result<Self,ErroCertificarCaptacao>{
        let buscas=captacoes_emissao_real_completa(m,mapa,emissao,upro,5000,100000,Some(refino)).map_err(ErroCertificarCaptacao::Busca)?;
        Ok(Self{emissao,upro,buscas})
    }
    /// Pesquisa curta com prova de cobertura de candidatos. Nenhum
    /// candidato incerto fica omitido; confirmar_limites poderá
    /// exigir refino antes de produzir o conjunto de estações.
    pub(super) fn pesquisar_limites(m:&MalhaRegionalIndexada,mapa:&super::upro_avancos_ativos::MapaAvancosCandidato,
        emissao:PacoteDiscoUpro,upro:u64)->Result<Self,ErroCertificarCaptacao>{
        Self::pesquisar_orcamento(m,mapa,emissao,upro,5000)
    }
    pub(super) fn pesquisar_orcamento(m:&MalhaRegionalIndexada,mapa:&super::upro_avancos_ativos::MapaAvancosCandidato,
        emissao:PacoteDiscoUpro,upro:u64,max_caixas:u64)->Result<Self,ErroCertificarCaptacao>{
        let buscas=captacoes_emissao_real(m,mapa,emissao,upro,max_caixas,100000).map_err(ErroCertificarCaptacao::Busca)?;
        Ok(Self{emissao,upro,buscas})
    }
    pub(super) fn confirmar_limites(&self,m:&MalhaRegionalIndexada,mapa:&super::upro_avancos_ativos::MapaAvancosCandidato,agora:Instante)
        ->Result<Option<CaptacaoInicialComLimites>,ErroCertificarCaptacao>{
        use super::acesso_extracelular_temporal::{certificar_temporal,AcessoTemporal};
        use crate::adam::pcrt::intervalo_causal::IntervaloInstante;
        let mut recepcoes=vec![];
        for c in &self.buscas{
            let Some(w)=c.busca.melhor else{
                if c.busca.provada{continue;}else{return Ok(None);}
            };
            if w.recepcao.quantum_caracteristico>agora{return Ok(None);}
            let r=certificar_temporal(m,mapa,w.recepcao.pacote,w.recepcao.receptor,agora,100000).map_err(ErroCertificarCaptacao::Acesso)?;
            let AcessoTemporal::DiretoCertificado{chegada,..}=r else{return Ok(None);};
            if chegada!=w.recepcao.quantum_caracteristico||chegada.somar(w.caminho.atraso)!=Some(w.soma_em){return Err(ErroCertificarCaptacao::Inconsistente);}
            let lower=if c.busca.provada{w.soma_em}else{c.inferior};
            let soma=IntervaloInstante::novo(lower,w.soma_em).map_err(|_|ErroCertificarCaptacao::Inconsistente)?;
            recepcoes.push(RecepcaoInicialComLimite{ustr:c.ustr,soma,testemunho:w});
        }
        Ok(Some(CaptacaoInicialComLimites{emissao:self.emissao,upro:self.upro,recepcoes}))
    }
    /// S352: candidatos estáticos antigos formam limite
    /// otimista; o caminho vencedor e a face da fonte devem
    /// permanecer fisicamente expostos no histórico MISTO.
    #[cfg(feature="certificacao-numerica")]
    pub(super) fn confirmar_limites_misto(&self,m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,agora:Instante)
        ->Result<Option<CaptacaoInicialComLimites>,ErroCertificarCaptacao>{
        use super::acesso_extracelular_temporal::{certificar_temporal_misto,AcessoTemporal};
        use crate::adam::pcrt::intervalo_causal::IntervaloInstante;
        let mut recepcoes=vec![];
        for c in &self.buscas{
            let Some(w)=c.busca.melhor else{if c.busca.provada{continue;}else{return Ok(None);}};
            if w.recepcao.quantum_caracteristico>agora{return Ok(None);}
            let face=w.recepcao.pacote.face;
            let a=reg.material_historico_misto(face.corpo,self.emissao.liberado).map_err(|_|ErroCertificarCaptacao::Inconsistente)?;
            let b=reg.material_historico_misto(face.exterior,self.emissao.liberado).map_err(|_|ErroCertificarCaptacao::Inconsistente)?;
            if !a.certos.iter().any(|x|x.upro==self.upro)||!a.refinar.is_empty()||!b.certos.is_empty()||!b.refinar.is_empty(){return Ok(None);}
            let r=certificar_temporal_misto(m,reg,w.recepcao.pacote,w.recepcao.receptor,agora,100000).map_err(ErroCertificarCaptacao::Acesso)?;
            let AcessoTemporal::DiretoCertificado{chegada,..}=r else{return Ok(None);};
            if chegada!=w.recepcao.quantum_caracteristico||chegada.somar(w.caminho.atraso)!=Some(w.soma_em){return Err(ErroCertificarCaptacao::Inconsistente);}
            // Toda caixa ainda não excluída tem limite inferior certificado.
            // Uma busca incompleta pode estreitar o intervalo sem eleger
            // um receptor; o testemunho temporal acima continua obrigatório.
            let lower=if c.busca.provada{w.soma_em}else{c.inferior.max(c.busca.menor_pendente.unwrap_or(c.inferior).min(w.soma_em))};
            let soma=IntervaloInstante::novo(lower,w.soma_em).map_err(|_|ErroCertificarCaptacao::Inconsistente)?;
            recepcoes.push(RecepcaoInicialComLimite{ustr:c.ustr,soma,testemunho:w});
        }
        Ok(Some(CaptacaoInicialComLimites{emissao:self.emissao,upro:self.upro,recepcoes}))
    }
    pub(super) fn identidade(&self)->(PacoteDiscoUpro,u64){(self.emissao,self.upro)}
    /// Limite inferior de qualquer efeito de estação. A pesquisa
    /// potencial estática é otimista frente à matéria crescente;
    /// ausência estática integral pode descartar um receptor. Não
    /// exige trajetória testemunhada para provar só "não antes de".
    pub(super) fn limite_efeito(&self)->Option<Instante>{
        let mut minimo=None;
        for b in &self.buscas{
            let v=if b.busca.provada{
                if let Some(w)=b.busca.melhor{w.soma_em}else{continue;}
            }else{
                let c=match(b.busca.menor_pendente,b.busca.melhor){
                    (Some(a),Some(w))=>a.min(w.soma_em),(Some(a),None)=>a,_=>b.inferior
                };
                b.inferior.max(c)
            };
            minimo=Some(minimo.map_or(v,|a:Instante|a.min(v)));
        }minimo
    }
    pub(super) fn buscas(&self)->&[CaptacaoRegionalPendente]{&self.buscas}
    /// A mesma malha material fixa e o mesmo histórico monotônico.
    /// Se alguma possibilidade anterior não foi excluída ou a
    /// trajetória real ainda não foi certificada, não há certificado.
    pub(super) fn confirmar(&self,m:&MalhaRegionalIndexada,mapa:&super::upro_avancos_ativos::MapaAvancosCandidato,agora:Instante)
        ->Result<Option<CaptacaoInicialCertificada>,ErroCertificarCaptacao>{
        use super::acesso_extracelular_temporal::{certificar_temporal,AcessoTemporal};
        let mut recepcoes=vec![];
        for c in &self.buscas{
            if !c.busca.provada{return Ok(None);}
            let Some(x)=c.busca.melhor else{continue;};
            if x.recepcao.quantum_caracteristico>agora{return Ok(None);}
            let r=certificar_temporal(m,mapa,x.recepcao.pacote,x.recepcao.receptor,agora,100000).map_err(ErroCertificarCaptacao::Acesso)?;
            let AcessoTemporal::DiretoCertificado{chegada,..}=r else{return Ok(None);};
            if chegada!=x.recepcao.quantum_caracteristico||chegada.somar(x.caminho.atraso)!=Some(x.soma_em){return Err(ErroCertificarCaptacao::Inconsistente);}
            recepcoes.push(x);
        }
        Ok(Some(CaptacaoInicialCertificada{emissao:self.emissao,upro:self.upro,recepcoes}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::adam::{pcrt::{disco_terminal::DiscoTerminal,dispersao::SinalPlasticidade},sdom::ustr_encaminhamento::Ida,transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas,
        upro_avanco_tempo::DirecaoLocal,upro_geometria::Espessura,ustr_superficie_ril::testemunhos_superficies};
    #[test]
    fn s243_bound_monotono_conservador(){
        let mut casos=0;
        for r0 in [3_999_999u128,4_000_000,7_000_000]{
            for i in 0..257u128{
                let r=r0+i*17_123;
                for j in 0..29u128{
                    let d=j*71_123;
                    if d>RAIO_OPERACIONAL_PM{continue;}
                    let a=atraso_geometrico_quadrado(r*r).unwrap().femtossegundos()+atraso_caracteristico(d*d).unwrap().unwrap().femtossegundos();
                    for d0 in [r+d+1,(r+d+1).saturating_sub(779)]{
                        assert!(limite_triangulo(d0,r0).unwrap().femtossegundos()<=a);
                        casos+=1;
                    }
                }
            }
        }
        println!("S243 {casos} atrasos compatíveis confrontados com limite conjunto, sem eleger receptor");
    }
    #[test]
    fn s237_receptor_real_observado_do_disco_s234(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let m=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let sa=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        // Reproduzir exatamente o evento gerado pelo motor S234;
        // aqui só geometria/exposição estática, sem declarar recepção.
        let lado=UtrdAuditiva::Esquerda;let o=OrigemTransdutiva{utrd:lado,faixa:7,ponto:0};
        let a=aproximacao(&c,&sa,o).unwrap();let p=Voxel::novo(-5577207194,6436010349,-67280366);
        let tubo=TrechoUpro::novo(a.saida,p,Espessura::inicial()).unwrap();
        let disco=PacoteDiscoUpro::novo(SinalPlasticidade::Propagacao(Ida{upro:1494,ramo:0,emissao:12}),Instante::de_femtossegundos(28800165634313302983),Instante::de_femtossegundos(28800270798711233672),1,
            DiscoTerminal{centro:p,normal:DirecaoLocal::nova([0,-1,0]).unwrap(),raio2_pm2:160000000000}).unwrap();
        let f=FaceMaterial::nova(p,p.deslocar(0,-1,0).unwrap()).unwrap();let seed=disco.testemunho_de_face(f).unwrap();
        let antigos=testemunhos_superficies(&m,lado,seed).unwrap();let mut ns=0;let(mut candidatos,mut provadas,mut pendentes)=(0,0,0);
        for (id,_) in m.centros_para_esfera(p,RAIO_OPERACIONAL_PM as i64+400_002).unwrap(){
            let mut seed=antigos.testemunhos.iter().filter(|x|x.ustr==id).map(|x|x.recepcao.receptor).collect::<Vec<_>>();
            // S236 já guardou estes três testemunhos da mesma
            // emissão real; usar todos como limites superiores,
            // não como eleição do primeiro receptor.
            if id==234232{
                for (corpo,exterior) in [
                    (Voxel::novo(-5576429116,6436117711,-66929425),Voxel::novo(-5576429117,6436117711,-66929425)),
                    (Voxel::novo(-5577187765,6436405574,-65985893),Voxel::novo(-5577187765,6436405574,-65985894)),
                    (Voxel::novo(-5575782334,6434855117,-67509483),Voxel::novo(-5575782335,6434855117,-67509483)),
                ]{let f=FaceMaterial::nova(corpo,exterior).unwrap();if !seed.contains(&f){seed.push(f);}}
            }
            if std::env::var_os("V21_SEMENTES_RADIAIS").is_some(){
                let novas=sementes_radiais(&m,disco,&m.snapshot().forma(id).unwrap(),&[tubo],100000).unwrap();
                println!("S245 Ustr={} {} sementes radiais, ainda sem eleger mínimo",id,novas.len());
                seed.extend(novas);
            }
            let mut soma_exata=None;
            if std::env::var_os("V21_BUSCA_SOMA_2D").is_some(){
                let limite=std::env::var("V21_BUDGET_SUPERFICIE").ok().and_then(|v|v.parse::<u64>().ok()).unwrap_or(100000);
                let s=buscar_superficie_soma(&m,disco,id,&[tubo],limite,100000,&seed).unwrap();
                println!("S239 Ustr={} busca_soma_2D melhor={:?} provada={} caixas={} pendente={:?}",id,s.melhor.map(|x|x.soma_em.femtossegundos()),s.provada,s.caixas,s.menor_pendente);
                if let Some(x)=s.melhor{seed.push(x.recepcao.receptor);if s.provada&&matches!(x.caminho.parte,SuperficieUstr::Soma){soma_exata=Some(s);}}
            }
            let r=if std::env::var_os("V21_PROVAR_PROLONGAMENTOS").is_some(){
                if let Some(soma)=soma_exata{
                    let r=verificar_prolongamentos(&m,disco,id,&[tubo],5_000_000,100000,soma).unwrap();
                    println!("S254 Ustr={} superfície integral? {} caixas={} instante={:?} pendente={:?}",id,r.provada,r.caixas,r.melhor.map(|x|x.soma_em.femtossegundos()),r.menor_pendente);
                    r
                }else{buscar_soma(&m,disco,id,&[tubo],5000,100000,&seed).unwrap()}
            }else{buscar_soma(&m,disco,id,&[tubo],5000,100000,&seed).unwrap()};ns+=1;
            let limite=limite_global_soma(disco,m.snapshot().forma(id).unwrap().centro()).unwrap();
            println!("S243 Ustr={} limite_global_fs={}",id,limite.femtossegundos());
            if let Some(x)=r.melhor{assert!(limite<=x.soma_em);}
            if let Some(x)=r.melhor{candidatos+=1;println!("S237 Ustr={} soma_potencial_fs={} receptor={:?} fonte_minima={} mínimo_global_provado={} caixas={} limite_pendente={:?}",id,x.soma_em.femtossegundos(),x.recepcao.receptor,x.fonte_minima_provada,r.provada,r.caixas,r.menor_pendente);}
            if r.provada{provadas+=1;}else{pendentes+=1;}
        }
        println!("S237 Ustrs_consultadas={} candidatos={} provas={} pendencias={} (geometria estática, não recepção efetiva)",ns,candidatos,provadas,pendentes);
    }
}

#[cfg(feature="certificacao-numerica")]
impl PesquisaCaptacaoCurva{
    /// A pesquisa pendente guarda APENAS testemunhos e fronteiras,
    /// não uma recepção efetiva. O checkpoint conserva também as
    /// alternativas não provadas e o orçamento original.
    pub(super) fn partes_checkpoint(&self)->(super::motor_candidato::SppCurvoPendente,u64,u64,&[(u64,Vec<FaceMaterial>)],&[(u64,BuscaReceptor)]){
        (self.sp,self.max_caixas,self.max_fonte,&self.sementes,&self.buscas)
    }
    pub(super) fn de_checkpoint(sp:super::motor_candidato::SppCurvoPendente,max_caixas:u64,max_fonte:u64,semente:Vec<(u64,Vec<FaceMaterial>)>,buscas:Vec<(u64,BuscaReceptor)>)->Self{
        Self{sp,max_caixas,max_fonte,sementes:semente,buscas}
    }
}
