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
/// S169: tentativa local de detorno geométrico para o fan candidato.
/// Mantém todo segmento original fora da pequena vizinhança escolhida.
/// Não escolhe caminho por incidências, nem altera o diâmetro, a origem
/// ou o destino. Aproximação inconclusiva não vira autorização material.
#[cfg(test)]
mod detorno{
    use super::*;
    use std::collections::{BTreeMap,BTreeSet};
    type Caminhos=BTreeMap<OrigemTransdutiva,Vec<GuiaFan>>;
    fn proximo(a:&GuiaFan,b:&GuiaFan)->bool{
        !caixas(a,b)&&separar_por_planos(a.seg,b.seg)!=Some(true)&&
        !matches!(separar(a.seg,b.seg),SeparacaoMaterial::SeparadaPorCaixas|SeparacaoMaterial::SeparadaPorCapsulas)
    }
    fn alinhar(p:&GuiaFan,y:i64)->Voxel{
        let a=p.seg.inicio;let b=p.seg.fim;
        let d=i128::from(b.y)-i128::from(a.y);let j=i128::from(y)-i128::from(a.y);
        // Arredondamento para centro inteiro mais próximo, empate par;
        // o teste material final usa o ponto efetivamente resultante.
        let interp=|a:i64,b:i64|{
            let n=(i128::from(b)-i128::from(a))*j+i128::from(a)*d;
            let(n,d)=if d<0{(-n,-d)}else{(n,d)};
            let q=n.div_euclid(d);let r=n.rem_euclid(d);
            i64::try_from(q+i128::from(2*r>d||2*r==d&&q.rem_euclid(2)!=0)).unwrap()
        };
        Voxel::novo(interp(a.x,b.x),y,interp(a.z,b.z))
    }
    fn centro_conflito(p:&GuiaFan,q:&GuiaFan)->i64{
        let mut s=*p;
        while s.seg.inicio.y.abs_diff(s.seg.fim.y)>4_000_000{
            let y=i64::try_from((i128::from(s.seg.inicio.y)+i128::from(s.seg.fim.y))/2).unwrap();
            if y==s.seg.inicio.y||y==s.seg.fim.y{break;}
            let m=alinhar(&s,y);let a=guia(p.origem,s.seg.inicio,m);let b=guia(p.origem,m,s.seg.fim);
            if proximo(&a,q){s=a;}else if proximo(&b,q){s=b;}else{break;}
        }
        i64::try_from((i128::from(s.seg.inicio.y)+i128::from(s.seg.fim.y))/2).unwrap()
    }
    fn candidatos(p:&GuiaFan,q:&GuiaFan,amplo:bool)->Vec<Vec<GuiaFan>>{
        let mut out=vec![];let d=UPRO_DIAMETRO_INICIAL_PM;let yc=centro_conflito(p,q);
        let start=p.seg.inicio;let end=p.seg.fim;let sg=if end.y>start.y{1}else{-1};
        let ws=if amplo{vec![d,2*d,4*d,8*d,16*d,32*d,64*d,128*d]}else{vec![4*d,8*d,16*d,32*d]};
        let ks=if amplo{vec![1,2,3,4,6,8,12,16,24,32,48,64]}else{vec![1,2,3,4,6,8,12,16]};
        for w in ws{
            let lo=if amplo{(yc-w).max(start.y.min(end.y)+1)}else{yc-w};
            let hi=if amplo{(yc+w).min(start.y.max(end.y)-1)}else{yc+w};
            if lo<=start.y.min(end.y)||hi>=start.y.max(end.y)||lo>=yc||hi<=yc{continue;}
            let a=alinhar(p,if sg>0{lo}else{hi});let z=alinhar(p,if sg>0{hi}else{lo});let m=alinhar(p,yc);
            for &k in &ks{
                for (x,zoff) in [(1,0),(-1,0),(0,1),(0,-1),(1,1),(-1,1),(1,-1),(-1,-1)]{
                    let b=m.deslocar(x*k*d,0,zoff*k*d).unwrap();
                    let ps=[start,a,b,z,end];out.push(ps.windows(2).map(|v|guia(p.origem,v[0],v[1])).collect());
                }
            }
        }out
    }
    fn conflitos(c:&[GuiaFan],outros:&[&GuiaFan])->BTreeSet<OrigemTransdutiva>{
        let mut ret=BTreeSet::new();for p in c{for &q in outros{if proximo(p,q){ret.insert(q.origem);}}}ret
    }
    fn tentar(c:&Caminhos,dst:&[GuiaFan],o:OrigemTransdutiva,alvo:OrigemTransdutiva,amplo:bool)->Option<Vec<GuiaFan>>{
        let atual=&c[&o];let obst=&c[&alvo];
        let (i,p,q)=atual.iter().enumerate().find_map(|(i,p)|obst.iter().find(|q|proximo(p,q)).map(|q|(i,p,q)))?;
        // Selecionar todas as linhas que podem interceptar qualquer
        // proposta. O desvio máximo por eixo é 16 diâmetros; a linha
        // entre pontos permanece dentro da caixa expandida.
        let mut envelope=*p;
        let raio=if amplo{64}else{16};
        for k in [0,2]{envelope.lo[k]-=raio*UPRO_DIAMETRO_INICIAL_PM+2;envelope.hi[k]+=raio*UPRO_DIAMETRO_INICIAL_PM+2;}
        let outros=c.iter().filter(|(&k,_)|k!=o).flat_map(|(_,v)|v).filter(|q|!caixas(&envelope,q)).collect::<Vec<_>>();
        let distais=dst.iter().filter(|q|q.origem!=o&&!caixas(&envelope,q)).collect::<Vec<_>>();
        let antes=conflitos(&[*p],&outros);
        for prop in candidatos(p,q,amplo){
            let depois=conflitos(&prop,&outros);
            if depois.contains(&alvo)||!depois.is_subset(&antes)||!conflitos(&prop,&distais).is_empty(){continue;}
            let mut ret=atual[..i].to_vec();ret.extend(prop);ret.extend_from_slice(&atual[i+1..]);
            // Verificar todas as partes do caminho para eliminar o par
            // alvo, mesmo se outro trecho original também o alcançava.
            if ret.iter().any(|x|obst.iter().any(|y|proximo(x,y))){continue;}
            return Some(ret);
        }None
    }
    fn pares(v:&[GuiaFan])->(Contagens,u64){
        let mut r=Contagens::default();let mut mesmo=0u64;
        for (i,p) in v.iter().enumerate(){
            let rest=&v[i+1..];let n=rest.partition_point(|q|i128::from(q.lo[0])-i128::from(p.hi[0])<=i128::from(UPRO_DIAMETRO_INICIAL_PM));
            r.caixas+=(rest.len()-n) as u64;
            for q in &rest[..n]{if p.origem==q.origem{mesmo+=1;}else{r.comparar(p,q);}}
        }assert_eq!(r.total()+mesmo,(v.len() as u64)*(v.len() as u64-1)/2);(r,mesmo)
    }
    fn ler_fan_trace(path:&str,c:&ConfiguracaoRilCandidata,g:&GuiasDistaisCandidatas)->Caminhos{
        use crate::adam::transducao::transdutor_candidato::UtrdAuditiva;
        fn voxel(s:&str)->Voxel{
            let s=s.strip_prefix("Voxel { x: ").unwrap().strip_suffix(" }").unwrap();
            let(a,s)=s.split_once(", y: ").unwrap();let(b,z)=s.split_once(", z: ").unwrap();
            Voxel::novo(a.parse().unwrap(),b.parse().unwrap(),z.parse().unwrap())
        }
        let mut caminhos=Caminhos::new();
        for l in std::fs::read_to_string(path).unwrap().lines(){
            let f=l.split('\t').collect::<Vec<_>>();assert_eq!(f.len(),5);
            let o=OrigemTransdutiva{utrd:match f[0]{"Esquerda"=>UtrdAuditiva::Esquerda,"Direita"=>UtrdAuditiva::Direita,_=>panic!("lado")},faixa:f[1].parse().unwrap(),ponto:f[2].parse().unwrap()};
            let a=voxel(f[3]);let b=voxel(f[4]);let v=caminhos.entry(o).or_default();
            if let Some(p)=v.last(){assert_eq!(p.seg.fim,a);}
            v.push(guia(o,a,b));
        }
        assert_eq!(caminhos.len(),c.raizes().len());
        for (o,v) in &caminhos{
            assert_eq!(v[0].seg.inicio,c.raizes().consultar(*o).unwrap().local_cabeca);
            assert_eq!(v.last().unwrap().seg.fim,g.ponto(*o,0).unwrap());
            let sentido=(i128::from(g.ponto(*o,1).unwrap().y)-i128::from(g.ponto(*o,0).unwrap().y)).signum();
            assert!(v.iter().all(|s|(i128::from(s.seg.fim.y)-i128::from(s.seg.inicio.y)).signum()==sentido));
        }caminhos
    }
    #[test]
    fn s169_detornos_locais_no_fan_candidato(){
        use super::super::{ril_configuracao::carregar_fixture,saidas_upro_cpro::AssociacaoSaidas};
        let Ok(path)=std::env::var("V21_GUIAS_RIL_BIN")else{return;};
        let c=carregar_fixture();let bytes=std::fs::read(path).unwrap();
        let g=GuiasDistaisCandidatas::novo_com_associacao(&c,&bytes,AssociacaoSaidas::CustoQuadratico).unwrap();
        let v=fan(&c,&g).unwrap();
        let prev=std::env::var("V21_FAN_PREV").ok();let amplo=prev.is_some();
        let mut atual=if let Some(p)=prev.as_deref(){ler_fan_trace(p,&c,&g)}else{v.iter().map(|&p|(p.origem,vec![p])).collect::<Caminhos>()};
        let mut iniciais=atual.values().flatten().copied().collect::<Vec<_>>();iniciais.sort_unstable_by_key(|p|(p.lo[0],p.origem));
        let (inicio,_)=pares(&iniciais);assert_eq!(inicio.proximos,if amplo{32}else{167});
        let mut pares_ini=inicio.conflitos.iter().map(|&(a,b)|(a.min(b),a.max(b))).collect::<Vec<_>>();pares_ini.sort_unstable();pares_ini.dedup();
        let mut dst=v.iter().map(|p|guia(p.origem,p.seg.fim,g.ponto(p.origem,1).unwrap())).collect::<Vec<_>>();
        dst.sort_unstable_by_key(|p|(p.lo[0],p.origem));
        let mut alterados=BTreeSet::new();let mut aceitos=0;let mut sem=0;
        for &(a,b) in &pares_ini{
            if !atual[&a].iter().any(|x|atual[&b].iter().any(|y|proximo(x,y))){continue;}
            // Ordem fixa SOMENTE na construção de guia de hardware.
            // Não é prioridade causal de crescimento simultâneo.
            if let Some(x)=tentar(&atual,&dst,b,a,amplo){atual.insert(b,x);alterados.insert(b);aceitos+=1;}
            else if let Some(x)=tentar(&atual,&dst,a,b,amplo){atual.insert(a,x);alterados.insert(a);aceitos+=1;}
            else{sem+=1;println!("S172 residual sem detorno par {:?} {:?}",a,b);}
        }
        let mut linhas=atual.values().flatten().copied().collect::<Vec<_>>();
        linhas.sort_unstable_by_key(|p|(p.lo[0],p.origem));let (fim,mesmo)=pares(&linhas);
        let mut trans=Contagens::default();let mut mesmo_trans=0;
        for p in &linhas{
            let n=dst.partition_point(|q|i128::from(q.lo[0])-i128::from(p.hi[0])<=i128::from(UPRO_DIAMETRO_INICIAL_PM));
            trans.caixas+=(dst.len()-n) as u64;
            for q in &dst[..n]{if q.origem!=p.origem{trans.comparar(p,q);}else{mesmo_trans+=1;}}
        }
        assert_eq!(trans.total()+mesmo_trans,linhas.len() as u64*dst.len() as u64);
        println!("S169 pares_iniciais={} detornos={} origens_alteradas={} sem_solucao_local={} segmentos={} proximos_fan={} indeterminados={} proximos_distal={} indeterminados_distal={} pares_mesma_origem={}",pares_ini.len(),aceitos,alterados.len(),sem,linhas.len(),fim.proximos,fim.indeterminados,trans.proximos,trans.indeterminados,mesmo);
        assert!(fim.proximos<=inicio.proximos);
        if let Ok(path)=std::env::var("V21_FAN_TRACE"){
            use std::fmt::Write;let mut t=String::new();
            for (o,ps) in atual{
                assert_eq!(ps[0].seg.inicio,c.raizes().consultar(o).unwrap().local_cabeca);
                assert_eq!(ps.last().unwrap().seg.fim,g.ponto(o,0).unwrap());
                for p in ps{writeln!(t,"{:?}\t{}\t{}\t{:?}\t{:?}",o.utrd,o.faixa,o.ponto,p.seg.inicio,p.seg.fim).unwrap();}
            }
            std::fs::write(path,t).unwrap();
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{ril_configuracao::carregar_fixture,saidas_upro_cpro::AssociacaoSaidas};
    // S181 é prova OFFLINE da geometria completa; sem o refinador
    // certificado há 403.992 indeterminações observadas (S194), não
    // colisões. A execução carrega o hardware previamente certificado.
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s181_transicao_distal_para_aproximacao_sem_colisao_entre_upros(){
        use super::super::aproximacao_nucleo_ril::aproximacao;
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let g=GuiasDistaisCandidatas::ler_fixas(&c,&std::fs::read(h.join("guias-distais-s159.bin")).unwrap(),&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
        let mut aprox=vec![];let mut ultimos=vec![];
        for s in g.saidas().iter(){
            let o=s.origem;let a=aproximacao(&c,g.saidas(),o).unwrap();
            let n=g.pontos_n(o).unwrap();let ant=g.ponto(o,n-2).unwrap();let fim=g.ponto(o,n-1).unwrap();
            assert_eq!(fim,a.saida);
            assert!(ant.y.abs_diff(fim.y)>UPRO_DIAMETRO_INICIAL_PM as u64);
            // Todos os segmentos distais anteriores são monotônicos
            // em y e ficam a mais de um diâmetro da saída: caixa y
            // prova separação da aproximação de mesmo ouvido. Dois
            // ouvidos ocupam semiespaços laterais distintos.
            assert!(ant.y.signum()==fim.y.signum()&&a.primeiro_centro_no_nucleo.y.signum()==fim.y.signum());
            aprox.push(guia(o,a.saida,a.primeiro_centro_no_nucleo));ultimos.push(guia(o,ant,fim));
        }
        aprox.sort_unstable_by_key(|a|(a.lo[0],a.origem));ultimos.sort_unstable_by_key(|a|(a.lo[0],a.origem));
        let mut r=Contagens::default();let mut proprio=0;
        for p in &aprox{
            let n=ultimos.partition_point(|q|i128::from(q.lo[0])-i128::from(p.hi[0])<=i128::from(UPRO_DIAMETRO_INICIAL_PM));
            r.caixas+=(ultimos.len()-n) as u64;
            for q in &ultimos[..n]{if p.origem==q.origem{proprio+=1;}else{r.comparar(p,q);}}
        }
        assert_eq!(r.total()+proprio,43462u64.pow(2));
        println!("S181 pares_transicao={} separados_caixa={} separados_capsula={} proximos={} indeterminados={} (sem matéria Ustr instalada)",r.total(),r.caixas,r.capsulas,r.proximos,r.indeterminados);
        assert_eq!(r.proximos+r.indeterminados,0);
    }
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
