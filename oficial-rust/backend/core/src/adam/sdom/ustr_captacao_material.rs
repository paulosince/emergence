//! S189: captação em qualquer superfície Ustr (decisão de Paulo).
//! O sinal entra no voxel efetivamente alcançado e percorre matéria
//! até o centro do soma. Não se transfere à ponta do prolongamento.
//! A cadeia digital é prova material; régua geométrica S117 mede a
//! reta no interior soma/frusto, não uma soma de passos ortogonais.
use crate::{Voxel,Duracao,medidas::DistanciaEntreVoxels};
use super::{ustr_morfologia::{FormaUstr,ErroForma},ustr_material_rede::USTR_FRONTEIRA_INICIAL,
    ustr_ocupacao::OcupacaoCandidata,ustr_tempo::{medir_segmento,ErroAtraso}};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum SuperficieUstr{Soma,Prolongamento(u8)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCaptacao{Forma(ErroForma),Atraso(ErroAtraso),Material,Continuidade,Capacidade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ChegadaAoSomaCertificada{pub parte:SuperficieUstr,pub receptor:Voxel,pub soma:Voxel,pub distancia:DistanciaEntreVoxels,pub atraso:Duracao,pub caixas_certificadas:u64}
fn ocupacao(f:&FormaUstr,p:Voxel,parte:SuperficieUstr)->Result<(bool,bool),ErroCaptacao>{
    let (soma,ps)=f.material(p,USTR_FRONTEIRA_INICIAL).map_err(ErroCaptacao::Forma)?;
    let a=soma==OcupacaoCandidata::Dentro;
    let b=match parte{SuperficieUstr::Soma=>false,SuperficieUstr::Prolongamento(id)=>ps.iter().any(|(i,x)|*i==id&&*x==OcupacaoCandidata::Dentro)};
    Ok((a,b))
}
fn material(f:&FormaUstr,p:Voxel,parte:SuperficieUstr)->Result<bool,ErroCaptacao>{
    let(a,b)=ocupacao(f,p,parte)?;Ok(a||b)
}
fn caixa(f:&FormaUstr,a:Voxel,b:Voxel,parte:SuperficieUstr)->Result<bool,ErroCaptacao>{
    let(mut soma,mut frusto)=(true,true);
    for x in [a.x,b.x]{for y in [a.y,b.y]{for z in [a.z,b.z]{
        let(s,p)=ocupacao(f,Voxel::novo(x,y,z),parte)?;soma&=s;frusto&=p;
    }}}Ok(soma||frusto)
}
fn folha(f:&FormaUstr,a:Voxel,b:Voxel,parte:SuperficieUstr)->Result<bool,ErroCaptacao>{
    let mut pts=vec![];for x in a.x.min(b.x)..=a.x.max(b.x){for y in a.y.min(b.y)..=a.y.max(b.y){for z in a.z.min(b.z)..=a.z.max(b.z){
        let p=Voxel::novo(x,y,z);if material(f,p,parte)?{pts.push(p);}
    }}}
    let mut vistos=vec![a];let mut i=0;
    while i<vistos.len(){let p=vistos[i];i+=1;if p==b{return Ok(true);}
        for &q in &pts{if !vistos.contains(&q)&&p.x.abs_diff(q.x)+p.y.abs_diff(q.y)+p.z.abs_diff(q.z)==1{vistos.push(q);}}
    }Ok(false)
}
/// Soma é convexa. Cada frusto é o casco convexo dos discos S101;
/// na reta radial ao soma, a seção permitida cresce rumo à base;
/// na base o disco está contido na esfera. Provar cadeia digital por
/// subdivisão: se todos os oito centros de canto da caixa pertencem
/// à MESMA parte convexa, qualquer caminho de faces dentro dela
/// é material. No menor caso, testar conectividade entre até 8 voxels.
/// Falha é indeterminada, não autorização por interpolação.
pub fn certificar(f:&FormaUstr,p:Voxel,parte:SuperficieUstr)->Result<ChegadaAoSomaCertificada,ErroCaptacao>{
    let c=f.centro();let (s,q)=ocupacao(f,p,parte)?;
    if match parte{SuperficieUstr::Soma=>!s,SuperficieUstr::Prolongamento(_)=>!q}{return Err(ErroCaptacao::Material);}
    let mut pilha=vec![(c,p)];let mut n=0u64;
    while let Some((a,b))=pilha.pop(){
        n+=1;if n>1_000_000{return Err(ErroCaptacao::Continuidade);}
        if caixa(f,a,b,parte)?{continue;}
        if a.x.abs_diff(b.x).max(a.y.abs_diff(b.y)).max(a.z.abs_diff(b.z))<=1{
            if !folha(f,a,b,parte)?{return Err(ErroCaptacao::Continuidade);}continue;
        }
        let meio=|x:i64,y:i64|i64::try_from((i128::from(x)+i128::from(y))/2).unwrap();
        let m=Voxel::novo(meio(a.x,b.x),meio(a.y,b.y),meio(a.z,b.z));
        if m==a||m==b||!material(f,m,parte)?{return Err(ErroCaptacao::Continuidade);}
        pilha.push((a,m));pilha.push((m,b));
    }
    let med=medir_segmento(c,p).map_err(ErroCaptacao::Atraso)?;
    Ok(ChegadaAoSomaCertificada{parte,receptor:p,soma:c,distancia:med.distancia,atraso:med.atraso_geometrico_direto,caixas_certificadas:n})
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ril_configuracao::carregar_fixture,malha_inicial_ril::MalhaInicialCandidata,ustr_morfologia::Extremidade,
        ustr_contato_voxel::testemunhar};
    use std::collections::BTreeMap;
    #[test]
    fn s189_captacao_soma_e_lateral_em_formas_reais(){
        let c=carregar_fixture();let m=MalhaInicialCandidata::nova_regional(&c,[0x53444f45,0x53444f44],1_000_000).unwrap();
        let mut a=BTreeMap::new();
        for u in m.centros(){if let Some(r)=c.regiao(u.chave.lado,u.centro).unwrap(){
            let score=(u8::abs_diff(r.i,31) as u16+u8::abs_diff(r.l,31) as u16,u.id);
            let x=a.entry((u.chave.lado,r.r)).or_insert(score);if score<*x{*x=score;}
        }}
        let(mut ns,mut np,mut nl,mut caixas)=(0,0,0,0u64);
        for &(_,id) in a.values(){
            let f=m.forma(id).unwrap();let c=f.centro();
            let p=c.deslocar(2_400_000,3_200_000,0).unwrap();
            let x=certificar(&f,p,SuperficieUstr::Soma).unwrap();ns+=1;caixas+=x.caixas_certificadas;
            for v in f.prolongamentos(){
                let t=match v.extremidade{
                    Extremidade::Livre{ponta}=>ponta,
                    Extremidade::ContatoCandidato{vizinho}=>{
                        let w=testemunhar(c,vizinho,USTR_FRONTEIRA_INICIAL).unwrap().primeiro.unwrap();
                        if (c.x,c.y,c.z)<(vizinho.x,vizinho.y,vizinho.z){w.menor}else{w.maior}
                    }
                };
                let parte=SuperficieUstr::Prolongamento(v.id);
                let a=certificar(&f,t,parte).unwrap();np+=1;caixas+=a.caixas_certificadas;
                // Posição não-terminal no trecho, seguida de busca
                // radial inteira da última célula material em +x/+z.
                // Não ajustar a morfologia, só consultar o corpo.
                let p=Voxel::novo((c.x+t.x)/2,(c.y+t.y)/2,(c.z+t.z)/2);
                if !ocupacao(&f,p,parte).unwrap().1{continue;}
                for (dx,dy,dz) in [(1,0,0),(0,1,0),(0,0,1)]{
                    let mut lo=0i64;let mut hi=2_000_000i64;
                    if ocupacao(&f,p.deslocar(dx*hi,dy*hi,dz*hi).unwrap(),parte).unwrap().1{continue;}
                    while hi-lo>1{let k=lo+(hi-lo)/2;if ocupacao(&f,p.deslocar(dx*k,dy*k,dz*k).unwrap(),parte).unwrap().1{lo=k;}else{hi=k;}}
                    let q=p.deslocar(dx*lo,dy*lo,dz*lo).unwrap();
                    if let Ok(z)=certificar(&f,q,parte){nl+=1;caixas+=z.caixas_certificadas;}
                }
            }
        }
        assert_eq!(ns,128);assert_eq!(np,128*14);assert!(nl>0);
        println!("S189 somas={} terminais={} laterais_certificados={} caixas_continuas={} (não autoriza pacote sem prova de superfície e acesso)",ns,np,nl,caixas);
    }
}
