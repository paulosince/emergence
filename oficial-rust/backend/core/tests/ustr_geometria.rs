use emergence_core::Voxel;
use emergence_core::adam::sdom::ustr_geometria::{GeometriaUstr,ErroGeometriaUstr};

#[test]
fn registro_fiel_sem_sorteio(){
    let centro=Voxel::novo(9_007_199_254_740_999,-9_007_199_254_741_333,0);
    let g=GeometriaUstr::sortear(u64::MAX,centro,41).unwrap();
    let texto=g.registro();
    assert_eq!(GeometriaUstr::ler_registro(&texto).unwrap(),g);
    assert_eq!(GeometriaUstr::sortear(u64::MAX,centro,41).unwrap(),g);
    assert_eq!(GeometriaUstr::ler_registro(&texto).unwrap().json_observacao(),g.json_observacao());
    assert!(g.json_observacao().contains("\"9007199254740999\""));
    assert!(g.json_observacao().contains("\"18446744073709551615\""));
    // Uma geometria válida persistida é autoridade, mesmo quando diferente
    // da saída original daquela semente. Ler não recomputa o sorteio.
    let mut ls:Vec<String>=texto.lines().map(str::to_owned).collect();
    ls[1]=format!("P\t0\t{}\t{}\t{}\t1600000\t250000",centro.x+10_000_000,centro.y,centro.z);
    let alternativa=ls.join("\n")+"\n";
    let g2=GeometriaUstr::ler_registro(&alternativa).unwrap();
    assert_ne!(g,g2);assert_eq!(g.semente(),g2.semente());
    assert_eq!(g2.registro(),alternativa);
}

#[test]
fn falhas_explicitas(){
    assert_eq!(GeometriaUstr::sortear(1,Voxel::novo(i64::MAX,0,0),0),Err(ErroGeometriaUstr::Capacidade));
    assert_eq!(GeometriaUstr::sortear(1,Voxel::novo(i64::MIN,0,0),0),Err(ErroGeometriaUstr::Capacidade));
    let g=GeometriaUstr::sortear(7,Voxel::novo(0,0,0),7).unwrap();
    let r=g.registro();
    assert_eq!(GeometriaUstr::ler_registro(&r.replace("USTR_GEOMETRIA/1","USTR_GEOMETRIA/999")),Err(ErroGeometriaUstr::RegistroInvalido));
    let mut ls:Vec<String>=r.lines().map(str::to_owned).collect();
    ls[1]="P\t0\t1\t0\t0\t1600000\t250000".to_owned();
    assert!(GeometriaUstr::ler_registro(&(ls.join("\n")+"\n")).is_err());
    assert!(GeometriaUstr::ler_registro(&r.lines().take(4).collect::<Vec<_>>().join("\n")).is_err());
    let mut ls:Vec<String>=r.lines().map(str::to_owned).collect();
    let a:Vec<_>=ls[1].split('\t').collect();
    ls[2]=format!("P\t1\t{}",a[2..].join("\t"));
    assert!(GeometriaUstr::ler_registro(&(ls.join("\n")+"\n")).is_err());
}

#[test]
fn geometrias_persistidas_e_exportadas(){
    let mut registros=String::new();let mut jsons=String::new();
    let mut contagens=std::collections::BTreeSet::new();
    for seed in 0..1024u64{
        let c=Voxel::novo(9_007_199_254_740_993+seed as i64*100_000_000,-7_000_000_000,seed as i64);
        let g=GeometriaUstr::sortear(10_000+seed,c,seed).unwrap();
        let n=g.protuberancias().len();assert!((5..=10).contains(&n));contagens.insert(n);
        let r=g.registro();let h=GeometriaUstr::ler_registro(&r).unwrap();
        assert_eq!(g,h);
        assert_eq!(g.json_observacao(),h.json_observacao());
        registros.push_str(&r);registros.push_str("---\n");
        jsons.push_str(&h.json_observacao());jsons.push('\n');
    }
    assert_eq!(contagens.len(),6);
    if let Some(dir)=std::env::var_os("USTR_TRACE_DIR"){
        let p=std::path::PathBuf::from(dir);std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("registro.tsv"),registros).unwrap();
        std::fs::write(p.join("observacao.jsonl"),jsons).unwrap();
    }
}
