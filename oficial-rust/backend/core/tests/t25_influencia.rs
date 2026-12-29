use emergence_core::{Instante,Voxel};
use emergence_core::espaco::influencia::{Caixa,VelocidadeLimite,Limite,Envelope,Candidato,Influencia,ErroInfluencia};

fn t(n:u128)->Instante { Instante::de_femtossegundos(n) }
fn p(x:i64,y:i64,z:i64)->Caixa { Caixa::ponto(Voxel::novo(x,y,z)) }

#[test]
fn fronteiras_s36_s74() {
    for (v, d, demora) in [(VelocidadeLimite::SINAL_USTR,60_000_000,1_000_000_000_000_000u128),
        (VelocidadeLimite::CONDUCAO_UPRO,370_000_000_000,1_000_000_000_000_000)] {
        let i=Influencia{origem:p(0,0,0),emissao:t(10),limite:Limite::Velocidade(v)};
        assert_eq!(v.atraso_minimo_fs(d as u128),Ok(demora));
        assert_eq!(i.candidato_ate(p(d,0,0),t(10+demora-1)),Ok(Candidato::ForaDoAlcance));
        assert_eq!(i.candidato_ate(p(d,0,0),t(10+demora)),Ok(Candidato::Possivel));
        assert_eq!(i.candidato_ate(p(d,0,0),t(10+demora+1)),Ok(Candidato::Possivel));
        assert_eq!(i.candidato_ate(p(0,0,0),t(9)),Ok(Candidato::AntesDaEmissao));
        assert_eq!(i.envelope_ate(t(9)),Ok(Envelope::AindaNaoEmitido));
        assert_eq!(i.envelope_ate(t(10)),Ok(Envelope::Caixa(p(0,0,0))));
    }
    // Aresta Ustr de 25 µm: antes e na chegada possível; não há instantaneidade.
    assert_eq!(VelocidadeLimite::SINAL_USTR.atraso_minimo_fs(25_000_000),Ok(416_666_666_666_667));
    // Aresta Upro de 150 µm, prazo por arredondamento para cima.
    assert_eq!(VelocidadeLimite::CONDUCAO_UPRO.atraso_minimo_fs(150_000_000),Ok(405_405_405_406));
}

#[test]
fn sem_conhecimento_nao_excluir() {
    let i=Influencia{origem:p(0,0,0),emissao:t(10),limite:Limite::SemLimiteComprovado};
    assert_eq!(i.envelope_ate(t(10)),Ok(Envelope::NaoExcluir));
    assert_eq!(i.candidato_ate(p(i64::MAX,i64::MIN,0),t(10)),Ok(Candidato::Indeterminado));
    assert_eq!(i.candidato_ate(p(0,0,0),t(9)),Ok(Candidato::AntesDaEmissao));
}

#[test]
fn capacidade_e_caixa() {
    assert_eq!(Caixa::nova(Voxel::novo(1,0,0),Voxel::novo(0,0,0)),Err(ErroInfluencia::CaixaInvertida));
    assert_eq!(VelocidadeLimite::nova(0,1),Err(ErroInfluencia::TaxaInvalida));
    assert_eq!(VelocidadeLimite::nova(1,0),Err(ErroInfluencia::TaxaInvalida));
    assert_eq!(p(i64::MIN,0,0).distancia_minima_pm(p(i64::MAX,0,0)),u128::from(u64::MAX));
    assert_eq!(p(i64::MAX,0,0).expandir(1),Err(ErroInfluencia::CapacidadeExcedida));
    assert_eq!(p(i64::MIN,0,0).expandir(1),Err(ErroInfluencia::CapacidadeExcedida));
    assert_eq!(VelocidadeLimite::nova(2,1).unwrap().alcance_pm(u128::MAX),Err(ErroInfluencia::CapacidadeExcedida));
    assert_eq!(VelocidadeLimite::nova(1,2).unwrap().atraso_minimo_fs(u128::MAX),Err(ErroInfluencia::CapacidadeExcedida));
    let v=VelocidadeLimite::nova(37,100_000).unwrap();
    assert_eq!(v.alcance_pm(u128::MAX),Ok((u128::MAX/100_000)*37+(u128::MAX%100_000)*37/100_000));
    let i=Influencia{origem:p(i64::MAX,0,0),emissao:t(0),limite:Limite::Velocidade(VelocidadeLimite::nova(1,1).unwrap())};
    assert_eq!(i.envelope_ate(t(1)),Err(ErroInfluencia::CapacidadeExcedida));
}

#[test]
fn candidato_nao_e_chegada() {
    let i=Influencia{origem:p(0,0,0),emissao:t(0),limite:Limite::Velocidade(VelocidadeLimite::nova(1,1).unwrap())};
    // Diagonal (3,4,0) está a 5 pm: envelope pode incluir candidato em 4 fs,
    // porém não autoriza entrega; apenas um trajeto causal pode fazê-lo.
    assert_eq!(i.candidato_ate(p(3,4,0),t(4)),Ok(Candidato::Possivel));
    assert_eq!(i.candidato_ate(p(3,4,0),t(3)),Ok(Candidato::ForaDoAlcance));
    let c=Caixa::nova(Voxel::novo(-2,-1,0),Voxel::novo(2,1,1)).unwrap();
    let d=Caixa::nova(Voxel::novo(4,0,0),Voxel::novo(8,1,3)).unwrap();
    assert_eq!(c.distancia_minima_pm(d),2);
    assert_eq!(d.distancia_minima_pm(c),2);
    let i=Influencia{origem:c,..i};
    assert_eq!(i.envelope_ate(t(2)),Ok(Envelope::Caixa(Caixa::nova(Voxel::novo(-4,-3,-2),Voxel::novo(4,3,3)).unwrap())));
}

// Traço para verificador independente em Python; somente fixtures instrumentais.
#[test]
fn gerar_traco_t25() {
    let Some(path)=std::env::var_os("T25_TRACE") else { return; };
    let mut out=String::from("n,d,dt,ax,ay,az,bx,by,bz,cx,cy,cz,dx,dy,dz,raio,atraso,candidato\n");
    let mut seed=0x25_2026_1229u64;
    fn sorteio(s:&mut u64, max:u64)->u64 { *s=s.wrapping_mul(6364136223846793005).wrapping_add(1); (*s>>32)%max }
    for i in 0..4096 {
        let (n,d)=if i%2==0 {(3u64,50_000_000u64)} else {(37,100_000)};
        let v=VelocidadeLimite::nova(n,d).unwrap();
        let mut a=[0i64;3];let mut b=[0i64;3];let mut c=[0i64;3];let mut e=[0i64;3];
        for j in 0..3 {
            a[j]=sorteio(&mut seed,201) as i64-100;
            b[j]=a[j]+sorteio(&mut seed,11) as i64;
            c[j]=sorteio(&mut seed,201) as i64-100;
            e[j]=c[j]+sorteio(&mut seed,11) as i64;
        }
        let origem=Caixa::nova(Voxel::novo(a[0],a[1],a[2]),Voxel::novo(b[0],b[1],b[2])).unwrap();
        let alvo=Caixa::nova(Voxel::novo(c[0],c[1],c[2]),Voxel::novo(e[0],e[1],e[2])).unwrap();
        // Amostrar fronteira exata, suas vizinhanças e horizontes variados.
        let atraso=v.atraso_minimo_fs(origem.distancia_minima_pm(alvo)).unwrap();
        let dt=match i%4 {0=>atraso.saturating_sub(1),1=>atraso,2=>atraso+1,_=>sorteio(&mut seed,300) as u128*d as u128/n as u128};
        let inf=Influencia{origem,emissao:t(17),limite:Limite::Velocidade(v)};
        let candidato=inf.candidato_ate(alvo,t(17+dt)).unwrap()==Candidato::Possivel;
        let raio=v.alcance_pm(dt).unwrap();
        out.push_str(&format!("{n},{d},{dt},{},{},{},{},{},{},{},{},{},{},{},{},{raio},{atraso},{}\n",a[0],a[1],a[2],b[0],b[1],b[2],c[0],c[1],c[2],e[0],e[1],e[2],u8::from(candidato)));
    }
    std::fs::write(path,out).unwrap();
}
