//! S144: domínio físico candidato dos núcleos cocleares, preparado
//! para RIL isolado. A geometria é a referência histórica V20 de Adam,
//! e não segmentação neonatal ou resultado de constituição.
//! Só R possui orientação espacial herdada/inspirada pela tonotopia;
//! I e L não são arbitrariamente coordenadas nem destinos de Upro.
use crate::Voxel;
use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroNucleo{Formato,Capacidade,Posicao,Exterior}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct GradienteRegional{
    /// Projeção exata no eixo normalizado medial/superior.
    /// É uma preferência geométrica candidata, não frequência medida.
    pub numerador:i128,pub denominador:u128,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NucleoCoclearCandidato{lado:UtrdAuditiva,centro:Voxel,eixos:[i64;3]}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NucleosCoclearesCandidatos{nucleos:[NucleoCoclearCandidato;2]}
/// Produto de três fatores de até 64 bits (até 192 bits), sem truncar.
/// O predicado elipsoidal pode exigir >128 bits mesmo em escala mm/pm.
fn prod3(a:u64,b:u64,c:u64)->[u64;4]{
    let p=u128::from(a)*u128::from(b);
    let q=u128::from(p as u64)*u128::from(c);
    let r=(p>>64)*u128::from(c);
    let(s,carry)=((q>>64) as u64).overflowing_add(r as u64);
    let h=((r>>64) as u64)+u64::from(carry); // produto de três u64 cabe em 192 bits
    [q as u64,s,h,0]
}
fn soma(a:[u64;4],b:[u64;4])->Result<[u64;4],ErroNucleo>{
    let mut saida=[0;4];let mut carry=false;
    for i in 0..4{
        let(s,c1)=a[i].overflowing_add(b[i]);let(t,c2)=s.overflowing_add(u64::from(carry));
        saida[i]=t;carry=c1||c2;
    }
    if carry{return Err(ErroNucleo::Capacidade);}Ok(saida)
}
fn quadrado(x:i64)->Result<u64,ErroNucleo>{u64::try_from(i128::from(x)*i128::from(x)).map_err(|_|ErroNucleo::Capacidade)}
impl NucleoCoclearCandidato{
    pub fn novo(lado:UtrdAuditiva,centro:Voxel,eixos:[i64;3])->Result<Self,ErroNucleo>{
        if eixos.iter().any(|&x|x<=0||quadrado(x).is_err()){return Err(ErroNucleo::Formato);}
        centro.deslocar(-eixos[0],-eixos[1],-eixos[2]).ok_or(ErroNucleo::Capacidade)?;
        centro.deslocar(eixos[0],eixos[1],eixos[2]).ok_or(ErroNucleo::Capacidade)?;
        Ok(Self{lado,centro,eixos})
    }
    /// S186: padding de distribuição, não muro material. Redução
    /// homotética pelo menor semieixo: ||A⁻¹p||<=1-r/min(a);
    /// ||A⁻¹v||<=r/min(a) para |v|<=r, logo o centro admite esfera
    /// de raio r inteiramente na região. Piso de cada semieixo
    /// é conservador. Não recortar unidade se ultrapassar a carta.
    pub fn com_padding_distribuicao(self,r:i64)->Result<Self,ErroNucleo>{
        let m=*self.eixos.iter().min().ok_or(ErroNucleo::Formato)?;
        if r<0||r>=m{return Err(ErroNucleo::Formato);}
        let e=self.eixos.map(|a|i64::try_from(i128::from(a)*i128::from(m-r)/i128::from(m)).unwrap());
        Self::novo(self.lado,self.centro,e)
    }
    pub fn lado(self)->UtrdAuditiva{self.lado}
    pub fn centro(self)->Voxel{self.centro}
    pub fn eixos(self)->[i64;3]{self.eixos}
    fn delta(self,p:Voxel)->[i128;3]{[i128::from(p.x)-i128::from(self.centro.x),i128::from(p.y)-i128::from(self.centro.y),i128::from(p.z)-i128::from(self.centro.z)]}
    /// Centro de voxel no domínio inclusivo do elipsoide de referência.
    /// Não implica que o voxel inteiro de uma unidade esteja desocupado.
    pub fn contem(self,p:Voxel)->Result<bool,ErroNucleo>{
        let d=self.delta(p);
        if d.iter().zip(self.eixos).any(|(&a,b)|a.abs()>i128::from(b)){return Ok(false);}
        let dx=u64::try_from(d[0]*d[0]).map_err(|_|ErroNucleo::Capacidade)?;
        let dy=u64::try_from(d[1]*d[1]).map_err(|_|ErroNucleo::Capacidade)?;
        let dz=u64::try_from(d[2]*d[2]).map_err(|_|ErroNucleo::Capacidade)?;
        let [a,b,c]=[quadrado(self.eixos[0])?,quadrado(self.eixos[1])?,quadrado(self.eixos[2])?];
        let esquerda=soma(soma(prod3(dx,b,c),prod3(a,dy,c))?,prod3(a,b,dz))?;
        let direita=prod3(a,b,c);
        Ok(esquerda.iter().rev().cmp(direita.iter().rev())!=std::cmp::Ordering::Greater)
    }
    /// Projeção geométrica candidata do grave ventrolateral ao agudo
    /// dorsomedial. Partes iguais em coordenadas NORMALIZADAS do atlas
    /// são hipótese de orientação, não medida anatômica do ângulo.
    /// Não subdivide o núcleo em faixas rígidas nem devolve destino.
    pub fn gradiente_r(self,p:Voxel)->Result<GradienteRegional,ErroNucleo>{
        if !self.contem(p)?{return Err(ErroNucleo::Exterior);}
        self.projecao_r(p)
    }
    /// Projeção do eixo também fora do domínio (e.g. saídas potenciais
    /// das Cpros). NÃO confere pertença ao núcleo, nem território.
    pub fn projecao_r(self,p:Voxel)->Result<GradienteRegional,ErroNucleo>{
        let d=self.delta(p);let a=i128::from(self.eixos[1]);let b=i128::from(self.eixos[2]);
        let face=if self.lado==UtrdAuditiva::Esquerda{1i128}else{-1i128};
        let z=d[2].checked_mul(a).ok_or(ErroNucleo::Capacidade)?;
        let y=d[1].checked_mul(b).and_then(|v|v.checked_mul(face)).ok_or(ErroNucleo::Capacidade)?;
        Ok(GradienteRegional{numerador:z.checked_sub(y).ok_or(ErroNucleo::Capacidade)?,denominador:(a*b) as u128})
    }
    /// Condição SUFICIENTE: caixa que circunscreve o soma toda contida.
    /// False não comprova impossibilidade da esfera; testar geometria
    /// material específica posteriormente. Não instala Ustr ou Uint.
    pub fn caixa_soma_contida(self,p:Voxel,raio:i64)->Result<bool,ErroNucleo>{
        if raio<0{return Err(ErroNucleo::Formato);}
        for x in [-raio,raio]{for y in [-raio,raio]{for z in [-raio,raio]{
            let q=p.deslocar(x,y,z).ok_or(ErroNucleo::Capacidade)?;
            if !self.contem(q)?{return Ok(false);}
        }}}Ok(true)
    }
}
// Valores congelados da referência V20 no run 52782067684.
// Semieixo superior derivado da geometria visual original (volume 15,4857
// mm³); unidade inteira pm. Não recalcular pi ou floats na execução.
pub const NUCLEOS_CENTROS_V20_PM:[Voxel;2]=[
    Voxel::novo(-5_720_000_000,5_450_000_000,460_000_000),
    Voxel::novo(-5_720_000_000,-6_850_000_000,460_000_000),
];
pub const NUCLEOS_SEMIEIXOS_V20_PM:[i64;3]=[1_640_000_000,1_120_000_000,2_012_710_376];
impl NucleosCoclearesCandidatos{
    pub fn referencia_v20()->Result<Self,ErroNucleo>{
        Ok(Self{nucleos:[
            NucleoCoclearCandidato::novo(UtrdAuditiva::Esquerda,NUCLEOS_CENTROS_V20_PM[0],NUCLEOS_SEMIEIXOS_V20_PM)?,
            NucleoCoclearCandidato::novo(UtrdAuditiva::Direita,NUCLEOS_CENTROS_V20_PM[1],NUCLEOS_SEMIEIXOS_V20_PM)?,
        ]})
    }
    /// Dados offline do atlas histórico, coordenadas inteiras no quadro
    /// local da cabeça; não se recalcula pi/escala em tempo de execução.
    pub fn ler(bytes:&[u8])->Result<Self,ErroNucleo>{
        if bytes.len()!=8+2*6*8||&bytes[..8]!=b"V21NCL01"{return Err(ErroNucleo::Formato);}
        let mut ns=Vec::new();
        for i in 0..2{
            let v:[i64;6]=std::array::from_fn(|j|i64::from_le_bytes(bytes[8+(i*6+j)*8..8+(i*6+j+1)*8].try_into().unwrap()));
            ns.push(NucleoCoclearCandidato::novo(if i==0{UtrdAuditiva::Esquerda}else{UtrdAuditiva::Direita},
                Voxel::novo(v[0],v[1],v[2]),[v[3],v[4],v[5]])?);
        }
        Ok(Self{nucleos:ns.try_into().map_err(|_|ErroNucleo::Formato)?})
    }
    pub fn lado(&self,lado:UtrdAuditiva)->NucleoCoclearCandidato{self.nucleos[if lado==UtrdAuditiva::Esquerda{0}else{1}]}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s144_volume_exato_e_r_bilateral(){
        let Ok(path)=std::env::var("V21_NUCLEOS_BIN")else{return;};
        let n=NucleosCoclearesCandidatos::ler(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(n,NucleosCoclearesCandidatos::referencia_v20().unwrap());
        let es=n.lado(UtrdAuditiva::Esquerda);let di=n.lado(UtrdAuditiva::Direita);
        assert_eq!(es.eixos(),di.eixos());let [a,b,c]=es.eixos();
        for v in [es,di]{
            let p=v.centro();assert!(v.contem(p).unwrap());
            assert!(v.contem(p.deslocar(a,0,0).unwrap()).unwrap());
            assert!(!v.contem(p.deslocar(a+1,0,0).unwrap()).unwrap());
            assert!(!v.contem(p.deslocar(a,b,0).unwrap()).unwrap());
            assert!(v.caixa_soma_contida(p,4_000_000).unwrap());
            let side=if v.lado()==UtrdAuditiva::Esquerda{1}else{-1};
            let grave=p.deslocar(0,side*b/2,-c/2).unwrap();
            let agudo=p.deslocar(0,-side*b/2,c/2).unwrap();
            assert!(v.gradiente_r(grave).unwrap().numerador<0);
            assert!(v.gradiente_r(agudo).unwrap().numerador>0);
        }
        // Testa predicado e escore em amostra espacial regular (não
        // cria população). Comparador Python usa inteiros arbitrários.
        let mut t=String::new();use std::fmt::Write;
        for v in [es,di]{
            let p=v.centro();let a=v.eixos();
            for x in -11..=11{for y in -11..=11{for z in -11..=11{
                let q=p.deslocar(a[0]*x/10,a[1]*y/10,a[2]*z/10).unwrap();
                let inc=v.contem(q).unwrap();
                let r=if inc{v.gradiente_r(q).unwrap().numerador.to_string()}else{"-".into()};
                writeln!(t,"{:?}\t{}\t{}\t{}\t{}\t{}",v.lado(),q.x,q.y,q.z,u8::from(inc),r).unwrap();
            }}}
        }
        if let Ok(path)=std::env::var("V21_NUCLEOS_TRACE"){std::fs::write(path,t).unwrap();}
        println!("S144 centros {:?}/{:?}; semieixos {:?}; 24334 consultas, R é direção e não destino",es.centro(),di.centro(),es.eixos());
    }
    #[test]
    fn s144_produto_largo_nao_perde_bits(){
        let m=u64::MAX;
        assert_eq!(prod3(m,m,m),[m,2,m-2,0]); // (2^64-1)^3
    }
}
