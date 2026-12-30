//! S188: guarda de avanço local da Upro na malha regional.
//! Um trecho só é livre quanto às Ustrs se a cápsula inteira estiver
//! separada de seus corpos e envelopes de prolongamentos. Quando o
//! envelope toca, não confundir com colisão: procurar testemunho de
//! centro de voxel real, senão indeterminado. Outros tipos de matéria
//! ainda não estão incluídos aqui.
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva,medidas::DistanciaEntreVoxels};
use super::{malha_snapshot_indice::{FonteMaterialUstr,ErroFonteMaterial},malha_inicial_ril::{MalhaInicialCandidata,ErroMalha},ustr_morfologia::{Extremidade,ErroForma},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::{OcupacaoCandidata,caixa_fora_frusto,caixa_fora_soma},upro_geometria::{TrechoUpro,Espessura,ErroUproGeom},
    separacao_upro::{separar,EnvelopeSegmento,SeparacaoMaterial},
    parametros::{UPRO_DIAMETRO_INICIAL_PM,USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_BASE_DIAM_PM}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuardaTrecho{LivreQuantoUstr,ColisaoCertificada{ustr:u64,voxel:Voxel},Indeterminado{ustr:u64}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroGuarda{Material(ErroFonteMaterial),Malha(ErroMalha),Forma(ErroForma),Geometria(ErroUproGeom),Capacidade,Passo}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a.into_iter().zip(b).map(|(a,b)|a*b).sum()}
fn soma_separado(a:Voxel,b:Voxel,c:Voxel,raio:i128)->bool{
    let n=delta(a,b);let w=delta(a,c);let nn=dot(n,n);let h=dot(w,n);
    if h<=0{dot(w,w)>raio*raio}
    else if h>=nn{let w=delta(b,c);dot(w,w)>raio*raio}
    else{dot(w,w)*nn-h*h>raio*raio*nn}
}
fn dobro(v:Voxel)->Result<Voxel,ErroGuarda>{
    Ok(Voxel::novo(v.x.checked_mul(2).ok_or(ErroGuarda::Capacidade)?,v.y.checked_mul(2).ok_or(ErroGuarda::Capacidade)?,v.z.checked_mul(2).ok_or(ErroGuarda::Capacidade)?))
}
/// S268: envelopes conservadores de oito trechos para o frusto,
/// em coordenadas DOBRADAS (como S154). A seção diminui da base
/// ao disco terminal. Usar a menor redução garantida pela norma
/// inferior do eixo e pela maior posição possível da base (R).
/// Os endpoints racionais são arredondados para baixo por eixo:
/// acrescentar 2pm dobrados cobre erro euclidiano menor que sqrt(3).
/// Não substituir a geometria: só prova separação se TODAS cápsulas
/// forem separadas; contato continua exigindo prova material.
pub(crate) fn subenvelopes_frusto(a:Voxel,b:Voxel)->Option<Vec<EnvelopeSegmento>>{
    let n=delta(a,b);let nn=u128::try_from(dot(n,n)).ok()?;if nn==0{return None;}
    let teto=crate::medidas::raiz_inteira_teto(nn);let len=teto-u128::from(teto*teto>nn);
    let base2=USTR_PROTUBERANCIA_BASE_DIAM_PM as u128;
    let ponta2=super::parametros::USTR_PROTUBERANCIA_PONTA_DIAM_PM as u128;
    let ax_base=USTR_DIAMETRO_PM as u128; // 2*raio do soma, limite superior da base axial
    let ponto=|j:i128|->Option<Voxel>{
        a.deslocar(i64::try_from((n[0]*j).div_euclid(8)).ok()?,i64::try_from((n[1]*j).div_euclid(8)).ok()?,i64::try_from((n[2]*j).div_euclid(8)).ok()?)
    };
    let mut out=vec![];
    for j in 0..8u128{
        let red=if len>ax_base{
            let num=(j*len).saturating_sub(8*ax_base);
            (base2-ponta2).checked_mul(num)?/(8*(len-ax_base))
        }else{0};
        let r=base2.checked_sub(red)?.checked_add(2)?;
        let inicio=ponto(j as i128)?;let fim=ponto(j as i128+1)?;
        if inicio==fim{return None;}
        out.push(EnvelopeSegmento{inicio,fim,raio2_pm2:r*r});
    }
    Some(out)
}
pub fn guardar_passo(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,a:Voxel,b:Voxel)->Result<GuardaTrecho,ErroGuarda>{
    guardar_passo_com_envelope(m,lado,a,b,false)
}
fn guardar_passo_com_envelope(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,a:Voxel,b:Voxel,usar_sub:bool)->Result<GuardaTrecho,ErroGuarda>{
    let d=DistanciaEntreVoxels::medir(a,b).ok_or(ErroGuarda::Capacidade)?.quadrado_pm2();
    if d==0||d>2_000_000u128.pow(2){return Err(ErroGuarda::Passo);}
    let meio=Voxel::novo(i64::try_from((i128::from(a.x)+i128::from(b.x))/2).map_err(|_|ErroGuarda::Capacidade)?,
        i64::try_from((i128::from(a.y)+i128::from(b.y))/2).map_err(|_|ErroGuarda::Capacidade)?,
        i64::try_from((i128::from(a.z)+i128::from(b.z))/2).map_err(|_|ErroGuarda::Capacidade)?);
    let ru=UPRO_DIAMETRO_INICIAL_PM/2;
    // Distância da linha ao meio <=1µm, erro de centro <2pm.
    let cs=m.formas_relevantes(lado,meio,ru+1_000_002).map_err(ErroGuarda::Material)?;
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroGuarda::Geometria)?;
    let a2=dobro(a)?;let b2=dobro(b)?;
    let seg=EnvelopeSegmento{inicio:a2,fim:b2,raio2_pm2:(2*ru as u128).pow(2)};
    let mut pendente=None;
    for (id,f) in cs{
        let c=f.centro();
        let mut inc=!soma_separado(a,b,c,i128::from(ru+USTR_DIAMETRO_PM/2));
        let c2=dobro(c)?;
        for p in f.prolongamentos(){
            let z=match p.extremidade{Extremidade::Livre{ponta}=>dobro(ponta)?,Extremidade::ContatoCandidato{vizinho}=>c.deslocar(vizinho.x,vizinho.y,vizinho.z).ok_or(ErroGuarda::Capacidade)?};
            let env=EnvelopeSegmento{inicio:c2,fim:z,raio2_pm2:(USTR_PROTUBERANCIA_BASE_DIAM_PM as u128).pow(2)};
            let separado=matches!(separar(seg,env),SeparacaoMaterial::SeparadaPorCaixas|SeparacaoMaterial::SeparadaPorCapsulas);
            if !separado{
                // S272: cada subenvelope contém sua seção inteira.
                // Só a separação de TODOS os subenvelopes permite
                // dispensar a busca de matéria desse prolongamento.
                let sub=usar_sub&&subenvelopes_frusto(c2,z).is_some_and(|es|es.into_iter().all(|e|matches!(separar(seg,e),SeparacaoMaterial::SeparadaPorCaixas|SeparacaoMaterial::SeparadaPorCapsulas)));
                if !sub{inc=true;}
            }
        }
        if !inc{continue;}
        // Testemunho suficiente: pontos reais do eixo e vizinhos
        // imediatos. Falhar em achá-lo NÃO é prova de liberdade.
        for p in [a,meio,b]{for x in -1..=1{for y in -1..=1{for z in -1..=1{
            let q=p.deslocar(x,y,z).ok_or(ErroGuarda::Capacidade)?;
            if !tubo.contem(q).map_err(ErroGuarda::Geometria)?{continue;}
            let(soma,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
            if soma==OcupacaoCandidata::Dentro||ps.iter().any(|(_,o)|*o==OcupacaoCandidata::Dentro){
                return Ok(GuardaTrecho::ColisaoCertificada{ustr:id,voxel:q});
            }
        }}}}if pendente.is_none(){pendente=Some(id);}
    }
    Ok(match pendente{Some(ustr)=>GuardaTrecho::Indeterminado{ustr},None=>GuardaTrecho::LivreQuantoUstr})
}

/// S195: só refinar o que a cápsula ampla não decidiu. A caixa é
/// sobre centros inteiros da matéria do cilindro real, não o seu
/// envelope. A partição em duas caixas cobre cada voxel exatamente.
/// O orçamento é COMPUTACIONAL: esgotá-lo devolve indeterminado,
/// nunca modifica a física ou autoriza ocupação.
pub fn guardar_passo_refinado(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,a:Voxel,b:Voxel,max_caixas:u64)->Result<(GuardaTrecho,u64),ErroGuarda>{
    let inicial=guardar_passo(m,lado,a,b)?;
    if !matches!(inicial,GuardaTrecho::Indeterminado{..}){return Ok((inicial,0));}
    let ru=UPRO_DIAMETRO_INICIAL_PM/2;
    let medio=|a:i64,b:i64|((i128::from(a)+i128::from(b))/2) as i64;
    let meio=Voxel::novo(medio(a.x,b.x),medio(a.y,b.y),medio(a.z,b.z));
    let cs=m.formas_relevantes(lado,meio,ru+1_000_002).map_err(ErroGuarda::Material)?;
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroGuarda::Geometria)?;
    let cx=tubo.caixa_material().map_err(ErroGuarda::Geometria)?;let(lo,hi)=(cx.min(),cx.max());
    let (mut caixas,mut pendente)=(0,None);
    for (id,f) in cs{let c=f.centro();
        let ns=f.prolongamentos().iter().map(|p|match p.extremidade{
            Extremidade::Livre{ponta}=>delta(c,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)
        }).collect::<Vec<_>>();
        let mut pilha=vec![(lo,hi)];
        while let Some((l,h))=pilha.pop(){
            if caixas>=max_caixas{return Ok((GuardaTrecho::Indeterminado{ustr:id},caixas));}caixas+=1;
            if tubo.caixa_fora(l,h){continue;}
            if (caixa_fora_soma(c,l,h)||tubo.plano_sem_esfera(c,USTR_DIAMETRO_PM/2,l,h))&&ns.iter().all(|&n|caixa_fora_frusto(c,n,l,h)){continue;}
            let l0=[l.x,l.y,l.z];let h0=[h.x,h.y,h.z];
            let d=std::array::from_fn::<_,3,_>(|i|h0[i].abs_diff(l0[i]));
            let p0=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(l0[i])+i128::from(d[i]/2)).unwrap());
            let q=Voxel::novo(p0[0],p0[1],p0[2]);
            if tubo.contem(q).map_err(ErroGuarda::Geometria)?{
                let (soma,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
                if soma==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro){
                    return Ok((GuardaTrecho::ColisaoCertificada{ustr:id,voxel:q},caixas));
                }
                if l==h&&(soma==OcupacaoCandidata::Indeterminado||ps.iter().any(|x|x.1==OcupacaoCandidata::Indeterminado)){
                    pendente=Some(id);
                }
            }
            if l==h{continue;}
            let k=(0..3).max_by_key(|&i|d[i]).unwrap();
            let mut h1=h0;h1[k]=p0[k];let mut l2=l0;l2[k]=p0[k]+1;
            let v=|x:[i64;3]|Voxel::novo(x[0],x[1],x[2]);
            pilha.push((v(l2),h));pilha.push((l,v(h1)));
        }
    }
    Ok((match pendente{Some(ustr)=>GuardaTrecho::Indeterminado{ustr},None=>GuardaTrecho::LivreQuantoUstr},caixas))
}

/// S260: para um passo primitivo (componentes -1..1), a projeção
/// axial de todo centro permitido está entre 0 e |n|². A camada
/// é descrita por duas coordenadas inteiras; a terceira tem
/// no máximo QUATRO valores. Não reduzir o raio ou mover vértice.
fn caixa_primitiva_2d(n:[i128;3],lim_l:[i128;3],lim_h:[i128;3],l:[i128;2],h:[i128;2])->Option<([i128;3],[i128;3])>{
    let k=(0..3).find(|&k|n[k]!=0)?;let u=[(k+1)%3,(k+2)%3];let sg=n[k];
    let nn=n.into_iter().map(|x|x*x).sum::<i128>();let(mut r0,mut r1)=(0,0);
    for j in 0..2{let a=n[u[j]]*l[j];let b=n[u[j]]*h[j];r0+=a.min(b);r1+=a.max(b);}
    let z0=(-r1).max((sg*lim_l[k]).min(sg*lim_h[k]));let z1=(nn-r0).min((sg*lim_l[k]).max(sg*lim_h[k]));
    if z0>z1{return None;}
    let mut lo=[0;3];let mut hi=[0;3];
    for j in 0..2{lo[u[j]]=l[j];hi[u[j]]=h[j];}
    lo[k]=(sg*z0).min(sg*z1);hi[k]=(sg*z0).max(sg*z1);
    Some((lo,hi))
}
/// Prova independente de permissão no próximo centro, restrita a
/// passo primitivo. Mesmo cilindro e mesma geometria de Ustr.
/// Orçamento é só de pesquisa; indeterminação nunca concede passo.
/// O testemunho de colisão pode diferir do da busca 3D: ainda NÃO
/// usar esta rotina para escolher o tamanho de um bloco de contorno.
pub fn guardar_passo_primitivo_2d(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,a:Voxel,b:Voxel,max_caixas:u64)->Result<(GuardaTrecho,u64),ErroGuarda>{
    let n=delta(a,b);if n==[0;3]||n.iter().any(|x|x.abs()>1){return Err(ErroGuarda::Passo);}
    let inicial=guardar_passo(m,lado,a,b)?;
    if !matches!(inicial,GuardaTrecho::Indeterminado{..}){return Ok((inicial,0));}
    let ru=UPRO_DIAMETRO_INICIAL_PM/2;
    let cs=m.formas_relevantes(lado,a,ru+1_000_003).map_err(ErroGuarda::Material)?;
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroGuarda::Geometria)?;
    let cx=tubo.caixa_material().map_err(ErroGuarda::Geometria)?;
    let (ll,hh)=(delta(a,cx.min()),delta(a,cx.max()));
    let k=(0..3).find(|&k|n[k]!=0).unwrap();let u=[(k+1)%3,(k+2)%3];
    let ponto=|v:[i128;3]|->Result<Voxel,ErroGuarda>{
        a.deslocar(i64::try_from(v[0]).map_err(|_|ErroGuarda::Capacidade)?,i64::try_from(v[1]).map_err(|_|ErroGuarda::Capacidade)?,
            i64::try_from(v[2]).map_err(|_|ErroGuarda::Capacidade)?).ok_or(ErroGuarda::Capacidade)
    };
    let(mut caixas,mut pendente)=(0,None);
    for (id,f) in cs{
        let c=f.centro();let ns=f.prolongamentos().iter().map(|p|match p.extremidade{
            Extremidade::Livre{ponta}=>delta(c,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)
        }).collect::<Vec<_>>();
        let mut pilha=vec![([ll[u[0]],ll[u[1]]],[hh[u[0]],hh[u[1]]])];
        while let Some((l,h))=pilha.pop(){
            if caixas>=max_caixas{return Ok((GuardaTrecho::Indeterminado{ustr:id},caixas));}caixas+=1;
            let Some((lo,hi))=caixa_primitiva_2d(n,ll,hh,l,h)else{continue;};
            let (p,q)=(ponto(lo)?,ponto(hi)?);
            if tubo.caixa_fora(p,q){continue;}
            if (caixa_fora_soma(c,p,q)||tubo.plano_sem_esfera(c,USTR_DIAMETRO_PM/2,p,q))&&ns.iter().all(|&n|caixa_fora_frusto(c,n,p,q)){continue;}
            let w=[l[0]+(h[0]-l[0])/2,l[1]+(h[1]-l[1])/2];
            if let Some((lo,hi))=caixa_primitiva_2d(n,ll,hh,w,w){
                if hi[k]-lo[k]>3{return Err(ErroGuarda::Capacidade);}
                for z in lo[k]..=hi[k]{let mut w=lo;w[k]=z;let p=ponto(w)?;
                    if tubo.contem(p).map_err(ErroGuarda::Geometria)?{
                        let(soma,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
                        if soma==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro){
                            return Ok((GuardaTrecho::ColisaoCertificada{ustr:id,voxel:p},caixas));
                        }
                        if l==h&&(soma==OcupacaoCandidata::Indeterminado||ps.iter().any(|x|x.1==OcupacaoCandidata::Indeterminado)){pendente=Some(id);}
                    }
                }
            }
            if l==h{continue;}
            let j=usize::from(h[1]-l[1]>h[0]-l[0]);let mid=w[j];
            let(mut h1,mut l2)=(h,l);h1[j]=mid;l2[j]=mid+1;pilha.push((l2,h));pilha.push((l,h1));
        }
    }
    Ok((match pendente{Some(ustr)=>GuardaTrecho::Indeterminado{ustr},None=>GuardaTrecho::LivreQuantoUstr},caixas))
}

/// S285: procurar um voxel testemunho que bloqueia a direção
/// melhor no primeiro E no último passo transladado do bloco,
/// na mesma parte convexa da Ustr. Todos centros intermediários da
/// testemunha transladada são inteiros e permanecem nessa parte.
/// O orçamento só limita procura de certificação, jamais física.
/// Falhar em achar testemunho não prova direção livre ou impedida.
pub fn testemunha_persistente_2d(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,a:Voxel,b:Voxel,
    deslocamento:[i64;3],max_caixas:u64)->Result<Option<(u64,Voxel)>,ErroGuarda>{
    let n=delta(a,b);if n==[0;3]||n.iter().any(|x|x.abs()>1){return Err(ErroGuarda::Passo);}
    let ru=UPRO_DIAMETRO_INICIAL_PM/2;
    let cs=m.formas_relevantes(lado,a,ru+1_000_003).map_err(ErroGuarda::Material)?;
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroGuarda::Geometria)?;
    let cx=tubo.caixa_material().map_err(ErroGuarda::Geometria)?;
    let (ll,hh)=(delta(a,cx.min()),delta(a,cx.max()));
    let k=(0..3).find(|&k|n[k]!=0).unwrap();let u=[(k+1)%3,(k+2)%3];
    let ponto=|v:[i128;3]|->Result<Voxel,ErroGuarda>{
        a.deslocar(i64::try_from(v[0]).map_err(|_|ErroGuarda::Capacidade)?,i64::try_from(v[1]).map_err(|_|ErroGuarda::Capacidade)?,
            i64::try_from(v[2]).map_err(|_|ErroGuarda::Capacidade)?).ok_or(ErroGuarda::Capacidade)
    };
    let mover=|p:Voxel|p.deslocar(deslocamento[0],deslocamento[1],deslocamento[2]).ok_or(ErroGuarda::Capacidade);
    let mut caixas=0;
    for(id,f) in cs{
        let c=f.centro();let ns=f.prolongamentos().iter().map(|p|match p.extremidade{
            Extremidade::Livre{ponta}=>delta(c,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)
        }).collect::<Vec<_>>();
        let mut pilha=vec![([ll[u[0]],ll[u[1]]],[hh[u[0]],hh[u[1]]])];
        while let Some((l,h))=pilha.pop(){
            if caixas>=max_caixas{return Ok(None);}caixas+=1;
            let Some((lo,hi))=caixa_primitiva_2d(n,ll,hh,l,h)else{continue;};
            let(p,q)=(ponto(lo)?,ponto(hi)?);let(p2,q2)=(mover(p)?,mover(q)?);
            if tubo.caixa_fora(p,q){continue;}
            let sem_soma=caixa_fora_soma(c,p,q)||caixa_fora_soma(c,p2,q2)||tubo.plano_sem_esfera(c,USTR_DIAMETRO_PM/2,p,q);
            if sem_soma&&ns.iter().all(|&v|caixa_fora_frusto(c,v,p,q)||caixa_fora_frusto(c,v,p2,q2)){continue;}
            let w=[l[0]+(h[0]-l[0])/2,l[1]+(h[1]-l[1])/2];
            if let Some((lo,hi))=caixa_primitiva_2d(n,ll,hh,w,w){
                if hi[k]-lo[k]>3{return Err(ErroGuarda::Capacidade);}
                for z in lo[k]..=hi[k]{let mut w=lo;w[k]=z;let p=ponto(w)?;
                    if !tubo.contem(p).map_err(ErroGuarda::Geometria)?{continue;}
                    let (s,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
                    let (t,qs)=f.material(mover(p)?,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
                    if (s==OcupacaoCandidata::Dentro&&t==OcupacaoCandidata::Dentro)||
                        ps.iter().any(|(i,x)|*x==OcupacaoCandidata::Dentro&&qs.iter().any(|(j,y)|i==j&&*y==OcupacaoCandidata::Dentro)){
                        return Ok(Some((id,p)));
                    }
                }
            }
            if l==h{continue;}
            let j=usize::from(h[1]-l[1]>h[0]-l[0]);let mid=w[j];
            let(mut h1,mut l2)=(h,l);h1[j]=mid;l2[j]=mid+1;pilha.push((l2,h));pilha.push((l,h1));
        }
    }
    Ok(None)
}

/// S288: coordenadas inteiras ortogonais do cilindro, sem girar
/// voxels ou aproximar ângulos. h = n·w; a = u·w; b = v·w,
/// com vetores inteiros ortogonais (n é direção primitiva).
/// A inversa racional só admite centros cuja coordenada cartesiana
/// é exatamente inteira; a matéria original não muda.
#[derive(Clone,Copy)]
struct BaseCilindro{e:[[i128;3];3],norma:[i128;3],den:i128,k:i128}
impl BaseCilindro{
    fn nova(a:Voxel,b:Voxel)->Option<Self>{
        let d=delta(a,b);let k=d.iter().map(|x|x.abs()).max()?;
        if k==0||d.iter().any(|x|*x!=0&&x.abs()!=k){return None;}
        let n=d.map(|x|x/k);
        let ativos=(0..3).filter(|&i|n[i]!=0).collect::<Vec<_>>();
        let mut u=[0;3];
        if ativos.len()==1{u[(ativos[0]+1)%3]=1;}else{u[ativos[0]]=n[ativos[1]];u[ativos[1]]=-n[ativos[0]];}
        let mut v=[n[1]*u[2]-n[2]*u[1],n[2]*u[0]-n[0]*u[2],n[0]*u[1]-n[1]*u[0]];
        if v.iter().all(|x|x%2==0){v=v.map(|x|x/2);}
        let e=[n,u,v];let norma=e.map(|x|dot(x,x));
        if norma.contains(&0){return None;}
        let den=norma.into_iter().product();Some(Self{e,norma,den,k})
    }
    fn coord(self,w:[i128;3])->[i128;3]{self.e.map(|e|dot(e,w))}
    fn inversa(self,q:[i128;3])->Option<[i128;3]>{
        let mut w=[0;3];
        for j in 0..3{
            let num=(0..3).map(|i|q[i]*self.e[i][j]*(self.den/self.norma[i])).sum::<i128>();
            if num%self.den!=0{return None;}w[j]=num/self.den;
        }Some(w)
    }
    fn projecao(self,coef:[i128;3],off:[i128;3],l:[i128;3],h:[i128;3])->(i128,i128){
        let(mut lo,mut hi)=(0,0);
        for i in 0..3{
            let k=dot(coef,self.e[i])*(self.den/self.norma[i]);
            let (a,b)=(k*l[i],k*h[i]);lo+=a.min(b);hi+=a.max(b);
        }
        let o=dot(coef,off);
        (o+lo.div_euclid(self.den),o+hi.div_euclid(self.den)+i128::from(hi.rem_euclid(self.den)!=0))
    }
    fn perto(lo:i128,hi:i128,c:i128)->i128{if c<lo{lo-c}else if c>hi{c-hi}else{0}}
    fn fora_cilindro(self,l:[i128;3],h:[i128;3],r:i128)->bool{
        let a=Self::perto(l[1],h[1],0);let b=Self::perto(l[2],h[2],0);
        a*a*self.norma[2]+b*b*self.norma[1]>r*r*self.norma[1]*self.norma[2]
    }
    fn fora_soma(self,c:[i128;3],l:[i128;3],h:[i128;3],r:i128)->bool{
        let q=self.coord(c);
        (0..3).map(|i|Self::perto(l[i],h[i],q[i]).pow(2)*(self.den/self.norma[i])).sum::<i128>()>r*r*self.den
    }
}
/// Prova de volume do cilindro COLINEAR em base ortogonal.
/// O frusto recebe seus limites de produto linear diretamente
/// das caixas transformadas, preservando correlação de coordenadas.
/// Não se converte a grade para outra resolução; folha só avalia
/// o centro no universo original. Orçamento esgotado é pendência.
pub fn guardar_colinear_ortogonal(m:&impl FonteMaterialUstr,lado:UtrdAuditiva,a:Voxel,b:Voxel,max_caixas:u64)->Result<(GuardaTrecho,u64),ErroGuarda>{
    use super::ustr_ocupacao::fora_frusto_por_projecoes;
    let Some(base)=BaseCilindro::nova(a,b)else{return Err(ErroGuarda::Passo);};
    let inicial=guardar_passo(m,lado,a,b)?;
    if !matches!(inicial,GuardaTrecho::Indeterminado{..}){return Ok((inicial,0));}
    let ru=UPRO_DIAMETRO_INICIAL_PM/2;let r=i128::from(ru);
    let meio=|a:i64,b:i64|((i128::from(a)+i128::from(b))/2) as i64;
    let medio=Voxel::novo(meio(a.x,b.x),meio(a.y,b.y),meio(a.z,b.z));
    let cs=m.formas_relevantes(lado,medio,ru+1_000_002).map_err(ErroGuarda::Material)?;
    let tubo=TrechoUpro::novo(a,b,Espessura::inicial()).map_err(ErroGuarda::Geometria)?;
    let ra=crate::medidas::raiz_inteira_teto((r*r*base.norma[1]) as u128) as i128;
    let rb=crate::medidas::raiz_inteira_teto((r*r*base.norma[2]) as u128) as i128;
    let lo=[0,-ra,-rb];let hi=[base.k*base.norma[0],ra,rb];
    let converter=|q:[i128;3]|->Result<Option<Voxel>,ErroGuarda>{
        let Some(w)=base.inversa(q)else{return Ok(None);};
        Ok(Some(a.deslocar(i64::try_from(w[0]).map_err(|_|ErroGuarda::Capacidade)?,i64::try_from(w[1]).map_err(|_|ErroGuarda::Capacidade)?,i64::try_from(w[2]).map_err(|_|ErroGuarda::Capacidade)?).ok_or(ErroGuarda::Capacidade)?))
    };
    let(mut caixas,mut pendente)=(0,None);
    for (id,f) in cs{
        let c=f.centro();let off=delta(c,a);
        let ns=f.prolongamentos().iter().map(|p|match p.extremidade{
            Extremidade::Livre{ponta}=>delta(c,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)
        }).collect::<Vec<_>>();
        let mut pilha=vec![(lo,hi)];
        while let Some((l,h))=pilha.pop(){
            if caixas>=max_caixas{return Ok((GuardaTrecho::Indeterminado{ustr:id},caixas));}caixas+=1;
            if base.fora_cilindro(l,h,r){continue;}
            if base.fora_soma(delta(a,c),l,h,i128::from(USTR_DIAMETRO_PM/2))&&ns.iter().all(|&n|fora_frusto_por_projecoes(n,|coef|base.projecao(coef,off,l,h))){continue;}
            let mid=std::array::from_fn::<_,3,_>(|i|l[i]+(h[i]-l[i])/2);
            if let Some(p)=converter(mid)?{
                if tubo.contem(p).map_err(ErroGuarda::Geometria)?{
                    let(s,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroGuarda::Forma)?;
                    if s==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro){return Ok((GuardaTrecho::ColisaoCertificada{ustr:id,voxel:p},caixas));}
                    if l==h&&(s==OcupacaoCandidata::Indeterminado||ps.iter().any(|x|x.1==OcupacaoCandidata::Indeterminado)){pendente=Some(id);}
                }
            }
            if l==h{continue;}
            let k=(0..3).max_by(|&i,&j|((h[i]-l[i]).pow(2)*base.norma[j]).cmp(&((h[j]-l[j]).pow(2)*base.norma[i]))).unwrap();
            let(mut he,mut ld)=(h,l);he[k]=mid[k];ld[k]=mid[k]+1;pilha.push((ld,h));pilha.push((l,he));
        }
    }
    Ok((match pendente{Some(ustr)=>GuardaTrecho::Indeterminado{ustr},None=>GuardaTrecho::LivreQuantoUstr},caixas))
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas};
    #[test]
    fn s288_base_inteira_e_contorno_colinear(){
        use super::super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata};
        let a=Voxel::novo(0,0,0);let mut folhas=0;
        for dx in -1..=1{for dy in -1..=1{for dz in -1..=1{if [dx,dy,dz]==[0;3]{continue;}
            for k in [1,3,7]{
                let b=a.deslocar(dx*k,dy*k,dz*k).unwrap();let base=BaseCilindro::nova(a,b).unwrap();
                let n=base.e[0];let nn=base.norma[0];let r=3i128;
                for x in -5i128..=5{for y in -5i128..=5{for z in -5i128..=5{
                    let w=[x,y,z];let q=base.coord(w);assert_eq!(base.inversa(q),Some(w));
                    let h=dot(w,n);let pp=nn*dot(w,w)-h*h;
                    let dentro=h>=0&&h<=k as i128*nn&&pp<=r*r*nn;
                    let trans=q[0]>=0&&q[0]<=k as i128*nn&&!base.fora_cilindro(q,q,r);
                    assert_eq!(dentro,trans);folhas+=1;
                }}}
            }
        }}}
        println!("S288 {} centros em bases inteiras, equivalente à equação original",folhas);
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let p=Voxel::novo(-6034760966,6479171475,25553485);
        for k in [1,10,100,1000,10000,100000,1000000]{
            let q=p.deslocar(-k,-k,0).unwrap();let(a,n3)=guardar_passo_refinado(&ix,UtrdAuditiva::Esquerda,p,q,100_000).unwrap();
            let(b,n2)=guardar_colinear_ortogonal(&ix,UtrdAuditiva::Esquerda,p,q,100_000).unwrap();
            match(a,b){
                (GuardaTrecho::LivreQuantoUstr,GuardaTrecho::ColisaoCertificada{..})|(GuardaTrecho::ColisaoCertificada{..},GuardaTrecho::LivreQuantoUstr)=>panic!("divergência"),
                _=>{}
            }
            if let GuardaTrecho::ColisaoCertificada{ustr,voxel}=b{
                assert!(TrechoUpro::novo(p,q,Espessura::inicial()).unwrap().contem(voxel).unwrap());
                let f=ix.snapshot().forma(ustr).unwrap();let(s,ps)=f.material(voxel,USTR_FRONTEIRA_INICIAL).unwrap();assert!(s==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro));
            }
            println!("S288 k={} referência={:?} caixas={} base={:?} caixas={}",k,a,n3,b,n2);
        }
    }
    #[test]
    fn s272_subenvelopes_contra_guarda_de_materia(){
        use super::super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata};
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let lado=UtrdAuditiva::Esquerda;let(mut casos,mut extras,mut comprovados,mut inconc)=(0,0,0,0);
        let mut conferir=|p:Voxel,q:Voxel|{
            let a=guardar_passo_com_envelope(&ix,lado,p,q,false).unwrap();
            let b=guardar_passo_com_envelope(&ix,lado,p,q,true).unwrap();casos+=1;
            match(a,b){
                (GuardaTrecho::Indeterminado{..},GuardaTrecho::LivreQuantoUstr)=>{
                    extras+=1;let (r,_)=guardar_passo_refinado(&ix,lado,p,q,1_000_000).unwrap();
                    match r{GuardaTrecho::LivreQuantoUstr=>comprovados+=1,GuardaTrecho::Indeterminado{..}=>inconc+=1,
                        _=>panic!("prova de cápsulas contradiz matéria {r:?}")};
                },
                (GuardaTrecho::LivreQuantoUstr,GuardaTrecho::LivreQuantoUstr)|(GuardaTrecho::ColisaoCertificada{..},GuardaTrecho::ColisaoCertificada{..})|
                (GuardaTrecho::Indeterminado{..},GuardaTrecho::Indeterminado{..})=>{},
                _=>panic!("divergência {a:?} {b:?}"),
            }
        };
        for p in [Voxel::novo(-6034761054,6479171387,25553485),Voxel::novo(-5432161835,6464511500,33028050)]{
            for dx in -1..=1{for dy in -1..=1{for dz in -1..=1{if [dx,dy,dz]!=[0;3]{conferir(p,p.deslocar(dx,dy,dz).unwrap());}}}}
        }
        let p=Voxel::novo(-6034760966,6479171475,25553485);
        for k in [1,10,100,1000,10000,100000,1000000]{conferir(p,p.deslocar(-k,-k,0).unwrap());}
        println!("S272 casos={} novos_livres={} confirmados_busca_material={} busca_anterior_inconclusiva={}",casos,extras,comprovados,inconc);
    }
    #[test]
    fn s268_subenvelopes_preservam_frusto_real(){
        use super::super::ustr_ocupacao::classificar_frusto_livre;
        let c=Voxel::novo(-23,41,17);let mut cont=0;
        for d in [[20_000_000,0,0],[0,-22_000_000,0],[10_000_000,10_000_000,10_000_000],[20_000_000,1_000_000,-200_000],[0,0,-5_000_000]]{
            let fim=c.deslocar(d[0],d[1],d[2]).unwrap();let env=subenvelopes_frusto(dobro(c).unwrap(),dobro(fim).unwrap()).unwrap();
            assert_eq!(env.len(),8);
            for k in 0..=128{
                let p=c.deslocar(d[0]*k/128,d[1]*k/128,d[2]*k/128).unwrap();
                for r in [0,124_999,125_000,125_001,200_000,350_000,500_000,799_999,800_000,800_001]{
                    for off in [[r,0,0],[-r,0,0],[0,r,0],[0,-r,0],[0,0,r],[0,0,-r]]{
                        let q=p.deslocar(off[0],off[1],off[2]).unwrap();
                        if classificar_frusto_livre(c,fim,q).unwrap()==OcupacaoCandidata::Dentro{
                            let q=dobro(q).unwrap();
                            assert!(env.iter().any(|e|!soma_separado(e.inicio,e.fim,q,crate::medidas::raiz_inteira_teto(e.raio2_pm2) as i128)));
                            cont+=1;
                        }
                    }
                }
            }
        }
        assert!(cont>1000);
        println!("S268 {} centros materiais reais contidos na união de cápsulas por seção",cont);
    }
    #[test]
    fn s260_primitivos_2d_guardam_as_mesmas_materias(){
        use super::super::{malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata};
        let mut count=0;for x in -1i128..=1{for y in -1i128..=1{for z in -1i128..=1{
            let n=[x,y,z];if n==[0;3]{continue;}
            let k=(0..3).find(|&i|n[i]!=0).unwrap();let u=[(k+1)%3,(k+2)%3];let nn=n.into_iter().map(|x|x*x).sum::<i128>();
            for v in -4..=4{for w in -4..=4{
                let mut oracle=vec![];for t in -4..=4{let mut p=[0;3];p[k]=t;p[u[0]]=v;p[u[1]]=w;let h=dot(p,n);if h>=0&&h<=nn{oracle.push(p);}}
                let mut got=vec![];if let Some((l,h))=caixa_primitiva_2d(n,[-4;3],[4;3],[v,w],[v,w]){for t in l[k]..=h[k]{let mut p=l;p[k]=t;got.push(p);}}
                assert_eq!(oracle,got);count+=1;
            }}
        }}}
        println!("S260 {} folhas da camada primitiva equivalentes a enumeração",count);
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let lado=UtrdAuditiva::Esquerda;let(mut bx3,mut bx2,mut concordantes,mut extras,mut pendentes)=(0,0,0,0,0);
        for p in [Voxel::novo(-6034761054,6479171387,25553485),Voxel::novo(-5432161835,6464511500,33028050)]{
            for dx in -1..=1{for dy in -1..=1{for dz in -1..=1{if [dx,dy,dz]==[0;3]{continue;}
                let q=p.deslocar(dx,dy,dz).unwrap();let(a,n3)=guardar_passo_refinado(&ix,lado,p,q,1_000_000).unwrap();
                let(b,n2)=guardar_passo_primitivo_2d(&ix,lado,p,q,1_000_000).unwrap();
                bx3+=n3;bx2+=n2;
                if let GuardaTrecho::ColisaoCertificada{ustr,voxel}=b{
                    assert!(TrechoUpro::novo(p,q,Espessura::inicial()).unwrap().contem(voxel).unwrap());
                    let f=ix.snapshot().forma(ustr).unwrap();let(s,ps)=f.material(voxel,USTR_FRONTEIRA_INICIAL).unwrap();
                    assert!(s==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro));
                }
                match(a,b){
                    (GuardaTrecho::LivreQuantoUstr,GuardaTrecho::LivreQuantoUstr)|(GuardaTrecho::ColisaoCertificada{..},GuardaTrecho::ColisaoCertificada{..})=>concordantes+=1,
                    (GuardaTrecho::Indeterminado{..},GuardaTrecho::LivreQuantoUstr|GuardaTrecho::ColisaoCertificada{..})=>extras+=1,
                    (_,GuardaTrecho::Indeterminado{..})=>pendentes+=1,
                    _=>panic!("classificação divergente {a:?} {b:?}"),
                }
            }}}
        }
        assert_eq!(concordantes+extras+pendentes,52);
        println!("S260 52 passos de dois centros difíceis, concordantes={} extras={} pendentes={} caixas 3D={} 2D={}",concordantes,extras,pendentes,bx3,bx2);
    }
    #[test]
    fn s195_refina_intersecao_sem_enumerar_volume(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let(mut livres,mut col,mut inc,mut completos,mut resolvidos,mut caixas)=(0,0,0,0,0,0u64);
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=crate::adam::transducao::transdutor_candidato::OrigemTransdutiva{utrd:lado,faixa,ponto:0};
            let a=aproximacao(&c,&s,o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let mut p=a.primeiro_centro_no_nucleo;let mut n=0;
            for _ in 0..100{
                let q=p.deslocar(0,sg*1_000_000,0).unwrap();
                let x=guardar_passo(&m,lado,p,q).unwrap();
                let (y,bx)=guardar_passo_refinado(&m,lado,p,q,100_000).unwrap();caixas+=bx;
                if !matches!(x,GuardaTrecho::Indeterminado{..}){assert_eq!(x,y);}else{
                    assert!(matches!(guardar_passo_refinado(&m,lado,p,q,0).unwrap().0,GuardaTrecho::Indeterminado{..}));
                    if !matches!(y,GuardaTrecho::Indeterminado{..}){resolvidos+=1;}
                }
                match y{
                    GuardaTrecho::LivreQuantoUstr=>{livres+=1;n+=1;p=q;},
                    GuardaTrecho::ColisaoCertificada{ustr,voxel}=>{
                        assert!(TrechoUpro::novo(p,q,Espessura::inicial()).unwrap().contem(voxel).unwrap());
                        let f=m.forma(ustr).unwrap();let (so,ps)=f.material(voxel,USTR_FRONTEIRA_INICIAL).unwrap();
                        assert!(so==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro));col+=1;break;
                    },
                    GuardaTrecho::Indeterminado{..}=>{inc+=1;break;}
                }
            }if n==100{completos+=1;}
        }}
        assert_eq!(col+inc+completos,128);
        println!("S195 passos_livres={} raias_100um={} colisoes={} indeterminadas={} refinamentos_decisivos={} caixas={} (sem desvio automático)",livres,completos,col,inc,resolvidos,caixas);
    }
    #[test]
    fn s188_primeiros_passos_locais_na_malha_regional(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let(mut livres,mut col,mut inc,mut completos,mut min,mut max)=(0,0,0,0,100,0);
        let mut tr=String::new();use std::fmt::Write;
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=crate::adam::transducao::transdutor_candidato::OrigemTransdutiva{utrd:lado,faixa,ponto:0};
            let a=aproximacao(&c,&s,o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1}else{-1};let mut p=a.primeiro_centro_no_nucleo;
            let mut n=0;
            // Observação da hipótese de continuação cega, sem escolher
            // direção por um receptor; stop ao primeiro caso não livre.
            for _ in 0..100{
                let q=p.deslocar(0,sg*1_000_000,0).unwrap();
                match guardar_passo(&m,lado,p,q).unwrap(){
                    GuardaTrecho::LivreQuantoUstr=>{livres+=1;n+=1;p=q;},
                    GuardaTrecho::ColisaoCertificada{..}=>{col+=1;break;},
                    GuardaTrecho::Indeterminado{..}=>{inc+=1;break;}
                }
            }
            if n==100{completos+=1;}
            min=min.min(n);max=max.max(n);writeln!(tr,"{:?}\t{}\t{}",lado,faixa,n).unwrap();
        }}
        assert_eq!(col+inc+completos,128);
        println!("S188 passos_1um_livres={} raias_100um_livres={} colisoes_certificadas={} indeterminados={} alcance_um={}..{} (não criar desvio automaticamente)",livres,completos,col,inc,min,max);
        if let Ok(p)=std::env::var("V21_GUARDA_LOCAL_TRACE"){std::fs::write(p,tr).unwrap();}
    }
}
