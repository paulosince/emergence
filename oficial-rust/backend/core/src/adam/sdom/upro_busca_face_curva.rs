//! S320: minimização por faces reais da seção terminal analítica.
//! A caixa é somente limite inferior para distância entre exteriores.
//! Um teste geométrico em caixa pode eliminar, jamais admitir face.
//! Exposição vem do mapa material no quantum, não da pose arredondada.
use std::{cmp::Reverse,collections::BinaryHeap};
use crate::{Voxel,adam::pcrt::{disco_terminal::{BuscaFace,FaceMinima,Exposicao},dispersao::FaceMaterial}};
use super::{upro_peca_universo::{PrefixoPeca,ErroPeca},upro_arco_certificado::MateriaArco};
const FACES:[[i64;3];6]=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
fn xyz(p:Voxel)->[i64;3]{[p.x,p.y,p.z]}
fn v(p:[i64;3])->Voxel{Voxel::novo(p[0],p[1],p[2])}
pub fn face_mais_proxima_curva<F>(p:&PrefixoPeca,alvo:Voxel,max:u64,exp:F)->Result<BuscaFace,ErroPeca>
where F:FnMut(FaceMaterial)->Result<Exposicao,ErroPeca>{
    face_mais_proxima_curva_limitada(p,alvo,u128::MAX,max,exp)
}
/// S659: uma esfera é limite de procura, não testemunho de contato.
/// Caixas fora do raio são excluídas por prova, faces ainda exigem matéria.
pub(super) fn face_mais_proxima_curva_limitada<F>(p:&PrefixoPeca,alvo:Voxel,raio2:u128,max:u64,mut exp:F)->Result<BuscaFace,ErroPeca>
where F:FnMut(FaceMaterial)->Result<Exposicao,ErroPeca>{
    let (l,h)=p.limites();
    // Um centro do corpo pode pertencer à peça anterior e ficar
    // até um pm atrás do plano do cap. Aresta que cruza o disco
    // garante distância <=1 até o disco; ampliar a caixa, nunca
    // reduzir o conjunto com um arredondamento de pose.
    let l=l.deslocar(-1,-1,-1).ok_or(ErroPeca::Capacidade)?;
    let h=h.deslocar(1,1,1).ok_or(ErroPeca::Capacidade)?;
    let alvo=xyz(alvo);
    let mut fila=BinaryHeap::new();let mut melhor=None::<FaceMinima>;let mut pendente=None::<u128>;let mut caixas=0;
    // S361: projeção somente como testemunho inicial. O mínimo
    // continua sendo provado pela mesma fila de caixas, e toda
    // face sugerida precisa de exposição material efetiva.
    let limite=p.limite_terminal()?;
    let global=limite.distancia2_exterior(v(alvo),v(alvo)).map_err(|_|ErroPeca::Capacidade)?;
    if global>raio2{return Ok(BuscaFace{melhor:None,provada:true,caixas:0,menor_pendente:None});}
    if max>=500{
        for face in limite.sementes_exterior(v(alvo)).map_err(|_|ErroPeca::Capacidade)?.into_iter().take(160){
            if p.face_terminal(face.corpo,face.exterior)?==MateriaArco::Fora{continue;}
            let ex=xyz(face.exterior);
            let d=(0..3).try_fold(0u128,|s,i|s.checked_add(u128::from(alvo[i].abs_diff(ex[i])).pow(2))).ok_or(ErroPeca::Capacidade)?;
            if d>raio2||exp(face)?!=Exposicao::Livre{continue;}
            melhor=Some(FaceMinima{face,distancia2_pm:d});break;
        }
    }

    let chave=|f:usize,l:[i64;3],h:[i64;3]|->Result<Option<(u128,[i64;3])>,ErroPeca>{
        if (0..3).any(|i|l[i]>h[i]){return Ok(None);}
        let dir=FACES[f];if p.face_terminal_caixa(v(l),v(h),dir)?==MateriaArco::Fora{return Ok(None);}
        let mut q=[0i64;3];let mut d=0u128;
        for i in 0..3 {
            q[i]=alvo[i].checked_sub(dir[i]).ok_or(ErroPeca::Capacidade)?.clamp(l[i],h[i]);
            let ext=q[i].checked_add(dir[i]).ok_or(ErroPeca::Capacidade)?;
            d=d.checked_add(u128::from(alvo[i].abs_diff(ext)).pow(2)).ok_or(ErroPeca::Capacidade)?;
        }
        let d=d.max(global);Ok((d<=raio2).then_some((d,q)))
    };
    for f in 0..6{if let Some((d,q))=chave(f,xyz(l),xyz(h))?{fila.push(Reverse((d,f,xyz(l),xyz(h),q)));}}
    while let Some(Reverse((d,f,l,h,q)))=fila.pop(){
        if melhor.is_some_and(|m|d>=m.distancia2_pm){break;}
        if caixas>=max{pendente=Some(pendente.map_or(d,|x|x.min(d)));break;}
        caixas+=1;let dir=FACES[f];let corpo=v(q);let exterior=corpo.deslocar(dir[0],dir[1],dir[2]).ok_or(ErroPeca::Capacidade)?;
        let face=FaceMaterial::nova(corpo,exterior).map_err(|_|ErroPeca::Geometria)?;
        match exp(face)?{
            Exposicao::Livre=>{melhor=Some(FaceMinima{face,distancia2_pm:d});continue;}
            Exposicao::Indeterminada if l==h=>{pendente=Some(pendente.map_or(d,|x|x.min(d)));continue;}
            _=>{}
        }
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|h[i].abs_diff(l[i])).unwrap();
        let m=i64::try_from(i128::from(l[k])+i128::from(h[k].abs_diff(l[k])/2)).map_err(|_|ErroPeca::Capacidade)?;
        let(mut he,mut ld)=(h,l);he[k]=m;ld[k]=m+1;
        for (l,h) in [(l,he),(ld,h)]{
            if let Some((d,q))=chave(f,l,h)?{if melhor.is_none_or(|m|d<m.distancia2_pm){fila.push(Reverse((d,f,l,h,q)));}}
        }
    }
    Ok(BuscaFace{melhor,provada:pendente.is_none_or(|x|melhor.is_some_and(|m|x>=m.distancia2_pm)),caixas,menor_pendente:pendente})
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{upro_peca_universo::PecaUniverso,upro_pose_curva::{TrajetoAnalitico,QuadroCurvo,PassoPose},upro_tateamento::EscalaAngular,upro_geometria::Espessura};
    #[test]
    fn s361_testemunho_projetado_distante_sem_minimo_presumido(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let t=crate::Instante::de_femtossegundos(100);let a=PecaUniverso::nova(1,2,0,t,TrajetoAnalitico::novo(Voxel::novo(0,0,0),esc,e),PassoPose{quadro:q,k0:0,k1:1,pm:1}).unwrap();
        let p=a.certificar(a.fim().unwrap(),128).unwrap().unwrap();
        let exp=|f:FaceMaterial|->Result<Exposicao,ErroPeca>{
            let cls=p.face_terminal(f.corpo,f.exterior)?;let corpo=p.caixa(f.corpo,f.corpo,false)?;let ext=p.caixa(f.exterior,f.exterior,false)?;
            Ok(if cls==MateriaArco::Fora||corpo==MateriaArco::Fora||ext==MateriaArco::Dentro{Exposicao::Impedida}
            else if cls==MateriaArco::Dentro&&corpo==MateriaArco::Dentro&&ext==MateriaArco::Fora{Exposicao::Livre}else{Exposicao::Indeterminada})
        };
        let alvo=Voxel::novo(1_000_000,-1_200_000,0);
        let r=face_mais_proxima_curva(&p,alvo,500,exp).unwrap();let w=r.melhor.expect("testemunho distante");
        assert_eq!(exp(w.face).unwrap(),Exposicao::Livre);
        let ex=w.face.exterior;let d=u128::from(alvo.x.abs_diff(ex.x)).pow(2)+u128::from(alvo.y.abs_diff(ex.y)).pow(2)+u128::from(alvo.z.abs_diff(ex.z)).pow(2);
        assert_eq!(w.distancia2_pm,d);
        println!("S361 testemunho distante {:?}, d²={d}, mínimo provado={} caixas={}",w.face,r.provada,r.caixas);
    }
    #[test]
    fn s320_minimo_curvo_contra_enumeracao_local(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let t=crate::Instante::de_femtossegundos(100);let a=PecaUniverso::nova(1,2,0,t,TrajetoAnalitico::novo(Voxel::novo(0,0,0),esc,e),PassoPose{quadro:q,k0:0,k1:1,pm:1}).unwrap();
        let p=a.certificar(a.fim().unwrap(),128).unwrap().unwrap();
        let exp=|f:FaceMaterial|->Result<Exposicao,ErroPeca>{
            let cls=p.face_terminal(f.corpo,f.exterior)?;let corpo=p.caixa(f.corpo,f.corpo,false)?;let ext=p.caixa(f.exterior,f.exterior,false)?;
            Ok(if cls==MateriaArco::Fora||corpo==MateriaArco::Fora||ext==MateriaArco::Dentro{Exposicao::Impedida}
            else if cls==MateriaArco::Dentro&&corpo==MateriaArco::Dentro&&ext==MateriaArco::Fora{Exposicao::Livre}else{Exposicao::Indeterminada})
        };
        let alvo=Voxel::novo(10,-100000,0);
        let r=face_mais_proxima_curva(&p,alvo,100000,exp).unwrap();assert!(r.provada);let w=r.melhor.unwrap();assert_eq!(w.distancia2_pm,64);
        let b=p.limite_terminal().unwrap().distancia2_exterior(alvo,alvo).unwrap();
        assert!(b<=w.distancia2_pm,"limite dirigido excedeu face analítica real");
        println!("S358 alvo curva real: limite d²={b}, mínimo certificado d²={}",w.distancia2_pm);
        let mut min=None;
        // Qualquer exterior melhor ou empatado está contido neste
        // raio 8, logo a enumeração local é referência completa.
        for x in 2..=18{for y in -100008..=-99992{for z in -8..=8{
            let ext=Voxel::novo(x,y,z);let d=(x-10).pow(2)+(y+100000).pow(2)+z*z;if d>64{continue;}
            for dir in FACES{let corpo=ext.deslocar(-dir[0],-dir[1],-dir[2]).unwrap();
                let f=FaceMaterial::nova(corpo,ext).unwrap();if exp(f).unwrap()==Exposicao::Livre{min=Some(min.map_or(d as u128,|x:u128|x.min(d as u128)));}
            }
        }}}
        assert_eq!(Some(w.distancia2_pm),min);assert!(!face_mais_proxima_curva(&p,alvo,0,exp).unwrap().provada);
        println!("S320 mínimo de face curvo {:?}, prova {} caixas, igual à enumeração independente",w,r.caixas);
    }
}
