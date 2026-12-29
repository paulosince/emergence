//! Teste instrumental de polivalência no componente Rust existente.
//! Não introduz regras de conexão, não estima parâmetros biológicos e
//! não é execução do núcleo coclear. Compara duas Uints com uma hipótese de
//! reutilização forçada somente para medir consequências constitutivas.
#[path="../../backend/core/src/adam/sdom/integracao.rs"]
mod integracao;
use integracao::{Arrival,Config,Uint,Tick};
use std::collections::BTreeMap;
use std::io::{Write,BufWriter};
use std::fs::File;
const MS:Tick=1_000_000_000_000;
const CFG:Config=Config{threshold:2,refractory:2*MS};
const DUR:Tick=MS;
type Access=(Tick,Vec<u64>);
fn run(events:&[Arrival],origins:&[u64])->Vec<Access>{
    let mut unit=Uint::new(CFG,None).unwrap();
    let mut todo:BTreeMap<Tick,Vec<Arrival>>=BTreeMap::new();
    for a in events.iter().copied().filter(|a|origins.contains(&a.origin)){
        todo.entry(a.at).or_default().push(a);
    }
    let mut accesses=Vec::new();
    loop{
        let t=match (todo.first_key_value().map(|(&t,_)|t),unit.next_wake()){
            (None,None)=>break,(Some(x),None)|(None,Some(x))=>x,(Some(a),Some(b))=>a.min(b)
        };
        let arr=todo.remove(&t).unwrap_or_default();
        let e=unit.step(t,&arr).unwrap();
        if e.fired{
            let mut consumed:Vec<u64>=e.consumed.values().flatten().map(|a|a.id).collect();
            consumed.sort_unstable(); assert!(!consumed.is_empty()); accesses.push((e.at,consumed));
        }
    }
    accesses
}
#[derive(Default,Clone,Copy)]
struct Stats{cases:u64,exact:u64,base:u64,shared:u64,matched:u64,missed:u64,additional:u64,mixed:u64,with_mixed:u64,with_loss:u64,with_new:u64}
impl Stats{
    fn add(&mut self,b:Stats){self.cases+=b.cases;self.exact+=b.exact;self.base+=b.base;self.shared+=b.shared;self.matched+=b.matched;self.missed+=b.missed;self.additional+=b.additional;self.mixed+=b.mixed;self.with_mixed+=b.with_mixed;self.with_loss+=b.with_loss;self.with_new+=b.with_new;}
    fn vals(&self)->String{format!("{},{},{},{},{},{},{},{},{},{},{}",self.cases,self.exact,self.base,self.shared,self.matched,self.missed,self.additional,self.mixed,self.with_mixed,self.with_loss,self.with_new)}
}
fn arrival(id:u64,origin:u64,at:Tick,mag:u64)->Arrival{Arrival{id,origin,emission:id,branch:origin,at,duration:DUR,magnitude:mag}}
fn compare(ev:&[Arrival],a:&[u64],b:&[u64],uni:&[u64])->(Stats,Vec<Access>,Vec<Access>){
    let mut isolated=run(ev,a);isolated.extend(run(ev,b));isolated.sort();
    let mut merged=run(ev,uni);merged.sort();
    let mut used=vec![false;merged.len()];let mut matched=0;
    for x in &isolated{
        if let Some(i)=merged.iter().enumerate().position(|(i,y)|!used[i]&&x==y){used[i]=true;matched+=1;}
    }
    let missed=isolated.len()-matched;let add=merged.len()-matched;
    let mut mixed=0;
    for (i,(_t,ids)) in merged.iter().enumerate(){
        if used[i]{continue}
        let org:Vec<u64>=ids.iter().map(|id|ev.iter().find(|e|e.id==*id).unwrap().origin).collect();
        if !org.iter().all(|o|a.contains(o))&&!org.iter().all(|o|b.contains(o)){mixed+=1;}
    }
    (Stats{cases:1,exact:u64::from(missed==0&&add==0),base:isolated.len() as u64,shared:merged.len() as u64,matched:matched as u64,missed:missed as u64,additional:add as u64,mixed,with_mixed:u64::from(mixed>0),with_loss:u64::from(missed>0),with_new:u64::from(add>0)},isolated,merged)
}
fn main(){
    let mut out=BufWriter::new(File::create("casos-uint.tsv").unwrap());
    let mut summary=BufWriter::new(File::create("sumario-uint.csv").unwrap());
    writeln!(out,"tipo\tsobreposicao\tdefasagem_fs\tmagnitude\tmascara\teventos\tisoladas\tcompartilhada\texato\tmistos").unwrap();
    writeln!(summary,"tipo,sobreposicao,defasagem_fs,magnitude,casos,exatos,acessos_isolados,acessos_compartilhados,acessos_pareados,acessos_perdidos,acessos_adicionais,acessos_mistos_adicionais,casos_com_mistos,casos_com_perda,casos_com_adicional").unwrap();
    let mut all=Stats::default();let mut all_seq=Stats::default();
    for common in 0..=2usize{
        let a=vec![0,1,2];let b:Vec<u64>=(3-common as u64..6-common as u64).collect();let uni:Vec<u64>=(0..6-common as u64).collect();
        for lag in [0,MS/2,MS,2*MS,3*MS]{
            for magnitude in [0,1]{ // 0: todas 1; 1: alternância 1,2; não calibração.
                let mag=|o:u64|if magnitude==0{1}else{1+o%2};
                let mut agg=Stats::default();
                for mask in 0..(1u64<<uni.len()){
                    let ev:Vec<Arrival>=uni.iter().copied().filter(|o|mask&(1<<o)!=0)
                       .map(|o|arrival(o,o,if a.contains(&o){0}else{lag},mag(o))).collect();
                    let (st,base,m)=compare(&ev,&a,&b,&uni);agg.add(st);all.add(st);
                    writeln!(out,"subconjuntos\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{}\t{}",common,lag,magnitude,mask,ev.iter().map(|x|(x.id,x.origin,x.at,x.magnitude)).collect::<Vec<_>>(),base,m,st.exact,st.mixed).unwrap();
                }
                writeln!(summary,"subconjuntos,{},{},{},{}",common,lag,magnitude,agg.vals()).unwrap();
                println!("SUB common={} lag={} mag={} {}",common,lag,magnitude,agg.vals());
                // duas apresentações íntegras A e B, novas emissões; lag 0
                // com origem comum é uma só incidência encaminhada ao candidato
                // compartilhado. Com lag>0 são incidências distintas.
                let mut seq=Vec::new();for &o in &a{seq.push(arrival(o,o,0,mag(o)))}
                for &o in &b{if lag==0&&a.contains(&o){continue}seq.push(arrival(10+o,o,lag,mag(o)))}
                let (st,base,m)=compare(&seq,&a,&b,&uni);all_seq.add(st);
                writeln!(summary,"sequencial,{},{},{},{}",common,lag,magnitude,st.vals()).unwrap();
                writeln!(out,"sequencial\t{}\t{}\t{}\t-\t{:?}\t{:?}\t{:?}\t{}\t{}",common,lag,magnitude,seq.iter().map(|x|(x.id,x.origin,x.at,x.magnitude)).collect::<Vec<_>>(),base,m,st.exact,st.mixed).unwrap();
            }
        }
    }
    // Witness case A,B from first group and D from the second reach same instant.
    let ev=vec![arrival(0,0,0,1),arrival(1,1,0,1),arrival(3,3,0,1)];
    let (st,base,shared)=compare(&ev,&[0,1,2],&[3,4,5],&[0,1,2,3,4,5]);
    assert!(base.is_empty());assert_eq!(shared,vec![(0,vec![0,1,3])]);assert_eq!(st.mixed,1);
    println!("EXEMPLO ABC/DEF: A B D => isoladas={:?} compartilhada={:?}",base,shared);
    println!("TOTAL_SUBCONJUNTOS {}",all.vals());println!("TOTAL_SEQUENCIAIS {}",all_seq.vals());
}
