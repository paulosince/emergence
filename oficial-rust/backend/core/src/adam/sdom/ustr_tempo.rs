//! S109: aritmética de atraso da Ustr em pm/fs, não escolha de trajeto.
//! S36 60 µm/s -> 3 pm/50.000.000 fs. S37 aprovou arredondamento
//! para cima POR quantum em V20; auditar a tradução aos novos quanta,
//! sem confundi-la com arredondamento único ao fim de um percurso.
//! Comprimentos devem provir de um trajeto material efetivamente medido.
use crate::{Duracao,Instante};
use crate::espaco::influencia::VelocidadeLimite;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ConvencaoAtraso{PorQuantum,PorPercurso}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAtraso{Capacidade}

/// S37 candidato atual: o mesmo princípio do teto por unidade,
/// não o mesmo valor de tempo da implementação antiga.
pub fn atraso(distancia_pm:u128,regra:ConvencaoAtraso)->Result<Duracao,ErroAtraso>{
    let v=VelocidadeLimite::SINAL_USTR;
    let t=match regra{
        ConvencaoAtraso::PorQuantum=>distancia_pm.checked_mul(v.atraso_minimo_fs(1).map_err(|_|ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?,
        ConvencaoAtraso::PorPercurso=>v.atraso_minimo_fs(distancia_pm).map_err(|_|ErroAtraso::Capacidade)?,
    };
    Ok(Duracao::de_femtossegundos(t))
}
/// Acúmulo de um MESMO percurso: não introduz atraso adicional de bloco
/// ou consulta. O instante de um revezamento em outra Ustr exige evento
/// próprio, não reaproveitamento deste acumulador para garantir entrega.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PercursoCandidato{
    origem:Instante,distancia_pm:u128,regra:ConvencaoAtraso,agora:Instante,
}
impl PercursoCandidato{
    pub fn novo(origem:Instante,regra:ConvencaoAtraso)->Self{Self{origem,distancia_pm:0,regra,agora:origem}}
    pub fn instante(&self)->Instante{self.agora}
    pub fn distancia_pm(&self)->u128{self.distancia_pm}
    /// Atualização atômica. Em caso de overflow, não desloca o relógio
    /// nem perde resíduo; o resultado não pode autorizar uma chegada.
    pub fn avancar(&mut self,segmento_pm:u128)->Result<Instante,ErroAtraso>{
        let total=self.distancia_pm.checked_add(segmento_pm).ok_or(ErroAtraso::Capacidade)?;
        let t=self.origem.somar(atraso(total,self.regra)?).ok_or(ErroAtraso::Capacidade)?;
        self.distancia_pm=total;self.agora=t;Ok(t)
    }
}


/// S110: alternativas de leitura da régua sobre um segmento entre
/// posições efetivas. Não assegura que o sinal percorra esse segmento.
/// A distância quadrática é exata; o teto em pm é uma leitura distinta
/// do teto do tempo calculado diretamente da distância algébrica.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MedidaSegmento{
    pub distancia:crate::medidas::DistanciaEntreVoxels,
    pub atraso_geometrico_direto:Duracao,
    pub atraso_geometrico_teto_pm:Duracao,
    pub atraso_ortogonal:Duracao,
}
/// S238: a mesma régua em distância² inferior comprovada.
pub fn atraso_geometrico_quadrado(d2:u128)->Result<Duracao,ErroAtraso>{
    let (num,den)=VelocidadeLimite::SINAL_USTR.razao_pm_fs();let(num,den)=(u128::from(num),u128::from(den));
    let esc=d2.checked_mul(den.checked_mul(den).ok_or(ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?;
    let r=crate::medidas::raiz_inteira_teto(esc);Ok(Duracao::de_femtossegundos(r/num+u128::from(r%num!=0)))
}
pub fn medir_segmento(a:crate::Voxel,b:crate::Voxel)->Result<MedidaSegmento,ErroAtraso>{
    use crate::medidas::{DistanciaEntreVoxels,raiz_inteira_teto};
    let d=DistanciaEntreVoxels::medir(a,b).ok_or(ErroAtraso::Capacidade)?;
    let (num,den)=VelocidadeLimite::SINAL_USTR.razao_pm_fs();
    let (num,den)=(u128::from(num),u128::from(den));
    // ceil(sqrt(D²)*den/num) = ceil(ceil(sqrt(D²*den²))/num).
    // Se exceder capacidade, não inferir chegada a partir de truncamento.
    let esc=d.quadrado_pm2().checked_mul(den.checked_mul(den).ok_or(ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?;
    let r=raiz_inteira_teto(esc);
    let t=r/num+u128::from(r%num!=0);
    let (_,hi)=d.limites_euclidianos_pm();
    Ok(MedidaSegmento{distancia:d,atraso_geometrico_direto:Duracao::de_femtossegundos(t),
        atraso_geometrico_teto_pm:atraso(hi,ConvencaoAtraso::PorQuantum)?,
        atraso_ortogonal:atraso(d.ortogonal_pm(),ConvencaoAtraso::PorQuantum)?})
}

/// S443: progresso material de uma frente em trilho que
/// pode deformar. s é coordenada material normalizada, com
/// orientação e identidade preservadas. Limites do fator
/// métrico |∂X/∂s| devem ser certificados para o intervalo e
/// para TODA posição possível da frente. Não confundir esse
/// fator local com comprimento total de curva não uniforme.
/// Se v é velocidade de condução relativa ao material,
/// ds/dt=v/|∂X/∂s|. A ordem não depende de um reinício nem de
/// recalcular o trajeto inteiro usando apenas a forma final.
/// Este é somente um instrumento de prova, não lei de
/// deformação adotada nem agenda de chegadas.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct ProgressoMaterialIntervalar{
    minimo:rug::Rational,maximo:rug::Rational,
    decorrido:Duracao,
}
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum EstadoFrente{NaoChegou,ChegouAte,Indeterminado}
#[cfg(feature="certificacao-numerica")]
impl ProgressoMaterialIntervalar{
    pub(crate) fn novo()->Self{Self{minimo:rug::Rational::from(0),maximo:rug::Rational::from(0),decorrido:Duracao::de_femtossegundos(0)}}
    pub(crate) fn estado(&self)->EstadoFrente{
        if self.minimo>=1{EstadoFrente::ChegouAte}
        else if self.maximo<1{EstadoFrente::NaoChegou}
        else{EstadoFrente::Indeterminado}
    }
    pub(crate) fn decorrido(&self)->Duracao{self.decorrido}
    /// Um bloco tem duração física e limites métricos em pm
    /// por unidade material. Normalização não introduz
    /// unidade de espaço adicional no universo. Se a chegada
    /// é possível antes do fim do bloco, NÃO avançar mais;
    /// o escalonador deve refinar/consumir seu próprio evento.
    pub(crate) fn avancar(&mut self,dt:Duracao,metrica_min:u128,metrica_max:u128)
        ->Result<EstadoFrente,ErroAtraso>{
        use rug::{Integer,Rational};
        if self.estado()!=EstadoFrente::NaoChegou||metrica_min==0||metrica_min>metrica_max{return Err(ErroAtraso::Capacidade);}
        let t=self.decorrido.femtossegundos().checked_add(dt.femtossegundos()).ok_or(ErroAtraso::Capacidade)?;
        let (num,den)=VelocidadeLimite::SINAL_USTR.razao_pm_fs();
        let n=Integer::from(dt.femtossegundos())*num;
        let qmin=Rational::from((n.clone(),Integer::from(metrica_max)*den));
        let qmax=Rational::from((n,Integer::from(metrica_min)*den));
        self.minimo+=qmin;self.maximo+=qmax;self.decorrido=Duracao::de_femtossegundos(t);
        Ok(self.estado())
    }
}

/// S444: cota local candidata do fator métrico de um trilho
/// Bézier com o MESMO parâmetro material s nas duas formas.
/// A hipótese de movimento neste instrumento é interpolação
/// linear dos controles durante o bloco, com extremos fixos.
/// B'(s) pertence ao fecho convexo das três diferenças de
/// controles multiplicadas por 3; durante a interpolação,
/// o fecho das seis diferenças cobre todos os tempos.
/// Caixa de diferenças fornece limite inferior e superior de
/// norma. Limite inferior zero => não certifica, subdividir;
/// não força alongamento nem assume elasticidade uniforme.
#[cfg(feature="certificacao-numerica")]
pub(crate) fn metrica_bezier_intervalar(a:[crate::Voxel;4],b:[crate::Voxel;4])
    ->Result<Option<(u128,u128)>,ErroAtraso>{
    if a[0]!=b[0]||a[3]!=b[3]{return Err(ErroAtraso::Capacidade);}
    let mut lo=[i128::MAX;3];let mut hi=[i128::MIN;3];
    for forma in [a,b]{
        let p=forma.map(|v|[i128::from(v.x),i128::from(v.y),i128::from(v.z)]);
        for i in 0..3{for k in 0..3{
            let d=3*(p[i+1][k]-p[i][k]);
            lo[k]=lo[k].min(d);hi[k]=hi[k].max(d);
        }}
    }
    let(mut qlo,mut qhi)=(0u128,0u128);
    for k in 0..3{
        let l=if lo[k]<=0&&hi[k]>=0{0}else{lo[k].unsigned_abs().min(hi[k].unsigned_abs())};
        let h=lo[k].unsigned_abs().max(hi[k].unsigned_abs());
        qlo=qlo.checked_add(l.checked_mul(l).ok_or(ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?;
        qhi=qhi.checked_add(h.checked_mul(h).ok_or(ErroAtraso::Capacidade)?).ok_or(ErroAtraso::Capacidade)?;
    }
    let(l,_)=crate::medidas::raiz_limites_escalada(qlo,0).ok_or(ErroAtraso::Capacidade)?;
    let(_,h)=crate::medidas::raiz_limites_escalada(qhi,0).ok_or(ErroAtraso::Capacidade)?;
    Ok((l>0).then_some((l,h)))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s444_metrica_local_da_curva_nao_e_comprimento_final(){
        use crate::Voxel;
        let a=[Voxel::novo(0,0,0),Voxel::novo(10,0,0),Voxel::novo(20,0,0),Voxel::novo(30,0,0)];
        let b=[a[0],Voxel::novo(10,5,0),Voxel::novo(20,-4,3),a[3]];
        assert_eq!(metrica_bezier_intervalar(a,a).unwrap(),Some((30,30)));
        let (l,h)=metrica_bezier_intervalar(a,b).unwrap().unwrap();
        assert_eq!(l,30);assert!(h>30);
        // Cotejo racional independente: interpolar controles
        // no tempo t e avaliar derivada Bernstein em s.
        let v=|p:Voxel|[p.x as i128,p.y as i128,p.z as i128];
        let (a0,b0)=(a.map(v),b.map(v));let mut n=0;
        for ti in 0..=16i128{for si in 0..=32i128{
            let p=std::array::from_fn::<_,4,_>(|i|std::array::from_fn::<_,3,_>(|k|(16-ti)*a0[i][k]+ti*b0[i][k]));
            let j=32-si;let w=[j*j,2*j*si,si*si];
            let d=std::array::from_fn::<_,3,_>(|k|3*(0..3).map(|i|w[i]*(p[i+1][k]-p[i][k])).sum::<i128>());
            let q=d.iter().map(|v|v.unsigned_abs().pow(2)).sum::<u128>();
            let den=(16u128*32*32).pow(2);
            assert!(l*l*den<=q&&q<=h*h*den);n+=1;
        }}
        // Se a curva faz retorno e a caixa de derivadas
        // inclui zero, não presumir uma métrica positiva.
        let amb=[a[0],Voxel::novo(40,0,0),Voxel::novo(-10,0,0),a[3]];
        assert_eq!(metrica_bezier_intervalar(a,amb).unwrap(),None);
        let mut sem_ent= a;sem_ent[3]=Voxel::novo(31,0,0);
        assert_eq!(metrica_bezier_intervalar(a,sem_ent),Err(ErroAtraso::Capacidade));
        println!("S444 {n} cotejos métricos racionais, trilho estacionário exato e singularidade pendente; nenhuma deformação executada");
    }

    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s443_frente_material_preserva_progresso_ao_deformar(){
        use EstadoFrente::*;
        let d=Duracao::de_femtossegundos;
        let mut n=0;
        for dist in [1u128,2,3,4,21_000_000,25_000_000]{
            let t=atraso(dist,ConvencaoAtraso::PorPercurso).unwrap().femtossegundos();
            let mut p=ProgressoMaterialIntervalar::novo();
            assert_eq!(p.avancar(d(t-1),dist,dist).unwrap(),NaoChegou);
            assert_eq!(p.avancar(d(1),dist,dist).unwrap(),ChegouAte);
            assert_eq!(p.decorrido().femtossegundos(),t);n+=1;
        }
        // Caso de dilatação métrica uniforme INSTRUMENTAL:
        // após 3pm num trecho de 6pm, a frente está em s=1/2.
        // Se fator métrico subsequente é 12pm, sobram 6pm.
        // Nem reinício nem prazo antigo são corretos.
        let mut p=ProgressoMaterialIntervalar::novo();
        assert_eq!(p.avancar(d(50_000_000),6,6).unwrap(),NaoChegou);
        assert_eq!(p.minimo,rug::Rational::from((1,2)));
        assert_eq!(p.avancar(d(99_999_999),12,12).unwrap(),NaoChegou);
        assert_eq!(p.avancar(d(1),12,12).unwrap(),ChegouAte);
        assert_eq!(p.decorrido().femtossegundos(),150_000_000);
        assert_eq!(p.avancar(d(1),12,12),Err(ErroAtraso::Capacidade));
        let mut q=ProgressoMaterialIntervalar::novo();
        assert_eq!(q.avancar(d(100_000_000),6,12).unwrap(),Indeterminado);
        assert_eq!(q.minimo,rug::Rational::from((1,2)));assert_eq!(q.maximo,1);
        let antes=q.clone();assert_eq!(q.avancar(d(1),6,12),Err(ErroAtraso::Capacidade));assert_eq!(q,antes);
        println!("S443 {n} relógios estáticos iguais ao primeiro quantum; dilatação preserva frente e limite incerto bloqueia novo avanço");
    }
    #[test]
    fn arredondamento_de_unitario_nao_e_equivalencia_de_percurso(){
        let d=|n,f|atraso(n,f).unwrap().femtossegundos();
        assert_eq!(d(1,ConvencaoAtraso::PorQuantum),16_666_667);
        assert_eq!(d(3,ConvencaoAtraso::PorQuantum),50_000_001);
        assert_eq!(d(3,ConvencaoAtraso::PorPercurso),50_000_000);
        assert_eq!(d(1_000_000_000,ConvencaoAtraso::PorQuantum)-d(1_000_000_000,ConvencaoAtraso::PorPercurso),333_333_333);
        assert_eq!(atraso(u128::MAX,ConvencaoAtraso::PorQuantum),Err(ErroAtraso::Capacidade));
        assert_eq!(atraso(u128::MAX,ConvencaoAtraso::PorPercurso),Err(ErroAtraso::Capacidade));
    }
    #[test]
    fn percurso_nao_depende_de_segmentacao(){
        let origin=Instante::de_femtossegundos((1u128<<64)+1);
        for regra in [ConvencaoAtraso::PorQuantum,ConvencaoAtraso::PorPercurso]{
            let mut p=PercursoCandidato::novo(origin,regra);
            for n in [1,2,3,42_000_001,0,1_000_000_000]{
                p.avancar(n).unwrap();
                assert_eq!(p.instante(),origin.somar(atraso(p.distancia_pm(),regra).unwrap()).unwrap());
            }
            let old=p;assert_eq!(p.avancar(u128::MAX),Err(ErroAtraso::Capacidade));assert_eq!(p,old);
            let mut q=PercursoCandidato::novo(Instante::de_femtossegundos(u128::MAX),regra);
            let old=q;assert_eq!(q.avancar(1),Err(ErroAtraso::Capacidade));assert_eq!(q,old);
        }
    }

    #[test]
    fn regua_do_segmento_nao_e_contagem_de_faces(){
        use super::super::{ustr_semeadura::semear,ustr_material_rede::{RedeMaterialCandidata,ResultadoContato}};
        use crate::Voxel;
        use std::fmt::Write;
        let mut trace=String::from("USTR_REGUA_SEGMENTOS_REF/1\n");
        let mut n=0usize;
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
            let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
            let m=RedeMaterialCandidata::nova_inicial(&refs,&us,25_000_000,1000).unwrap();
            for (i,&(a,ca)) in us.iter().enumerate(){for &(b,cb) in &us[i+1..]{
                if let ResultadoContato::Candidato(w)=m.contato_candidato(a,b).unwrap(){
                    let (ca,cb)=if w.menor==a{(ca,cb)}else{(cb,ca)};
                    for (x,y) in [(ca,w.voxel_menor),(w.voxel_menor,w.voxel_maior),(w.voxel_maior,cb)]{
                        let d=medir_segmento(x,y).unwrap();
                        let q=d.distancia.quadrado_pm2();let (l,h)=d.distancia.limites_euclidianos_pm();
                        assert_eq!(d,medir_segmento(y,x).unwrap());
                        assert!(d.atraso_geometrico_direto<=d.atraso_geometrico_teto_pm);
                        assert!(d.atraso_geometrico_teto_pm<=d.atraso_ortogonal);
                        writeln!(trace,"{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            x.x,x.y,x.z,y.x,y.y,y.z,q,l,h,d.distancia.ortogonal_pm(),
                            d.atraso_geometrico_direto.femtossegundos(),d.atraso_geometrico_teto_pm.femtossegundos(),d.atraso_ortogonal.femtossegundos()).unwrap();n+=1;
                    }
                }
            }}
        }
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(21_000_000,21_000_000,21_000_000);
        let d=medir_segmento(a,b).unwrap();assert_eq!(d.distancia.ortogonal_pm(),63_000_000);
        assert_eq!(medir_segmento(Voxel::novo(i64::MIN,0,0),Voxel::novo(i64::MAX,0,0)),Err(ErroAtraso::Capacidade));
        assert_eq!(n,3495);
        if let Ok(path)=std::env::var("USTR_REGUA_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S110 segmentos={}",n);
    }

    #[test]
    fn traço_de_arredondamento(){
        use std::fmt::Write;
        let mut s=String::from("USTR_ATRASO_REF/1\n");let mut casos=0;
        for d in (0..1000u128).chain([10_000_000,25_000_000,42_000_000,50_000_000,1_000_000_000,1u128<<64]){
            let a=atraso(d,ConvencaoAtraso::PorQuantum).unwrap().femtossegundos();
            let b=atraso(d,ConvencaoAtraso::PorPercurso).unwrap().femtossegundos();
            assert!(a>=b);
            writeln!(s,"{}\t{}\t{}",d,a,b).unwrap();casos+=1;
        }
        if let Ok(path)=std::env::var("USTR_ATRASO_TRACE"){std::fs::write(path,s).unwrap();}
        println!("S109 atrasos_casos={}",casos);
    }
}
