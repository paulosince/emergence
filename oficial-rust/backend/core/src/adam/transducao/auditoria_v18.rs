//! S132: comparação diferencial de toda a cadeia candidata a partir da
//! pressão nos microfones. Hardware congelado como dados, processamento
//! Rust; comando e eventos do Python servem somente de referência.
use super::{hardware_v18::{Leitor,HardwareAuditivoV18,HardwareBordaV18},coclea_v18::CocleaContinua,
    reflexo_v18::ReflexoV18,motor_v18::BordaV18,quanta::teto_fs};
use std::fmt::Write;
#[test]
fn reflexo_coclea_e_eventos_v18(){
    let (Ok(fp),Ok(bp))=(std::env::var("V18_FILTRO_REFERENCIA"),std::env::var("V18_HARDWARE_BORDA"))else{return;};
    let dados=std::fs::read(fp).unwrap();let mut l=Leitor::novo(&dados);
    let hw=HardwareAuditivoV18::ler_prefixo(&mut l).unwrap();
    let borda=HardwareBordaV18::ler(&std::fs::read(bp).unwrap()).unwrap();
    let ears=l.u32().unwrap() as usize;let n=l.u32().unwrap() as usize;
    assert_eq!((ears,n),(2,7680));
    let pressao:Vec<Vec<f64>>=(0..ears).map(|_|l.f64s(n).unwrap()).collect();
    let nivel_py=l.f64s(n).unwrap();
    let aten_py:Vec<_>=(0..64).map(|_|l.f64s(n).unwrap()).collect();
    let comandos_py:Vec<Vec<Vec<f64>>>=(0..ears).map(|_|(0..64).map(|_|l.f64s(n).unwrap()).collect()).collect();
    assert!(l.fim());
    let mut reflexo=ReflexoV18::novo(hw.reflexo.clone(),ears).unwrap();
    let mut cocleas:Vec<_>=(0..ears).map(|_|CocleaContinua::nova(hw.coclea.clone()).unwrap()).collect();
    let mut rust:Vec<_>=(0..ears).map(|_|BordaV18::nova(borda.pontos.clone(),borda.calibracao).unwrap()).collect();
    let mut pycmd:Vec<_>=(0..ears).map(|_|BordaV18::nova(borda.pontos.clone(),borda.calibracao).unwrap()).collect();
    let (mut nivel_diff,mut aten_diff,mut cmd_diff,mut cmd_n)=(0u64,0u64,0u64,0u64);
    let(mut max_nivel,mut max_aten,mut max_cmd)=(0.0f64,0.0f64,0.0f64);
    let(mut cont_diff,mut len_diff,mut ponto_diff,mut tempo_diff,mut qdiff,mut passa_diff,mut mag_diff,mut total,mut post)=(0u64,0u64,0u64,0u64,0u64,0u64,0u64,0u64,0u64);
    let(mut max_fs,mut exemplos)=(0u128,0usize);
    let mut trace=String::from("V18_CADEIA_CANDIDATA/1\n");
    for (j,(ini,fim)) in [(0,1920),(1920,3840),(3840,7680)].into_iter().enumerate(){
        let bloco:Vec<_>=pressao.iter().map(|p|p[ini..fim].to_vec()).collect();
        let(nivel,aten)=reflexo.processar(&bloco).unwrap();
        for (a,p) in nivel.iter().zip(&nivel_py[ini..fim]){
            if a.to_bits()!=p.to_bits(){nivel_diff+=1;max_nivel=max_nivel.max((a-p).abs());}
        }
        for (b,at) in aten.iter().enumerate(){
            for(a,p)in at.iter().zip(&aten_py[b][ini..fim]){
                if a.to_bits()!=p.to_bits(){aten_diff+=1;max_aten=max_aten.max((a-p).abs());}
            }
        }
        for ear in 0..ears{
            let d=cocleas[ear].processar(&bloco[ear],&aten).unwrap();
            let pd:Vec<_>=comandos_py[ear].iter().map(|x|x[ini..fim].to_vec()).collect();
            for (a,p) in d.iter().zip(&pd){for(a,p)in a.iter().zip(p){
                cmd_n+=1;if a.to_bits()!=p.to_bits(){cmd_diff+=1;max_cmd=max_cmd.max((a-p).abs());}
            }}
            let t0=ini as f64/48000.0;
            let ev=rust[ear].rodar(&d,t0,500000).unwrap();
            let esperados=pycmd[ear].rodar(&pd,t0,500000).unwrap();
            for (b,(a,p)) in ev.into_iter().zip(esperados).enumerate(){
                if a.contagem!=p.contagem{cont_diff+=1;}
                if a.eventos.len()!=p.eventos.len(){len_diff+=1;println!("S132 len ear={ear} trecho={j} faixa={b} rust={} ref={}",a.eventos.len(),p.eventos.len());}
                for (i,(x,y)) in a.eventos.iter().zip(&p.eventos).enumerate(){
                    total+=1;if y.repasse_virtual_bits.is_some(){post+=1;}
                    if x.ponto!=y.ponto{ponto_diff+=1;}
                    if x.instante_bits!=y.instante_bits{tempo_diff+=1;}
                    let tx=teto_fs(x.instante_bits).unwrap().instante.femtossegundos();
                    let ty=teto_fs(y.instante_bits).unwrap().instante.femtossegundos();
                    if tx!=ty{qdiff+=1;max_fs=max_fs.max(tx.abs_diff(ty));}
                    if x.repasse_virtual_bits.is_some()!=y.repasse_virtual_bits.is_some(){passa_diff+=1;}
                    if let(Some(x),Some(y))=(x.repasse_virtual_bits,y.repasse_virtual_bits){if x!=y{mag_diff+=1;}}
                    if x!=y&&exemplos<10{println!("S132 diff ear={ear} trecho={j} faixa={b} i={i} rust={x:?} ref={y:?} fs_delta={}",tx.abs_diff(ty));exemplos+=1;}
                }
                for e in a.eventos{writeln!(trace,"{}\t{}\t{}\t{}\t{}\t{:?}",ear,j,b,e.ponto,e.instante_bits,e.repasse_virtual_bits).unwrap();}
            }
        }
    }
    if let Ok(p)=std::env::var("V18_CADEIA_TRACE"){std::fs::write(p,trace).unwrap();}
    println!("S132 comandos={} cmd_diff={} max_delta_pa={} nivel_diff={} max_delta_db={} atenuacao_diff={} max_delta_atenuacao={} comparados_pre={} comparados_pos={} cont_diff={} len_diff={} ponto_diff={} tempo_bits_diff={} quanta_diff={} max_delta_fs={} passagem_diff={} magnitude_diff={}",cmd_n,cmd_diff,max_cmd,nivel_diff,max_nivel,aten_diff,max_aten,total,post,cont_diff,len_diff,ponto_diff,tempo_diff,qdiff,max_fs,passa_diff,mag_diff);
    // Não aceitar sequer equivalência discreta se alguma propriedade
    // comparada divergir. Diferenças binárias no filtro são registradas
    // mesmo que não mudem as incidências.
    assert_eq!((cont_diff,len_diff,ponto_diff,qdiff,passa_diff,mag_diff),(0,0,0,0,0,0),"equivalência discreta não demonstrada");
}

/// S134: o oráculo é a V18 nos dois modos documentados. Esta análise
/// não aprova nenhuma divergência; mede a estabilidade da referência
/// à divisão em blocos, sem alterar o algoritmo histórico.
#[test]
fn v18_particionamento_referencia(){
    let (Ok(a),Ok(b),Ok(bp))=(std::env::var("V18_FILTRO_REFERENCIA"),std::env::var("V18_FILTRO_CONTINUO"),std::env::var("V18_HARDWARE_BORDA"))else{return;};
    fn comandos(p:String)->Vec<Vec<Vec<f64>>>{
        let dados=std::fs::read(p).unwrap();let mut l=Leitor::novo(&dados);
        HardwareAuditivoV18::ler_prefixo(&mut l).unwrap();
        let ears=l.u32().unwrap() as usize;let n=l.u32().unwrap() as usize;
        for _ in 0..ears+65{l.f64s(n).unwrap();}
        let d=(0..ears).map(|_|(0..64).map(|_|l.f64s(n).unwrap()).collect()).collect();
        assert!(l.fim());d
    }
    let a=comandos(a);let b=comandos(b);
    let hw=HardwareBordaV18::ler(&std::fs::read(bp).unwrap()).unwrap();
    let(mut total,mut len,mut origem,mut bits,mut fs,mut passagem,mut magnitude,mut max_fs)=(0u64,0u64,0u64,0u64,0u64,0u64,0u64,0u128);
    for ear in 0..2{
        let mut ma=BordaV18::nova(hw.pontos.clone(),hw.calibracao).unwrap();
        let mut mb=BordaV18::nova(hw.pontos.clone(),hw.calibracao).unwrap();
        for (ini,fim) in [(0,1920),(1920,3840),(3840,7680)]{
            let da=a[ear].iter().map(|x|x[ini..fim].to_vec()).collect::<Vec<_>>();
            let db=b[ear].iter().map(|x|x[ini..fim].to_vec()).collect::<Vec<_>>();
            let t0=ini as f64/48000.0;
            for(x,y)in ma.rodar(&da,t0,500000).unwrap().iter().zip(mb.rodar(&db,t0,500000).unwrap().iter()){
                if x.eventos.len()!=y.eventos.len(){len+=1;}
                for (x,y) in x.eventos.iter().zip(&y.eventos){
                    total+=1;
                    origem+=u64::from(x.ponto!=y.ponto);
                    bits+=u64::from(x.instante_bits!=y.instante_bits);
                    let tx=teto_fs(x.instante_bits).unwrap().instante.femtossegundos();
                    let ty=teto_fs(y.instante_bits).unwrap().instante.femtossegundos();
                    fs+=u64::from(tx!=ty);max_fs=max_fs.max(tx.abs_diff(ty));
                    passagem+=u64::from(x.repasse_virtual_bits.is_some()!=y.repasse_virtual_bits.is_some());
                    if let(Some(a),Some(b))=(x.repasse_virtual_bits,y.repasse_virtual_bits){magnitude+=u64::from(a!=b);}
                }
            }
        }
    }
    println!("S134 V18 batch vs contínua pre={total} len_diff={len} origem_diff={origem} bits_diff={bits} quanta_diff={fs} max_delta_fs={max_fs} passagem_diff={passagem} magnitude_diff={magnitude}");
}
