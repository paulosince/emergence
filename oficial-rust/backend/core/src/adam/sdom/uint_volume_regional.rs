//! S210: consulta conjunta para uma proposta de soma Uint em espaço
//! regional congelado. Ownership do CENTRO não é prova de volume.
//! A esfera de 15µm não pode ocupar voxel de outra unidade, inclusive
//! Upro que efetivamente cresceu. Nenhum endereço é escolhido aqui.
use crate::{Voxel,espaco::influencia::Caixa};
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
use super::{malha_snapshot_indice::{MalhaRegionalIndexada,ErroIndiceMaterial},malha_volume_ril::{volume_uint_local,ErroVolumeMalha},
    ustr_volume_uint::VolumeCandidato,upro_material_dinamico::{MaterialUprosCandidato,ErroMapaUpro},
    upro_geometria::{TrechoUpro,ErroUproGeom},parametros::{UINT_DIAMETRO_PM,USTR_CREATION_RADIUS_PM}};
const R:i64=UINT_DIAMETRO_PM/2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroVolumeRegional{Indice(ErroIndiceMaterial),Ustr(ErroVolumeMalha),Upro(ErroMapaUpro),Geometria(ErroUproGeom),Crescimento(super::crescimento_regional_candidato::ErroPrimario),Capacidade}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum OwnerCentro{Lacuna,Unico{ustr:u64},Fronteira(Vec<u64>)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VolumeUpro{LivreQuantoUpros,Colisao{segmento:u64,voxel:Voxel},Indeterminado{segmento:u64}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConsultaRegional{pub owner:OwnerCentro,pub ustr:VolumeCandidato,pub upro:VolumeUpro}
fn q(a:Voxel,b:Voxel)->Option<u128>{
    let d=[a.x.abs_diff(b.x),a.y.abs_diff(b.y),a.z.abs_diff(b.z)];
    d.into_iter().try_fold(0u128,|x,k|x.checked_add(u128::from(k).pow(2)))
}
pub fn owner_centro(m:&MalhaRegionalIndexada,p:Voxel)->Result<OwnerCentro,ErroVolumeRegional>{
    // Mesmo alcance inicial de 25µm da definição de território,
    // não uma consulta de ocupação ou captação.
    let mut melhor=None;let mut ids=vec![];
    for (id,c) in m.centros_para_esfera(p,0).map_err(ErroVolumeRegional::Indice)?{
        let d=q(c,p).ok_or(ErroVolumeRegional::Capacidade)?;
        if d> (USTR_CREATION_RADIUS_PM as u128).pow(2){continue;}
        if melhor.is_none_or(|x|d<x){melhor=Some(d);ids.clear();ids.push(id);}else if melhor==Some(d){ids.push(id);}
    }
    Ok(match ids.len(){0=>OwnerCentro::Lacuna,1=>OwnerCentro::Unico{ustr:ids[0]},_=>OwnerCentro::Fronteira(ids)})
}
fn esfera_contem_raio(c:Voxel,p:Voxel,r:i64)->bool{q(c,p).is_some_and(|v|v<=(r as u128).pow(2))}
#[cfg(test)]
fn esfera_contem(c:Voxel,p:Voxel)->bool{esfera_contem_raio(c,p,R)}
fn esfera_fora_raio(c:Voxel,l:[i64;3],h:[i64;3],r:i64)->bool{
    let v=[c.x,c.y,c.z];let d=std::array::from_fn::<_,3,_>(|k|if v[k]<l[k]{v[k].abs_diff(l[k])}else if v[k]>h[k]{v[k].abs_diff(h[k])}else{0});
    d.iter().any(|&x|x>r as u64)||d.into_iter().map(|x|u128::from(x).pow(2)).sum::<u128>()>(r as u128).pow(2)
}
fn validar_raio(r:i64)->Result<(),ErroVolumeRegional>{
    if r<=0||r>R{return Err(ErroVolumeRegional::Capacidade);}Ok(())
}
fn vox(x:[i64;3])->Voxel{Voxel::novo(x[0],x[1],x[2])}
fn coords(x:Voxel)->[i64;3]{[x.x,x.y,x.z]}
/// Prova exata dos centros de voxel compartilhados com o cilindro.
fn intersecao_raio(c:Voxel,t:TrechoUpro,r:i64,max:u64)->Result<(Option<Voxel>,bool),ErroVolumeRegional>{
    let cx=t.caixa_material().map_err(ErroVolumeRegional::Geometria)?;let l=coords(cx.min());let h=coords(cx.max());
    let c0=coords(c.deslocar(-r,-r,-r).ok_or(ErroVolumeRegional::Capacidade)?);let c1=coords(c.deslocar(r,r,r).ok_or(ErroVolumeRegional::Capacidade)?);
    let l=std::array::from_fn::<_,3,_>(|i|l[i].max(c0[i]));let h=std::array::from_fn::<_,3,_>(|i|h[i].min(c1[i]));
    if (0..3).any(|i|l[i]>h[i]){return Ok((None,false));}
    let mut pilha=vec![(l,h)];let mut n=0;
    while let Some((l,h))=pilha.pop(){
        if n>=max{return Ok((None,true));}n+=1;
        if esfera_fora_raio(c,l,h,r)||t.caixa_fora(vox(l),vox(h)){continue;}
        let ds=std::array::from_fn::<_,3,_>(|i|h[i].abs_diff(l[i]));
        let m=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(l[i])+i128::from(ds[i]/2)).unwrap());let p=vox(m);
        if esfera_contem_raio(c,p,r)&&t.contem(p).map_err(ErroVolumeRegional::Geometria)?{return Ok((Some(p),false));}
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|ds[i]).unwrap();let mut he=h;he[k]=m[k];let mut ld=l;ld[k]=m[k]+1;pilha.push((ld,h));pilha.push((l,he));
    }Ok((None,false))
}
fn intersecao(c:Voxel,t:TrechoUpro,max:u64)->Result<(Option<Voxel>,bool),ErroVolumeRegional>{intersecao_raio(c,t,R,max)}
/// S407: a mesma interseção física é simétrica: uma Upro
/// que propõe matéria também tem de respeitar a esfera Uint
/// já constituída. Não inferir conexão pela sobreposição,
/// nem chamar envelopamento geométrico de ocupação.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuardaSomaUint{Livre,Colisao{uint:u64,voxel:Voxel},Indeterminada{uint:u64}}
pub(super) fn guardar_trecho_contra_uints(t:TrechoUpro,uints:&[super::uint_material_candidato::SomaUintCandidata],max:u64)->Result<GuardaSomaUint,ErroVolumeRegional>{
    let mut pendente=None;
    for u in uints{
        let (v,inc)=intersecao(u.centro,t,max)?;
        if let Some(voxel)=v{return Ok(GuardaSomaUint::Colisao{uint:u.id,voxel});}
        if inc&&pendente.is_none(){pendente=Some(u.id);}
    }
    Ok(pendente.map_or(GuardaSomaUint::Livre,|uint|GuardaSomaUint::Indeterminada{uint}))
}
pub(super) fn volume_upros_raio(m:&MaterialUprosCandidato,p:Voxel,r:i64,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{
    validar_raio(r)?;
    volume_upros_esfera_auxiliar(m,p,r,max)
}
#[cfg_attr(not(feature="certificacao-numerica"),allow(dead_code))]
fn volume_upros_esfera_auxiliar(m:&MaterialUprosCandidato,p:Voxel,r:i64,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{
    if r<=0||r>2*R{return Err(ErroVolumeRegional::Capacidade);}
    let c=Caixa::ponto(p).expandir(r as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let mut pendente=None;
    for t in m.candidatos(c).map_err(ErroVolumeRegional::Upro)?{
        let (v,inc)=intersecao_raio(p,t.trecho,r,max)?;
        if let Some(voxel)=v{return Ok(VolumeUpro::Colisao{segmento:t.id,voxel});}
        if inc&&pendente.is_none(){pendente=Some(t.id);}
    }
    Ok(match pendente{Some(segmento)=>VolumeUpro::Indeterminado{segmento},None=>VolumeUpro::LivreQuantoUpros})
}
pub fn volume_upros(m:&MaterialUprosCandidato,p:Voxel,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{volume_upros_raio(m,p,R,max)}
/// S351: interseção da esfera com peça realmente constituída no
/// quantum solicitado. Usar a mesma expressão/corte da consulta
/// de matéria, sem converter a envolvente em volume. Um voxel
/// certo compartilhado basta; ausência só após excluir todas as
/// caixas. Refinamento ou orçamento nunca autoriza a soma.
#[cfg(feature="certificacao-numerica")]
fn intersecao_curva_raio(c:Voxel,t:&super::upro_peca_universo::PrefixoPeca,r:i64,max:u64)->Result<(Option<Voxel>,bool),ErroVolumeRegional>{
    use super::upro_arco_certificado::MateriaArco;
    let(lo,hi)=t.limites();let l=coords(lo);let h=coords(hi);
    let c0=coords(c.deslocar(-r,-r,-r).ok_or(ErroVolumeRegional::Capacidade)?);
    let c1=coords(c.deslocar(r,r,r).ok_or(ErroVolumeRegional::Capacidade)?);
    let l=std::array::from_fn::<_,3,_>(|i|l[i].max(c0[i]));let h=std::array::from_fn::<_,3,_>(|i|h[i].min(c1[i]));
    if (0..3).any(|i|l[i]>h[i]){return Ok((None,false));}
    // Testemunhos nos extremos axiais da esfera permitem
    // resolver tangência exata sem varrer primeiro milhares de
    // caixas tangentes. Todos são voxels verificados na matéria.
    if max>0{
        for d in [[r,0,0],[-r,0,0],[0,r,0],[0,-r,0],[0,0,r],[0,0,-r],[0,0,0]]{
            let p=c.deslocar(d[0],d[1],d[2]).ok_or(ErroVolumeRegional::Capacidade)?;
            let x=coords(p);if (0..3).all(|k|l[k]<=x[k]&&x[k]<=h[k])&&esfera_contem_raio(c,p,r)&&t.material_novo(p).map_err(|_|ErroVolumeRegional::Capacidade)?==MateriaArco::Dentro{return Ok((Some(p),false));}
        }
    }
    let mut pilha=vec![(l,h)];let mut n=0;let mut inc=false;
    while let Some((l,h))=pilha.pop(){
        if n>=max{return Ok((None,true));}n+=1;
        if esfera_fora_raio(c,l,h,r)||t.caixa(vox(l),vox(h),true).map_err(|_|ErroVolumeRegional::Capacidade)?==MateriaArco::Fora{continue;}
        let ds=std::array::from_fn::<_,3,_>(|i|h[i].abs_diff(l[i]));
        let m=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(l[i])+i128::from(ds[i]/2)).unwrap());let p=vox(m);
        if esfera_contem_raio(c,p,r){
            let mat=t.material_novo(p).map_err(|_|ErroVolumeRegional::Capacidade)?;
            if mat==MateriaArco::Dentro{return Ok((Some(p),false));}
            if l==h&&mat==MateriaArco::Refinar{inc=true;}
        }
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|ds[i]).unwrap();let mut he=h;he[k]=m[k];let mut ld=l;ld[k]=m[k]+1;
        pilha.push((ld,h));pilha.push((l,he));
    }
    Ok((None,inc))
}
#[cfg(feature="certificacao-numerica")]
fn intersecao_curva(c:Voxel,t:&super::upro_peca_universo::PrefixoPeca,max:u64)->Result<(Option<Voxel>,bool),ErroVolumeRegional>{intersecao_curva_raio(c,t,R,max)}
/// S407: guarda simétrica da peça curva analítica contra
/// somas reais. Usar o prefixo certificado inteiro, inclusive
/// o volume próprio até seu corte; a caixa só exclui candidatos.
#[cfg(feature="certificacao-numerica")]
pub(super) fn guardar_prefixo_curvo_contra_uints(t:&super::upro_peca_universo::PrefixoPeca,uints:&[super::uint_material_candidato::SomaUintCandidata],max:u64)->Result<GuardaSomaUint,ErroVolumeRegional>{
    let mut pendente=None;
    for u in uints{
        let(v,inc)=intersecao_curva(u.centro,t,max)?;
        if let Some(voxel)=v{return Ok(GuardaSomaUint::Colisao{uint:u.id,voxel});}
        if inc&&pendente.is_none(){pendente=Some(u.id);}
    }
    Ok(pendente.map_or(GuardaSomaUint::Livre,|uint|GuardaSomaUint::Indeterminada{uint}))
}
#[cfg(feature="certificacao-numerica")]
pub(super) fn volume_upros_misto_raio(reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,p:Voxel,t:crate::Instante,r:i64,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{
    validar_raio(r)?;
    let c=Caixa::ponto(p).expandir(r as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let mut pendente=None;
    for s in reg.mapa().segmentos_historicos_em_caixa(c,t).map_err(|e|ErroVolumeRegional::Crescimento(super::crescimento_regional_candidato::ErroPrimario::Ativos(e)))?{
        let(v,inc)=intersecao_raio(p,s.trecho,r,max)?;
        if let Some(voxel)=v{return Ok(VolumeUpro::Colisao{segmento:s.id,voxel});}
        if inc&&pendente.is_none(){pendente=Some(s.id);}
    }
    for a in reg.pecas_materiais(){
        let id=a.identidade().0;let mut inc=false;
        for bits in [96,192,384]{
            let Some(x)=a.certificar(t,bits).map_err(|_|ErroVolumeRegional::Capacidade)?else{break;};
            let(v,i)=intersecao_curva_raio(p,&x,r,max)?;
            if let Some(voxel)=v{return Ok(VolumeUpro::Colisao{segmento:id,voxel});}
            inc=i;if !inc{break;}
        }
        if inc&&pendente.is_none(){pendente=Some(id);}
    }
    Ok(match pendente{Some(segmento)=>VolumeUpro::Indeterminado{segmento},None=>VolumeUpro::LivreQuantoUpros})
}

#[cfg(feature="certificacao-numerica")]
pub fn volume_upros_misto(reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,p:Voxel,t:crate::Instante,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{volume_upros_misto_raio(reg,p,t,R,max)}
//// S429: cache LOCAL somente para leitura em instante fixo
/// coberto pela envolvente de todos os corpos candidatos.
/// Pré-certifica cada peça na MESMA precisão inicial (96 bits)
/// que volume_upros_misto, descarta apenas AABBs disjuntas da
/// envolvente e preserva ordem/identidade. Onde necessário,
/// refinamento 192/384 continua com a peça original.
// S786, bancada: memorizar certificações já concluídas, apenas
// se a expressão material CANÔNICA inteira for idêntica. Não
// usar ID, endereço, coordenada arredondada ou digest como chave.
// As três variantes limitam toda leitura posterior ao próprio fim.
// Prefixos ainda em crescimento nunca entram neste cache.
// Não integra o estado do universo nem autoriza uma fronteira.
#[cfg(all(test,feature="certificacao-numerica"))]
std::thread_local!{
    static MEMORIA_PECAS_S786: std::cell::RefCell<(usize,std::collections::BTreeMap<Vec<u8>,std::rc::Rc<super::upro_peca_universo::PrefixoPeca>>)> =
        std::cell::RefCell::new((0,std::collections::BTreeMap::new()));
}
#[cfg(feature="certificacao-numerica")]
fn prefixo_96_s786(a:super::upro_peca_universo::PecaMaterialRef<'_>,t:crate::Instante)
    ->Result<(Option<std::rc::Rc<super::upro_peca_universo::PrefixoPeca>>,bool),super::upro_peca_universo::ErroPeca>{
    #[cfg(test)]
    if std::env::var_os("V21_S786_CACHE_PECAS").is_some(){
        use super::upro_peca_universo::PecaMaterialRef::*;
        let fim=a.fim()?;
        if t>=fim{
            const LIM:usize=256*1024;
            let chave=match a{Inteira(p)=>p.checkpoint(LIM),Cortada(p)=>p.checkpoint(LIM),Fracionaria(p)=>p.checkpoint(LIM)};
            if let Some(k)=chave.filter(|k|k.len()<=LIM){
                if let Some(x)=MEMORIA_PECAS_S786.with(|m|m.borrow().1.get(&k).cloned()){return Ok((Some(x),true));}
                let x=a.certificar(fim,96)?.map(std::rc::Rc::new);
                if let Some(ref p)=x{
                    MEMORIA_PECAS_S786.with(|m|{
                        let mut m=m.borrow_mut();
                        if m.1.len()<8192&&m.0.checked_add(k.len()).is_some_and(|n|n<=16*1024*1024){
                            m.0+=k.len();m.1.insert(k,p.clone());
                        }
                    });
                }
                return Ok((x,false));
            }
        }
    }
    Ok((a.certificar(t,96)?.map(std::rc::Rc::new),false))
}
#[cfg(feature="certificacao-numerica")]
pub(super) struct CacheUprosJanela<'a>{
    reg:&'a super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    t:crate::Instante,caixa:Caixa,
    pecas:Vec<(super::upro_peca_universo::PecaMaterialRef<'a>,std::rc::Rc<super::upro_peca_universo::PrefixoPeca>)>,
    totais:usize,
}
#[cfg(feature="certificacao-numerica")]
impl<'a> CacheUprosJanela<'a>{
    pub(super) fn novo(reg:&'a super::crescimento_regional_candidato::CrescimentoRegionalCandidato,t:crate::Instante,caixa:Caixa)->Result<Self,ErroVolumeRegional>{
        let mut pecas=vec![];let mut totais=0usize;let(l,h)=(caixa.min(),caixa.max());
        let mut acertos=0usize;
        #[cfg(test)] let inicio_s786=std::time::Instant::now();
        for a in reg.pecas_materiais(){
            totais+=1;
            let (x,hit)=prefixo_96_s786(a,t).map_err(|_|ErroVolumeRegional::Capacidade)?;
            acertos+=hit as usize;
            if let Some(x)=x{
                let(lo,hi)=x.limites();
                if h.x<lo.x||h.y<lo.y||h.z<lo.z||l.x>hi.x||l.y>hi.y||l.z>hi.z{continue;}
                pecas.push((a,x));
            }
        }
        #[cfg(test)]
        if std::env::var_os("V21_S786_CACHE_PECAS").is_some(){println!("S786 peças={totais} acertos={acertos} locais={} em {:.6}s",pecas.len(),inicio_s786.elapsed().as_secs_f64());}
        let _=acertos;
        Ok(Self{reg,t,caixa,pecas,totais})
    }
    pub(super) fn contagens(&self)->(usize,usize){(self.totais,self.pecas.len())}
    pub(super) fn consultar_raio(&self,p:Voxel,r:i64,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{
        validar_raio(r)?;
        self.consultar_esfera_auxiliar(p,r,max)
    }
    fn consultar_esfera_auxiliar(&self,p:Voxel,r:i64,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{
        if r<=0||r>2*R{return Err(ErroVolumeRegional::Capacidade);}
        let c=Caixa::ponto(p).expandir(r as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
        let(a,b,l,h)=(c.min(),c.max(),self.caixa.min(),self.caixa.max());
        if a.x<l.x||a.y<l.y||a.z<l.z||b.x>h.x||b.y>h.y||b.z>h.z{return Err(ErroVolumeRegional::Capacidade);}
        let mut pendente=None;
        // Os cilindros conservam a consulta e ordem originais.
        for s in self.reg.mapa().segmentos_historicos_em_caixa(c,self.t).map_err(|e|ErroVolumeRegional::Crescimento(super::crescimento_regional_candidato::ErroPrimario::Ativos(e)))?{
            let(v,inc)=intersecao_raio(p,s.trecho,r,max)?;
            if let Some(voxel)=v{return Ok(VolumeUpro::Colisao{segmento:s.id,voxel});}
            if inc&&pendente.is_none(){pendente=Some(s.id);}
        }
        for (a,x) in &self.pecas{
            let id=a.identidade().0;
            let(v,mut inc)=intersecao_curva_raio(p,x,r,max)?;
            if let Some(voxel)=v{return Ok(VolumeUpro::Colisao{segmento:id,voxel});}
            if inc{
                for bits in [192,384]{
                    let Some(x)=a.certificar(self.t,bits).map_err(|_|ErroVolumeRegional::Capacidade)?else{break;};
                    let(v,i)=intersecao_curva_raio(p,&x,r,max)?;
                    if let Some(voxel)=v{return Ok(VolumeUpro::Colisao{segmento:id,voxel});}
                    inc=i;if !inc{break;}
                }
            }
            if inc&&pendente.is_none(){pendente=Some(id);}
        }
        Ok(match pendente{Some(segmento)=>VolumeUpro::Indeterminado{segmento},None=>VolumeUpro::LivreQuantoUpros})
    }
    pub(super) fn consultar(&self,p:Voxel,max:u64)->Result<VolumeUpro,ErroVolumeRegional>{self.consultar_raio(p,R,max)}
}

/// S442: consulta estática independente de varredura contra
/// TODA matéria Ustr/Upro de mapas explicitamente fornecidos.
/// Sem Uint existente nesta modalidade; não usar em universo
/// arbitrário sem consultar outros corpos.
#[cfg(feature="certificacao-numerica")]
fn varredura_ustr_upro_estatica(mapa:&super::ustr_mapa_formas::MapaFormasCandidato,
    upro:&MaterialUprosCandidato,ps:[Voxel;4],r:u64,caixas:u64,max:u64)->Result<(bool,u64),ErroVolumeRegional>{
    use super::ustr_volume_uint::{varrer_bezier_com,consultar_esfera_auxiliar};
    varrer_bezier_com(ps,r,caixas,max,|c,r,max|{
        let a=consultar_esfera_auxiliar(mapa,c,r,max).map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e)))?;
        if a!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{return Ok(false);}
        Ok(volume_upros_esfera_auxiliar(upro,c,r as i64,max)?==VolumeUpro::LivreQuantoUpros)
    },|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e)))
}
/// S442: varredura de corpo candidato na malha/snapshot real.
/// Toda a envolvente dos corpos EFETIVOS deve
/// permanecer estável durante o intervalo. Usa índice regional,
/// cache de peças materiais no instante de leitura e raios
/// auxiliares só como superconjuntos. Válida apenas ANTES de
/// qualquer Uint publicada e sem deformação Ustr concorrente;
/// essas duas guardas pertencem ao motor chamador.
#[cfg(feature="certificacao-numerica")]
pub(super) fn varredura_mista_estavel_primeira(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    ps:[Voxel;4],r:u64,li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,caixas:u64,max:u64)
    ->Result<Option<(bool,u64)>,ErroVolumeRegional>{
    use super::ustr_volume_uint::{varrer_bezier_com,consultar_esfera_auxiliar};
    if li.minimo>li.maximo{return Err(ErroVolumeRegional::Capacidade);}
    let a=Voxel::novo(ps.iter().map(|p|p.x).min().unwrap(),ps.iter().map(|p|p.y).min().unwrap(),ps.iter().map(|p|p.z).min().unwrap());
    let b=Voxel::novo(ps.iter().map(|p|p.x).max().unwrap(),ps.iter().map(|p|p.y).max().unwrap(),ps.iter().map(|p|p.z).max().unwrap());
    if r==0||r>R as u64{return Err(ErroVolumeRegional::Capacidade);}
    let dominio=Caixa::nova(a,b).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let corpo=dominio.expandir(r as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let c=dominio.expandir((2*R) as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    if !reg.material_estavel_em_caixa(corpo,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?{return Ok(None);}
    let fs=m.formas_para_caixa(c.min(),c.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024)
        .map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
    let cache=CacheUprosJanela::novo(reg,li.minimo,c)?;
    let out=varrer_bezier_com(ps,r,caixas,max,|c,r,max|{
        let a=consultar_esfera_auxiliar(&mapa,c,r,max).map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e)))?;
        if a!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{return Ok(false);}
        Ok(cache.consultar_esfera_auxiliar(c,r as i64,max)?==VolumeUpro::LivreQuantoUpros)
    },|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e)))?;
    Ok(Some(out))
}


/// S522: crivo do primeiro deslocamento de uma semente
/// COMPLETAMENTE formada. O chamador ainda precisa provar fase,
/// instante real, regras de crescimento e concorrência na agenda.
/// A exclusão do soma materno é válida SÓ pela prova radial,
/// não por invisibilidade das suas matérias. Trilhos permanecem
/// na consulta. Outras envolventes de formação são superconjuntos;
/// sobreposição exige refinamento, não significa colisão.
#[cfg(feature="certificacao-numerica")]
pub(super) fn varredura_primeiro_passo_broto(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    broto:&super::ustr_volume_uint::RegistroBrotamentoMaterial,destino:Voxel,
    outras:&[Caixa],li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,max:u64)
    ->Result<Option<(bool,u64)>,ErroVolumeRegional>{
    use super::ustr_volume_uint::{varrer_bezier_com,consultar_esfera_auxiliar,esfera_livre_trilhos_maternos};
    let erro=|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e));
    if li.minimo>li.maximo{return Err(ErroVolumeRegional::Capacidade);}
    if !broto.certificar_saida_soma(destino,max).map_err(erro)?{return Ok(None);}
    let a=broto.centro();let b=destino;let r=broto.raio_semente();let mae=broto.mae_id();
    let faixa=Caixa::nova(Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)),Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z))).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let corpo=faixa.expandir(r as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    if outras.iter().any(|&c|corpo.distancia_minima_pm(c)==0){return Ok(None);}
    if !reg.material_estavel_em_caixa(corpo,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?{return Ok(None);}
    let c=faixa.expandir((2*R) as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let mut fs=m.formas_para_caixa(c.min(),c.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let i=fs.iter().position(|(u,_)|*u==mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let (_,f)=fs.swap_remove(i);if f.centro()!=broto.mae_centro(){return Ok(None);}
    let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024)
        .map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
    let cache=CacheUprosJanela::novo(reg,li.minimo,c)?;
    let out=varrer_bezier_com([a,a,b,b],r,4096,max,|c,r,max|{
        if !esfera_livre_trilhos_maternos(&f,c,r,max).map_err(erro)?{return Ok(false);}
        if consultar_esfera_auxiliar(&mapa,c,r,max).map_err(erro)?!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{return Ok(false);}
        Ok(cache.consultar_esfera_auxiliar(c,r as i64,max)?==VolumeUpro::LivreQuantoUpros)
    },erro)?;
    Ok(Some(out))
}

/// S555: prova suficiente da fronteira pós-desprendimento no
/// material estável. A filha é varrida com raio máximo do lote,
/// contra toda matéria estática (inclusive soma materno original,
/// que contém todo possível material recuperado). A recuperação
/// deve caber no soma original sem terceiros; não apagar trilhos.
/// Envolvente que toca outro broto NÃO é colisão demonstrada; é
/// apenas uma recusa de certificar. A fase/ordem pertence à agenda.
#[cfg(feature="certificacao-numerica")]
pub(super) fn varredura_frente_pos_broto(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    pos:&super::ustr_volume_uint::PosBrotoMaterial,frente:super::ustr_volume_uint::FrentePosBroto,outras:&[Caixa],
    li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,max:u64)->Result<Option<bool>,ErroVolumeRegional>{
    use super::ustr_volume_uint::consultar_esfera_auxiliar;
    let erro=|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e));
    let (a,r0,n)=pos.estado_fisico().ok_or(ErroVolumeRegional::Capacidade)?;let b=frente.centro;
    if li.minimo>li.maximo||frente.recuperadas<n||frente.raio<r0||frente.raio>R as u64||
        a.x.abs_diff(b.x)>1||a.y.abs_diff(b.y)>1||a.z.abs_diff(b.z)>1{return Ok(None);}
    let caixa=Caixa::nova(Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)),Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z))).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let filha=caixa.expandir(frente.raio as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    if outras.iter().any(|&c|filha.distancia_minima_pm(c)==0){return Ok(None);}
    let br=pos.broto_original();
    let radial=a!=b&&br.certificar_afastamento_soma(a,b,frente.raio,max).map_err(erro)?;
    // S783: preservar primeiro o crivo comum de centro imóvel.
    // Se recusado, uma prova discreta independente do soma
    // nominal pode eliminar APENAS o soma da consulta seguinte.
    let comum_estatico=if a==b{Some(varredura_mista_estavel_primeira(m,reg,[a,a,b,b],frente.raio,li,4096,max)?.is_some_and(|(livre,_)|livre))}else{None};
    let extremos=!radial&&comum_estatico!=Some(true)&&br.certificar_varredura_soma_local(a,b,frente.raio,max).map_err(erro)?;
    #[cfg(test)]
    if comum_estatico==Some(false){println!("S783 comum imóvel recusado; soma nominal livre={extremos}, centro {a:?} raio {}",frente.raio);}
    #[cfg(test)]
    if a!=b&&!radial{println!("S780 prova local extremos={extremos} {a:?} -> {b:?}, raio {}",frente.raio);}
    if radial||extremos{
        // Prova radial OU união discreta dos extremos permite retirar SOMENTE o soma, não
        // remover a Ustr de seu próprio inventário de trilhos.
        use super::ustr_volume_uint::{varrer_bezier_com,esfera_livre_trilhos_maternos};
        if !reg.material_estavel_em_caixa(filha,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?{return Ok(None);}
        let c=caixa.expandir((2*R) as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
        let mut fs=m.formas_para_caixa(c.min(),c.max(),1024).map_err(ErroVolumeRegional::Indice)?;
        let i=fs.iter().position(|x|x.0==br.mae_id()).ok_or(ErroVolumeRegional::Capacidade)?;
        let (_,f)=fs.swap_remove(i);if f.centro()!=br.mae_centro(){return Ok(None);}
        let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024)
            .map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
        let cache=CacheUprosJanela::novo(reg,li.minimo,c)?;
        let (livre,_)=varrer_bezier_com([a,a,b,b],frente.raio,4096,max,|c,r,max|{
            if !esfera_livre_trilhos_maternos(&f,c,r,max).map_err(erro)?{
                #[cfg(test)] if comum_estatico==Some(false){println!("S783 recusado trilhos maternos");}
                return Ok(false);
            }
            let demais=consultar_esfera_auxiliar(&mapa,c,r,max).map_err(erro)?;
            if demais!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{
                #[cfg(test)] if comum_estatico==Some(false){println!("S783 recusado outras Ustrs {demais:?}");}
                return Ok(false);
            }
            let up=cache.consultar_esfera_auxiliar(c,r as i64,max)?;
            #[cfg(test)] if comum_estatico==Some(false){println!("S783 crivo independente trilhos e outras Ustrs livres; Upro {up:?}");}
            Ok(up==VolumeUpro::LivreQuantoUpros)
        },erro)?;
        if !livre{return Ok(None);}
        #[cfg(test)]
        if std::env::var_os("V21_SONDA_PAUSA_POS_BROTO").is_some(){println!("S561/S780 varredura discreta provada: {a:?} -> {b:?}, raio {}",frente.raio);}
    }else if comum_estatico==Some(false)||(comum_estatico.is_none()&&!varredura_mista_estavel_primeira(m,reg,[a,a,b,b],frente.raio,li,4096,max)?.is_some_and(|(livre,_)|livre)){return Ok(None);}
    if frente.recuperadas>n{
        let br=pos.broto_original();let mae=br.mae_id();let c=br.mae_centro();let r=4_000_000u64; // soma nominal 8µm
        let corpo=Caixa::ponto(c).expandir(r as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
        if outras.iter().any(|&q|corpo.distancia_minima_pm(q)==0)||
           !reg.material_estavel_em_caixa(corpo,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?{return Ok(None);}
        let mut fs=m.formas_para_caixa(corpo.min(),corpo.max(),1024).map_err(ErroVolumeRegional::Indice)?;
        let i=fs.iter().position(|x|x.0==mae).ok_or(ErroVolumeRegional::Capacidade)?;
        let (_,f)=fs.swap_remove(i);if f.centro()!=c{return Ok(None);}
        let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024)
            .map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
        if consultar_esfera_auxiliar(&mapa,c,r,max).map_err(erro)?!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{return Ok(None);}
        if CacheUprosJanela::novo(reg,li.minimo,corpo)?.consultar_esfera_auxiliar(c,r as i64,max)?!=VolumeUpro::LivreQuantoUpros{return Ok(None);}
    }
    Ok(Some(true))
}

/// S446: sondar a camada subcortical do soma CAUSAL no intervalo
/// estável da primeira janela vencida. Não autoriza brotamento:
/// excluir a mãe da consulta a outros corpos só APÓS partição
/// interna certificada (incluindo todos os seus trilhos).
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_semente_materna_real(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    mae:u64,li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,max:u64)
    ->Result<Option<(usize,usize,Vec<Voxel>)>,ErroVolumeRegional>{
    use super::ustr_volume_uint::{certificar_semente_soma,consultar_volume_uint_raio};
    if li.minimo>li.maximo{return Err(ErroVolumeRegional::Capacidade);}
    let o=m.snapshot().centro(mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let c=Caixa::ponto(o).expandir(4_000_000).map_err(|_|ErroVolumeRegional::Capacidade)?;
    if !reg.material_estavel_em_caixa(c,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?{return Ok(None);}
    let mut fs=m.formas_para_caixa(c.min(),c.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let i=fs.iter().position(|x|x.0==mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let (_,f)=fs.swap_remove(i);
    let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024)
        .map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
    let cache=CacheUprosJanela::novo(reg,li.minimo,c)?;
    let mut total=0;let mut particoes=0;let mut livres=vec![];
    // Direções de sonda, NÃO espaço completo de direções,
    // nem trajetória/destino escolhidos. Componente inteira
    // conservadora de 3,5µm ao interior do soma.
    for x in -1i64..=1{for y in -1i64..=1{for z in -1i64..=1{
        let n=[x,y,z].into_iter().filter(|&v|v!=0).count();
        if n==0{continue;}
        let d=[0,3_500_000,2_474_873,2_020_725][n];
        let p=o.deslocar(x*d,y*d,z*d).ok_or(ErroVolumeRegional::Capacidade)?;
        total+=1;
        let s=certificar_semente_soma(&f,p,500_000,max).map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e)))?;
        if s.is_none(){continue;}particoes+=1;
        let v=consultar_volume_uint_raio(&mapa,p,500_000,max).map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e)))?;
        if v!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{continue;}
        if cache.consultar_raio(p,500_000,max)?!=VolumeUpro::LivreQuantoUpros{continue;}
        livres.push(p);
    }}}
    Ok(Some((total,particoes,livres)))
}


/// S448: prova de envolvente para as direções instrumentais
/// admitidas em S446, de uma fronteira do soma à oposta e
/// exterior. O eixo atravessa a própria matéria a deformar:
/// é uma ENvolvente de possível transporte do material,
/// NÃO trajetória de uma filha que passa pelo soma.
/// Guardar todas as demais matérias e cada trilho da mãe.
/// Não prova a lei de extrusão, a forma final ou a direção
/// efetiva, e não autoriza um nascimento.
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_envolventes_brotamento(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    mae:u64,ls:&[Voxel],li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,max:u64,diagonal:bool)
    ->Result<Option<Vec<(Voxel,u64)>>,ErroVolumeRegional>{
    use super::ustr_volume_uint::{esfera_livre_trilhos_maternos,varrer_bezier_com,consultar_esfera_auxiliar};
    if li.minimo>li.maximo{return Err(ErroVolumeRegional::Capacidade);}
    let o=m.snapshot().centro(mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let corpo=Caixa::ponto(o).expandir(6_000_000).map_err(|_|ErroVolumeRegional::Capacidade)?;
    if !reg.material_estavel_em_caixa(corpo,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?{return Ok(None);}
    let c=Caixa::ponto(o).expandir(15_000_000).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let mut fs=m.formas_para_caixa(c.min(),c.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let i=fs.iter().position(|x|x.0==mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let (_,f)=fs.swap_remove(i);
    let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024).map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
    let cache=CacheUprosJanela::novo(reg,li.minimo,c)?;
    let erro=|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e));
    let mut livres=vec![];
    for &p in ls{
        let d=[i128::from(p.x)-i128::from(o.x),i128::from(p.y)-i128::from(o.y),i128::from(p.z)-i128::from(o.z)];
        if d.iter().any(|&x|x.abs()>3_500_000)||d==[0;3]{return Err(ErroVolumeRegional::Capacidade);}
        let ponto=|s:i128|o.deslocar(i64::try_from(d[0]*s/3_500_000).ok()?,i64::try_from(d[1]*s/3_500_000).ok()?,i64::try_from(d[2]*s/3_500_000).ok()?);
        let (ext,lim)=if diagonal{
            // S450: somente as 12 primitivas diagonais; o
            // comprimento físico do cilindro cobre R+2r+2pm.
            if d.iter().filter(|&&x|x!=0).count()!=2||d.iter().any(|x|x.abs()!=0&&x.abs()!=2_474_873){continue;}
            (5_000_020i128,5_000_002u128)
        }else{(4_500_010,4_500_001)};
        let a=ponto(-ext).ok_or(ErroVolumeRegional::Capacidade)?;
        let b=ponto(ext).ok_or(ErroVolumeRegional::Capacidade)?;
        if q(o,a).is_none_or(|x|x<lim.pow(2))||q(o,b).is_none_or(|x|x<lim.pow(2)){continue;}
        let (ok,n)=varrer_bezier_com([a,a,b,b],500_000,1024,max,|c,r,max|{
            if !esfera_livre_trilhos_maternos(&f,c,r,max).map_err(erro)?{return Ok(false);}
            if consultar_esfera_auxiliar(&mapa,c,r,max).map_err(erro)?!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{return Ok(false);}
            Ok(cache.consultar_esfera_auxiliar(c,r as i64,max)?==VolumeUpro::LivreQuantoUpros)
        },erro)?;
        if ok{livres.push((p,n));}
    }
    Ok(Some(livres))
}


/// S462: a face discreta e a esfera COMPLETA de 1µm são
/// consultadas na matéria real da Ustr causal. Verifica a
/// esfera doadora oposta também. As diferenças de 1pm do
/// centro externo não são absorvidas pelo certificado S450:
/// a esfera deslocada é consultada de novo, exatamente.
/// Não executa extrusão, não seleciona direção da Uint.
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_brotos_conexos_reais(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    mae:u64,es:&[(Voxel,u64)],li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,max:u64)
    ->Result<Option<Vec<(Voxel,Voxel,Voxel,Voxel)>>,ErroVolumeRegional>{
    use super::ustr_volume_uint::{certificar_semente_soma,consultar_volume_uint_raio,esfera_livre_trilhos_maternos,testemunhar_face_broto_refinada,BrotoCapasCandidato,PropriedadeSemente};
    let o=m.snapshot().centro(mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let c=Caixa::ponto(o).expandir(6_000_000).map_err(|_|ErroVolumeRegional::Capacidade)?;
    if li.minimo>li.maximo||!reg.material_estavel_em_caixa(c,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?{return Ok(None);}
    let mut fs=m.formas_para_caixa(c.min(),c.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let i=fs.iter().position(|x|x.0==mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let (_,f)=fs.swap_remove(i);
    let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024).map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
    let cache=CacheUprosJanela::novo(reg,li.minimo,c)?;
    let erro=|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e));
    let mut out=vec![];
    for &(p,_) in es{
        let dd=[p.x-o.x,p.y-o.y,p.z-o.z];
        if dd.iter().filter(|&&x|x!=0).count()!=2||dd.iter().any(|x|x.abs()!=0&&x.abs()!=2_474_873){continue;}
        let s=dd.map(i64::signum);
        let d=o.deslocar(-dd[0],-dd[1],-dd[2]).ok_or(ErroVolumeRegional::Capacidade)?;
        if certificar_semente_soma(&f,d,500_000,max).map_err(erro)?.is_none(){continue;}
        if consultar_volume_uint_raio(&mapa,d,500_000,max).map_err(erro)?!=VolumeCandidato::LivreQuantoAsUstrsCandidatas||cache.consultar_raio(d,500_000,max)?!=VolumeUpro::LivreQuantoUpros{continue;}
        let a=s.iter().enumerate().filter(|(_,x)|**x!=0).map(|(i,_)|i).collect::<Vec<_>>();
        let k=crate::medidas::raiz_inteira_teto(4_500_000u128.pow(2)/2) as i64;
        for (u,w) in [(0,0),(-1,0),(0,-1),(1,-1),(-1,1),(-1,-1)]{
            let mut pp=s.map(|x|x*k);pp[a[0]]+=s[a[0]]*u;pp[a[1]]+=s[a[1]]*w;
            let q=o.deslocar(pp[0],pp[1],pp[2]).ok_or(ErroVolumeRegional::Capacidade)?;
            let Some((face,raiz))=testemunhar_face_broto_refinada(o,4_000_000,q,500_000,max).map_err(erro)?else{continue;};
            if !esfera_livre_trilhos_maternos(&f,q,500_000,max).map_err(erro)?{continue;}
            if consultar_volume_uint_raio(&mapa,q,500_000,max).map_err(erro)?!=VolumeCandidato::LivreQuantoAsUstrsCandidatas||cache.consultar_raio(q,500_000,max)?!=VolumeUpro::LivreQuantoUpros{continue;}
            let Some(b)=BrotoCapasCandidato::nova(o,4_000_000,q,500_000,raiz,face,d)else{continue;};
            if b.propriedade(raiz,0)!=PropriedadeSemente::Semente||b.propriedade(face,0)!=PropriedadeSemente::Materna||b.propriedade(d,2_000_000)!=PropriedadeSemente::Exterior{return Err(ErroVolumeRegional::Capacidade);}
            out.push((q,face,raiz,d));break;
        }
    }
    Ok(Some(out))
}


/// S475: provar que as colunas retiradas da superfície
/// permanecem fora dos prolongamentos materiais da Ustr real.
#[cfg(feature="certificacao-numerica")]
pub(super) fn sondar_retiradas_superficiais_reais(m:&MalhaRegionalIndexada,mae:u64,bs:&[(Voxel,Voxel,Voxel,Voxel)],max:u64)
    ->Result<Vec<(Voxel,usize,u64)>,ErroVolumeRegional>{
    use super::ustr_volume_uint::BrotoRetiradaSuperficial;
    let o=m.snapshot().centro(mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let c=Caixa::ponto(o).expandir(6_000_000).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let fs=m.formas_para_caixa(c.min(),c.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let f=&fs.iter().find(|x|x.0==mae).ok_or(ErroVolumeRegional::Capacidade)?.1;
    let mut out=vec![];
    for &(p,face,r,d) in bs{
        for eixo in 0..3{
            let Some(b)=BrotoRetiradaSuperficial::nova(o,4_000_000,p,500_000,r,face,d,eixo)else{continue;};
            let(ok,n)=b.certificar_trilhos(f,4096,max).map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e)))?;
            if ok{out.push((p,eixo,n));}
        }
    }
    Ok(out)
}

/// S407: após selecionar uma soma livre no instante de
/// nascimento, identificar planos de crescimento cuja futura
/// execução deve ser reavaliada. Um plano NÃO é matéria e
/// sua interseção futura não invalida a posição de nascimento.
/// Não publicar soma nem cortar planos aqui.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) enum GuardaNascimentoVsPlanos{
    VolumeAtual(VolumeUpro),
    LivreSemReavaliacao,
    Reavaliar{planos:Vec<u64>},
}
#[cfg(feature="certificacao-numerica")]
pub(super) fn guardar_nascimento_vs_planos(reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    soma:super::uint_material_candidato::SomaUintCandidata,t:crate::Instante,max:u64)->Result<GuardaNascimentoVsPlanos,ErroVolumeRegional>{
    let atual=volume_upros_misto(reg,soma.centro,t,max)?;
    if atual!=VolumeUpro::LivreQuantoUpros{return Ok(GuardaNascimentoVsPlanos::VolumeAtual(atual));}
    let c=Caixa::ponto(soma.centro).expandir(R as u128).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let mut ps=std::collections::BTreeSet::new();
    for a in reg.mapa().prospectivos_em_caixa(c).map_err(|e|ErroVolumeRegional::Crescimento(super::crescimento_regional_candidato::ErroPrimario::Ativos(e)))?{
        if guardar_trecho_contra_uints(a.trecho,&[soma],max)?!=GuardaSomaUint::Livre{ps.insert(a.id);}
    }
    for a in reg.pecas_materiais(){
        let fim=a.fim().map_err(|_|ErroVolumeRegional::Capacidade)?;
        if fim<=t{continue;}
        let id=a.identidade().0;
        let mut g=GuardaSomaUint::Indeterminada{uint:soma.id};
        for bits in [96,192,384]{
            let x=a.certificar(fim,bits).map_err(|_|ErroVolumeRegional::Capacidade)?.ok_or(ErroVolumeRegional::Capacidade)?;
            g=guardar_prefixo_curvo_contra_uints(&x,&[soma],max)?;
            if !matches!(g,GuardaSomaUint::Indeterminada{..}){break;}
        }
        if g!=GuardaSomaUint::Livre{ps.insert(id);}
    }
    Ok(if ps.is_empty(){GuardaNascimentoVsPlanos::LivreSemReavaliacao}else{GuardaNascimentoVsPlanos::Reavaliar{planos:ps.into_iter().collect()}})
}
#[cfg(feature="certificacao-numerica")]
pub fn consultar_misto(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,lado:UtrdAuditiva,p:Voxel,t:crate::Instante,max:u64)->Result<ConsultaRegional,ErroVolumeRegional>{
    Ok(ConsultaRegional{owner:owner_centro(m,p)?,ustr:volume_uint_local(m,lado,p).map_err(ErroVolumeRegional::Ustr)?,upro:volume_upros_misto(reg,p,t,max)?})
}
pub fn consultar(m:&MalhaRegionalIndexada,upros:&MaterialUprosCandidato,lado:UtrdAuditiva,p:Voxel,max:u64)->Result<ConsultaRegional,ErroVolumeRegional>{
    Ok(ConsultaRegional{owner:owner_centro(m,p)?,ustr:volume_uint_local(m,lado,p).map_err(ErroVolumeRegional::Ustr)?,upro:volume_upros(upros,p,max)?})
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{upro_material_dinamico::SegmentoMaterial,upro_geometria::Espessura,
        malha_snapshot_ril::SnapshotMalhaCandidata,ustr_territorio_inicial::{TerritorioInicialCandidato,ConsultaTerritorio},ustr_lacuna::UstrPresente};
    #[test]
    fn s210_volume_uint_contra_upro_real(){
        let mut m=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        let tr=TrechoUpro::novo(Voxel::novo(-1_000_000,0,0),Voxel::novo(1_000_000,0,0),Espessura::inicial()).unwrap();
        m.inserir_confirmado(SegmentoMaterial{id:1,upro:2,ramo:0,trecho:tr},100_000).unwrap();
        let p=Voxel::novo(0,0,0);let e=volume_upros(&m,p,100_000).unwrap();
        let VolumeUpro::Colisao{segmento:1,voxel}=e else{panic!()};assert!(esfera_contem(p,voxel)&&tr.contem(voxel).unwrap());
        assert_eq!(volume_upros(&m,Voxel::novo(0,7_900_001,0),100_000).unwrap(),VolumeUpro::LivreQuantoUpros);
        assert_eq!(volume_upros(&m,p,0).unwrap(),VolumeUpro::Indeterminado{segmento:1});
        println!("S210 esfera Uint não ocupa volume da Upro; indeterminação não libera nascimento");
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s442_varredura_contra_ustr_e_upro_sem_confundir_extremos(){
        let ustr=super::super::ustr_mapa_formas::MapaFormasCandidato::novo(vec![],25_000_000,1024).unwrap();
        let mut upro=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        let tr=TrechoUpro::novo(Voxel::novo(-1_000_000,0,0),Voxel::novo(1_000_000,0,0),Espessura::inicial()).unwrap();
        upro.inserir_confirmado(SegmentoMaterial{id:1,upro:2,ramo:0,trecho:tr},100_000).unwrap();
        let a=Voxel::novo(0,-2_000_000,0);let b=Voxel::novo(0,2_000_000,0);
        for p in [a,b]{assert_eq!(volume_upros_raio(&upro,p,500_000,512).unwrap(),VolumeUpro::LivreQuantoUpros);}
        assert!(!varredura_ustr_upro_estatica(&ustr,&upro,[a,a,b,b],500_000,512,512).unwrap().0);
        let ps=[Voxel::novo(4_000_000,-2_000_000,0),Voxel::novo(5_000_000,-1_000_000,0),
                Voxel::novo(5_000_000,1_000_000,0),Voxel::novo(4_000_000,2_000_000,0)];
        assert!(varredura_ustr_upro_estatica(&ustr,&upro,ps,500_000,512,512).unwrap().0);
        assert!(!varredura_ustr_upro_estatica(&ustr,&upro,ps,500_000,0,512).unwrap().0);
        println!("S442 varredura combinada recusa cruzar Upro mesmo com extremos livres e sem Ustr; outra curva livre");
    }
    #[test]
    fn s440_volume_de_upro_contra_raio_variavel(){
        let mut m=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        let tr=TrechoUpro::novo(Voxel::novo(-1_000_000,0,0),Voxel::novo(1_000_000,0,0),Espessura::inicial()).unwrap();
        m.inserir_confirmado(SegmentoMaterial{id:1,upro:2,ramo:0,trecho:tr},100_000).unwrap();
        let mut n=0;
        for r in [500_000,1_000_000,3_000_000,R]{
            // raio inicial de Upro 0,4µm: fronteira da esfera com
            // cilindro em voxel compartilhado e 1pm além.
            let c=Voxel::novo(0,r+400_000,0);
            let e=volume_upros_raio(&m,c,r,100_000).unwrap();
            let VolumeUpro::Colisao{segmento:1,voxel}=e else{panic!("interseção faltante {r}")};
            assert!(esfera_contem_raio(c,voxel,r)&&tr.contem(voxel).unwrap());
            assert_eq!(volume_upros_raio(&m,c.deslocar(0,1,0).unwrap(),r,100_000).unwrap(),VolumeUpro::LivreQuantoUpros);
            assert_eq!(volume_upros_raio(&m,c,r,0).unwrap(),VolumeUpro::Indeterminado{segmento:1});
            if r==R{assert_eq!(volume_upros(&m,c,100_000).unwrap(),e);}
            n+=3;
        }
        let p=Voxel::novo(0,1_000_000,0);
        assert_eq!(volume_upros_raio(&m,p,500_000,100_000).unwrap(),VolumeUpro::LivreQuantoUpros);
        assert!(matches!(volume_upros(&m,p,100_000).unwrap(),VolumeUpro::Colisao{..}));
        assert_eq!(volume_upros_raio(&m,p,0,1),Err(ErroVolumeRegional::Capacidade));
        println!("S440 {n} crivos de raio variável em cilindro real, igualdade e 1pm além; decisão, testemunho e orçamento preservados");
    }
    #[test]
    fn s407_guarda_simetrica_nao_ignora_soma_uint(){
        use super::super::uint_material_candidato::SomaUintCandidata;
        let t=TrechoUpro::novo(Voxel::novo(-1_000_000,0,0),Voxel::novo(1_000_000,0,0),Espessura::inicial()).unwrap();
        let s=SomaUintCandidata{id:41,centro:Voxel::novo(0,7_900_000,0)};
        assert_eq!(guardar_trecho_contra_uints(t,&[],0).unwrap(),GuardaSomaUint::Livre);
        let GuardaSomaUint::Colisao{uint,voxel}=guardar_trecho_contra_uints(t,&[s],100_000).unwrap()else{panic!("contato material compartilhado");};
        assert_eq!(uint,41);assert!(esfera_contem(s.centro,voxel)&&t.contem(voxel).unwrap());
        assert_eq!(guardar_trecho_contra_uints(t,&[s],0).unwrap(),GuardaSomaUint::Indeterminada{uint:41});
        let livre=SomaUintCandidata{id:42,centro:Voxel::novo(0,7_900_001,0)};
        assert_eq!(guardar_trecho_contra_uints(t,&[livre],100_000).unwrap(),GuardaSomaUint::Livre);
        // Prova inversa na mesma matéria, sem criar Uint real.
        let mut m=MaterialUprosCandidato::novo(25_000_000,1000).unwrap();
        m.inserir_confirmado(SegmentoMaterial{id:1,upro:2,ramo:0,trecho:t},100_000).unwrap();
        assert!(matches!(volume_upros(&m,s.centro,100_000).unwrap(),VolumeUpro::Colisao{voxel:v,..} if v==voxel));
        assert_eq!(volume_upros(&m,livre.centro,100_000).unwrap(),VolumeUpro::LivreQuantoUpros);
        println!("S407 guarda de soma simétrica, voxel compartilhado impedido, adjacente 1pm livre, orçamento zero indeterminado; sem Uint na coorte");
    }
    #[test]
    fn s210_owner_centro_snapshot_contra_territorio(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let z=SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap();
        let t=TerritorioInicialCandidato::novo(z.centros().map(|(id,centro)|UstrPresente{id,centro}).collect()).unwrap();
        let m=MalhaRegionalIndexada::nova(z);let mut n=0;
        for (_,c) in m.snapshot().centros().step_by(4096){for p in [c,c.deslocar(14_000_000,14_000_000,0).unwrap(),c.deslocar(-25_000_000,7_000_000,0).unwrap()]{
            let a=match t.consultar(p){ConsultaTerritorio::Lacuna=>OwnerCentro::Lacuna,ConsultaTerritorio::Fronteira{ustrs}=>OwnerCentro::Fronteira(ustrs),ConsultaTerritorio::CobertoUnico{ustr,..}=>OwnerCentro::Unico{ustr}};
            assert_eq!(owner_centro(&m,p).unwrap(),a);n+=1;
        }}
        println!("S210 ownership do centro: {} posições iguais à referência exaustiva; não atribui dono/nascimento por si",n);
    }
}

/// S794: provar, para TODO um corredor espesso e intervalo
/// estável, ausência dos corpos de terceiros. Soma da própria
/// mãe excluído SOMENTE da consulta de filha; sua ocupação
/// efetiva e relógios continuam requerendo crivo local exato.
/// O resultado não autoriza nenhum avanço ou alteração.
#[cfg(all(test,feature="certificacao-numerica"))]
pub(super) fn s794_corredor_externo(m:&MalhaRegionalIndexada,reg:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    pos:&super::ustr_volume_uint::PosBrotoMaterial,c:Voxel,r:u64,outras:&[Caixa],
    li:crate::adam::pcrt::intervalo_causal::IntervaloInstante,max:u64)->Result<Option<[bool;6]>,ErroVolumeRegional>{
    use super::ustr_volume_uint::{consultar_esfera_auxiliar,esfera_livre_trilhos_maternos};
    let erro=|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Volume(e));
    if li.minimo>li.maximo||r==0||r>2*R as u64{return Ok(None);}
    let br=pos.broto_original();let mae=br.mae_id();let cm=br.mae_centro();let rm=4_000_000u64;
    let cf=Caixa::ponto(c).expandir(u128::from(r)).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let cp=Caixa::ponto(cm).expandir(u128::from(rm)).map_err(|_|ErroVolumeRegional::Capacidade)?;
    let terceiros=outras.iter().all(|&q|cf.distancia_minima_pm(q)>0&&cp.distancia_minima_pm(q)>0);
    if !terceiros{return Ok(Some([false,false,false,false,false,false]));}
    let estavel=reg.material_estavel_em_caixa(cf,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?&&
        reg.material_estavel_em_caixa(cp,li.minimo,li.maximo).map_err(ErroVolumeRegional::Crescimento)?;
    if !estavel{return Ok(Some([true,false,false,false,false,false]));}
    let mut fs=m.formas_para_caixa(cf.min(),cf.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let i=fs.iter().position(|x|x.0==mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let (_,f)=fs.swap_remove(i);if f.centro()!=cm{return Ok(None);}
    let trilhos=esfera_livre_trilhos_maternos(&f,c,r,max).map_err(erro)?;
    let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024)
        .map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
    let outras_ustrs=consultar_esfera_auxiliar(&mapa,c,r,max).map_err(erro)?==VolumeCandidato::LivreQuantoAsUstrsCandidatas;
    let up=CacheUprosJanela::novo(reg,li.minimo,cf)?.consultar_esfera_auxiliar(c,r as i64,max)?==VolumeUpro::LivreQuantoUpros;
    let mut fs=m.formas_para_caixa(cp.min(),cp.max(),1024).map_err(ErroVolumeRegional::Indice)?;
    let i=fs.iter().position(|x|x.0==mae).ok_or(ErroVolumeRegional::Capacidade)?;
    let (_,f)=fs.swap_remove(i);if f.centro()!=cm{return Ok(None);}
    let mapa=super::ustr_mapa_formas::MapaFormasCandidato::novo(fs,USTR_CREATION_RADIUS_PM,1024)
        .map_err(|e|ErroVolumeRegional::Ustr(ErroVolumeMalha::Mapa(e)))?;
    let rec=consultar_esfera_auxiliar(&mapa,cm,rm,max).map_err(erro)?==VolumeCandidato::LivreQuantoAsUstrsCandidatas&&
        CacheUprosJanela::novo(reg,li.minimo,cp)?.consultar_esfera_auxiliar(cm,rm as i64,max)?==VolumeUpro::LivreQuantoUpros;
    Ok(Some([terceiros,estavel,trilhos,outras_ustrs,up,rec]))
}

#[cfg(all(test,feature="certificacao-numerica"))]
pub(super) fn s796_soma_local(pos:&super::ustr_volume_uint::PosBrotoMaterial,f:super::ustr_volume_uint::FrentePosBroto,max:u64)->Result<bool,super::ustr_volume_uint::ErroVolume>{
    let Some((a,r,n))=pos.estado_fisico()else{return Ok(false);};
    let b=f.centro;
    if f.recuperadas<n||f.raio<r||f.raio>R as u64||a.x.abs_diff(b.x)>1||a.y.abs_diff(b.y)>1||a.z.abs_diff(b.z)>1{return Ok(false);}
    let br=pos.broto_original();
    // As mesmas provas POSITIVAS da varredura original.
    // Qualquer recusa mantém o caminho integral original.
    if a!=b&&br.certificar_afastamento_soma(a,b,f.raio,max)?{return Ok(true);}
    br.certificar_varredura_soma_local(a,b,f.raio,max)
}
