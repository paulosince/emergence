//! S230: superfície terminal Upro como disco inteiro em voxels.
//! Paulo 16h01: disco, não ponto central. A busca por face é
//! implícita e mantém UMA identidade de emissão; exposição é
//! predicado da matéria efetiva, não só geometria do disco.
//! Mínimo abaixo é relativo a UM ponto receptor exterior fornecido,
//! não afirma que toda a superfície receptora foi analisada.
use std::{cmp::Reverse,collections::BinaryHeap};
use crate::{Instante,Voxel,medidas::{raiz_inteira_teto,proximo_plano_primitivo}};
use crate::adam::sdom::upro_avanco_tempo::DirecaoLocal;
use super::dispersao::{FaceMaterial,ErroDispersao,PacotePlasticidade,SinalPlasticidade};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroDisco{Capacidade,Direcao,Face(ErroDispersao)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DiscoTerminal{pub centro:Voxel,pub normal:DirecaoLocal,pub raio2_pm2:u128}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Exposicao{Livre,Impedida,Indeterminada}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceMinima{pub face:FaceMaterial,pub distancia2_pm:u128}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct BuscaFace{pub melhor:Option<FaceMinima>,pub provada:bool,pub caixas:u64,pub menor_pendente:Option<u128>}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn norma2(x:[i128;3])->Option<u128>{x.into_iter().try_fold(0u128,|s,k|s.checked_add(k.unsigned_abs().checked_pow(2)?))}
fn voxel(c:Voxel,x:[i128;3])->Result<Voxel,ErroDisco>{
    c.deslocar(i64::try_from(x[0]).map_err(|_|ErroDisco::Capacidade)?,i64::try_from(x[1]).map_err(|_|ErroDisco::Capacidade)?,i64::try_from(x[2]).map_err(|_|ErroDisco::Capacidade)?).ok_or(ErroDisco::Capacidade)
}
impl DiscoTerminal{
    pub fn contem(self,p:Voxel)->bool{
        let d=delta(self.centro,p);let n=self.normal.componentes();
        d.into_iter().zip(n).map(|(a,b)|a*i128::from(b)).sum::<i128>()==0&&norma2(d).is_some_and(|v|v<=self.raio2_pm2)
    }
    pub fn caixa_exterior(self)->Result<crate::espaco::influencia::Caixa,ErroDisco>{
        let(l,h)=self.limites()?;let a=voxel(self.centro,l.map(|x|x-1))?;let b=voxel(self.centro,h.map(|x|x+1))?;
        crate::espaco::influencia::Caixa::nova(a,b).map_err(|_|ErroDisco::Capacidade)
    }
    fn limites(self)->Result<([i128;3],[i128;3]),ErroDisco>{
        let n=self.normal.componentes();let nn=self.normal.norma2();
        let mut e=[0i128;3];
        for i in 0..3{
            let v=self.raio2_pm2.checked_mul(nn-u128::from(n[i].unsigned_abs()).pow(2)).ok_or(ErroDisco::Capacidade)?;
            let ceil=v/nn+u128::from(v%nn!=0);e[i]=i128::try_from(raiz_inteira_teto(ceil)).map_err(|_|ErroDisco::Capacidade)?;
        }
        Ok((e.map(|x|-x),e))
    }
}
/// Uma emissão física de disco terminal. Não há um pacote por face:
/// faces são testemunhos de acesso à mesma identidade causal.
/// A concentração não é multiplicada pelo número de voxels.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PacoteDiscoUpro{
    pub sinal:SinalPlasticidade,pub marca_fonte:Instante,pub liberado:Instante,pub magnitude:u64,pub disco:DiscoTerminal,
}
impl PacoteDiscoUpro{
    pub fn novo(sinal:SinalPlasticidade,marca_fonte:Instante,liberado:Instante,magnitude:u64,disco:DiscoTerminal)->Result<Self,ErroDisco>{
        use crate::adam::sdom::parametros::VIDA_MARCA;
        if magnitude==0{return Err(ErroDisco::Face(ErroDispersao::Magnitude));}
        if liberado<marca_fonte{return Err(ErroDisco::Face(ErroDispersao::Causalidade));}
        if liberado>=marca_fonte.somar(VIDA_MARCA).ok_or(ErroDisco::Capacidade)?{return Err(ErroDisco::Face(ErroDispersao::MarcaExpirada));}
        Ok(Self{sinal,marca_fonte,liberado,magnitude,disco})
    }
    /// Face escolhida apenas para testemunhar trajetória/recepção
    /// do MESMO disco. Exposição e caminho devem vir da guarda real.
    pub fn testemunho_de_face(&self,face:FaceMaterial)->Result<PacotePlasticidade,ErroDisco>{
        if !self.disco.contem(face.corpo){return Err(ErroDisco::Face(ErroDispersao::Face));}
        PacotePlasticidade::novo(self.sinal,self.marca_fonte,self.liberado,self.magnitude,face).map_err(ErroDisco::Face)
    }
}
const FACES:[[i128;3];6]=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
/// Prova mínimo geométrico dentre faces expostas que o predicado
/// fornecido certifica. Predicado pode incluir caminho extracelular
/// real; falha/indeterminação não significa face inexistente. Uma
/// face empatada é testemunho da mesma emissão, não outra emissão.
pub fn face_mais_proxima<F>(disco:DiscoTerminal,alvo:Voxel,max:u64,mut exposicao:F)->Result<BuscaFace,ErroDisco>
where F:FnMut(FaceMaterial)->Result<Exposicao,ErroDisco>{
    let (l,h)=disco.limites()?;let n=disco.normal.componentes();let a=delta(disco.centro,alvo);
    // Domínio explicitamente representável; cálculo que excederia
    // capacidade não pode virar ausência de uma face.
    if disco.raio2_pm2>400_000u128.pow(2)||a.iter().any(|x|x.unsigned_abs()>1_000_000_000_000_000_000){return Err(ErroDisco::Capacidade);}
    let mut fila=BinaryHeap::new();let mut caixas=0;let mut melhor=None::<FaceMinima>;let mut pendente=None::<u128>;
    let chave=|f:usize,l:[i128;3],h:[i128;3]|{
        let x=std::array::from_fn(|i|a[i]-FACES[f][i]);let p=proximo_plano_primitivo(n,l,h,x,0)?;
        let r=proximo_plano_primitivo(n,l,h,[0;3],0)?;if norma2(r)?>disco.raio2_pm2{return None;}
        Some((norma2(std::array::from_fn(|i|p[i]-x[i]))?,p))
    };
    for f in 0..6{if let Some((d,p))=chave(f,l,h){fila.push(Reverse((d,f,l,h,p)));}}
    while let Some(Reverse((d,f,l,h,x)))=fila.pop(){
        if melhor.is_some_and(|m|d>=m.distancia2_pm){break;}
        if caixas>=max{pendente=Some(pendente.map_or(d,|p|p.min(d)));break;}caixas+=1;
        let corpo=voxel(disco.centro,x)?;
        if disco.contem(corpo){
            let ext=voxel(disco.centro,std::array::from_fn(|i|x[i]+FACES[f][i]))?;
            let face=FaceMaterial::nova(corpo,ext).map_err(ErroDisco::Face)?;
            match exposicao(face)?{
                Exposicao::Livre=>{melhor=Some(FaceMinima{face,distancia2_pm:d});continue;},
                Exposicao::Impedida=>{},
                Exposicao::Indeterminada=>{if l==h{pendente=Some(pendente.map_or(d,|p|p.min(d)));continue;}}
            }
        }
        if l==h{continue;}
        let k=(0..3).max_by_key(|&i|h[i]-l[i]).unwrap();let m=l[k]+(h[k]-l[k])/2;
        let(mut he,mut ld)=(h,l);he[k]=m;ld[k]=m+1;
        for (l,h) in [(l,he),(ld,h)]{if let Some((d,p))=chave(f,l,h){
            if melhor.is_none_or(|m|d<m.distancia2_pm){fila.push(Reverse((d,f,l,h,p)));}
        }}
    }
    Ok(BuscaFace{melhor,provada:pendente.is_none_or(|p|melhor.is_some_and(|m|p>=m.distancia2_pm)),caixas,menor_pendente:pendente})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s230_disco_inteiro_contra_varredura_e_minimo_em_face_exposta(){
        let mut total=0;let c=Voxel::novo(0,0,0);
        for i in -1..=1{for j in -1..=1{for k in -1..=1{
            if [i,j,k]==[0;3]{continue;}
            let disco=DiscoTerminal{centro:c,normal:DirecaoLocal::nova([i,j,k]).unwrap(),raio2_pm2:25};
            let n=disco.normal.componentes();
            // Controle: faces de plano frontal (não afirmar que são
            // todas as faces expostas do terminal real).
            let livre=|f:FaceMaterial|Ok(if delta(f.corpo,f.exterior).into_iter().zip(n).map(|(x,y)|x*i128::from(y)).sum::<i128>()>0{Exposicao::Livre}else{Exposicao::Impedida});
            for a in [Voxel::novo(8,3,-6),Voxel::novo(-1,0,0),Voxel::novo(0,7,6)]{
                let mut min=None;
                for x in -5..=5{for y in -5..=5{for z in -5..=5{
                    let q=Voxel::novo(x,y,z);if !disco.contem(q){continue;}
                    for d in FACES{let f=FaceMaterial::nova(q,voxel(q,d).unwrap()).unwrap();if livre(f).unwrap()==Exposicao::Livre{
                        let d=norma2(delta(a,f.exterior)).unwrap();min=Some(min.map_or(d,|m:u128|m.min(d)));
                    }}
                }}}
                let r=face_mais_proxima(disco,a,10000,livre).unwrap();assert!(r.provada);assert_eq!(r.melhor.map(|x|x.distancia2_pm),min);total+=1;
            }
        }}}
        let d=DiscoTerminal{centro:c,normal:DirecaoLocal::nova([0,1,0]).unwrap(),raio2_pm2:160_000_000_000};
        let a=Voxel::novo(300_000,1_000_000,0);
        let r=face_mais_proxima(d,a,1000,|f|Ok(if f.exterior.y>0{Exposicao::Livre}else{Exposicao::Impedida})).unwrap();
        assert!(r.provada);assert_eq!(r.melhor.unwrap().face.corpo,Voxel::novo(300_000,0,0));
        let r=face_mais_proxima(d,a,0,|_|Ok(Exposicao::Livre)).unwrap();assert!(!r.provada);
        println!("S230 {} mínimos de disco/face iguais à enumeração exaustiva; disco real inclui face fora do centro",total);
    }
}
