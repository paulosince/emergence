//! S237: primeiro instante potencial no soma considerando a
//! superfície receptora inteira e o disco emissor inteiro.
//! A menor demora é soma da difusão característica e trilho físico
//! interno, não menor distância de uma face isolada. Prova ainda
//! relativa à exposição estática informada; caminho temporal S235
//! permanece necessário antes de aceitar recepção efetiva.
use std::{cmp::Reverse,collections::BinaryHeap};
use crate::{Voxel,Instante,espaco::influencia::Caixa};
use crate::adam::pcrt::{disco_terminal::{PacoteDiscoUpro,face_mais_proxima,Exposicao,ErroDisco},
    dispersao::{FaceMaterial,RecepcaoPossivel,atraso_caracteristico,ErroDispersao,RAIO_OPERACIONAL_PM}};
use super::{malha_snapshot_indice::{MalhaRegionalIndexada,ErroIndiceMaterial},ustr_morfologia::{FormaUstr,Extremidade,ErroForma},
    ustr_ocupacao::{OcupacaoCandidata,caixa_fora_soma,caixa_fora_frusto},ustr_material_rede::USTR_FRONTEIRA_INICIAL,
    ustr_captacao_material::{certificar,SuperficieUstr,ChegadaAoSomaCertificada},ustr_tempo::{medir_segmento,ErroAtraso},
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
/// Ater-se a um receptor Ustr fisicamente localizado. Não eleger
/// "o mais próximo" pela ordem de iteração nem por testemunhos
/// esparsos. Se o orçamento não resolve o limite inferior, manter
/// a pendência no relógio, não afirmar que o receptor não recebe.
pub fn buscar_soma(m:&MalhaRegionalIndexada,emissao:PacoteDiscoUpro,id:u64,upros:&[TrechoUpro],max_caixas:u64,max_fonte:u64,semente:Option<FaceMaterial>)->Result<BuscaReceptor,ErroBuscaReceptor>{
    let f=m.snapshot().forma(id).map_err(|_|ErroBuscaReceptor::Capacidade)?;let soma=f.centro();
    let fonte=emissao.disco.caixa_exterior().map_err(ErroBuscaReceptor::Disco)?;
    let busca=fonte.expandir(RAIO_OPERACIONAL_PM+1).map_err(|_|ErroBuscaReceptor::Capacidade)?;
    let (l,h)=(xyz(busca.min()),xyz(busca.max()));let s=xyz(soma);
    let ns=f.prolongamentos().iter().map(|p|match p.extremidade{Extremidade::Livre{ponta}=>d(soma,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>d(soma,vizinho)}).collect::<Vec<_>>();
    let chave=|face:usize,l:[i64;3],h:[i64;3]|->Result<Option<(Instante,[i64;3])>,ErroBuscaReceptor>{
        if caixa_fora_soma(soma,v(l),v(h))&&ns.iter().all(|&n|caixa_fora_frusto(soma,n,v(l),v(h))){return Ok(None);}
        let ex=FACES[face];let ext=|p:[i64;3]|v(p).deslocar(ex[0],ex[1],ex[2]).ok_or(ErroBuscaReceptor::Capacidade);
        let cx=Caixa::nova(ext(l)?,ext(h)?).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        let d2=menor_quadrado(fonte,cx).ok_or(ErroBuscaReceptor::Capacidade)?;
        let Some(td)=atraso_caracteristico(d2).map_err(ErroBuscaReceptor::Dispersao)?else{return Ok(None);};
        let q=std::array::from_fn(|i|s[i].clamp(l[i],h[i]));
        let tg=medir_segmento(soma,v(q)).map_err(ErroBuscaReceptor::Atraso)?.atraso_geometrico_direto;
        let t=emissao.liberado.somar(td).and_then(|t|t.somar(tg)).ok_or(ErroBuscaReceptor::Capacidade)?;
        Ok(Some((t,q)))
    };
    let mut fila=BinaryHeap::new();let(mut melhor,mut pendente,mut caixas)=(None::<ReceptorPotencial>,None::<Instante>,0);
    if let Some(q)=semente{
        let (x,_)=avaliar_face(m,emissao,&f,id,q.corpo,q,upros,max_fonte)?;melhor=x;
    }
    for face in 0..6{if let Some((t,q))=chave(face,l,h)?{fila.push(Reverse((t,face,l,h,q)));}}
    while let Some(Reverse((t,dir,l,h,q)))=fila.pop(){
        if melhor.is_some_and(|x|x.soma_em<=t){break;}
        if caixas>=max_caixas{pendente=Some(pendente.map_or(t,|p|p.min(t)));break;}caixas+=1;
        let p=v(q);let ex=FACES[dir];let ext=p.deslocar(ex[0],ex[1],ex[2]).ok_or(ErroBuscaReceptor::Capacidade)?;
        let face=FaceMaterial::nova(p,ext).map_err(ErroBuscaReceptor::Dispersao)?;
        let(x,inc)=avaliar_face(m,emissao,&f,id,p,face,upros,max_fonte)?;
        if let Some(x)=x{
            if melhor.is_none_or(|a|x.soma_em<a.soma_em){melhor=Some(x);}
            if x.soma_em==t{continue;}
        }
        if l==h{if inc{pendente=Some(pendente.map_or(t,|a|a.min(t)));}continue;}
        let k=(0..3).max_by_key(|&i|h[i].abs_diff(l[i])).unwrap();
        let z=i64::try_from(i128::from(l[k])+i128::from(h[k].abs_diff(l[k])/2)).map_err(|_|ErroBuscaReceptor::Capacidade)?;
        let(mut he,mut ld)=(h,l);he[k]=z;ld[k]=z+1;
        for(l,h)in [(l,he),(ld,h)]{if let Some((t,q))=chave(dir,l,h)?{
            if melhor.is_none_or(|x|t<x.soma_em){fila.push(Reverse((t,dir,l,h,q)));}
        }}
    }
    Ok(BuscaReceptor{melhor,provada:pendente.is_none_or(|p|melhor.is_some_and(|a|p>=a.soma_em)),caixas,menor_pendente:pendente})
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::adam::{pcrt::{disco_terminal::DiscoTerminal,dispersao::SinalPlasticidade},sdom::ustr_encaminhamento::Ida,transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,ril_configuracao::carregar_fixture,aproximacao_nucleo_ril::aproximacao,saidas_upro_cpro::SaidasUprosCandidatas,
        upro_avanco_tempo::DirecaoLocal,upro_geometria::Espessura,ustr_superficie_ril::testemunhos_superficies};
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
            let seed=antigos.testemunhos.iter().find(|x|x.ustr==id).map(|x|x.recepcao.receptor);
            let r=buscar_soma(&m,disco,id,&[tubo],1000,10000,seed).unwrap();ns+=1;
            if let Some(x)=r.melhor{candidatos+=1;println!("S237 Ustr={} soma_potencial_fs={} receptor={:?} fonte_minima={} mínimo_global_provado={} caixas={} limite_pendente={:?}",id,x.soma_em.femtossegundos(),x.recepcao.receptor,x.fonte_minima_provada,r.provada,r.caixas,r.menor_pendente);}
            if r.provada{provadas+=1;}else{pendentes+=1;}
        }
        println!("S237 Ustrs_consultadas={} candidatos={} provas={} pendencias={} (geometria estática, não recepção efetiva)",ns,candidatos,provadas,pendentes);
    }
}
