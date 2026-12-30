//! S-99: semeadura inicial candidata em uma região explicitamente escolhida.
//! Não cria Ustr, não determina território nem constitui ligação.
//! Cada sítio tem chave estável e jitter local reproduzível. A posição
//! deve ser persistida/validada pelo chamador antes do nascimento.
use crate::Voxel;
use super::parametros::{USTR_INITIAL_BCC_STEP_PM,USTR_INITIAL_JITTER_MAX_PM,USTR_CREATION_RADIUS_PM};

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct SitioBcc {
    pub x:i64, pub y:i64, pub z:i64, pub corpo:bool,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SementeUstr {
    pub sitio:SitioBcc, pub nominal:Voxel, pub centro:Voxel,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSemeadura { Limites, Capacidade, Posicao }

fn mix(mut z:u64)->u64 {
    // Overflow modular exclusivamente na função de sorteio.
    z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);
    z^(z>>31)
}
fn chave(semente:u64,s:SitioBcc)->u64 {
    let mut h=semente;
    for v in [s.x as u64,s.y as u64,s.z as u64,u64::from(s.corpo)] {
        h=mix(h ^ mix(v.wrapping_add(0x9e3779b97f4a7c15)));
    }
    h
}
fn abaixo(estado:&mut u64,n:u64)->u64 {
    let limite=(1u128<<64)-((1u128<<64)%u128::from(n));
    loop {
        *estado=estado.wrapping_add(0x9e3779b97f4a7c15);
        let v=u128::from(mix(*estado));
        if v<limite {return (v%u128::from(n)) as u64;}
    }
}
fn coordenada(origem:i64,i:i64,corpo:bool)->Result<i64,ErroSemeadura>{
    let a=i128::from(USTR_INITIAL_BCC_STEP_PM);
    let base=i128::from(origem)+i128::from(i)*a+if corpo{a/2}else{0};
    i64::try_from(base).map_err(|_|ErroSemeadura::Posicao)
}
pub fn amostrar(origem:Voxel,s:SitioBcc,semente:u64)->Result<SementeUstr,ErroSemeadura>{
    let nominal=Voxel::novo(coordenada(origem.x,s.x,s.corpo)?,coordenada(origem.y,s.y,s.corpo)?,coordenada(origem.z,s.z,s.corpo)?);
    let j=USTR_INITIAL_JITTER_MAX_PM;
    // Erro explícito na fronteira, sem truncar a distribuição.
    nominal.deslocar(-j,-j,-j).ok_or(ErroSemeadura::Posicao)?;
    nominal.deslocar(j,j,j).ok_or(ErroSemeadura::Posicao)?;
    let mut estado=chave(semente,s);
    let n=(2*j+1) as u64;
    let dx=abaixo(&mut estado,n) as i64-j;
    let dy=abaixo(&mut estado,n) as i64-j;
    let dz=abaixo(&mut estado,n) as i64-j;
    let centro=nominal.deslocar(dx,dy,dz).ok_or(ErroSemeadura::Posicao)?;
    Ok(SementeUstr{sitio:s,nominal,centro})
}
/// Gera sítios em células convencionais [min,max) explicitamente fornecidas.
/// Não infere onde existe região sensorial ou se todo o Sdom deve ser semeado.
/// A borda física deve ser verificada com a ocupação real: jitter pode cruzar
/// a borda nominal da caixa de índices. Não clampa posições.
pub fn semear(origem:Voxel,min:[i64;3],max:[i64;3],semente:u64,limite:usize)->Result<Vec<SementeUstr>,ErroSemeadura>{
    let mut n=2u128;
    for i in 0..3 {
        let d=i128::from(max[i])-i128::from(min[i]);
        if d<=0{return Err(ErroSemeadura::Limites);}
        n=n.checked_mul(d as u128).ok_or(ErroSemeadura::Capacidade)?;
    }
    let n=usize::try_from(n).map_err(|_|ErroSemeadura::Capacidade)?;
    if n>limite{return Err(ErroSemeadura::Capacidade);}
    let mut out=Vec::new();
    out.try_reserve_exact(n).map_err(|_|ErroSemeadura::Capacidade)?;
    for x in min[0]..max[0]{for y in min[1]..max[1]{for z in min[2]..max[2]{
        for corpo in [false,true]{out.push(amostrar(origem,SitioBcc{x,y,z,corpo},semente)?);}
    }}}
    Ok(out)
}
/// Registro canônico somente leitura. A posição efetiva, não a semente
/// do observador, é o dado de referência. Não registra uma conexão.
pub fn registro_sementes(sementes:&[SementeUstr])->String{
    use std::fmt::Write;
    let mut s=String::from("USTR_SEMENTES/1\n");
    for p in sementes{
        writeln!(s,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",p.sitio.x,p.sitio.y,p.sitio.z,u8::from(p.sitio.corpo),p.nominal.x,p.nominal.y,p.nominal.z,p.centro.x,p.centro.y,p.centro.z).expect("String");
    }
    s
}
/// Prova apenas o limite máximo radial. Dentro do raio não significa
/// que o território atual de fato cubra o ponto ou possa estender-se nele.
/// Fora do raio de todos os centros cadastrados é condição necessária
/// de lacuna irrecuperável por simples expansão, não autorização de nascer.
/// Chamador deve fornecer TODOS os centros localmente relevantes.
pub fn dentro_alcance_maximo(centro:Voxel,ponto:Voxel)->bool{
    let d=[i128::from(centro.x)-i128::from(ponto.x),i128::from(centro.y)-i128::from(ponto.y),i128::from(centro.z)-i128::from(ponto.z)];
    let r=i128::from(USTR_CREATION_RADIUS_PM);
    d.iter().all(|v|v.abs()<=r) && d.iter().map(|v|v*v).sum::<i128>()<=r*r
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn sementes_estaveis_e_fronteiras(){
        let o=Voxel::novo(-1_000,2_000,3_000);
        let mut trace=String::new();
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(o,[-2,-2,-2],[3,3,3],seed,250).unwrap();
            assert_eq!(pts.len(),250);
            assert_eq!(pts,semear(o,[-2,-2,-2],[3,3,3],seed,250).unwrap());
            for p in &pts{
                assert_eq!(*p,amostrar(o,p.sitio,seed).unwrap());
                assert!([p.centro.x-p.nominal.x,p.centro.y-p.nominal.y,p.centro.z-p.nominal.z].iter().all(|v|v.abs()<=500_000));
            }
            for i in 0..pts.len(){for j in 0..i{
                let (a,b)=(pts[i].centro,pts[j].centro);
                let d2=[a.x-b.x,a.y-b.y,a.z-b.z].iter().map(|x|i128::from(*x).pow(2)).sum::<i128>();
                assert!(d2>=i128::from(8_000_000).pow(2));
            }}
            trace.push_str(&format!("seed={}\n{}",seed,registro_sementes(&pts)));
        }
        let s=SitioBcc{x:0,y:0,z:0,corpo:false};
        assert_eq!(amostrar(Voxel::novo(i64::MAX,0,0),s,1),Err(ErroSemeadura::Posicao));
        assert_eq!(semear(o,[0,0,0],[1,1,1],1,1),Err(ErroSemeadura::Capacidade));
        assert_eq!(semear(o,[0,0,0],[0,1,1],1,1),Err(ErroSemeadura::Limites));
        if let Ok(path)=std::env::var("USTR_SEMENTES_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("USTR_SEMENTES sites=1250 seeds=5 jitter=500000pm");
    }
    #[test]
    fn alcance_nao_equivale_a_nascimento(){
        let a=Voxel::novo(0,0,0);
        let b=Voxel::novo(52_000_000,0,0);
        let c=Voxel::novo(26_000_000,0,0);
        assert!(!dentro_alcance_maximo(a,c)&&!dentro_alcance_maximo(b,c));
        assert!(dentro_alcance_maximo(a,Voxel::novo(25_000_000,0,0)));
        assert!(!dentro_alcance_maximo(a,Voxel::novo(25_000_001,0,0)));
        assert!(dentro_alcance_maximo(a,Voxel::novo(15_000_000,20_000_000,0)));
        assert!(!dentro_alcance_maximo(Voxel::novo(i64::MIN,0,0),Voxel::novo(i64::MAX,0,0)));
    }
}
