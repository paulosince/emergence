//! S235: testemunho extracelular DIRETO nos instantes característicos
//! da dispersão, com matéria Upro crescente (prefixos históricos).
//! A escala de difusão continua proxy RMS S184, não trajetória
//! molecular observada. Caixas comprovadamente vazias no último
//! instante de travessia permanecem vazias durante travessia em
//! crescimento monotônico; quando não vazias, subdividir e verificar
//! cada centro no seu quantum. Ainda sem Uint/poda dinâmica.
use crate::{Voxel,Instante,espaco::influencia::Caixa,medidas::DistanciaEntreVoxels};
use crate::adam::pcrt::dispersao::{PacotePlasticidade,FaceMaterial,atraso_caracteristico,RAIO_OPERACIONAL_PM,ErroDispersao};
use super::{malha_snapshot_indice::{MalhaRegionalIndexada,ErroIndiceMaterial},ustr_morfologia::{FormaUstr,Extremidade,ErroForma},
    ustr_material_rede::USTR_FRONTEIRA_INICIAL,ustr_ocupacao::{OcupacaoCandidata,caixa_fora_soma,caixa_fora_frusto},
    upro_avancos_ativos::{MapaAvancosCandidato,ErroAtivos},upro_geometria::ErroUproGeom};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAcessoTemporal{Indice(ErroIndiceMaterial),Forma(ErroForma),Ativos(ErroAtivos),Upro(ErroUproGeom),Dispersao(ErroDispersao),MaterialMisto(super::crescimento_regional_candidato::ErroPrimario),Capacidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AcessoTemporal{DiretoCertificado{caixas:u64,chegada:Instante},DiretoNaoCertificado,TempoPendente}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn instante(p:PacotePlasticidade,q:Voxel)->Result<Instante,ErroAcessoTemporal>{
    let d=DistanciaEntreVoxels::medir(p.face.exterior,q).ok_or(ErroAcessoTemporal::Capacidade)?.quadrado_pm2();
    let t=atraso_caracteristico(d).map_err(ErroAcessoTemporal::Dispersao)?.ok_or(ErroAcessoTemporal::Capacidade)?;
    p.liberado.somar(t).ok_or(ErroAcessoTemporal::Capacidade)
}
fn caixa(a:Voxel,b:Voxel)->Result<Caixa,ErroAcessoTemporal>{
    Caixa::nova(Voxel::novo(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)),Voxel::novo(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z))).map_err(|_|ErroAcessoTemporal::Capacidade)
}
// Fonte de matéria temporal: o mapa antigo permanece como
// referência independente para retas; o motor misto inclui os
// prefixos analíticos realmente existentes no instante consultado.
trait FonteMaterialTemporal{
    fn fronteira(&self)->Option<Instante>;
    fn sem_materia(&self,c:Caixa,t:Instante)->Result<bool,ErroAcessoTemporal>;
    fn ponto_livre(&self,q:Voxel,t:Instante)->Result<bool,ErroAcessoTemporal>;
}
impl FonteMaterialTemporal for MapaAvancosCandidato{
    fn fronteira(&self)->Option<Instante>{self.proxima_fronteira()}
    fn sem_materia(&self,c:Caixa,t:Instante)->Result<bool,ErroAcessoTemporal>{
        let l=c.min();let h=c.max();
        for x in self.segmentos_historicos_em_caixa(c,t).map_err(ErroAcessoTemporal::Ativos)?{
            if !x.trecho.caixa_fora(l,h){return Ok(false);}
        }Ok(true)
    }
    fn ponto_livre(&self,q:Voxel,t:Instante)->Result<bool,ErroAcessoTemporal>{
        Ok(self.material_historico(q,t).map_err(ErroAcessoTemporal::Ativos)?.is_empty())
    }
}
impl FonteMaterialTemporal for super::crescimento_regional_candidato::CrescimentoRegionalCandidato{
    fn fronteira(&self)->Option<Instante>{self.proxima_fronteira()}
    fn sem_materia(&self,c:Caixa,t:Instante)->Result<bool,ErroAcessoTemporal>{
        self.caixa_material_mista_livre(c,t).map_err(ErroAcessoTemporal::MaterialMisto)
    }
    fn ponto_livre(&self,q:Voxel,t:Instante)->Result<bool,ErroAcessoTemporal>{
        let x=self.material_historico_misto(q,t).map_err(ErroAcessoTemporal::MaterialMisto)?;
        Ok(x.certos.is_empty()&&x.refinar.is_empty())
    }
}
fn caixa_livre(fs:&[(u64,FormaUstr)],u:&impl FonteMaterialTemporal,p:PacotePlasticidade,a:Voxel,b:Voxel)->Result<bool,ErroAcessoTemporal>{
    let c=caixa(a,b)?;let l=c.min();let h=c.max();
    for (_,f) in fs{
        let c=f.centro();if !caixa_fora_soma(c,l,h){return Ok(false);}
        for p in f.prolongamentos(){
            let n=match p.extremidade{Extremidade::Livre{ponta}=>delta(c,ponta).map(|x|2*x),Extremidade::ContatoCandidato{vizinho}=>delta(c,vizinho)};
            if !caixa_fora_frusto(c,n,l,h){return Ok(false);}
        }
    }
    // Todo subbox contém coordenadas monotônicas entre a fonte e
    // destino; maximizar distância por canto de maior |delta|.
    let s=p.face.exterior;
    let q=Voxel::novo(if l.x.abs_diff(s.x)>h.x.abs_diff(s.x){l.x}else{h.x},
        if l.y.abs_diff(s.y)>h.y.abs_diff(s.y){l.y}else{h.y},
        if l.z.abs_diff(s.z)>h.z.abs_diff(s.z){l.z}else{h.z});
    let t=instante(p,q)?;
    u.sem_materia(c,t)
}
fn livre(fs:&[(u64,FormaUstr)],u:&impl FonteMaterialTemporal,p:PacotePlasticidade,q:Voxel)->Result<bool,ErroAcessoTemporal>{
    for (_,f) in fs{
        let(s,ps)=f.material(q,USTR_FRONTEIRA_INICIAL).map_err(ErroAcessoTemporal::Forma)?;
        if s!=OcupacaoCandidata::Fora||ps.iter().any(|x|x.1!=OcupacaoCandidata::Fora){return Ok(false);}
    }
    u.ponto_livre(q,instante(p,q)?)
}
fn folha(fs:&[(u64,FormaUstr)],u:&impl FonteMaterialTemporal,p:PacotePlasticidade,a:Voxel,b:Voxel,
    extra:&impl Fn(Caixa)->Result<bool,ErroAcessoTemporal>)->Result<bool,ErroAcessoTemporal>{
    let mut pts=vec![];for x in a.x.min(b.x)..=a.x.max(b.x){for y in a.y.min(b.y)..=a.y.max(b.y){for z in a.z.min(b.z)..=a.z.max(b.z){
        let q=Voxel::novo(x,y,z);if extra(Caixa::ponto(q))?&&livre(fs,u,p,q)?{pts.push((q,instante(p,q)?));}
    }}}
    let mut vistos=vec![(a,instante(p,a)?)];let mut i=0;
    while i<vistos.len(){
        let(q,t)=vistos[i];i+=1;if q==b{return Ok(true);}
        for &(v,w) in &pts{if w>=t&&!vistos.iter().any(|x|x.0==v)&&v.x.abs_diff(q.x)+v.y.abs_diff(q.y)+v.z.abs_diff(q.z)==1{vistos.push((v,w));}}
    }Ok(false)
}
fn certificar_fonte_temporal(m:&MalhaRegionalIndexada,u:&impl FonteMaterialTemporal,p:PacotePlasticidade,receptor:FaceMaterial,agora:Instante,max_caixas:u64,
    extra:impl Fn(Caixa)->Result<bool,ErroAcessoTemporal>)->Result<AcessoTemporal,ErroAcessoTemporal>{
    let Some(r)=p.propor_recepcao(receptor).map_err(ErroAcessoTemporal::Dispersao)?else{return Ok(AcessoTemporal::DiretoNaoCertificado);};
    let a=p.face.exterior;let b=receptor.exterior;
    // A agenda deve ter alcançado o instante proposto; não usar
    // previsão de matéria futura como prova de recepção efetiva.
    if agora<r.quantum_caracteristico||u.fronteira().is_some_and(|t|t<=r.quantum_caracteristico){return Ok(AcessoTemporal::TempoPendente);}
    let fs=m.formas_para_esfera(a,RAIO_OPERACIONAL_PM as i64+2).map_err(ErroAcessoTemporal::Indice)?;
    if !extra(Caixa::ponto(a))?||!extra(Caixa::ponto(b))?||!livre(&fs,u,p,a)?||!livre(&fs,u,p,b)?{return Ok(AcessoTemporal::DiretoNaoCertificado);}
    let mut pilha=vec![(a,b)];let mut caixas=0;
    while let Some((a,b))=pilha.pop(){
        if caixas>=max_caixas{return Ok(AcessoTemporal::DiretoNaoCertificado);}caixas+=1;
        if extra(caixa(a,b)?)?&&caixa_livre(&fs,u,p,a,b)?{continue;}
        if a.x.abs_diff(b.x).max(a.y.abs_diff(b.y)).max(a.z.abs_diff(b.z))<=1{
            if !folha(&fs,u,p,a,b,&extra)?{return Ok(AcessoTemporal::DiretoNaoCertificado);}continue;
        }
        let mid=|a:i64,b:i64|((i128::from(a)+i128::from(b))/2) as i64;
        let q=Voxel::novo(mid(a.x,b.x),mid(a.y,b.y),mid(a.z,b.z));
        if q==a||q==b||!extra(Caixa::ponto(q))?||!livre(&fs,u,p,q)?{return Ok(AcessoTemporal::DiretoNaoCertificado);}
        pilha.push((a,q));pilha.push((q,b));
    }
    Ok(AcessoTemporal::DiretoCertificado{caixas,chegada:r.quantum_caracteristico})
}
pub fn certificar_temporal(m:&MalhaRegionalIndexada,u:&MapaAvancosCandidato,p:PacotePlasticidade,receptor:FaceMaterial,agora:Instante,max_caixas:u64)->Result<AcessoTemporal,ErroAcessoTemporal>{
    certificar_fonte_temporal(m,u,p,receptor,agora,max_caixas,|_|Ok(true))
}
/// S337: o chamador deve fornecer quantum já alcançado ou
/// horizonte material explicitamente provado na agenda do Motor.
pub fn certificar_temporal_misto(m:&MalhaRegionalIndexada,u:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,p:PacotePlasticidade,receptor:FaceMaterial,agora:Instante,max_caixas:u64)->Result<AcessoTemporal,ErroAcessoTemporal>{
    certificar_fonte_temporal(m,u,p,receptor,agora,max_caixas,|_|Ok(true))
}
/// S661: mesma régua de dispersão, mas com guarda adicional
/// de matéria variável certificada pelo chamador durante TODO
/// o intervalo. Uma caixa negada exige subdivisão; não é prova
/// de ausência de toda recepção, nem autorização para atravessar.
#[cfg(feature="certificacao-numerica")]
pub(super) fn certificar_temporal_misto_com_guarda(m:&MalhaRegionalIndexada,u:&super::crescimento_regional_candidato::CrescimentoRegionalCandidato,
    p:PacotePlasticidade,receptor:FaceMaterial,agora:Instante,max_caixas:u64,
    extra:impl Fn(Caixa)->Result<bool,ErroAcessoTemporal>)->Result<AcessoTemporal,ErroAcessoTemporal>{
    certificar_fonte_temporal(m,u,p,receptor,agora,max_caixas,extra)
}
#[cfg(test)]
mod tests{
    use super::*;use crate::{adam::pcrt::dispersao::SinalPlasticidade,adam::sdom::ustr_encaminhamento::Ida};
    use super::super::{malha_snapshot_ril::SnapshotMalhaCandidata,upro_avancos_ativos::AvancoAtivo,upro_avanco_tempo::{AvancoLocalGuardado,DirecaoLocal},
        upro_tempo::LimitesComprimento,upro_geometria::Espessura,upro_crescimento_tempo::FS_PM_BASAL};
    #[test]
    fn s235_difusao_escapa_da_ponta_sem_reservar_materia_futura(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let m=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let a=Voxel::novo(0,0,0);let d=DirecaoLocal::nova([1,0,0]).unwrap();
        let av=AvancoLocalGuardado::novo(a,d,1_000_000,Instante::ZERO,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&[]),FS_PM_BASAL).unwrap();
        let mut u=MapaAvancosCandidato::novo(25_000_000,1000).unwrap();
        u.admitir_guardados(Instante::ZERO,vec![AvancoAtivo{id:1,upro:7,ramo:0,avanco:av,espessura:Espessura::inicial()}],100000).unwrap();
        let t=Instante::de_femtossegundos(10*FS_PM_BASAL);let f=FaceMaterial::nova(Voxel::novo(10,0,0),Voxel::novo(11,0,0)).unwrap();
        let p=PacotePlasticidade::novo(SinalPlasticidade::Propagacao(Ida{upro:7,ramo:0,emissao:1}),t,t,1,f).unwrap();
        // Face de receptor instrumental: só testar percurso
        // extracelular, não afirmar material receptor neste lugar.
        let receptor=FaceMaterial::nova(Voxel::novo(1_000_012,0,0),Voxel::novo(1_000_011,0,0)).unwrap();
        let r=p.propor_recepcao(receptor).unwrap().unwrap();
        assert!(u.material_historico(f.exterior,t).unwrap().is_empty());
        assert!(!u.material_historico(f.exterior,r.quantum_caracteristico).unwrap().is_empty());
        assert_eq!(certificar_temporal(&m,&u,p,receptor,t,10000).unwrap(),AcessoTemporal::TempoPendente);
        let x=certificar_temporal(&m,&u,p,receptor,r.quantum_caracteristico,10000).unwrap();
        let AcessoTemporal::DiretoCertificado{chegada,caixas}=x else{panic!("{x:?}")};assert_eq!(chegada,r.quantum_caracteristico);
        println!("S235 caminho temporal certificado em {} caixas; exterior da fonte ocupado depois da travessia mas livre no quantum efetivo",caixas);
        // S661: a mesma prova deve perder validade diante de um
        // corpo adicional no percurso (nem atravessar nem declarar
        // que outra rota é impossível).
        let ob=Caixa::ponto(Voxel::novo(500_000,0,0));
        let guarda=|c:Caixa|Ok(c.distancia_minima_pm(ob)>0);
        assert_eq!(certificar_fonte_temporal(&m,&u,p,receptor,chegada,10000,guarda).unwrap(),AcessoTemporal::DiretoNaoCertificado);
        let longe=Caixa::ponto(Voxel::novo(500_000,100,0));
        assert_eq!(certificar_fonte_temporal(&m,&u,p,receptor,chegada,10000,|c|Ok(c.distancia_minima_pm(longe)>0)).unwrap(),x);
        println!("S661 obstáculo variável interceptado impede testemunho direto; corpo alheio não muda a prova anterior");
    }
}
