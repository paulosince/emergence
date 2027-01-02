//! S148–S149: carta RIL candidata, preservando as escalas do ensaio
//! observacional, mas sem importar seus clusters ou escolher endereço.
//! O grupo local chega por mecanismo físico; esta régua apenas
//! relaciona suas propriedades a uma REGIÃO preorganizada. Não é
//! seleção de Uint, nem ordem de crescimento, nem disparo.
use crate::Voxel;
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
use super::{nucleo_coclear::{NucleoCoclearCandidato,ErroNucleo},ril_temporal::{GrupoLocalMedido,MedidaRil}};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct CelulaRil{pub r:u8,pub i:u8,pub l:u8}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCarta{Formato,Capacidade,Nucleo(ErroNucleo)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RegiaoRelacional{Ril(CelulaRil),SemIntervalo,IntervaloForaCalibracao,LagForaCalibracao,FaixaForaCalibracao,MesmaOrigem}
#[derive(Clone,Debug)]
pub struct EscalasRil{i:[u64;65],l:[i64;65]}
impl EscalasRil{
    pub fn ler(b:&[u8])->Result<Self,ErroCarta>{
        if b.len()!=8+65*16||&b[..8]!=b"V21RIL01"{return Err(ErroCarta::Formato);}
        let i=std::array::from_fn(|j|u64::from_le_bytes(b[8+j*8..16+j*8].try_into().unwrap()));
        let l=std::array::from_fn(|j|i64::from_le_bytes(b[8+65*8+j*8..16+65*8+j*8].try_into().unwrap()));
        if i[0]!=200_000_000_000||i[64]!=40_000_000_000_000||l[0]!=-1_000_000_000_000||l[64]!=1_000_000_000_000
            ||i.windows(2).any(|x|x[0]>=x[1])||l.windows(2).any(|x|x[1].checked_sub(x[0])!=Some(31_250_000_000)){return Err(ErroCarta::Formato);}
        Ok(Self{i,l})
    }
    pub fn intervalo(&self,fs:u128)->Option<u8>{
        let v=u64::try_from(fs).ok()?;
        // Igual ao escopo experimental original: [0,2 ms,40 ms).
        if v<self.i[0]||v>=self.i[64]{return None;}
        Some((self.i.partition_point(|&x|x<=v)-1) as u8)
    }
    pub fn lag(&self,fs:i128)->Option<u8>{
        let v=i64::try_from(fs).ok()?;
        if v<self.l[0]||v>self.l[64]{return None;}
        Some((self.l.partition_point(|&x|x<=v)-1).min(63) as u8)
    }
    /// Relação dirigida âncora→outra origem (mesma definição L=b-a
    /// dos ensaios). O conjunto de relações pertence ao grupo inteiro;
    /// não se cria uma Uint por par nem se seleciona vizinho futuro.
    pub fn projetar(&self,a:&MedidaRil,b:&MedidaRil)->RegiaoRelacional{
        // L = b-a relativo à fonte do grupo; a subtração retém sinal.
        let x=a.l_fonte.femtossegundos();let y=b.l_fonte.femtossegundos();
        let lag=if y>=x{i128::try_from(y-x).ok()}else{i128::try_from(x-y).ok().map(|d|-d)};
        self.projetar_fontes(a.origem,b.origem,a.i_fonte,lag)
    }
    /// S248: dependências constitutivas desta carta RIL, explícitas:
    /// origem, intervalo da própria fonte e lag entre fontes.
    /// Não fabricar uma MedidaRil/chegada para consultar estes eixos.
    pub fn projetar_fontes(&self,a:crate::adam::transducao::transdutor_candidato::OrigemTransdutiva,b:crate::adam::transducao::transdutor_candidato::OrigemTransdutiva,i_fonte:Option<crate::Duracao>,lag:Option<i128>)->RegiaoRelacional{
        if a==b{return RegiaoRelacional::MesmaOrigem;}
        if a.faixa>=64||b.faixa>=64{return RegiaoRelacional::FaixaForaCalibracao;}
        let Some(i)=i_fonte else{return RegiaoRelacional::SemIntervalo;};
        let Some(i)=self.intervalo(i.femtossegundos())else{return RegiaoRelacional::IntervaloForaCalibracao;};
        let Some(l)=lag.and_then(|d|self.lag(d))else{return RegiaoRelacional::LagForaCalibracao;};
        RegiaoRelacional::Ril(CelulaRil{r:a.faixa,i,l})
    }
    /// Iteração preguiçosa das relações do grupo local, sem alocar
    /// matriz n², nem produzir estatística para a dinâmica sem demanda.
    pub fn relacoes<'a>(&'a self,g:&'a GrupoLocalMedido)->impl Iterator<Item=(&'a MedidaRil,&'a MedidaRil,RegiaoRelacional)>+'a{
        g.medidas.iter().flat_map(move |a|g.medidas.iter().filter(move |b|a.origem!=b.origem).map(move |b|(a,b,self.projetar(a,b))))
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EncaixeRil{
    /// Carta em todo cubo normalizado, recortada pelo volume físico:
    /// há combinações de RIL sem volume (nunca clampa).
    EnvolventeRecortada,
    /// Maior cubo de eixos ortogonais NORMALIZADOS inscrito no
    /// elipsoide, todas as combinações têm região não vazia.
    Inscrita,
}
#[derive(Clone,Debug)]
struct LimitesCampo{i:[i64;65],rl:[i64;65],i_max:i64,rl_max:i64}
#[derive(Clone,Debug)]
pub struct CampoRilCandidato{nucleo:NucleoCoclearCandidato,limites:LimitesCampo,pub modo:EncaixeRil}
#[derive(Debug)]
pub struct CompatibilidadeGrupoRil<'a>{pub local:CelulaRil,pub grupo:&'a GrupoLocalMedido,pub relacoes:Vec<(&'a MedidaRil,&'a MedidaRil)>}
impl CampoRilCandidato{
    pub fn ler(nucleo:NucleoCoclearCandidato,bytes:&[u8],modo:EncaixeRil)->Result<Self,ErroCarta>{
        if bytes.len()!=8+2*(65*16+16)||&bytes[..8]!=b"V21RFG01"{return Err(ErroCarta::Formato);}
        if nucleo.eixos()!=super::nucleo_coclear::NUCLEOS_SEMIEIXOS_V20_PM{return Err(ErroCarta::Formato);}
        let off=8+match modo{EncaixeRil::EnvolventeRecortada=>0,EncaixeRil::Inscrita=>65*16+16};
        let get=|j|i64::from_le_bytes(bytes[off+j*8..off+(j+1)*8].try_into().unwrap());
        let i=std::array::from_fn(|j|get(j));let rl=std::array::from_fn(|j|get(65+j));
        let i_max=get(130);let rl_max=get(131);
        if i.windows(2).any(|x|x[0]>=x[1])||rl.windows(2).any(|x|x[0]>=x[1])
            ||i_max<=0||rl_max<=0||i[0]!=-i_max||rl[0]!=-rl_max||!matches!(i[64].checked_sub(i_max),Some(0|1))||!matches!(rl[64].checked_sub(rl_max),Some(0|1)){return Err(ErroCarta::Formato);}
        Ok(Self{nucleo,limites:LimitesCampo{i,rl,i_max,rl_max},modo})
    }
    fn bin(x:i128,e:&[i64;65],max:i64)->Option<u8>{
        if x<i128::from(e[0])||x>i128::from(max){return None;}
        Some((e.partition_point(|&v|i128::from(v)<=x)-1).min(63) as u8)
    }
    /// Classificar o CENTRO de um voxel de matéria. A fronteira é
    /// atributo de região, todo voxel continua inteiro e seu owner
    /// material obedece a outros mecanismos. Fora da carta significa
    /// sem preferência RIL nesta calibração, não exterior do Sdom.
    pub fn localizar(&self,p:Voxel)->Result<Option<CelulaRil>,ErroCarta>{
        if !self.nucleo.contem(p).map_err(ErroCarta::Nucleo)?{return Ok(None);}
        let n=self.nucleo.centro();let[_,b,c]=self.nucleo.eixos();
        let r=self.nucleo.gradiente_r(p).map_err(ErroCarta::Nucleo)?.numerador;
        let i=i128::from(p.x)-i128::from(n.x);
        let side=if self.nucleo.lado()==UtrdAuditiva::Esquerda{1i128}else{-1i128};
        let l=(i128::from(p.z)-i128::from(n.z))*i128::from(b)+side*(i128::from(p.y)-i128::from(n.y))*i128::from(c);
        let e=&self.limites;
        Ok(match(Self::bin(r,&e.rl,e.rl_max),Self::bin(i,&e.i,e.i_max),Self::bin(l,&e.rl,e.rl_max)){
            (Some(r),Some(i),Some(l))=>Some(CelulaRil{r,i,l}),_=>None
        })
    }
    /// S217: AABB de centros inteiros candidatos de uma célula RIL.
    /// Inversão das réguas I=x, R=z*a−face*y*b, L=z*a+face*y*b;
    /// fronteiras da carta classificam centros, não recortam corpos.
    /// A caixa é APENAS região de pesquisa; verificar localizar(p).
    pub fn caixa_celula(&self,c:CelulaRil)->Result<Option<crate::espaco::influencia::Caixa>,ErroCarta>{
        if c.r>=64||c.i>=64||c.l>=64{return Err(ErroCarta::Formato);}
        let faixa=|j:u8,e:&[i64;65],max:i64|{let k=j as usize;(i128::from(e[k]),if k==63{i128::from(max)}else{i128::from(e[k+1])-1})};
        let e=&self.limites;let (r0,r1)=faixa(c.r,&e.rl,e.rl_max);let (l0,l1)=faixa(c.l,&e.rl,e.rl_max);
        let (i0,i1)=faixa(c.i,&e.i,e.i_max);
        let [_,a,b]=self.nucleo.eixos();let (a,b)=(i128::from(a),i128::from(b));let n=self.nucleo.centro();
        let face=if self.nucleo.lado()==UtrdAuditiva::Esquerda{1i128}else{-1i128};
        let y0=face*(l0-r1);let y1=face*(l1-r0);
        let ceil=|v:i128,d:i128|v.div_euclid(d)+i128::from(v.rem_euclid(d)!=0);
        let lo=[i0,ceil(y0.min(y1),2*b),ceil(r0+l0,2*a)];
        let hi=[i1,y0.max(y1).div_euclid(2*b),(r1+l1).div_euclid(2*a)];
        if (0..3).any(|i|lo[i]>hi[i]){return Ok(None);}
        let v=|x:[i128;3]|->Result<Voxel,ErroCarta>{
            n.deslocar(i64::try_from(x[0]).map_err(|_|ErroCarta::Capacidade)?,i64::try_from(x[1]).map_err(|_|ErroCarta::Capacidade)?,i64::try_from(x[2]).map_err(|_|ErroCarta::Capacidade)?).ok_or(ErroCarta::Capacidade)
        };
        Ok(Some(crate::espaco::influencia::Caixa::nova(v(lo)?,v(hi)?).map_err(|_|ErroCarta::Capacidade)?))
    }
    /// Prova conservadora de caixa sem nenhum centro naquela célula,
    /// por uma de suas três réguas. Não usa a AABB como território.
    pub fn caixa_pode_ter_celula(&self,c:CelulaRil,caixa:crate::espaco::influencia::Caixa)->Result<bool,ErroCarta>{
        if c.r>=64||c.i>=64||c.l>=64{return Err(ErroCarta::Formato);}
        let faixa=|j:u8,e:&[i64;65],max:i64|{let k=j as usize;(i128::from(e[k]),if k==63{i128::from(max)}else{i128::from(e[k+1])-1})};
        let e=&self.limites;let (r0,r1)=faixa(c.r,&e.rl,e.rl_max);let (l0,l1)=faixa(c.l,&e.rl,e.rl_max);let (i0,i1)=faixa(c.i,&e.i,e.i_max);
        let n=self.nucleo.centro();let p=caixa.min();let q=caixa.max();
        if i128::from(q.x)-i128::from(n.x)<i0||i128::from(p.x)-i128::from(n.x)>i1{return Ok(false);}
        let [_,a,b]=self.nucleo.eixos();let face=if self.nucleo.lado()==UtrdAuditiva::Esquerda{1i128}else{-1i128};
        let y0=face*(i128::from(p.y)-i128::from(n.y))*i128::from(b);
        let y1=face*(i128::from(q.y)-i128::from(n.y))*i128::from(b);
        let z0=(i128::from(p.z)-i128::from(n.z))*i128::from(a);
        let z1=(i128::from(q.z)-i128::from(n.z))*i128::from(a);
        Ok(!(z1-y0.min(y1)<r0||z0-y0.max(y1)>r1||z1+y0.max(y1)<l0||z0+y0.min(y1)>l1))
    }
    /// S719: intervalo de passos inteiros que satisfaz APENAS
    /// as três réguas lineares da célula. O núcleo/material e a
    /// varredura continuam provas separadas. Não escolhe direção.
    #[cfg(all(test,feature="certificacao-numerica"))]
    pub(super) fn intervalo_radial_regras(&self,c:CelulaRil,p:Voxel,d:[i8;3],max:u64)->Result<Option<(u64,u64)>,ErroCarta>{
        if c.r>=64||c.i>=64||c.l>=64||d==[0;3]||d.iter().any(|&v|!(-1..=1).contains(&v)){return Err(ErroCarta::Formato);}
        let faixa=|j:u8,e:&[i64;65],max:i64|{let k=j as usize;(i128::from(e[k]),if k==63{i128::from(max)}else{i128::from(e[k+1])-1})};
        let n=self.nucleo.centro();let [_,a,b]=self.nucleo.eixos();let (a,b)=(i128::from(a),i128::from(b));
        let face=if self.nucleo.lado()==UtrdAuditiva::Esquerda{1i128}else{-1i128};
        let x=i128::from(p.x)-i128::from(n.x);let y=(i128::from(p.y)-i128::from(n.y))*b*face;let z=(i128::from(p.z)-i128::from(n.z))*a;
        let dy=i128::from(d[1])*b*face;let dz=i128::from(d[2])*a;
        let e=&self.limites;let mut lo=0i128;let mut hi=i128::from(max);
        let ceil=|x:i128,d:i128|x.div_euclid(d)+i128::from(x.rem_euclid(d)!=0);
        for (o,v,(min,max)) in [(x,i128::from(d[0]),faixa(c.i,&e.i,e.i_max)),(z-y,dz-dy,faixa(c.r,&e.rl,e.rl_max)),(z+y,dz+dy,faixa(c.l,&e.rl,e.rl_max))]{
            if v==0{if o<min||o>max{return Ok(None);}}
            else if v>0{lo=lo.max(ceil(min-o,v));hi=hi.min((max-o).div_euclid(v));}
            else{lo=lo.max(ceil(o-max,-v));hi=hi.min((o-min).div_euclid(-v));}
            if lo>hi{return Ok(None);}
        }
        Ok(Some((u64::try_from(lo).map_err(|_|ErroCarta::Capacidade)?,u64::try_from(hi).map_err(|_|ErroCarta::Capacidade)?)))
    }
    /// Correspondência no lugar fisicamente consultado. Não fornece
    /// coordenada de destino nem busca por todo Sdom. O grupo continua
    /// indivisível para a regra constitutiva: resultado retém índices
    /// de ambas origens de cada relação compatível, sem fundi-las.
    pub fn compatibilidades<'a>(&self,p:Voxel,g:&'a GrupoLocalMedido,esc:&'a EscalasRil)->Result<Option<CompatibilidadeGrupoRil<'a>>,ErroCarta>{
        let Some(local)=self.localizar(p)?else{return Ok(None);};
        let relacoes=esc.relacoes(g).filter_map(|(a,b,r)|if r==RegiaoRelacional::Ril(local){Some((a,b))}else{None}).collect();
        Ok(Some(CompatibilidadeGrupoRil{local,grupo:g,relacoes}))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::nucleo_coclear::NucleosCoclearesCandidatos;
    #[test]
    fn s217_caixa_celula_ril_preserva_combinacoes(){
        use super::super::ril_configuracao::carregar_fixture;
        let c=carregar_fixture();let mut n=0;
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{
            let f=c.campo(lado);
            for r in 0..64{for i in 0..64{for l in 0..64{
                let cel=CelulaRil{r,i,l};let b=f.caixa_celula(cel).unwrap().unwrap();let (a,z)=(b.min(),b.max());
                let m=|a:i64,b:i64|((i128::from(a)+i128::from(b))/2) as i64;
                let p=Voxel::novo(m(a.x,z.x),m(a.y,z.y),m(a.z,z.z));
                assert_eq!(f.localizar(p).unwrap(),Some(cel));assert!(f.caixa_pode_ter_celula(cel,crate::espaco::influencia::Caixa::ponto(p)).unwrap());n+=1;
            }}}
        }
        println!("S217 {} células RIL com centro inteiro verificável dentro da caixa de pesquisa (não endereço de Uint)",n);
    }
    #[test]
    fn s148_escalas_exatas_historicas(){
        let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let e=EscalasRil::ler(&std::fs::read(root.join("ril-escalas.bin")).unwrap()).unwrap();
        for k in 0..64{
            let i=e.i[k];assert_eq!(e.intervalo(u128::from(i)),Some(k as u8));
            if k>0{assert_eq!(e.intervalo(u128::from(i-1)),Some(k as u8-1));}
            assert_eq!(e.lag(i128::from(e.l[k])),Some(k as u8));
        }
        assert_eq!(e.intervalo(40_000_000_000_000),None);
        assert_eq!(e.lag(1_000_000_000_000),Some(63));assert_eq!(e.lag(1_000_000_000_001),None);
        println!("S148 65 arestas I/L exatas; fora do escopo explícito");
    }
    #[test]
    fn s149_carta_consulta_voxels_e_compara_inscrito(){
        let (Ok(cfg),Ok(centros))=(std::env::var("V21_RIL_CAMPO_BIN"),std::env::var("V21_RIL_CENTROS_BIN"))else{return;};
        let b=std::fs::read(cfg).unwrap();let raw=std::fs::read(centros).unwrap();
        let n=NucleosCoclearesCandidatos::referencia_v20().unwrap();
        assert_eq!(raw.len(),64*64*64*24);
        let (e,d)=(n.lado(UtrdAuditiva::Esquerda),n.lado(UtrdAuditiva::Direita));
        let e_i=CampoRilCandidato::ler(e,&b,EncaixeRil::Inscrita).unwrap();
        let d_i=CampoRilCandidato::ler(d,&b,EncaixeRil::Inscrita).unwrap();
        let e_c=CampoRilCandidato::ler(e,&b,EncaixeRil::EnvolventeRecortada).unwrap();
        assert_eq!(e_c.localizar(e.centro()).unwrap(),Some(CelulaRil{r:32,i:32,l:32}));
        let mut k=0;
        for r in 0..64{for i in 0..64{for l in 0..64{
            let q:[i64;3]=std::array::from_fn(|j|i64::from_le_bytes(raw[k*24+j*8..k*24+j*8+8].try_into().unwrap()));k+=1;
            let a=e.centro().deslocar(q[0],q[1],q[2]).unwrap();
            let z=d.centro().deslocar(q[0],-q[1],q[2]).unwrap();
            let c=Some(CelulaRil{r,i,l});
            assert_eq!(e_i.localizar(a).unwrap(),c);assert_eq!(d_i.localizar(z).unwrap(),c);
        }}}
        println!("S149 {} regiões da carta inscrita com centros testemunhados em ambos os núcleos; sem criar unidades",k*2);
    }
    #[test]
    fn s149_grupo_local_compativel_com_regiao_sem_fabricar_uint(){
        use crate::{Instante,Duracao};
        use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
        use crate::adam::sdom::ril_temporal::{medir_grupo,RegistroRil,IncidenciaLocalRil};
        let (Ok(cfg),Ok(centros))=(std::env::var("V21_RIL_CAMPO_BIN"),std::env::var("V21_RIL_CENTROS_BIN"))else{return;};
        let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let esc=EscalasRil::ler(&std::fs::read(root.join("ril-escalas.bin")).unwrap()).unwrap();
        let bytes=std::fs::read(cfg).unwrap();let raw=std::fs::read(centros).unwrap();
        let n=NucleosCoclearesCandidatos::referencia_v20().unwrap().lado(UtrdAuditiva::Esquerda);
        let campo=CampoRilCandidato::ler(n,&bytes,EncaixeRil::Inscrita).unwrap();
        let ms=1_000_000_000_000_u128;
        let t=|x|Instante::de_femtossegundos(x);
        let e=|faixa,id,fonte,chegada|IncidenciaLocalRil{origem:OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa,ponto:0},emissao:id,fonte:t(fonte),chegada:t(chegada),duracao:Duracao::de_femtossegundos(ms)};
        let a=RegistroRil{atual:e(10,2,2*ms,4*ms),anterior:Some(e(10,1,ms,3*ms))};
        let b=RegistroRil{atual:e(12,3,5*ms/2,4*ms),anterior:None};
        let c=RegistroRil{atual:e(13,4,7*ms/2,4*ms),anterior:None};
        let g=medir_grupo(&[a,b,c]).unwrap();
        let cel=CelulaRil{r:10,i:esc.intervalo(ms).unwrap(),l:48};
        assert_eq!(cel.i,19);
        let k=(cel.r as usize*64+cel.i as usize)*64+cel.l as usize;
        let q:[i64;3]=std::array::from_fn(|j|i64::from_le_bytes(raw[k*24+j*8..k*24+j*8+8].try_into().unwrap()));
        let p=n.centro().deslocar(q[0],q[1],q[2]).unwrap();
        let comp=campo.compatibilidades(p,&g,&esc).unwrap().unwrap();
        assert_eq!(comp.local,cel);assert_eq!(comp.grupo.medidas.len(),3);assert_eq!(comp.relacoes.len(),1);
        assert_eq!(comp.relacoes[0].0.origem,a.atual.origem);assert_eq!(comp.relacoes[0].1.origem,b.atual.origem);
        // C não encaixa na escala de L de A. Continua no grupo e não
        // é descartada nem convertida em outra Uint pela consulta.
        assert_eq!(esc.projetar(&g.medidas[0],&g.medidas[2]),RegiaoRelacional::LagForaCalibracao);
        println!("S149 grupo ABC consultado na região RIL: relação AB compatível, C preservada, nenhum nascimento");
    }

}
