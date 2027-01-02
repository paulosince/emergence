//! S218: busca do centro material livre mais próximo da mediadora,
//! dentro da região RIL efetivamente observada. Não predefine Uint.
//! Busca inteira por caixas ordenadas pela menor distância geométrica
//! possível. Testemunho de voxel ocupado pode excluir TODOS os
//! centros de uma caixa se suas esferas o incluírem. Candidato
//! encontrado sem provar que não há mais próximo é PENDENTE.
use std::{cmp::Reverse,collections::BinaryHeap};
use crate::{Voxel,espaco::influencia::Caixa,adam::transducao::transdutor_candidato::UtrdAuditiva};
use super::{uint_volume_regional::{consultar,ConsultaRegional,ErroVolumeRegional,OwnerCentro,VolumeUpro},ustr_volume_uint::VolumeCandidato,
    malha_snapshot_indice::MalhaRegionalIndexada,upro_material_dinamico::MaterialUprosCandidato,
    uint_material_candidato::{SomaUintCandidata,comparar,Par},ril_campo::{CampoRilCandidato,CelulaRil,ErroCarta},parametros::UINT_DIAMETRO_PM};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPesquisaVolume{Capacidade,Carta(ErroCarta),Volume(ErroVolumeRegional)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AvaliacaoCentro{Livre{owner:u64},Ocupado{voxel:Voxel},Indeterminado}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CentroLivre{pub centro:Voxel,pub owner:u64,pub distancia2_pm:u128}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ResultadoPesquisaVolume{pub mais_proximos:Vec<CentroLivre>,pub exato:bool,pub caixas:u64,pub menor_pendente:Option<u128>}
fn xyz(x:Voxel)->[i64;3]{[x.x,x.y,x.z]}
fn v(x:[i64;3])->Voxel{Voxel::novo(x[0],x[1],x[2])}
fn dist2(a:Voxel,b:Voxel)->Result<u128,ErroPesquisaVolume>{
    xyz(a).into_iter().zip(xyz(b)).try_fold(0u128,|s,(a,b)|s.checked_add(u128::from(a.abs_diff(b)).pow(2)).ok_or(ErroPesquisaVolume::Capacidade))
}
fn vizinho(o:Voxel,l:[i64;3],h:[i64;3])->Voxel{let n=xyz(o);v(std::array::from_fn(|i|n[i].clamp(l[i],h[i])))}
fn exclui_por_voxel(l:[i64;3],h:[i64;3],w:Voxel,r:u64)->bool{
    let a=xyz(w);let d=std::array::from_fn::<_,3,_>(|i|a[i].abs_diff(l[i]).max(a[i].abs_diff(h[i])));
    d.iter().all(|&x|x<=r)&&d.into_iter().map(|x|u128::from(x).pow(2)).sum::<u128>()<=u128::from(r).pow(2)
}
/// 'pode' é predicado conservador de região; 'dentro' é classificador
/// exato de ponto. 'material' deve incluir todos os tipos de unidade
/// presentes no instante. Raio é parâmetro do corpo, não do índice.
pub fn buscar<F,G,H>(origem:Voxel,dominio:Caixa,r:u64,limite:u64,mut pode:F,mut dentro:G,mut material:H)->Result<ResultadoPesquisaVolume,ErroPesquisaVolume>
where F:FnMut(Caixa)->Result<bool,ErroPesquisaVolume>,G:FnMut(Voxel)->Result<bool,ErroPesquisaVolume>,H:FnMut(Voxel)->Result<AvaliacaoCentro,ErroPesquisaVolume>{
    let l=xyz(dominio.min());let h=xyz(dominio.max());let mut fila=BinaryHeap::new();
    fila.push(Reverse((dist2(origem,vizinho(origem,l,h))?,l,h)));
    let(mut melhor,mut mais,mut pendente,mut caixas)=(None::<u128>,Vec::new(),None::<u128>,0u64);
    while let Some(Reverse((d,l,h)))=fila.pop(){
        if melhor.is_some_and(|x|d>x){break;}
        if caixas>=limite{pendente=Some(pendente.map_or(d,|x|x.min(d)));break;}caixas+=1;
        let c=Caixa::nova(v(l),v(h)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        if !pode(c)?{continue;}
        let q=vizinho(origem,l,h);
        if dentro(q)?{
            match material(q)?{
                AvaliacaoCentro::Livre{owner}=>{
                    if melhor.is_none_or(|x|d<x){melhor=Some(d);mais.clear();}
                    mais.push(CentroLivre{centro:q,owner,distancia2_pm:d});
                    // q é o único minimizador inteiro desta caixa:
                    // outros centros da mesma caixa são estritamente mais longe.
                    continue;
                },
                AvaliacaoCentro::Ocupado{voxel}=>{if exclui_por_voxel(l,h,voxel,r){continue;}},
                AvaliacaoCentro::Indeterminado=>{if l==h{pendente=Some(pendente.map_or(d,|x|x.min(d)));continue;}},
            }
        }
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|h[i].abs_diff(l[i])).unwrap();
        let m=i64::try_from(i128::from(l[k])+i128::from(h[k].abs_diff(l[k])/2)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let(mut h1,mut l2)=(h,l);h1[k]=m;l2[k]=m+1;
        for (l,h) in [(l,h1),(l2,h)]{
            let d=dist2(origem,vizinho(origem,l,h))?;
            if melhor.is_none_or(|m|d<=m){fila.push(Reverse((d,l,h)));}
        }
    }
    mais.sort_unstable_by_key(|x|xyz(x.centro));mais.dedup();
    let exato=pendente.is_none_or(|p|melhor.is_some_and(|m|p>m));
    Ok(ResultadoPesquisaVolume{mais_proximos:mais,exato,caixas,menor_pendente:pendente})
}

/// S423: cota inferior provada para centros livres, e sondas
/// NÃO decisórias que fornecem apenas um eventual limite superior.
/// A busca posterior cobre todas caixas que podem empatar ou
/// melhorar o testemunho. Empate de prioridade não é escolha.
#[cfg(feature="certificacao-numerica")]
fn buscar_por_cota<F,G,H>(origem:Voxel,dominio:Caixa,r:u64,limite:u64,piso:u128,sondas:&[Voxel],max_sondas_locais:u64,
    mut pode:F,mut dentro:G,mut material:H)->Result<ResultadoPesquisaVolume,ErroPesquisaVolume>
where F:FnMut(Caixa)->Result<bool,ErroPesquisaVolume>,G:FnMut(Voxel)->Result<bool,ErroPesquisaVolume>,H:FnMut(Voxel,bool)->Result<AvaliacaoCentro,ErroPesquisaVolume>{
    let(l,h)=(xyz(dominio.min()),xyz(dominio.max()));
    let(mut melhor,mut mais)=(None::<u128>,Vec::<CentroLivre>::new());
    // Cada sonda é só testemunho. A posição é real, consistente
    // com a Carta e com o mapa material, nunca "amostragem livre".
    for &q in sondas{
        let a=xyz(q);if (0..3).any(|i|a[i]<l[i]||a[i]>h[i])||!dentro(q)?{continue;}
        let d=dist2(origem,q)?;if d<piso||melhor.is_some_and(|m|d>m)||!pode(Caixa::ponto(q))?{continue;}
        if let AvaliacaoCentro::Livre{owner}=material(q,true)?{
            if melhor.is_none_or(|x|d<x){melhor=Some(d);mais.clear();}
            mais.push(CentroLivre{centro:q,owner,distancia2_pm:d});
        }
    }

    // S434: melhorar somente a testemunha superior, por
    // vizinhanças inteiras de tamanho decrescente. Nenhum
    // caminho aqui é crescimento material: não avança relógio.
    // Cada candidato revalida carta e TODOS corpos; aceitar
    // exclusivamente centro certificado Livre e d² menor.
    // Busca exata posterior ainda cobre todos os concorrentes.
    let mut sondas_locais=0u64;let mut melhorias=0u64;
    if let Some(mut atual)=mais.first().copied(){
        let mut passo=1_000_000i64;
        while passo>0&&sondas_locais<max_sondas_locais{
            let mut cs=vec![];
            for dx in -1i64..=1{for dy in -1i64..=1{for dz in -1i64..=1{
                if [dx,dy,dz]==[0;3]{continue;}
                let Some(q)=atual.centro.deslocar(dx*passo,dy*passo,dz*passo)else{continue;};
                let a=xyz(q);if (0..3).any(|i|a[i]<l[i]||a[i]>h[i]){continue;}
                let d=dist2(origem,q)?;if d>=atual.distancia2_pm||d<piso{continue;}
                cs.push((d,a));
            }}}
            cs.sort_unstable();cs.dedup();let mut mudou=false;
            for (d,a) in cs{
                if sondas_locais>=max_sondas_locais{break;}sondas_locais+=1;
                let q=v(a);if !pode(Caixa::ponto(q))?||!dentro(q)?{continue;}
                if let AvaliacaoCentro::Livre{owner}=material(q,true)?{
                    atual=CentroLivre{centro:q,owner,distancia2_pm:d};melhor=Some(d);mais.clear();mais.push(atual);
                    melhorias+=1;mudou=true;break;
                }
            }
            if !mudou{passo/=2;}
        }
    }
    if max_sondas_locais>0{println!("S434 sondas locais {sondas_locais}, melhorias comprovadas {melhorias}, limite superior d²={melhor:?}; sem decisão final");}

    let mut fila=BinaryHeap::new();
    let chave=|l:[i64;3],h:[i64;3]|->Result<_,ErroPesquisaVolume>{
        let d=dist2(origem,vizinho(origem,l,h))?;
        // Dentro do mesmo menor limite, preferir a caixa com
        // maior distância mínima crua: não afeta precedência
        // de limites nem elimina concorrentes/empates.
        Ok(Reverse((d.max(piso),Reverse(d),l,h)))
    };
    if pode(dominio)?{fila.push(chave(l,h)?);}
    let(mut pendente,mut caixas)=(None::<u128>,0u64);
    while let Some(Reverse((d,Reverse(crua),l,h)))=fila.pop(){
        if melhor.is_some_and(|m|d>m){break;}
        if caixas>=limite{pendente=Some(pendente.map_or(d,|x|x.min(d)));break;}caixas+=1;
        let original=(l,h);
        let (l,h)=if let Some(m)=melhor{let Some((a,b))=recortar_por_raio(origem,l,h,m)?else{continue;};(a,b)}else{(l,h)};
        let kk=chave(l,h)?;let Reverse((dd,Reverse(crua2),_,_))=kk;
        if dd>d{fila.push(kk);continue;}
        if crua2!=crua{return Err(ErroPesquisaVolume::Capacidade);}
        if (l,h)!=original&&!pode(Caixa::nova(v(l),v(h)).map_err(|_|ErroPesquisaVolume::Capacidade)?)?{continue;}
        let q=vizinho(origem,l,h);
        if crua>=piso&&dentro(q)?{
            match material(q,l==h)?{
                AvaliacaoCentro::Livre{owner}=>{
                    if melhor.is_none_or(|x|crua<x){melhor=Some(crua);mais.clear();}
                    mais.push(CentroLivre{centro:q,owner,distancia2_pm:crua});continue;
                },
                AvaliacaoCentro::Ocupado{voxel}=>{if exclui_por_voxel(l,h,voxel,r){continue;}},
                AvaliacaoCentro::Indeterminado=>{if l==h{pendente=Some(pendente.map_or(d,|x|x.min(d)));continue;}}
            }
        }
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|h[i].abs_diff(l[i])).unwrap();
        let m=i64::try_from(i128::from(l[k])+i128::from(h[k].abs_diff(l[k])/2)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let(mut h1,mut l2)=(h,l);h1[k]=m;l2[k]=m+1;
        for (l,h) in [(l,h1),(l2,h)]{
            let(l,h)=if let Some(m)=melhor{let Some((a,b))=recortar_por_raio(origem,l,h,m)?else{continue;};(a,b)}else{(l,h)};
            let kk=chave(l,h)?;let c=Caixa::nova(v(l),v(h)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
            let Reverse((dd,_,_,_))=kk;
            if melhor.is_none_or(|m|dd<=m)&&pode(c)?{fila.push(kk);}
        }
    }
    mais.sort_unstable_by_key(|x|xyz(x.centro));mais.dedup();
    let exato=pendente.is_none_or(|p|melhor.is_some_and(|m|p>m));
    Ok(ResultadoPesquisaVolume{mais_proximos:mais,exato,caixas,menor_pendente:pendente})
}
/// Sondas em direções inteiras e raios inteiros; resolução mais
/// grosseira só fornece testemunhos de limite superior. Nenhuma
/// ausência é deduzida da lista. Busca em todos centros continua.
#[cfg(feature="certificacao-numerica")]
fn sondas_radiais(origem:Voxel,c:Caixa,minimo:u64)->Result<Vec<Voxel>,ErroPesquisaVolume>{
    let mut out=Vec::<Voxel>::new();
    for x in -3i64..=3{for y in -3i64..=3{for z in -3i64..=3{
        if [x,y,z]==[0;3]{continue;}
        let n=(x*x+y*y+z*z) as u128;
        for adicional in (0u64..=12).map(|n|n*250_000).chain([6_000_000]){
            let alvo=minimo.checked_add(adicional).ok_or(ErroPesquisaVolume::Capacidade)?;
            let(mut a,mut b)=(0u64,alvo);
            let alvo2=u128::from(alvo).pow(2);
            while a<b{let k=a+(b-a)/2;
                if n.checked_mul(u128::from(k).pow(2)).ok_or(ErroPesquisaVolume::Capacidade)?>=alvo2{b=k;}else{a=k+1;}
            }
            let k=i64::try_from(a).map_err(|_|ErroPesquisaVolume::Capacidade)?;
            let q=origem.deslocar(x.checked_mul(k).ok_or(ErroPesquisaVolume::Capacidade)?,y.checked_mul(k).ok_or(ErroPesquisaVolume::Capacidade)?,z.checked_mul(k).ok_or(ErroPesquisaVolume::Capacidade)?).ok_or(ErroPesquisaVolume::Capacidade)?;
            out.push(vizinho(q,xyz(c.min()),xyz(c.max())));
        }
    }}}
    out.sort_unstable_by_key(|p|xyz(*p));out.dedup();
    Ok(out)
}
fn avaliar(c:ConsultaRegional,centro:Voxel,uints:&[SomaUintCandidata])->AvaliacaoCentro{
    if let VolumeCandidato::ColisaoCertificada{voxel,..}=c.ustr{return AvaliacaoCentro::Ocupado{voxel};}
    if let VolumeUpro::Colisao{voxel,..}=c.upro{return AvaliacaoCentro::Ocupado{voxel};}
    let mut inc=false;
    for u in uints{match comparar(centro,u.centro){Par::Colisao(voxel)=>return AvaliacaoCentro::Ocupado{voxel},Par::Indeterminado=>inc=true,Par::Livre=>{}}}
    if inc||c.ustr!=VolumeCandidato::LivreQuantoAsUstrsCandidatas||c.upro!=VolumeUpro::LivreQuantoUpros{return AvaliacaoCentro::Indeterminado;}
    match c.owner{OwnerCentro::Unico{ustr}=>AvaliacaoCentro::Livre{owner:ustr},_=>AvaliacaoCentro::Indeterminado}
}
pub fn pesquisar_ril(m:&MalhaRegionalIndexada,upros:&MaterialUprosCandidato,uints:&[SomaUintCandidata],lado:UtrdAuditiva,mediadora:u64,campo:&CampoRilCandidato,celula:CelulaRil,limite:u64,max_caixas_material:u64)->Result<ResultadoPesquisaVolume,ErroPesquisaVolume>{
    let origem=m.snapshot().centro(mediadora).ok_or(ErroPesquisaVolume::Capacidade)?;
    let Some(dominio)=campo.caixa_celula(celula).map_err(ErroPesquisaVolume::Carta)?else{return Ok(ResultadoPesquisaVolume{mais_proximos:vec![],exato:true,caixas:0,menor_pendente:None});};
    buscar(origem,dominio,(UINT_DIAMETRO_PM/2) as u64,limite,
        |b|campo.caixa_pode_ter_celula(celula,b).map_err(ErroPesquisaVolume::Carta),
        |p|Ok(campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?==Some(celula)),
        |p|Ok(avaliar(consultar(m,upros,lado,p,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?,p,uints)))
}
/// S351: volumes de busca constitutiva leem o mesmo relógio e
/// mapa material misto. Não liberar soma só porque espaço está
/// vazio no índice legado de cilindros confirmados.
#[cfg(feature="certificacao-numerica")]
pub fn pesquisar_ril_misto(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,uints:&[SomaUintCandidata],lado:UtrdAuditiva,mediadora:u64,campo:&CampoRilCandidato,celula:CelulaRil,t:crate::Instante,limite:u64,max_caixas_material:u64)->Result<ResultadoPesquisaVolume,ErroPesquisaVolume>{
    let origem=m.snapshot().centro(mediadora).ok_or(ErroPesquisaVolume::Capacidade)?;
    let Some(dominio)=campo.caixa_celula(celula).map_err(ErroPesquisaVolume::Carta)?else{return Ok(ResultadoPesquisaVolume{mais_proximos:vec![],exato:true,caixas:0,menor_pendente:None});};
    buscar(origem,dominio,(UINT_DIAMETRO_PM/2) as u64,limite,
        |b|campo.caixa_pode_ter_celula(celula,b).map_err(ErroPesquisaVolume::Carta),
        |p|Ok(campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?==Some(celula)),
        |p|Ok(avaliar(super::uint_volume_regional::consultar_misto(m,reg,lado,p,t,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?,p,uints)))
}


/// S572: primeira posição madura livre ao longo da direção
/// radial que o broto já possui, no material OBSERVADO.
/// Não define destino físico futuro nem desloca a semente.
/// Um testemunho de voxel ocupado exclui todos centros
/// sucessivos que ainda o contêm, por convexidade na reta.
/// Indeterminação impede escolher um centro mais distante.
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_primeiro_radial_maduro(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    b:&super::ustr_volume_uint::RegistroBrotamentoMaterial,outras:&[Caixa],lado:UtrdAuditiva,campo:&CampoRilCandidato,
    celula:CelulaRil,t:crate::Instante,max_passo:u64,max_consultas:u64,max_material:u64)
    ->Result<(Option<(CentroLivre,u64,bool)>,u64,u64),ErroPesquisaVolume>{
    use super::upro_avanco_tempo::DirecaoLocal;
    let q=b.centro();let c=b.mae_centro();let r=(UINT_DIAMETRO_PM/2)as u64;
    let dir=DirecaoLocal::nova([(q.x-c.x).signum()as i8,(q.y-c.y).signum()as i8,(q.z-c.z).signum()as i8]).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    let ponto=|k|dir.ponto(q,k).map_err(|_|ErroPesquisaVolume::Capacidade);
    let (mut k,mut n)=(0u64,0u64);
    // A mãe recuperada é o superconjunto exigido no destino
    // maduro; o limite interior pode ser excluído por S421.
    let mut lo=0u64;let mut hi=max_passo;
    while lo<hi{let mid=lo+(hi-lo+1)/2;
        let d=dist2(c,ponto(mid)?)?;
        if d<=u128::from(4_000_000+r-2).pow(2){lo=mid;}else{hi=mid-1;}
    }
    if dist2(c,ponto(lo)?)?<=u128::from(4_000_000+r-2).pow(2){k=lo.checked_add(1).ok_or(ErroPesquisaVolume::Capacidade)?;}
    // S580: usar apenas segmentos internos já certificados S427/S433.
    // A soma de um fecho convexo de bolas internas com outra bola é
    // convexa; duas posições na mesma envolvente interna provada
    // excluem todos os centros intermediários, sem inspeção pontual.
    // Diagnóstico de posição, não autoriza deslocamento da filha.
    let segmentos=if std::env::var_os("V21_S580_SEGMENTOS_RADIAIS").is_some(){
        let a=ponto(k.min(max_passo))?;let z=ponto(max_passo)?;
        let caixa=Caixa::nova(v(std::array::from_fn(|i|xyz(a)[i].min(xyz(z)[i]))),v(std::array::from_fn(|i|xyz(a)[i].max(xyz(z)[i])))).map_err(|_|ErroPesquisaVolume::Capacidade)?.expandir(r as u128).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let formas=m.formas_para_caixa(caixa.min(),caixa.max(),100000).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let mut segs=vec![];for (_,f) in formas{segs.extend(segmentos_internos(&f)?);}
        println!("S580 segmentos internos certificados: {}",segs.len());segs
    }else{vec![]};
    let mut saltos=0usize;
    while k<=max_passo&&n<max_consultas{
        let p=ponto(k)?;let mut fim=None::<u64>;
        for &seg in &segmentos{
            if !perto_segmento(p,seg,r){continue;}
            let (mut a,mut b)=(k,max_passo);
            while a<b{let mid=a+(b-a+1)/2;if perto_segmento(ponto(mid)?,seg,r){a=mid;}else{b=mid-1;}}
            fim=Some(fim.map_or(a,|v|v.max(a)));
        }
        if let Some(lo)=fim{saltos+=1;k=lo.checked_add(1).ok_or(ErroPesquisaVolume::Capacidade)?;continue;}
        n+=1;
        let Some(cel)=campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?else{println!("S584 radial interrompida: sem célula RIL em {p:?}");return Ok((None,k,n));};
        let corpo=Caixa::ponto(p).expandir(r as u128).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let refino=std::env::var_os("V21_S584_RADIAL_REFINO").is_some();
        for &x in outras{
            if corpo.distancia_minima_pm(x)!=0{continue;}
            if refino&&dist2(p,vizinho(p,xyz(x.min()),xyz(x.max())))?>u128::from(r).pow(2){continue;}
            println!("S584 radial interrompida: envolvente de outro broto não excluída em {p:?}, {x:?}");
            return Ok((None,k,n));
        }
        let mut mat=super::uint_volume_regional::consultar_misto(m,reg,lado,p,t,max_material).map_err(ErroPesquisaVolume::Volume)?;
        if refino&&matches!(mat.ustr,VolumeCandidato::Indeterminado{..})
           &&matches!(mat.upro,VolumeUpro::LivreQuantoUpros)&&matches!(mat.owner,OwnerCentro::Unico{..}){
            for lim in [512u64,4096,65536,300000]{
                if lim>65536&&std::env::var_os("V21_S715_RADIAL_300K").is_none(){break;}
                mat.ustr=super::malha_volume_ril::volume_uint_local_refinado(m,lado,p,lim.min(max_material)).map_err(|e|ErroPesquisaVolume::Volume(ErroVolumeRegional::Ustr(e)))?;
                if !matches!(mat.ustr,VolumeCandidato::Indeterminado{..}){break;}
            }
        }
        let diag=mat.clone();
        match avaliar(mat,p,&[]){
            AvaliacaoCentro::Livre{owner}=>{println!("S580 saltos por segmentos: {saltos}");return Ok((Some((CentroLivre{centro:p,owner,distancia2_pm:dist2(q,p)?},k,cel==celula)),k,n));},
            AvaliacaoCentro::Indeterminado=>{println!("S584 radial interrompida: {diag:?}, passo {k}, centro {p:?}, {saltos} saltos");return Ok((None,k,n));},
            AvaliacaoCentro::Ocupado{voxel}=>{
                let r2=u128::from(r).pow(2);
                if dist2(p,voxel)?>r2{return Err(ErroPesquisaVolume::Capacidade);}
                let (mut lo,mut hi)=(k,max_passo);
                while lo<hi{let mid=lo+(hi-lo+1)/2;
                    if dist2(ponto(mid)?,voxel)?<=r2{lo=mid;}else{hi=mid-1;}
                }
                // Todas as posições de k até lo contêm este
                // voxel de matéria real. Nenhuma foi ignorada
                // por amostragem ou tolerância.
                k=lo.checked_add(1).ok_or(ErroPesquisaVolume::Capacidade)?;
            }
        }
    }
    println!("S580 saltos por segmentos: {saltos}");Ok((None,k,n))
}

/// S723: sonda de segundo trecho, sem escolher destino físico.
#[cfg(all(test,feature="certificacao-numerica"))]
pub(super) fn sondar_radial_apos_virada(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    b:&super::ustr_volume_uint::RegistroBrotamentoMaterial,outras:&[Caixa],lado:UtrdAuditiva,campo:&CampoRilCandidato,
    celula:CelulaRil,t:crate::Instante,q:Voxel,dir:super::upro_avanco_tempo::DirecaoLocal,min_passo:u64,max_passo:u64,max_consultas:u64,max_material:u64)
    ->Result<(Option<(CentroLivre,u64,bool)>,u64,u64),ErroPesquisaVolume>{
    let c=b.mae_centro();let r=(UINT_DIAMETRO_PM/2)as u64;
    if min_passo>max_passo{return Ok((None,min_passo,0));}
    let comp=dir.componentes();let a=[i128::from(q.x)-i128::from(c.x),i128::from(q.y)-i128::from(c.y),i128::from(q.z)-i128::from(c.z)];
    // Este crivo de sonda exige afastamento não decrescente
    // para a busca binária de exclusão do soma. Outros rumos
    // permanecem indeterminados, não são excluídos.
    if a.iter().zip(comp).map(|(&x,d)|x*i128::from(d)).sum::<i128>()<0{return Ok((None,min_passo,0));}
    let ponto=|k|dir.ponto(q,k).map_err(|_|ErroPesquisaVolume::Capacidade);
    let (mut k,mut n)=(min_passo,0u64);
    // A mãe recuperada é o superconjunto exigido no destino
    // maduro; o limite interior pode ser excluído por S421.
    let mut lo=0u64;let mut hi=max_passo;
    while lo<hi{let mid=lo+(hi-lo+1)/2;
        let d=dist2(c,ponto(mid)?)?;
        if d<=u128::from(4_000_000+r-2).pow(2){lo=mid;}else{hi=mid-1;}
    }
    if dist2(c,ponto(lo)?)?<=u128::from(4_000_000+r-2).pow(2){k=k.max(lo.checked_add(1).ok_or(ErroPesquisaVolume::Capacidade)?);}
    // S580: usar apenas segmentos internos já certificados S427/S433.
    // A soma de um fecho convexo de bolas internas com outra bola é
    // convexa; duas posições na mesma envolvente interna provada
    // excluem todos os centros intermediários, sem inspeção pontual.
    // Diagnóstico de posição, não autoriza deslocamento da filha.
    let segmentos=if std::env::var_os("V21_S580_SEGMENTOS_RADIAIS").is_some(){
        let a=ponto(k.min(max_passo))?;let z=ponto(max_passo)?;
        let caixa=Caixa::nova(v(std::array::from_fn(|i|xyz(a)[i].min(xyz(z)[i]))),v(std::array::from_fn(|i|xyz(a)[i].max(xyz(z)[i])))).map_err(|_|ErroPesquisaVolume::Capacidade)?.expandir(r as u128).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let formas=m.formas_para_caixa(caixa.min(),caixa.max(),100000).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let mut segs=vec![];for (_,f) in formas{segs.extend(segmentos_internos(&f)?);}
        println!("S580 segmentos internos certificados: {}",segs.len());segs
    }else{vec![]};
    let mut saltos=0usize;
    while k<=max_passo&&n<max_consultas{
        let p=ponto(k)?;let mut fim=None::<u64>;
        for &seg in &segmentos{
            if !perto_segmento(p,seg,r){continue;}
            let (mut a,mut b)=(k,max_passo);
            while a<b{let mid=a+(b-a+1)/2;if perto_segmento(ponto(mid)?,seg,r){a=mid;}else{b=mid-1;}}
            fim=Some(fim.map_or(a,|v|v.max(a)));
        }
        if let Some(lo)=fim{saltos+=1;k=lo.checked_add(1).ok_or(ErroPesquisaVolume::Capacidade)?;continue;}
        n+=1;
        let Some(cel)=campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?else{println!("S584 radial interrompida: sem célula RIL em {p:?}");return Ok((None,k,n));};
        let corpo=Caixa::ponto(p).expandir(r as u128).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let refino=std::env::var_os("V21_S584_RADIAL_REFINO").is_some();
        for &x in outras{
            if corpo.distancia_minima_pm(x)!=0{continue;}
            if refino&&dist2(p,vizinho(p,xyz(x.min()),xyz(x.max())))?>u128::from(r).pow(2){continue;}
            println!("S584 radial interrompida: envolvente de outro broto não excluída em {p:?}, {x:?}");
            return Ok((None,k,n));
        }
        let mut mat=super::uint_volume_regional::consultar_misto(m,reg,lado,p,t,max_material).map_err(ErroPesquisaVolume::Volume)?;
        if refino&&matches!(mat.ustr,VolumeCandidato::Indeterminado{..})
           &&matches!(mat.upro,VolumeUpro::LivreQuantoUpros)&&matches!(mat.owner,OwnerCentro::Unico{..}){
            for lim in [512u64,4096,65536,300000]{
                if lim>65536&&std::env::var_os("V21_S715_RADIAL_300K").is_none(){break;}
                mat.ustr=super::malha_volume_ril::volume_uint_local_refinado(m,lado,p,lim.min(max_material)).map_err(|e|ErroPesquisaVolume::Volume(ErroVolumeRegional::Ustr(e)))?;
                if !matches!(mat.ustr,VolumeCandidato::Indeterminado{..}){break;}
            }
        }
        let diag=mat.clone();
        match avaliar(mat,p,&[]){
            AvaliacaoCentro::Livre{owner}=>{println!("S580 saltos por segmentos: {saltos}");return Ok((Some((CentroLivre{centro:p,owner,distancia2_pm:dist2(q,p)?},k,cel==celula)),k,n));},
            AvaliacaoCentro::Indeterminado=>{println!("S584 radial interrompida: {diag:?}, passo {k}, centro {p:?}, {saltos} saltos");return Ok((None,k,n));},
            AvaliacaoCentro::Ocupado{voxel}=>{
                let r2=u128::from(r).pow(2);
                if dist2(p,voxel)?>r2{return Err(ErroPesquisaVolume::Capacidade);}
                let (mut lo,mut hi)=(k,max_passo);
                while lo<hi{let mid=lo+(hi-lo+1)/2;
                    if dist2(ponto(mid)?,voxel)?<=r2{lo=mid;}else{hi=mid-1;}
                }
                // Todas as posições de k até lo contêm este
                // voxel de matéria real. Nenhuma foi ignorada
                // por amostragem ou tolerância.
                k=lo.checked_add(1).ok_or(ErroPesquisaVolume::Capacidade)?;
            }
        }
    }
    println!("S580 saltos por segmentos: {saltos}");Ok((None,k,n))
}

/// S421: se a distância dos centros é <= r_ustr+r_uint-2pm,
/// há um voxel compartilhado: escolha racional no segmento
/// entre centros na proporção (r_ustr−1):(r_uint−1);
/// distâncias aos centros <= raios−1; arredondamento a um
/// centro de voxel inteiro desloca no máximo sqrt(3)/2<1pm.
/// Logo as duas esferas discretas têm interseção. Não usar
/// a tangência contínua como prova nem supor a recíproca.
/// A cota vale para TODA caixa se todos os seus vértices
/// estiverem dentro do raio inferior de conflito.
#[cfg(feature="certificacao-numerica")]
fn soma_ustr_impossibilita_caixa(ustr:Voxel,c:Caixa,r_ustr:u64,r_uint:u64)->bool{
    let Some(r)=r_ustr.checked_add(r_uint).and_then(|v|v.checked_sub(2)) else{return false;};
    if r_ustr<1||r_uint<1{return false;}
    exclui_por_voxel(xyz(c.min()),xyz(c.max()),ustr,r)
}

/// S425: material já presente na mediadora. Pontos de 32
/// subdivisões do eixo não são uma aproximação da forma: só
/// retidos quando o próprio classificador certifica o voxel.
/// Cada voxel pode excluir uma caixa inteira de centros se
/// a esfera de qualquer centro da caixa o ocupar.
#[cfg(feature="certificacao-numerica")]
fn testemunhos_prolongamentos(f:&super::ustr_morfologia::FormaUstr)->Result<Vec<Voxel>,ErroPesquisaVolume>{
    use super::{ustr_morfologia::Extremidade,ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::OcupacaoCandidata};
    let c=f.centro();let a=xyz(c);let mut ws=vec![];
    for p in f.prolongamentos(){
        let (e,den)=match p.extremidade{
            Extremidade::Livre{ponta}=>(ponta,32i128),
            Extremidade::ContatoCandidato{vizinho}=>(vizinho,64i128),
        };
        let b=xyz(e);
        for k in 1..=32i128{
            let mut q=[0i64;3];
            for j in 0..3{q[j]=i64::try_from(i128::from(a[j])+((i128::from(b[j])-i128::from(a[j]))*k).div_euclid(den))
                .map_err(|_|ErroPesquisaVolume::Capacidade)?;}
            let w=v(q);
            let (_,ps)=f.material(w,USTR_FRONTEIRA_INICIAL).map_err(|_|ErroPesquisaVolume::Capacidade)?;
            if ps.iter().any(|(id,x)|*id==p.id&&*x==OcupacaoCandidata::Dentro){ws.push(w);}
        }
    }
    ws.sort_unstable_by_key(|w|xyz(*w));ws.dedup();Ok(ws)
}
#[cfg(feature="certificacao-numerica")]
fn caixa_impedida_por_testemunhos(c:Caixa,ws:&[Voxel],r:u64)->bool{
    let(l,h)=(xyz(c.min()),xyz(c.max()));
    ws.iter().any(|&w|exclui_por_voxel(l,h,w,r))
}



/// S431: raio esférico interno em um ponto do eixo amostrado em
/// k/64 do vetor axial DOBRADO. O ponto inteiro usa piso por
/// coordenada; deslocamento do eixo exato <sqrt(3)<2pm.
/// Os limites axiais e radiais supõem a pior combinação:
/// z∈[zlo,zhi], deslocamento perpendicular <=2pm. Para a
/// bola de raio m, exigir (zlo−m) após base, (zhi+m)
/// estritamente antes da ponta, rho+m <= raio mínimo do
/// frusto em zhi+m e a bola dentro do alcance da Ustr.
/// Nenhuma representação flutuante ou raio extrapolado.
#[cfg(feature="certificacao-numerica")]
fn margem_bola_eixo(nn:u128,k:u128)->Option<u64>{
    use super::parametros::{USTR_DIAMETRO_PM,USTR_PROTUBERANCIA_BASE_DIAM_PM,USTR_PROTUBERANCIA_PONTA_DIAM_PM,USTR_CREATION_RADIUS_PM};
    let rs=(USTR_DIAMETRO_PM/2) as u128;let rb=(USTR_PROTUBERANCIA_BASE_DIAM_PM/2) as u128;
    let rt=(USTR_PROTUBERANCIA_PONTA_DIAM_PM/2) as u128;let alc=USTR_CREATION_RADIUS_PM as u128;
    let(na,nb)=crate::medidas::raiz_limites_escalada(nn,0)?;
    let(ba,bb)=crate::medidas::raiz_limites_escalada(rs.checked_mul(rs)?.checked_sub(rb.checked_mul(rb)?)?,0)?;
    let ta=na/2;let tb=nb/2+u128::from(nb%2!=0);
    let za=na.checked_mul(k)?/64;
    let zhi0=nb.checked_mul(k)?;let zhi=(zhi0/64).checked_add(u128::from(zhi0%64!=0))?.checked_add(2)?;
    let zlo=za.checked_sub(2)?;
    let den=tb.checked_sub(ba)?;
    if den==0||rb<rt{return None;}
    let max=rb.min(zlo.checked_sub(bb)?).min(ta.checked_sub(zhi)?.checked_sub(1)?).min(alc.checked_sub(zhi)?.checked_sub(2)?);
    let mut lo=0u128;let mut hi=max;
    while lo<hi{
        let m=lo+(hi-lo)/2+1;
        let num=ta.checked_sub(zhi)?.checked_sub(m)?;
        let rad=rt.checked_add((rb-rt).checked_mul(num)?/den)?;
        if m.checked_add(2)?<=rad{lo=m;}else{hi=m-1;}
    }
    u64::try_from(lo).ok()
}
/// S431: cortar uma caixa pela esfera de distância do melhor
/// testemunho. Para cada eixo, os mínimos absolutos dos outros
/// dois eixos impõem um teto ao desvio. Mantém todos os empates;
/// só descarta pontos matematicamente mais distantes, não matéria.
#[cfg(feature="certificacao-numerica")]
fn recortar_por_raio(o:Voxel,mut l:[i64;3],mut h:[i64;3],d2:u128)
    ->Result<Option<([i64;3],[i64;3])>,ErroPesquisaVolume>{
    let a=xyz(o);
    for i in 0..3{
        let mut outros=0u128;
        for j in 0..3{if j!=i{
            let d=u128::from(a[j].abs_diff(a[j].clamp(l[j],h[j])));
            outros=outros.checked_add(d.checked_mul(d).ok_or(ErroPesquisaVolume::Capacidade)?).ok_or(ErroPesquisaVolume::Capacidade)?;
        }}
        let Some(resto)=d2.checked_sub(outros)else{return Ok(None);};
        let (raio,_)=crate::medidas::raiz_limites_escalada(resto,0).ok_or(ErroPesquisaVolume::Capacidade)?;
        let r=i128::try_from(raio).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        let lo=(i128::from(a[i])-r).max(i128::from(l[i]));
        let hi=(i128::from(a[i])+r).min(i128::from(h[i]));
        if lo>hi{return Ok(None);}
        l[i]=i64::try_from(lo).map_err(|_|ErroPesquisaVolume::Capacidade)?;
        h[i]=i64::try_from(hi).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    }
    Ok(Some((l,h)))
}

/// S427: cada extremidade certifica um CUBO inteiramente
/// contido no mesmo frusto convexo, pelos oito cantos. O fecho
/// convexo dos dois cubos contém o segmento mais uma bola de
/// raio margem. Para centro q a distância <= R+margem-2pm
/// desse segmento, escolher ponto racional/real na bola
/// interna a m-1pm do eixo e <= R-1pm de q; arredondar ao
/// voxel mais próximo desloca <1pm. Há, logo, voxel comum.
/// Não é cápsula externa, nem aproximação do corpo para
/// permitir passagem. A interseção é uma prova suficiente.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug)]
struct SegmentoInterno{a:Voxel,b:Voxel,margem:u64,margem_b:u64}
#[cfg(feature="certificacao-numerica")]
fn cubo_dentro_frusto(f:&super::ustr_morfologia::FormaUstr,p:&super::ustr_morfologia::Prolongamento,q:Voxel,m:u64)
    ->Result<bool,ErroPesquisaVolume>{
    use super::{ustr_morfologia::Extremidade,ustr_ocupacao::{classificar_frusto,classificar_frusto_livre,OcupacaoCandidata},ustr_material_rede::USTR_FRONTEIRA_INICIAL};
    let k=i64::try_from(m).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    for x in [-k,k]{for y in [-k,k]{for z in [-k,k]{
        let w=q.deslocar(x,y,z).ok_or(ErroPesquisaVolume::Capacidade)?;
        let r=match p.extremidade{
            Extremidade::Livre{ponta}=>classificar_frusto_livre(f.centro(),ponta,w),
            Extremidade::ContatoCandidato{vizinho}=>classificar_frusto(f.centro(),vizinho,w,USTR_FRONTEIRA_INICIAL),
        }.map_err(|_|ErroPesquisaVolume::Capacidade)?;
        if r!=OcupacaoCandidata::Dentro{return Ok(false);}
    }}}
    Ok(true)
}
#[cfg(feature="certificacao-numerica")]
fn segmentos_internos(f:&super::ustr_morfologia::FormaUstr)->Result<Vec<SegmentoInterno>,ErroPesquisaVolume>{
    use super::ustr_morfologia::Extremidade;
    let a=xyz(f.centro());let teto=(super::parametros::USTR_PROTUBERANCIA_BASE_DIAM_PM/2) as u64;
    let mut out=vec![];
    for p in f.prolongamentos(){
        let(e,den)=match p.extremidade{Extremidade::Livre{ponta}=>(ponta,32i128),Extremidade::ContatoCandidato{vizinho}=>(vizinho,64i128)};
        let b=xyz(e);let mut pts=vec![];
        let fator=64/den;let mut nn=0u128;
        for i in 0..3{let n=(i128::from(b[i])-i128::from(a[i]))*fator;nn=nn.checked_add(n.unsigned_abs().checked_mul(n.unsigned_abs()).ok_or(ErroPesquisaVolume::Capacidade)?).ok_or(ErroPesquisaVolume::Capacidade)?;}
        for k in 1..32i128{
            let mut q=[0i64;3];for j in 0..3{
                q[j]=i64::try_from(i128::from(a[j])+((i128::from(b[j])-i128::from(a[j]))*k).div_euclid(den)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
            }
            let q=v(q);if !cubo_dentro_frusto(f,p,q,1)?{continue;}
            let(mut lo,mut hi)=(1u64,teto);
            while lo<hi{let m=lo+(hi-lo)/2+1;
                if cubo_dentro_frusto(f,p,q,m)?{lo=m;}else{hi=m-1;}}
            // O máximo de duas bolas internas independentemente
            // provadas (cubo S427 e margem axial S431) é seguro.
            let bola=margem_bola_eixo(nn,k as u128).unwrap_or(0);
            pts.push((q,lo.max(bola)));
        }
        if let (Some(&(a,ma)),Some(&(b,mb)))=(pts.first(),pts.last()){
            out.push(SegmentoInterno{a,b,margem:ma,margem_b:mb});
            let mut ids=(0..pts.len()).step_by(5).collect::<Vec<_>>();if ids.last()!=Some(&(pts.len()-1)){ids.push(pts.len()-1);}
            for w in ids.windows(2){let(a,ma)=pts[w[0]];let(b,mb)=pts[w[1]];out.push(SegmentoInterno{a,b,margem:ma,margem_b:mb});}
        }
    }
    // Segmentar é somente uma ordem de prova. O corpo original
    // continua integralmente consultado para toda posição aceita.
    Ok(out)
}
#[cfg(feature="certificacao-numerica")]
fn perto_segmento(q:Voxel,s:SegmentoInterno,r:u64)->bool{
    let f=||->Option<bool>{
        let ra=i128::from(r).checked_add(i128::from(s.margem))?.checked_sub(2)?;
        let rb=i128::from(r).checked_add(i128::from(s.margem_b))?.checked_sub(2)?;
        if ra<0||rb<0{return None;}
        let ra2=ra.checked_mul(ra)?;let rb2=rb.checked_mul(rb)?;
        let delta=|a:Voxel,b:Voxel|-> [i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]};
        let dot=|a:[i128;3],b:[i128;3]|->Option<i128>{a.into_iter().zip(b).try_fold(0i128,|z,(x,y)|z.checked_add(x.checked_mul(y)?))};
        let n=delta(s.a,s.b);let w=delta(s.a,q);let nn=dot(n,n)?;let h=dot(w,n)?;
        let ww=dot(w,w)?;let wb=delta(s.b,q);
        if ww<=ra2||dot(wb,wb)?<=rb2{return Some(true);}
        // S433: as bolas dos dois extremos e seu fecho convexo
        // estão no mesmo frusto. Em t∈[0,1], raio interno m(t)
        // é a interpolação linear das margens certificadas.
        // Distância²−(R+m(t)−2)² é quadrática; seus extremos
        // já foram testados. Se convexa, testar mínimo interno
        // por produto exato, sem divisão/flutuação.
        let dr=rb.checked_sub(ra)?;let den=nn.checked_sub(dr.checked_mul(dr)?)?;
        if den<=0{return Some(false);}
        let k=h.checked_add(ra.checked_mul(dr)?)?;
        if k<=0||k>=den{return Some(false);}
        let left=ww.checked_sub(ra2)?.checked_mul(den)?;
        Some(left<=k.checked_mul(k)?)
    };
    s.margem>=1&&s.margem_b>=1&&f().unwrap_or(false)
}
#[cfg(feature="certificacao-numerica")]
fn caixa_impedida_segmentos(c:Caixa,ss:&[SegmentoInterno],r:u64)->bool{
    let l=xyz(c.min());let h=xyz(c.max());
    for &s in ss{
        // AABB do segmento dilatado é condição necessária barata.
        let rr=i128::from(r)+i128::from(s.margem.max(s.margem_b))-2;
        if rr<0{continue;}
        let a=xyz(s.a);let b=xyz(s.b);
        if (0..3).any(|i|i128::from(l[i])<i128::from(a[i].min(b[i]))-rr||i128::from(h[i])>i128::from(a[i].max(b[i]))+rr){continue;}
        // Distância a segmento é convexa: seu subnível cápsula
        // convexo inclui a caixa se inclui todos os oito vértices.
        let mut todos=true;
        'cantos:for x in [l[0],h[0]]{for y in [l[1],h[1]]{for z in [l[2],h[2]]{
            if !perto_segmento(Voxel::novo(x,y,z),s,r){todos=false;break 'cantos;}
        }}}
        if todos{return true;}
    }
    false
}

/// S417: consulta exclusivamente material na célula da demanda
/// cujo relógio dependente venceu. O instante inferior é só ponto
/// de LEITURA de matéria, autorizado pela prova de estabilidade de
/// toda a envolvente das esferas possíveis; não é quantum do evento.
#[cfg(feature="certificacao-numerica")]
fn caixa_corpos_possiveis(dominio:Caixa)->Result<Caixa,ErroPesquisaVolume>{
    let r=UINT_DIAMETRO_PM/2;
    let l=dominio.min().deslocar(-r,-r,-r).ok_or(ErroPesquisaVolume::Capacidade)?;
    let h=dominio.max().deslocar(r,r,r).ok_or(ErroPesquisaVolume::Capacidade)?;
    Caixa::nova(l,h).map_err(|_|ErroPesquisaVolume::Capacidade)
}
/// S752: EXCLUSÃO geométrica, sem filtro RIL e sem posição aceita.
/// Só soma nominal e trilhos internos certificados da mãe. A cota
/// é condicional à permanência dessa matéria no instante considerado.
/// Não serve para publicar eventos enquanto essa condição não for provada.
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_cota_geometrica_mae(
    f:&super::ustr_morfologia::FormaUstr,origem:Voxel,limite:u64,alcance:u64
)->Result<(u128,u64,usize),ErroPesquisaVolume>{
    let r=(UINT_DIAMETRO_PM/2) as u64;
    let ru=(super::parametros::USTR_DIAMETRO_PM/2) as u64;
    let a=f.centro();
    let d=crate::medidas::raiz_inteira_teto(dist2(a,origem)?);
    let l=u128::from(ru.checked_add(r).and_then(|v|v.checked_sub(2)).ok_or(ErroPesquisaVolume::Capacidade)?).saturating_sub(d);
    let piso=l.checked_mul(l).ok_or(ErroPesquisaVolume::Capacidade)?;
    let dominio=Caixa::ponto(origem).expandir(u128::from(alcance)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    let ss=segmentos_internos(f)?;
    let res=buscar_por_cota(origem,dominio,r,limite,piso,&[],0,
        |b|Ok(!soma_ustr_impossibilita_caixa(a,b,ru,r)&&!caixa_impedida_segmentos(b,&ss,r)),
        |_|Ok(true),|_,_|Ok(AvaliacaoCentro::Indeterminado))?;
    assert!(res.mais_proximos.is_empty());
    // Exterior do cubo a distância >= alcance+1; no interior
    // todos centros inferiores à menor pendência foram excluídos.
    let fora=u128::from(alcance).checked_add(1).and_then(|x|x.checked_mul(x)).ok_or(ErroPesquisaVolume::Capacidade)?;
    let cota=res.menor_pendente.unwrap_or(fora).min(fora).max(piso);
    Ok((cota,res.caixas,ss.len()))
}
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_cota_trilhos_mae(
    f:&super::ustr_morfologia::FormaUstr,origem:Voxel,limite:u64,alcance:u64
)->Result<(u128,u64,usize),ErroPesquisaVolume>{
    let r=(UINT_DIAMETRO_PM/2) as u64;
    let piso=0u128;
    let dominio=Caixa::ponto(origem).expandir(u128::from(alcance)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    let ss=segmentos_internos(f)?;
    let res=buscar_por_cota(origem,dominio,r,limite,piso,&[],0,
        |b|Ok(!caixa_impedida_segmentos(b,&ss,r)),
        |_|Ok(true),|_,_|Ok(AvaliacaoCentro::Indeterminado))?;
    assert!(res.mais_proximos.is_empty());
    // Exterior do cubo a distância >= alcance+1; no interior
    // todos centros inferiores à menor pendência foram excluídos.
    let fora=u128::from(alcance).checked_add(1).and_then(|x|x.checked_mul(x)).ok_or(ErroPesquisaVolume::Capacidade)?;
    let cota=res.menor_pendente.unwrap_or(fora).min(fora).max(piso);
    Ok((cota,res.caixas,ss.len()))
}
/// S766: ampliar o crivo dos trilhos fixos a todas as formas
/// relevantes no mapa. Somente voxels internos certificados;
/// nenhuma conclusão sobre formas futuras ou células RIL.
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_cota_trilhos_regionais(m:&MalhaRegionalIndexada,mae:u64,origem:Voxel,limite:u64,alcance:u64)
->Result<(u128,u64,usize,usize),ErroPesquisaVolume>{
    let r=(UINT_DIAMETRO_PM/2) as u64;
    let dominio=Caixa::ponto(origem).expandir(u128::from(alcance)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    let corpos=dominio.expandir(u128::from(r)).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    let formas=m.formas_para_caixa(corpos.min(),corpos.max(),1024).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    let (_,mf)=formas.iter().find(|(id,_)|*id==mae).ok_or(ErroPesquisaVolume::Capacidade)?;
    let (piso,_,_)=sondar_cota_trilhos_mae(mf,origem,50_000,alcance)?;
    let mut ss=segmentos_internos(mf)?;
    for (id,f) in &formas{if *id!=mae{ss.extend(segmentos_internos(f)?);}}
    let res=buscar_por_cota(origem,dominio,r,limite,piso,&[],0,
        |b|Ok(!caixa_impedida_segmentos(b,&ss,r)),
        |_|Ok(true),|_,_|Ok(AvaliacaoCentro::Indeterminado))?;
    assert!(res.mais_proximos.is_empty());
    let fora=u128::from(alcance).checked_add(1).and_then(|x|x.checked_mul(x)).ok_or(ErroPesquisaVolume::Capacidade)?;
    Ok((res.menor_pendente.unwrap_or(fora).min(fora).max(piso),res.caixas,ss.len(),formas.len()))
}
#[cfg(feature="certificacao-numerica")]
pub(super) fn pesquisar_ril_misto_intervalar(
    m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    lado:UtrdAuditiva,mediadora:u64,campo:&CampoRilCandidato,celula:CelulaRil,
    li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,limite:u64,max_caixas_material:u64
)->Result<Option<ResultadoPesquisaVolume>,ErroPesquisaVolume>{
    if li.minimo>li.maximo{return Err(ErroPesquisaVolume::Capacidade);}
    let Some(c)=campo.caixa_celula(celula).map_err(ErroPesquisaVolume::Carta)?else{
        return Ok(Some(ResultadoPesquisaVolume{mais_proximos:vec![],exato:true,caixas:0,menor_pendente:None}));
    };
    let corpos=caixa_corpos_possiveis(c)?;
    // A primeira consulta não tem outras Uints. A estática das
    // Ustrs e a não existência de efeito material concorrente são
    // guardas adicionais do motor antes de entrar nesta função.
    if !reg.material_estavel_em_caixa(corpos,li.minimo,li.maximo)
        .map_err(|e|ErroPesquisaVolume::Volume(ErroVolumeRegional::Crescimento(e)))?{return Ok(None);}
    let origem=m.snapshot().centro(mediadora).ok_or(ErroPesquisaVolume::Capacidade)?;
    let r=(UINT_DIAMETRO_PM/2) as u64;
    let ru=(super::parametros::USTR_DIAMETRO_PM/2) as u64;
    // O soma real da mediadora ocupa sua esfera pela regra
    // classificar_soma; mesmo que seu voxel tenha outro dono,
    // matéria compartilhada continua impedindo a nova Uint.
    let raio_colisao=ru.checked_add(r).and_then(|v|v.checked_sub(2)).ok_or(ErroPesquisaVolume::Capacidade)?;
    let piso=u128::from(raio_colisao).pow(2).checked_add(1).ok_or(ErroPesquisaVolume::Capacidade)?;
    let sondas=sondas_radiais(origem,c,ru.checked_add(r).and_then(|v|v.checked_add(1)).ok_or(ErroPesquisaVolume::Capacidade)?)?;
    let forma=m.snapshot().forma(mediadora).map_err(|_|ErroPesquisaVolume::Capacidade)?;
    let segmentos=segmentos_internos(&forma)?;
    println!("S427 {} segmentos internos com cubos de extremos certificados; margens {:?}pm",segmentos.len(),segmentos.iter().map(|s|s.margem.min(s.margem_b)).min().zip(segmentos.iter().map(|s|s.margem.max(s.margem_b)).max()));
    println!("S423 domínio real {:?}, origem {:?}, piso de distância² {piso}, {} sondas não decisórias",c,origem,sondas.len());
    let cache=super::uint_volume_regional::CacheUprosJanela::novo(reg,li.minimo,corpos).map_err(ErroPesquisaVolume::Volume)?;
    let (total,relevantes)=cache.contagens();
    // Confronto de identidade/estado de testemunho antes de usar
    // cache no crivo. Todas as caixas são cobertas pela envolvente.
    let mut comparadas=0u64;
    for &p in sondas.iter().step_by((sondas.len()/64).max(1)){
        let old=super::uint_volume_regional::volume_upros_misto(reg,p,li.minimo,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?;
        let new=cache.consultar(p,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?;
        if old!=new{return Err(ErroPesquisaVolume::Capacidade);}
        // S440: a mesma cache cobre a semente e raios em
        // desenvolvimento, no mesmo intervalo de matéria estável.
        // Comparar com consulta integral de identidade e testemunho.
        for r in [500_000i64,3_000_000i64]{
            let original=super::uint_volume_regional::volume_upros_misto_raio(reg,p,li.minimo,r,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?;
            let cached=cache.consultar_raio(p,r,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?;
            if original!=cached{return Err(ErroPesquisaVolume::Capacidade);}
        }
        comparadas+=1;
    }
    println!("S429 cache local Upros: peças {total}, relevantes {relevantes}, {comparadas} consultas inteiramente iguais às originais");
    println!("S440 cache local também cotejada contra volume misto integral em {} crivos de dois raios menores",comparadas*2);
    let(mut refinadas,mut livres_refinadas)=(0u64,0u64);
    let result=buscar_por_cota(origem,c,r,limite,piso,&sondas,4096,
        |b|{if soma_ustr_impossibilita_caixa(origem,b,ru,r)||caixa_impedida_segmentos(b,&segmentos,r){Ok(false)}else{campo.caixa_pode_ter_celula(celula,b).map_err(ErroPesquisaVolume::Carta)}},
        |p|Ok(campo.localizar(p).map_err(ErroPesquisaVolume::Carta)?==Some(celula)),
        |p,refinar|{
            let mut q=ConsultaRegional{
                owner:super::uint_volume_regional::owner_centro(m,p).map_err(ErroPesquisaVolume::Volume)?,
                ustr:super::malha_volume_ril::volume_uint_local(m,lado,p).map_err(|e|ErroPesquisaVolume::Volume(ErroVolumeRegional::Ustr(e)))?,
                upro:cache.consultar(p,max_caixas_material).map_err(ErroPesquisaVolume::Volume)?,
            };
            // S434: refinar sondas (testemunho superior) ou folha exata,
            // e só se o resto do crivo material está resolvido.
            // Todas as caixas potencialmente melhores/empatadas
            // continuam na busca; pendências não viram ausência.
            if matches!(q.ustr,VolumeCandidato::Indeterminado{..})
                &&matches!(q.upro,VolumeUpro::LivreQuantoUpros)&&matches!(q.owner,OwnerCentro::Unico{..})
                &&refinar{
                refinadas+=1;
                q.ustr=super::malha_volume_ril::volume_uint_local_refinado(m,lado,p,max_caixas_material.min(512))
                    .map_err(|e|ErroPesquisaVolume::Volume(ErroVolumeRegional::Ustr(e)))?;
                livres_refinadas+=u64::from(q.ustr==VolumeCandidato::LivreQuantoAsUstrsCandidatas);
            }
            Ok(avaliar(q,p,&[]))
        })?;
    println!("S434 crivos refinados={refinadas} livres comprovadas={livres_refinadas}; nenhum testemunho escolhe posição");
    Ok(Some(result))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s421_cota_discreta_de_colisao_verificada_por_voxels(){
        let o=Voxel::novo(0,0,0);let mut n=0;
        for a in 1..=4u64{for b in 1..=4u64{
            let r=(a+b-2) as i64;
            for x in -r..=r{for y in -r..=r{for z in -r..=r{
                let p=Voxel::novo(x,y,z);
                if !soma_ustr_impossibilita_caixa(o,Caixa::ponto(p),a,b){continue;}
                // Testemunho discreto independente: varrer a esfera
                // menor. Não usa a fórmula geométrica testada.
                let mut w=false;
                let ai=a as i64;
                'prova:for qx in -ai..=ai{for qy in -ai..=ai{for qz in -ai..=ai{
                    let q=Voxel::novo(qx,qy,qz);
                    if dist2(o,q).unwrap()<=u128::from(a).pow(2)&&dist2(p,q).unwrap()<=u128::from(b).pow(2){w=true;break 'prova;}
                }}}
                assert!(w);n+=1;
            }}}
        }}
        let r=11_499_998i64;
        assert!(soma_ustr_impossibilita_caixa(o,Caixa::ponto(Voxel::novo(r,0,0)),4_000_000,7_500_000));
        assert!(!soma_ustr_impossibilita_caixa(o,Caixa::ponto(Voxel::novo(r+1,0,0)),4_000_000,7_500_000));
        let b=Caixa::nova(Voxel::novo(-1,-1,-1),Voxel::novo(1,1,1)).unwrap();
        assert!(soma_ustr_impossibilita_caixa(o,b,3,3));
        println!("S421 {n} centros com interseção garantida cotejados por busca de voxel independente; cota 2pm segura, não regra de contato");
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s417_dominio_material_inclui_todo_corpo_um_pm(){
        let d=Caixa::nova(Voxel::novo(1,2,3),Voxel::novo(4,5,6)).unwrap();
        let x=caixa_corpos_possiveis(d).unwrap();let r=UINT_DIAMETRO_PM/2;
        assert_eq!(x.min(),Voxel::novo(1-r,2-r,3-r));
        assert_eq!(x.max(),Voxel::novo(4+r,5+r,6+r));
        assert_eq!(caixa_corpos_possiveis(Caixa::nova(Voxel::novo(i64::MIN,0,0),Voxel::novo(i64::MIN,0,0)).unwrap()),Err(ErroPesquisaVolume::Capacidade));
        println!("S417 envolvente completa de corpos possíveis, fronteira de 1pm e overflow");
    }
    #[test]
    fn s218_busca_exata_contra_varredura_sem_eixo_privilegiado(){
        let o=Voxel::novo(0,0,0);let r=3;let dominio=Caixa::nova(Voxel::novo(-5,-5,-5),Voxel::novo(5,5,5)).unwrap();
        let bloqueados=[o,Voxel::novo(0,0,3),Voxel::novo(0,0,-3)];
        let mat=|p:Voxel|->Result<AvaliacaoCentro,ErroPesquisaVolume>{
            for w in bloqueados{if dist2(p,w)?<=u128::from(r).pow(2){return Ok(AvaliacaoCentro::Ocupado{voxel:w});}}
            Ok(AvaliacaoCentro::Livre{owner:1})
        };
        let x=buscar(o,dominio,r,10000,|_|Ok(true),|_|Ok(true),mat).unwrap();assert!(x.exato);
        let mut b=vec![];
        for x in -5..=5{for y in -5..=5{for z in -5..=5{let p=Voxel::novo(x,y,z);if let AvaliacaoCentro::Livre{owner}=mat(p).unwrap(){b.push(CentroLivre{centro:p,owner,distancia2_pm:dist2(o,p).unwrap()});}}}}
        let menor=b.iter().map(|x|x.distancia2_pm).min().unwrap();b.retain(|x|x.distancia2_pm==menor);b.sort_unstable_by_key(|x|xyz(x.centro));assert_eq!(x.mais_proximos,b);
        let y=buscar(o,dominio,r,1,|_|Ok(true),|_|Ok(true),mat).unwrap();assert!(!y.exato);
        // Uma posição indecidida mais próxima não pode ser ignorada
        // para declarar uma candidata mais distante a "mais próxima".
        let z=buscar(o,dominio,r,10000,|_|Ok(true),|_|Ok(true),|p|if p==o{Ok(AvaliacaoCentro::Indeterminado)}else{Ok(AvaliacaoCentro::Livre{owner:1})}).unwrap();assert!(!z.exato);
        println!("S218 {} centros mais próximos empatados, caixa exclui por voxel real, orçamento ou indeterminação não autoriza nascimento",b.len());
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s423_cota_e_sondas_nao_eliminam_empates(){
        let o=Voxel::novo(0,0,0);let d=Caixa::nova(Voxel::novo(-5,-5,-5),Voxel::novo(5,5,5)).unwrap();let r=3u64;
        let mat=|q|if dist2(o,q).unwrap()<=9{Ok(AvaliacaoCentro::Ocupado{voxel:o})}else{Ok(AvaliacaoCentro::Livre{owner:1})};
        let refi=buscar(o,d,r,10000,|_|Ok(true),|_|Ok(true),mat).unwrap();
        let x=buscar_por_cota(o,d,r,10000,10,&[Voxel::novo(3,1,0)],0,|_|Ok(true),|_|Ok(true),|p,_|mat(p)).unwrap();
        assert!(x.exato&&refi.exato);assert_eq!(x.mais_proximos,refi.mais_proximos);
        let y=buscar_por_cota(o,d,r,0,10,&[Voxel::novo(3,1,0)],0,|_|Ok(true),|_|Ok(true),|p,_|mat(p)).unwrap();
        assert!(!y.exato&&y.menor_pendente==Some(10)&&y.mais_proximos.len()==1);
        let z=buscar_por_cota(o,d,r,10000,10,&[],0,|b|Ok(!exclui_por_voxel(xyz(b.min()),xyz(b.max()),o,r)),|_|Ok(true),|p,_|mat(p)).unwrap();
        assert!(z.exato);assert_eq!(z.mais_proximos,refi.mais_proximos);
        println!("S423 {} centros empatados preservados; testemunho isolado não autoriza escolha; piso e prioridade apenas provas",x.mais_proximos.len());
    }



    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s425_testemunhos_preservam_todos_centros_e_empates(){
        let o=Voxel::novo(0,0,0);
        let d=Caixa::nova(Voxel::novo(-5,-5,-5),Voxel::novo(5,5,5)).unwrap();
        let r=3u64;let ws=[o,Voxel::novo(3,0,0),Voxel::novo(-3,0,0),Voxel::novo(0,3,0)];
        let mat=|q|{for w in ws{if dist2(w,q)?<=u128::from(r).pow(2){return Ok(AvaliacaoCentro::Ocupado{voxel:w});}}
            Ok(AvaliacaoCentro::Livre{owner:1})};
        let refi=buscar(o,d,r,10000,|_|Ok(true),|_|Ok(true),mat).unwrap();
        let x=buscar_por_cota(o,d,r,10000,10,&[],0,|b|Ok(!caixa_impedida_por_testemunhos(b,&ws,r)),|_|Ok(true),|p,_|mat(p)).unwrap();
        assert!(x.exato&&refi.exato);assert_eq!(x.mais_proximos,refi.mais_proximos);
        let mut n=0;
        for x in -5..=5{for y in -5..=5{for z in -5..=5{
            let b=Caixa::nova(Voxel::novo(x,y,z),Voxel::novo(x+1,y+1,z+1)).unwrap();
            if caixa_impedida_por_testemunhos(b,&ws,r){
                for i in x..=x+1{for j in y..=y+1{for k in z..=z+1{
                    assert!(matches!(mat(Voxel::novo(i,j,k)).unwrap(),AvaliacaoCentro::Ocupado{..}));n+=1;
                }}}
            }
        }}}
        println!("S425 {n} centros excluídos confirmados por varredura, {} empates preservados, {} caixas contra {}",x.mais_proximos.len(),x.caixas,refi.caixas);
    }


    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s427_segmento_interno_certifica_interseccao_discreta(){
        // Material independente: caixa inteira [-4..4]×[-2..2]×[-2..2]
        // que contém segmento [-2..2] no eixo x mais cubo de margem 2.
        let s=SegmentoInterno{a:Voxel::novo(-2,0,0),b:Voxel::novo(2,0,0),margem:2,margem_b:2};let r=3u64;
        let mut n=0;
        for x in -7..=7{for y in -7..=7{for z in -7..=7{
            let q=Voxel::novo(x,y,z);
            if perto_segmento(q,s,r){
                let mut encontrou=false;
                'mat:for a in -4..=4{for b in -2..=2{for c in -2..=2{
                    if dist2(q,Voxel::novo(a,b,c)).unwrap()<=u128::from(r).pow(2){encontrou=true;break 'mat;}
                }}}
                assert!(encontrou);n+=1;
            }
        }}}
        let mut nc=0;
        for x in -6..=6{for y in -6..=6{for z in -6..=6{
            let b=Caixa::nova(Voxel::novo(x,y,z),Voxel::novo(x+1,y+1,z+1)).unwrap();
            if caixa_impedida_segmentos(b,&[s],r){
                for i in x..=x+1{for j in y..=y+1{for k in z..=z+1{
                    assert!(perto_segmento(Voxel::novo(i,j,k),s,r));nc+=1;
                }}}
            }
        }}}
        assert!(!perto_segmento(Voxel::novo(i64::MAX,i64::MIN,0),s,r));
        println!("S427 {n} centros e {nc} cantos excluídos por testemunho discreto independente; nenhuma colisão presumida");
    }


    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s431_recorte_e_bola_axial_preservam_provas(){
        use super::super::ustr_ocupacao::{classificar_frusto_livre,OcupacaoCandidata};
        let o=Voxel::novo(0,0,0);
        let e=Voxel::novo(21_000_000,0,0);
        let nn=42_000_000u128.pow(2);let mut n=0;
        for k in 1..32u128{
            let Some(m)=margem_bola_eixo(nn,k)else{continue;};if m==0{continue;}
            let q=Voxel::novo((42_000_000u128*k/64) as i64,0,0);let r=m as i64;
            for x in [-r,-r/2,0,r/2,r]{for y in [-r,-r/2,0,r/2,r]{for z in [-r,-r/2,0,r/2,r]{
                if u128::from(x.unsigned_abs()).pow(2)+u128::from(y.unsigned_abs()).pow(2)+u128::from(z.unsigned_abs()).pow(2)>u128::from(m).pow(2){continue;}
                let p=q.deslocar(x,y,z).unwrap();assert_eq!(classificar_frusto_livre(o,e,p).unwrap(),OcupacaoCandidata::Dentro);n+=1;
            }}}
        }
        assert!(n>0);let mut nc=0;
        for x in -5..=5{for y in -5..=5{for z in -5..=5{
            let l=[x,y,z];let h=[x+3,y+3,z+3];
            for lim in [0,3,10,21,50]{
                let c=recortar_por_raio(o,l,h,lim).unwrap();
                for a in l[0]..=h[0]{for b in l[1]..=h[1]{for c0 in l[2]..=h[2]{
                    if dist2(o,Voxel::novo(a,b,c0)).unwrap()<=lim{
                        let (a0,b0)=c.unwrap();assert!((a0[0]..=b0[0]).contains(&a)&&(a0[1]..=b0[1]).contains(&b)&&(a0[2]..=b0[2]).contains(&c0));nc+=1;
                    }
                }}}
            }
        }}}
        println!("S431 {n} voxels de bolas internas conferidos pelo frusto exato, {nc} centros dentro da distância inclusive empates preservados");
    }


    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s433_capsula_interna_variavel_cotejada_com_feixo_convexo_de_cubos(){
        use rug::Rational;
        let s=SegmentoInterno{a:Voxel::novo(-3,0,0),b:Voxel::novo(3,0,0),margem:2,margem_b:4};
        // Oráculo separado: fecho convexo de cubos de margens
        // 2 e 4. Para cada voxel testar existência de t por
        // inequações LINEARES em coordenadas, não cápsula.
        let dentro=|p:Voxel|{
            let mut lo=Rational::from(0);let mut hi=Rational::from(1);
            let l=[-5i64,-2,-2];let h=[-1i64,2,2];
            let lb=[-1i64,-4,-4];let hb=[7i64,4,4];
            let q=xyz(p);
            for i in 0..3{
                for (a,b) in [(lb[i]-l[i],q[i]-l[i]),(h[i]-hb[i],h[i]-q[i])]{
                    // a*t<=b
                    if a==0{if b<0{return false;}continue;}
                    let z=Rational::from((b,a));
                    if a>0{hi=hi.min(z);}else{lo=lo.max(z);}
                    if lo>hi{return false;}
                }
            }
            true
        };
        let mut material=vec![];
        for x in -5..=7{for y in -4..=4{for z in -4..=4{
            let q=Voxel::novo(x,y,z);if dentro(q){material.push(q);}
        }}}
        let mut n=0;let mut a_mais=0;
        let antiga=SegmentoInterno{margem_b:2,..s};
        let r=3u64;
        for x in -9..=11{for y in -8..=8{for z in -8..=8{
            let q=Voxel::novo(x,y,z);
            if perto_segmento(q,s,r){
                assert!(material.iter().any(|&p|dist2(p,q).unwrap()<=u128::from(r).pow(2)));
                n+=1;if !perto_segmento(q,antiga,r){a_mais+=1;}
            }
            if perto_segmento(q,antiga,r){assert!(perto_segmento(q,s,r));}
        }}}
        assert!(a_mais>0);
        // Invariância da orientação do segmento e raios extremos.
        let inv=SegmentoInterno{a:s.b,b:s.a,margem:s.margem_b,margem_b:s.margem};
        for x in -9..=11{for y in -8..=8{for z in -8..=8{
            let q=Voxel::novo(x,y,z);assert_eq!(perto_segmento(q,s,r),perto_segmento(q,inv,r));
        }}}
        println!("S433 {n} centros provados no oráculo de voxels do fecho convexo de cubos, {a_mais} adicionais sobre raio constante mínimo; orientação invariável");
    }


    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s434_refino_de_testemunha_nao_substitui_busca_exata(){
        let o=Voxel::novo(0,0,0);let d=Caixa::nova(Voxel::novo(-5,-5,-5),Voxel::novo(5,5,5)).unwrap();let r=3u64;
        let mat=|p|if dist2(o,p).unwrap()<=9{Ok(AvaliacaoCentro::Ocupado{voxel:o})}else{Ok(AvaliacaoCentro::Livre{owner:1})};
        let q=Voxel::novo(5,5,5);
        let inicial=buscar_por_cota(o,d,r,0,10,&[q],0,|_|Ok(true),|_|Ok(true),|p,_|mat(p)).unwrap();
        let melhor=buscar_por_cota(o,d,r,0,10,&[q],4096,|_|Ok(true),|_|Ok(true),|p,_|mat(p)).unwrap();
        assert!(!inicial.exato&&!melhor.exato);assert!(melhor.mais_proximos[0].distancia2_pm<inicial.mais_proximos[0].distancia2_pm);
        let x=buscar_por_cota(o,d,r,10000,10,&[q],4096,|_|Ok(true),|_|Ok(true),|p,_|mat(p)).unwrap();
        let refi=buscar(o,d,r,10000,|_|Ok(true),|_|Ok(true),mat).unwrap();
        assert!(x.exato&&refi.exato);assert_eq!(x.mais_proximos,refi.mais_proximos);
        println!("S434 testemunha melhorada sem escolher a posição, {} empates reais preservados contra oráculo",x.mais_proximos.len());
    }

}
