//! S162: auditoria da hipótese geométrica mais simples para o fan
//! de cada raiz física ao seu ponto individual do tronco da Cpro.
//! Uma rota reta é TESTEMUNHO candidato, não ordem para a ponta crescer
//! em linha reta através de matéria. Não mudar raízes para obter sucesso.
use super::{upro_distal_ril::{GuiasDistaisCandidatas,ErroDistal},
    ril_configuracao::ConfiguracaoRilCandidata,separacao_upro::{separar,EnvelopeSegmento,SeparacaoMaterial},
    parametros::UPRO_DIAMETRO_INICIAL_PM};
use crate::{Voxel,adam::transducao::transdutor_candidato::OrigemTransdutiva};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct GuiaFan{origem:OrigemTransdutiva,seg:EnvelopeSegmento,lo:[i64;3],hi:[i64;3]}
fn guia(o:OrigemTransdutiva,a:Voxel,b:Voxel)->GuiaFan{
    GuiaFan{origem:o,seg:EnvelopeSegmento{inicio:a,fim:b,raio2_pm2:(UPRO_DIAMETRO_INICIAL_PM as u128/2).pow(2)},
        lo:[a.x.min(b.x),a.y.min(b.y),a.z.min(b.z)],hi:[a.x.max(b.x),a.y.max(b.y),a.z.max(b.z)]}
}
fn caixas(a:&GuiaFan,b:&GuiaFan)->bool{
    (0..3).any(|i|i128::from(a.lo[i])-i128::from(b.hi[i])>i128::from(UPRO_DIAMETRO_INICIAL_PM)||
        i128::from(b.lo[i])-i128::from(a.hi[i])>i128::from(UPRO_DIAMETRO_INICIAL_PM))
}
// Projeção em normal inteira das duas retas. A distância entre
// retas infinitas é limite inferior da distância entre segmentos.
// ||n||₂ <= ||n||₁; se |w·n| > D||n||₁, as cápsulas são disjuntas.
// Se não prova ou há overflow, recorrer ao predicado exato S154.
fn separar_por_planos(a:EnvelopeSegmento,b:EnvelopeSegmento)->Option<bool>{
    let d=|x:Voxel,y:Voxel|[i128::from(y.x)-i128::from(x.x),i128::from(y.y)-i128::from(x.y),i128::from(y.z)-i128::from(x.z)];
    let u=d(a.inicio,a.fim);let v=d(b.inicio,b.fim);let w=d(a.inicio,b.inicio);
    let mut n=[0i128;3];for (i,j,k) in [(0,1,2),(1,2,0),(2,0,1)]{n[i]=u[j].checked_mul(v[k])?.checked_sub(u[k].checked_mul(v[j])?)?;}
    let dot=n.into_iter().zip(w).try_fold(0i128,|a,(b,c)|a.checked_add(b.checked_mul(c)?))?;
    let l1=n.into_iter().try_fold(0u128,|a,b|a.checked_add(b.unsigned_abs()))?;
    Some(dot.unsigned_abs()>l1.checked_mul(UPRO_DIAMETRO_INICIAL_PM as u128)?)
}
#[derive(Default,Clone,Debug,PartialEq,Eq)]
struct Contagens{caixas:u64,capsulas:u64,proximos:u64,indeterminados:u64,proximos_mesma_faixa:u64,conflitos:Vec<(OrigemTransdutiva,OrigemTransdutiva)>}
impl Contagens{
    fn comparar(&mut self,a:&GuiaFan,b:&GuiaFan){
        if caixas(a,b){self.caixas+=1;return;}
        if separar_por_planos(a.seg,b.seg)==Some(true){self.capsulas+=1;return;}
        match separar(a.seg,b.seg){
            SeparacaoMaterial::SeparadaPorCaixas=>self.caixas+=1,
            SeparacaoMaterial::SeparadaPorCapsulas=>self.capsulas+=1,
            SeparacaoMaterial::EnvelopesTangentesOuSobrepostos=>{
                self.proximos+=1;self.conflitos.push((a.origem,b.origem));
                if a.origem.utrd==b.origem.utrd&&a.origem.faixa==b.origem.faixa{self.proximos_mesma_faixa+=1;}
            },
            SeparacaoMaterial::Indeterminada=>self.indeterminados+=1,
        }
    }
    fn total(&self)->u64{self.caixas+self.capsulas+self.proximos+self.indeterminados}
}
fn fan(c:&ConfiguracaoRilCandidata,g:&GuiasDistaisCandidatas)->Result<Vec<GuiaFan>,ErroDistal>{
    let mut v=vec![];
    for r in c.raizes().iter(){
        let o=r.origem;let a=r.local_cabeca;let b=g.ponto(o,0)?;
        if a==b{return Err(ErroDistal::NaoMonotono);}
        v.push(guia(o,a,b));
    }
    v.sort_unstable_by_key(|a|(a.lo[0],a.origem));Ok(v)
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{ril_configuracao::carregar_fixture,saidas_upro_cpro::AssociacaoSaidas};
    #[test]
    fn s162_auditar_hipotese_fan_reto_todas_as_raizes(){
        let Ok(path)=std::env::var("V21_GUIAS_RIL_BIN")else{return;};
        let c=carregar_fixture();let bytes=std::fs::read(path).unwrap();
        let g=if std::env::var_os("V21_FAN_ASSOC_QUADRATICA").is_some(){
            let old=GuiasDistaisCandidatas::novo(&c,&bytes).unwrap();
            let new=GuiasDistaisCandidatas::novo_com_associacao(&c,&bytes,AssociacaoSaidas::CustoQuadratico).unwrap();
            let secao=|g:&GuiasDistaisCandidatas|g.saidas().iter().map(|s|(s.origem.utrd,s.origem.faixa,s.saida_local_cabeca.x,s.saida_local_cabeca.y,s.saida_local_cabeca.z)).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(secao(&old),secao(&new));
            let mudaram=new.saidas().iter().filter(|s|old.saidas().consultar(s.origem).unwrap().saida_local_cabeca!=s.saida_local_cabeca).count();
            println!("S167 conjunto de saídas por faixa idêntico; associações alteradas={mudaram}; custo mínimo certificado");
            new
        }else{GuiasDistaisCandidatas::novo(&c,&bytes).unwrap()};
        let v=fan(&c,&g).unwrap();
        assert_eq!(v.len(),43462);
        let mut a=Contagens::default();let mut fora=0;let mut rmax=0i128;
        for (i,p) in v.iter().enumerate(){
            let o=p.origem;let n=g.ponto(o,1).unwrap();let b=p.seg.fim;let a0=p.seg.inicio;
            if (i128::from(b.y)-i128::from(a0.y))*(i128::from(n.y)-i128::from(b.y))<=0{fora+=1;}
            let centro=g.centro_guia(o,0).unwrap();
            let r2=(i128::from(a0.x)-i128::from(centro.x)).pow(2)+(i128::from(a0.y)-i128::from(centro.y)).pow(2)+(i128::from(a0.z)-i128::from(centro.z)).pow(2);
            rmax=rmax.max(r2);
            let rest=&v[i+1..];
            let n=rest.partition_point(|q|i128::from(q.lo[0])-i128::from(p.hi[0])<=i128::from(UPRO_DIAMETRO_INICIAL_PM));
            a.caixas+=(rest.len()-n) as u64;
            for q in &rest[..n]{a.comparar(p,q);}
            if i%5000==0{println!("S165 fan-fan progresso {} de {}",i,v.len());}
        }
        assert_eq!(a.total(),43462u64*43461/2);
        // Junto ao tronco, testar a transição fan ↔ primeira seção
        // distal de OUTRAS Upros. Só se todos os fans estão a montante
        // será possível reduzir o resto do distal pela coordenada y.
        let mut b=Contagens::default();
        let mut w=v.iter().map(|p|guia(p.origem,p.seg.fim,g.ponto(p.origem,1).unwrap())).collect::<Vec<_>>();
        w.sort_unstable_by_key(|p|(p.lo[0],p.origem));
        for (i,p) in v.iter().enumerate(){
            let n=w.partition_point(|q|i128::from(q.lo[0])-i128::from(p.hi[0])<=i128::from(UPRO_DIAMETRO_INICIAL_PM));
            b.caixas+=(w.len()-n) as u64;
            for q in &w[..n]{if q.origem!=p.origem{b.comparar(p,q);}}
            if i%5000==0{println!("S165 fan-distal progresso {} de {}",i,v.len());}
        }
        assert_eq!(b.total(),43462u64*43461);
        for (nome,r) in [("fan_fan",&a),("fan_distal_primeiro",&b)]{
            println!("S167 {nome} caixas={} capsulas={} proximos={} indeterminados={} proximos_mesma_faixa={}",r.caixas,r.capsulas,r.proximos,r.indeterminados,r.proximos_mesma_faixa);
        }
        println!("S162 raizes={} fan_nao_montante={} desvio_raiz_max_pm2={}",v.len(),fora,rmax);
        if let Ok(path)=std::env::var("V21_FAN_TRACE"){
            use std::fmt::Write;
            let mut s=String::new();
            for (nome,r) in [("F",&a),("D",&b)]{
                for (o,p) in &r.conflitos{writeln!(s,"{nome}\t{:?}\t{}\t{}\t{:?}\t{}\t{}",o.utrd,o.faixa,o.ponto,p.utrd,p.faixa,p.ponto).unwrap();}
            }
            std::fs::write(path,s).unwrap();
        }
        // Falhas são evidência sobre o candidato geométrico, não
        // motivação para ajustar a hipótese constitutiva.
    }
}
