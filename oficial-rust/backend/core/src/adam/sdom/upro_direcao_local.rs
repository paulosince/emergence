//! S203: decisão do menor desvio angular local (Paulo 15h06),
//! guiamento é dado física/localmente ou orientação anterior.
//! O conjunto inicial é o dos 26 centros vizinhos do voxel; qualquer
//! discretização além deste candidato requer auditoria. Aplicar
//! apenas ao próximo quantum, nunca a um destino pré-selecionado.
//! Sorteio exato e reprodutível é reservado a empate de permissividade.
use std::cmp::Ordering;
use crate::{Voxel,adam::transducao::transdutor_candidato::UtrdAuditiva};
use super::{upro_avanco_tempo::{DirecaoLocal,ErroAvanco},malha_snapshot_indice::FonteMaterialUstr,
    upro_crescimento_local_ril::{guardar_passo_refinado,GuardaTrecho,ErroGuarda},
    upro_material_dinamico::{MaterialUprosCandidato,SegmentoMaterial,GuardaUpro,ErroMapaUpro},upro_geometria::{TrechoUpro,Espessura,ErroUproGeom}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroDirecao{Capacidade,Preferencia,Avanco(ErroAvanco),Ustr(ErroGuarda),Upro(ErroMapaUpro),Geometria(ErroUproGeom)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Permissao{Livre,Impedida,Indeterminada}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ChaveEmpate{pub semente:u64,pub upro:u64,pub ramo:u64,pub decisao:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EscolhaDirecao{Escolhida{direcao:DirecaoLocal,empatadas:usize,sorteio:Option<u64>},Indeterminada,SemPassoLocal}
fn mix(mut x:u64)->u64{x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);x^(x>>31)}
fn empate(c:ChaveEmpate,n:usize)->(usize,u64){
    let n=n as u64;let base=mix(c.semente)^mix(c.upro)^mix(c.ramo.wrapping_add(0x3bb3baad))^mix(c.decisao.wrapping_add(0x7f4a7c15));
    let mut i=0u64;
    // Rejeição da faixa residual para não introduzir viés de módulo.
    let lim=n.wrapping_neg()%n;
    loop{let x=mix(base.wrapping_add(i.wrapping_mul(0x9e3779b97f4a7c15)));
        if x>=lim{return ((x%n) as usize,x);}i=i.wrapping_add(1);}
}
pub(crate) fn sorteio_reprodutivel(chave:ChaveEmpate,n:usize)->Result<(usize,u64),ErroDirecao>{
    if n==0{return Err(ErroDirecao::Capacidade);}Ok(empate(chave,n))
}
fn dot(p:[i64;3],d:DirecaoLocal)->i128{p.into_iter().zip(d.componentes()).map(|(x,y)|i128::from(x)*i128::from(y)).sum()}
pub(crate) fn angular(p:[i64;3],a:DirecaoLocal,b:DirecaoLocal)->Result<Ordering,ErroDirecao>{
    let (x,y)=(dot(p,a),dot(p,b));
    if x.signum()!=y.signum(){return Ok(x.signum().cmp(&y.signum()));}
    if x==0{return Ok(Ordering::Equal);}
    let aa=x.unsigned_abs().checked_pow(2).and_then(|v|v.checked_mul(b.norma2())).ok_or(ErroDirecao::Capacidade)?;
    let bb=y.unsigned_abs().checked_pow(2).and_then(|v|v.checked_mul(a.norma2())).ok_or(ErroDirecao::Capacidade)?;
    Ok(if x>0{aa.cmp(&bb)}else{bb.cmp(&aa)})
}
pub fn escolher<F>(preferencia:[i64;3],chave:ChaveEmpate,consultar:F)->Result<EscolhaDirecao,ErroDirecao>
where F:FnMut(DirecaoLocal)->Result<Permissao,ErroDirecao>{escolher_ou_manter(preferencia,chave,None,consultar)}
/// Persistência da decisão anterior enquanto ainda minimiza o desvio.
/// Não re-sortear devido à granularidade de um bloco de processamento.
pub fn escolher_ou_manter<F>(preferencia:[i64;3],chave:ChaveEmpate,atual:Option<DirecaoLocal>,mut consultar:F)->Result<EscolhaDirecao,ErroDirecao>
where F:FnMut(DirecaoLocal)->Result<Permissao,ErroDirecao>{
    if preferencia==[0;3]{return Err(ErroDirecao::Preferencia);}
    let mut dirs=vec![];
    for x in -1..=1{for y in -1..=1{for z in -1..=1{if [x,y,z]!=[0;3]{
        dirs.push(DirecaoLocal::nova([x,y,z]).map_err(ErroDirecao::Avanco)?);
    }}}}
    while !dirs.is_empty(){
        let mut melhor=dirs[0];for &d in &dirs{if angular(preferencia,d,melhor)?==Ordering::Greater{melhor=d;}}
        let (mut grupo,mut resto)=(vec![],vec![]);
        for d in dirs{if angular(preferencia,d,melhor)?==Ordering::Equal{grupo.push(d);}else{resto.push(d);}}
        let mut livres=vec![];let mut inc=false;
        for d in grupo{match consultar(d)?{Permissao::Livre=>livres.push(d),Permissao::Impedida=>{},Permissao::Indeterminada=>inc=true}}
        // Um candidato de ângulo igual ou melhor ainda indecidido
        // impede sortear apenas a parte conhecida ou avançar num pior.
        if inc{return Ok(EscolhaDirecao::Indeterminada);}
        if let Some(d)=atual{if livres.contains(&d){return Ok(EscolhaDirecao::Escolhida{direcao:d,empatadas:livres.len(),sorteio:None});}}
        if livres.len()==1{return Ok(EscolhaDirecao::Escolhida{direcao:livres[0],empatadas:1,sorteio:None});}
        if !livres.is_empty(){let (k,s)=empate(chave,livres.len());return Ok(EscolhaDirecao::Escolhida{direcao:livres[k],empatadas:livres.len(),sorteio:Some(s)});}
        dirs=resto;
    }
    Ok(EscolhaDirecao::SemPassoLocal)
}
/// S256: refinar apenas consultas ainda indeterminadas no MESMO
/// quantum e prefixo de matéria. Uma prova exata Livre/Impedida
/// independe do orçamento posterior. Não cachear entre fronteiras,
/// mudança de matéria ou identidade de Upro.
pub fn escolher_refinando<F>(preferencia:[i64;3],chave:ChaveEmpate,atual:Option<DirecaoLocal>,orcamentos:&[u64],mut consultar:F)->Result<(EscolhaDirecao,u64),ErroDirecao>
where F:FnMut(DirecaoLocal,u64)->Result<Permissao,ErroDirecao>{
    if orcamentos.is_empty()||orcamentos.windows(2).any(|x|x[0]>=x[1]){return Err(ErroDirecao::Capacidade);}
    let mut exatas=std::collections::BTreeMap::new();
    for &max in orcamentos{
        let escolha=escolher_ou_manter(preferencia,chave,atual,|d|{
            let c=d.componentes();
            if let Some(&p)=exatas.get(&c){return Ok(p);}
            let p=consultar(d,max)?;
            if p!=Permissao::Indeterminada{exatas.insert(c,p);}
            Ok(p)
        })?;
        if escolha!=EscolhaDirecao::Indeterminada{return Ok((escolha,max));}
    }
    Ok((EscolhaDirecao::Indeterminada,*orcamentos.last().unwrap()))
}

/// Guarda no próximo centro inteiro: não refazer direção por bloco,
/// não reservar o futuro, não tratar indeterminação como impedimento.
pub fn escolher_material(m:&impl FonteMaterialUstr,upros:&MaterialUprosCandidato,lado:UtrdAuditiva,p:Voxel,preferencia:[i64;3],chave:ChaveEmpate,max_caixas:u64)->Result<EscolhaDirecao,ErroDirecao>{
    escolher_material_ou_manter(m,upros,lado,p,preferencia,chave,None,max_caixas)
}
pub fn escolher_material_ou_manter(m:&impl FonteMaterialUstr,upros:&MaterialUprosCandidato,lado:UtrdAuditiva,p:Voxel,preferencia:[i64;3],chave:ChaveEmpate,atual:Option<DirecaoLocal>,max_caixas:u64)->Result<EscolhaDirecao,ErroDirecao>{
    escolher_ou_manter(preferencia,chave,atual,|d|{
        let q=d.ponto(p,1).map_err(ErroDirecao::Avanco)?;
        let u=guardar_passo_refinado(m,lado,p,q,max_caixas).map_err(ErroDirecao::Ustr)?.0;
        if matches!(u,GuardaTrecho::ColisaoCertificada{..}){return Ok(Permissao::Impedida);}
        let tr=TrechoUpro::novo(p,q,Espessura::inicial()).map_err(ErroDirecao::Geometria)?;
        let g=upros.guardar(SegmentoMaterial{id:u64::MAX,upro:chave.upro,ramo:chave.ramo,trecho:tr},max_caixas).map_err(ErroDirecao::Upro)?;
        if matches!(g,GuardaUpro::Colisao{..}){return Ok(Permissao::Impedida);}
        if u==GuardaTrecho::LivreQuantoUstr&&g==GuardaUpro::LivreQuantoUpros{Ok(Permissao::Livre)}else{Ok(Permissao::Indeterminada)}
    })
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s256_cache_no_mesmo_quantum_equivale_a_repetir_consultas(){
        let mut normal=0u64;let mut reduzido=0u64;let budgets=[100_000,1_000_000,5_000_000];
        for k in 0..8192u64{
            let chave=ChaveEmpate{semente:k,upro:42,ramo:0,decisao:k%29};
            let consulta=|d:DirecaoLocal,max:u64|{
                let v=d.componentes();let x=mix(k^(v[0]+1) as u64^((v[1]+1) as u64)<<2^((v[2]+1) as u64)<<4);
                let b=budgets[(x%3) as usize];
                if max<b{Permissao::Indeterminada}else if x%4==0{Permissao::Livre}else{Permissao::Impedida}
            };
            let atual=if k%2==0{Some(DirecaoLocal::nova([1,1,0]).unwrap())}else{None};
            let preferencia=[0,1,0];let mut a=(EscolhaDirecao::Indeterminada,budgets[2]);
            for max in budgets{a=(escolher_ou_manter(preferencia,chave,atual,|d|{normal+=1;Ok(consulta(d,max))}).unwrap(),max);if a.0!=EscolhaDirecao::Indeterminada{break;}}
            let b=escolher_refinando(preferencia,chave,atual,&budgets,|d,max|{reduzido+=1;Ok(consulta(d,max))}).unwrap();assert_eq!(a,b);
        }
        assert!(reduzido<normal);
        println!("S256 escolhas idênticas em 8192 cenários: consultas {} -> {}",normal,reduzido);
    }
    #[test]
    fn s203_minimo_desvio_e_empate_exato(){
        let mut ch=ChaveEmpate{semente:123,upro:42,ramo:0,decisao:1};
        let livre=|_|Ok(Permissao::Livre);
        assert_eq!(escolher([0,1,0],ch,livre).unwrap(),EscolhaDirecao::Escolhida{direcao:DirecaoLocal::nova([0,1,0]).unwrap(),empatadas:1,sorteio:None});
        let ob=|d:DirecaoLocal|Ok(if d.componentes()==[0,1,0]{Permissao::Impedida}else{Permissao::Livre});
        let a=escolher([0,1,0],ch,ob).unwrap();assert_eq!(a,escolher([0,1,0],ch,ob).unwrap());
        let mut dists=std::collections::BTreeMap::new();
        for s in 0..8192{ch.decisao=s;let x=escolher([0,1,0],ch,ob).unwrap();
            let EscolhaDirecao::Escolhida{direcao,empatadas:4,sorteio:Some(_)}=x else{panic!("{x:?}")};
            assert_eq!(direcao.norma2(),2);assert_eq!(direcao.componentes()[1],1);
            *dists.entry(direcao.componentes()).or_insert(0usize)+=1;
        }
        assert_eq!(dists.len(),4);assert!(dists.values().all(|&v|(1800..2300).contains(&v)));
        let ind=|d:DirecaoLocal|Ok(if d.componentes()==[0,1,0]{Permissao::Indeterminada}else{Permissao::Livre});
        assert_eq!(escolher([0,1,0],ch,ind).unwrap(),EscolhaDirecao::Indeterminada);
        assert_eq!(escolher([0,1,0],ch,|_|Ok(Permissao::Impedida)).unwrap(),EscolhaDirecao::SemPassoLocal);
        println!("S203 menor ângulo sem float; empate de quatro direções 8192 chaves: {:?}; indeterminado não permite escolher ângulo pior",dists);
    }
}
