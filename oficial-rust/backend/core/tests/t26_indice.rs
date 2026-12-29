use emergence_core::Voxel;
use emergence_core::espaco::{influencia::Caixa,indice::{IndiceEspacial,ErroIndice}};

fn caixa(a:[i64;3],b:[i64;3])->Caixa{Caixa::nova(Voxel::novo(a[0],a[1],a[2]),Voxel::novo(b[0],b[1],b[2])).unwrap()}
fn ponto(a:[i64;3])->Caixa{caixa(a,a)}

#[test]
fn fronteiras_movimento_remocao(){
    let mut i=IndiceEspacial::novo(8,4096).unwrap();
    // Caixa ocupa células negativas e a fronteira zero.
    i.inserir_ou_atualizar(1,caixa([-8,-8,-8],[0,0,0])).unwrap();
    i.inserir_ou_atualizar(2,caixa([0,0,0],[8,8,8])).unwrap();
    assert_eq!(i.consultar(ponto([0,0,0])).unwrap(),vec![1,2]);
    assert_eq!(i.consultar(ponto([-1,0,0])).unwrap(),vec![1]);
    assert_eq!(i.consultar(ponto([0,8,8])).unwrap(),vec![2]);
    assert_eq!(i.consultar(ponto([1,0,0])).unwrap(),vec![2]);
    assert_eq!(i.consultar(ponto([9,0,0])).unwrap(),Vec::<u64>::new());
    i.inserir_ou_atualizar(1,ponto([8,8,8])).unwrap();
    assert_eq!(i.consultar(ponto([0,0,0])).unwrap(),vec![2]);
    assert_eq!(i.consultar(ponto([8,8,8])).unwrap(),vec![1,2]);
    i.remover(2).unwrap();
    assert_eq!(i.consultar(ponto([8,8,8])).unwrap(),vec![1]);
    assert_eq!(i.quantidade(),1);
    assert_eq!(i.remover(2),Err(ErroIndice::IdentidadeAusente));
}

#[test]
fn capacidade_preserva_estado(){
    assert!(IndiceEspacial::novo(0,1).is_err());
    assert!(IndiceEspacial::novo(1,0).is_err());
    let mut i=IndiceEspacial::novo(1,8).unwrap();
    i.inserir_ou_atualizar(7,ponto([i64::MAX,0,0])).unwrap();
    i.inserir_ou_atualizar(8,ponto([i64::MIN,0,0])).unwrap();
    let enorme=caixa([i64::MIN;3],[i64::MAX;3]);
    assert_eq!(i.inserir_ou_atualizar(7,enorme),Err(ErroIndice::CapacidadeExcedida));
    assert_eq!(i.inserir_ou_atualizar(99,enorme),Err(ErroIndice::CapacidadeExcedida));
    assert_eq!(i.consultar(enorme),Err(ErroIndice::CapacidadeExcedida));
    assert_eq!(i.consultar(ponto([i64::MAX,0,0])).unwrap(),vec![7]);
    assert_eq!(i.consultar(ponto([i64::MIN,0,0])).unwrap(),vec![8]);
    assert_eq!(i.quantidade(),2);
}

#[test]
fn traco_independente(){
    let Some(path)=std::env::var_os("T26_TRACE") else{return;};
    fn next(seed:&mut u64,n:u64)->u64{*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(*seed>>32)%n}
    fn coordenadas(c:Caixa)->String{
        let a=c.min();let b=c.max();
        format!("{},{},{},{},{},{}",a.x,a.y,a.z,b.x,b.y,b.z)
    }
    fn sorteada(s:&mut u64)->Caixa{
        let mut a=[0;3];let mut b=[0;3];
        for j in 0..3 {a[j]=next(s,257) as i64-128;b[j]=a[j]+next(s,65) as i64;}
        caixa(a,b)
    }
    let mut out=String::new();
    for lado in [8,16,64] {
        let mut i=IndiceEspacial::novo(lado,100_000).unwrap();
        let mut seed=0x26_2026_1229u64;
        let mut ativos=std::collections::BTreeSet::new();
        for step in 0..1024 {
            let id=next(&mut seed,128);
            if step%5==0 && ativos.contains(&id) {
                i.remover(id).unwrap();ativos.remove(&id);
                out.push_str(&format!("{lado},R,{id}\n"));
            }else{
                let c=sorteada(&mut seed);
                i.inserir_ou_atualizar(id,c).unwrap();ativos.insert(id);
                out.push_str(&format!("{lado},I,{id},{}\n",coordenadas(c)));
            }
            let q=sorteada(&mut seed);
            let ids=i.consultar(q).unwrap().iter().map(u64::to_string).collect::<Vec<_>>().join(";");
            out.push_str(&format!("{lado},Q,{},{}\n",coordenadas(q),ids));
            // Consulta extensa atravesando divisões; no mesmo traço e para todos os lados.
            if step%64==0{
                let q=caixa([-129,-129,-129],[193,193,193]);
                let ids=i.consultar(q).unwrap().iter().map(u64::to_string).collect::<Vec<_>>().join(";");
                out.push_str(&format!("{lado},Q,{},{}\n",coordenadas(q),ids));
            }
        }
    }
    std::fs::write(path,out).unwrap();
}
