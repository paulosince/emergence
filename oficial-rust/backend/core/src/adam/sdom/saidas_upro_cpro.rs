//! S152: individualização das saídas potenciais dentro de cada
//! corredor Cpro. Capacidade vem do hardware V18, e diâmetro basal
//! Upro=0,8µm vem de S69. Não colapsa centenas de raízes no centro
//! de uma Cpro. Geração candidata, NÃO crescimento ou prova de percurso.
//! Cpro só existe materialmente depois de existir Upro.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Voxel,medidas::raiz_inteira_teto};
use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
use super::{ril_configuracao::{ConfiguracaoRilCandidata,ErroConfiguracaoRil},
    portas_ril::PortaCandidata,parametros::UPRO_DIAMETRO_INICIAL_PM};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSaidaUpro{Capacidade,Configuracao(ErroConfiguracaoRil),Duplicada,Ausente}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SaidaUproPotencial{
    pub origem:OrigemTransdutiva,pub porta:PortaCandidata,pub saida_local_cabeca:Voxel,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AssociacaoSaidas{Lexicografica,CustoQuadratico}
/// S167: associação geométrica ótima raiz→offset de seção. A
/// translação comum da seção não altera o ótimo. Potenciais duais
/// inteiros e complementaridade certificam o mínimo global, não a
/// ausência de colisão no fan. Empates são determinísticos.
fn associar_custo_quadratico(raizes:&[(i64,i64)],slots:&[(i64,i64)])->Result<Vec<usize>,ErroSaidaUpro>{
    let n=raizes.len();if n==0||n!=slots.len(){return Err(ErroSaidaUpro::Capacidade);}
    let base=raizes[0];let mut c=vec![vec![0i128;n];n];
    for (i,&(x,z)) in raizes.iter().enumerate(){for (j,&(a,b)) in slots.iter().enumerate(){
        let dx=i128::from(x)-i128::from(base.0)-i128::from(a);
        let dz=i128::from(z)-i128::from(base.1)-i128::from(b);
        c[i][j]=dx.checked_mul(dx).and_then(|v|v.checked_add(dz.checked_mul(dz)?)).ok_or(ErroSaidaUpro::Capacidade)?;
    }}
    let(mut u,mut v)=(vec![0i128;n+1],vec![0i128;n+1]);
    let(mut p,mut way)=(vec![0usize;n+1],vec![0usize;n+1]);
    for i in 1..=n{
        p[0]=i;let mut j0=0;let mut min=vec![i128::MAX;n+1];let mut used=vec![false;n+1];
        loop{
            used[j0]=true;let i0=p[j0];let mut delta=i128::MAX;let mut j1=0;
            for j in 1..=n{if !used[j]{
                let cur=c[i0-1][j-1].checked_sub(u[i0]).and_then(|x|x.checked_sub(v[j])).ok_or(ErroSaidaUpro::Capacidade)?;
                if cur<min[j]{min[j]=cur;way[j]=j0;}
                if min[j]<delta{delta=min[j];j1=j;}
            }}
            if j1==0||delta<0{return Err(ErroSaidaUpro::Capacidade);}
            for j in 0..=n{
                if used[j]{u[p[j]]=u[p[j]].checked_add(delta).ok_or(ErroSaidaUpro::Capacidade)?;v[j]=v[j].checked_sub(delta).ok_or(ErroSaidaUpro::Capacidade)?;}
                else{min[j]=min[j].checked_sub(delta).ok_or(ErroSaidaUpro::Capacidade)?;}
            }
            j0=j1;if p[j0]==0{break;}
        }
        loop{let j1=way[j0];p[j0]=p[j1];j0=j1;if j0==0{break;}}
    }
    let mut a=vec![usize::MAX;n];for j in 1..=n{if p[j]==0||a[p[j]-1]!=usize::MAX{return Err(ErroSaidaUpro::Capacidade);}a[p[j]-1]=j-1;}
    // Certificado primal-dual em TODOS os pares de custos.
    for i in 0..n{for j in 0..n{
        let d=u[i+1].checked_add(v[j+1]).ok_or(ErroSaidaUpro::Capacidade)?;
        if d>c[i][j]||j==a[i]&&d!=c[i][j]{return Err(ErroSaidaUpro::Capacidade);}
    }}Ok(a)
}
#[derive(Clone,Debug)]
pub struct SaidasUprosCandidatas{por_origem:BTreeMap<OrigemTransdutiva,SaidaUproPotencial>}
/// Lattice triangular para empacotamento geométrico de seção, com
/// distância entre centros >= diâmetro + 1 pm. Esse único pm é
/// testemunho de separação discreta, não espaçamento biológico.
fn slots(n:usize,p:i64)->Result<Vec<(i64,i64)>,ErroSaidaUpro>{
    if n==0||n>445||p<=UPRO_DIAMETRO_INICIAL_PM||p>100_000_000{return Err(ErroSaidaUpro::Capacidade);}
    let meia=p/2;
    let v=i64::try_from(raiz_inteira_teto((i128::from(p)*i128::from(p)-i128::from(meia)*i128::from(meia)) as u128)).map_err(|_|ErroSaidaUpro::Capacidade)?;
    // 2n+1 linhas e colunas são desnecessárias; janela crescente
    // até provar a seleção de n menores raios dentro dela.
    let mut m=1i64;
    loop{
        let mut c=Vec::new();
        for j in -m..=m{for i in -m..=m{
            let x=i*p+if j.rem_euclid(2)==1{meia}else{0};
            let z=j*v;let d2=i128::from(x)*i128::from(x)+i128::from(z)*i128::from(z);
            c.push((d2,x,z));
        }}
        c.sort_unstable();
        if c.len()>=n{
            let r2=c[n-1].0;
            // Qualquer linha/coluna fora da janela tem ao menos uma
            // destas distâncias em módulo, mesmo com o deslocamento.
            let xmin=(m+1)*p-meia;let zmin=(m+1)*v;
            let fora=i128::from(xmin)*i128::from(xmin);
            let fora=fora.min(i128::from(zmin)*i128::from(zmin));
            if r2<fora{
                let mut out=c.into_iter().take(n).map(|(_,x,z)|(x,z)).collect::<Vec<_>>();
                // Ordenar fisicamente, não pelo índice de limiar.
                out.sort_unstable();return Ok(out);
            }
        }
        m+=1;if m>64{return Err(ErroSaidaUpro::Capacidade);}
    }
}
impl SaidasUprosCandidatas{
    pub fn novo(c:&ConfiguracaoRilCandidata)->Result<Self,ErroSaidaUpro>{
        Self::novo_com_passos(c,&BTreeMap::new())
    }
    /// Passo geométrico candidato por faixa, derivado da separação ao
    /// longo da trajetória, não de intensidade ou reconhecimento.
    pub fn novo_com_passos(c:&ConfiguracaoRilCandidata,passos:&BTreeMap<(UtrdAuditiva,u8),i64>)->Result<Self,ErroSaidaUpro>{
        Self::novo_com_associacao(c,passos,AssociacaoSaidas::Lexicografica)
    }
    pub fn novo_com_associacao(c:&ConfiguracaoRilCandidata,passos:&BTreeMap<(UtrdAuditiva,u8),i64>,associacao:AssociacaoSaidas)->Result<Self,ErroSaidaUpro>{
        let mut grupos:BTreeMap<(UtrdAuditiva,u8),Vec<_>>=BTreeMap::new();
        for r in c.raizes().iter(){grupos.entry((r.origem.utrd,r.origem.faixa)).or_default().push(r);}
        let mut por_origem=BTreeMap::new();let mut centros=BTreeSet::new();
        for ((lado,faixa),mut rs) in grupos{
            // Seção da boca tem eixos anterior/superior no quadro da
            // cabeça. Ordem inicial dos pontos pela própria projeção
            // espacial, com o restante da posição desempata.
            rs.sort_by_key(|r|(r.local_cabeca.x,r.local_cabeca.z,r.local_cabeca.y));
            let n=rs.len();let s=slots(n,passos.get(&(lado,faixa)).copied().unwrap_or(UPRO_DIAMETRO_INICIAL_PM+1))?;
            let s=match associacao{
                AssociacaoSaidas::Lexicografica=>s,
                AssociacaoSaidas::CustoQuadratico=>{
                    let p=rs.iter().map(|r|(r.local_cabeca.x,r.local_cabeca.z)).collect::<Vec<_>>();
                    associar_custo_quadratico(&p,&s)?.into_iter().map(|j|s[j]).collect()
                }
            };
            for (r,(x,z))in rs.into_iter().zip(s){
                let e=c.extremos_potenciais(r.origem).map_err(ErroSaidaUpro::Configuracao)?;
                if e.porta.utrd!=lado||e.porta.faixa!=faixa{return Err(ErroSaidaUpro::Ausente);}
                let v=e.porta.local_cabeca.deslocar(x,0,z).ok_or(ErroSaidaUpro::Capacidade)?;
                if !centros.insert((v.x,v.y,v.z)){return Err(ErroSaidaUpro::Duplicada);}
                por_origem.insert(r.origem,SaidaUproPotencial{origem:r.origem,porta:e.porta,saida_local_cabeca:v});
            }
        }
        if por_origem.len()!=c.raizes().len(){return Err(ErroSaidaUpro::Ausente);}
        Ok(Self{por_origem})
    }
    /// S175: carregar as associações estáticas arquivadas, em vez
    /// de sortear/calcular o emparelhamento durante uma rodada.
    /// O manifesto externo identifica a geometria auditada.
    pub fn ler_fixas(c:&ConfiguracaoRilCandidata,b:&[u8])->Result<Self,ErroSaidaUpro>{
        if b.len()<12||&b[..8]!=b"V21LAN01"{return Err(ErroSaidaUpro::Ausente);}
        let n=u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        if n!=c.raizes().len()||n.checked_mul(30).and_then(|x|x.checked_add(12))!=Some(b.len()){return Err(ErroSaidaUpro::Capacidade);}
        let mut por_origem=BTreeMap::new();let mut centros=BTreeSet::new();
        for r in b[12..].chunks_exact(30){
            let utrd=match r[0]{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return Err(ErroSaidaUpro::Ausente)};
            let o=OrigemTransdutiva{utrd,faixa:r[1],ponto:u32::from_le_bytes(r[2..6].try_into().unwrap())};
            let e=c.extremos_potenciais(o).map_err(ErroSaidaUpro::Configuracao)?;
            let p=Voxel::novo(i64::from_le_bytes(r[6..14].try_into().unwrap()),i64::from_le_bytes(r[14..22].try_into().unwrap()),i64::from_le_bytes(r[22..30].try_into().unwrap()));
            if p.y!=e.porta.local_cabeca.y||!centros.insert((p.x,p.y,p.z))||por_origem.insert(o,SaidaUproPotencial{origem:o,porta:e.porta,saida_local_cabeca:p}).is_some(){return Err(ErroSaidaUpro::Duplicada);}
        }Ok(Self{por_origem})
    }
    pub fn consultar(&self,origem:OrigemTransdutiva)->Option<SaidaUproPotencial>{self.por_origem.get(&origem).copied()}
    pub fn iter(&self)->impl Iterator<Item=SaidaUproPotencial>+'_ {self.por_origem.values().copied()}
    /// Checa centros de todas saídas, inclusive entre bandas. Não
    /// prova que os cilindros ao longo do trajeto estão disjuntos.
    pub fn proximidades_incompativeis(&self)->usize{
        let dist=UPRO_DIAMETRO_INICIAL_PM;
        let d2=i128::from(dist)*i128::from(dist);
        let mut grid:BTreeMap<(i64,i64,i64),Vec<Voxel>>=BTreeMap::new();
        let mut n=0;
        for r in self.iter(){
            let p=r.saida_local_cabeca;let k=(p.x.div_euclid(dist),p.y.div_euclid(dist),p.z.div_euclid(dist));
            for x in -1..=1{for y in -1..=1{for z in -1..=1{
                if let Some(outros)=grid.get(&(k.0+x,k.1+y,k.2+z)){for q in outros{
                    let a=[i128::from(p.x)-i128::from(q.x),i128::from(p.y)-i128::from(q.y),i128::from(p.z)-i128::from(q.z)];
                    if a.into_iter().map(|x|x*x).sum::<i128>()<=d2{n+=1;}
                }}
            }}}
            grid.entry(k).or_default().push(p);
        }
        n
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ril_configuracao::carregar_fixture;
    #[test]
    fn s152_43462_saidas_individualizadas_sem_colapsar_centros(){
        let c=carregar_fixture();let s=SaidasUprosCandidatas::novo(&c).unwrap();let mut max_r2=0;let mut tr=String::new();use std::fmt::Write;
        for e in s.iter(){
            let q=e.saida_local_cabeca;let p=e.porta.local_cabeca;assert_eq!(q.y,p.y);
            let d2=i128::from(q.x-p.x).pow(2)+i128::from(q.z-p.z).pow(2);max_r2=max_r2.max(d2);
            assert_eq!(c.extremos_potenciais(e.origem).unwrap().porta,e.porta);
            writeln!(tr,"{:?}\t{}\t{}\t{}\t{}\t{}",e.origem.utrd,e.origem.faixa,e.origem.ponto,q.x,q.y,q.z).unwrap();
        }
        assert_eq!(s.iter().count(),43462);assert_eq!(s.proximidades_incompativeis(),0);
        println!("S152 potenciais={} proximidades_incompativeis=0 raio_extremo_pm2={}",s.iter().count(),max_r2);
        if let Ok(path)=std::env::var("V21_SAIDAS_UPRO_TRACE"){std::fs::write(path,tr).unwrap();}
    }
}
