//! S301: referência matemática independente para UM quantum de
//! comprimento da corda. Ângulo de início/fim racional, comprimento
//! de arco exatamente 1 pm; R = 1/|Δθ|, não raio arbitrado.
//! MPFR só certifica limites; não publica coordenada arredondada.
//! A posição analítica é auxiliar geométrica, matéria são voxels
//! inteiros. Ainda não é guarda volumétrica nem deslocamento real.
use rug::{Assign,Float,Integer,Rational,float::Round};
use super::{upro_tateamento::EscalaAngular,upro_geometria::Espessura};
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ErroArcoCert{Angulo,Precisao,Capacidade}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ValidadeRaio{Livre,Impedida,Refinar}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ArcoCertificado{
    pub raiz:ValidadeRaio,pub delta_theta:(Rational,Rational),
    pub raio:(Rational,Rational),
    pub longitudinal:(Rational,Rational),pub lateral:(Rational,Rational)
}
fn rat(a:u128,b:u128)->Rational{Rational::from((rug::Integer::from(a),rug::Integer::from(b)))}
/// Arco de comprimento exatamente um pm, em plano local preferência/lateral.
/// Para giro zero, usar crescimento retilíneo, não inventar raio infinito.
pub fn certificar_arco(escala:EscalaAngular,k0:u64,k1:u64,e:Espessura,bits:u32)->Result<ArcoCertificado,ErroArcoCert>{
    if bits<32{return Err(ErroArcoCert::Precisao);}
    if k0==k1{return Err(ErroArcoCert::Angulo);}
    let a=escala.tangente(k0).map_err(|_|ErroArcoCert::Angulo)?;
    let b=escala.tangente(k1).map_err(|_|ErroArcoCert::Angulo)?;
    let d=u128::from(escala.max());
    // atan(b)-atan(a)=atan((b-a)/(1+a*b)), ambos em [0,1].
    let q=rat(d.checked_mul(u128::from(k0.abs_diff(k1))).ok_or(ErroArcoCert::Capacidade)?,
        d.checked_mul(d).and_then(|x|x.checked_add(u128::from(k0)*u128::from(k1))).ok_or(ErroArcoCert::Capacidade)?);
    let mut lo=Float::with_val_round(bits,&q,Round::Down).0;
    let mut hi=Float::with_val_round(bits,&q,Round::Up).0;
    lo.atan_round(Round::Down);hi.atan_round(Round::Up);
    let mut theta_lo=lo.to_rational().ok_or(ErroArcoCert::Precisao)?;theta_lo*=2;
    let mut theta_hi=hi.to_rational().ok_or(ErroArcoCert::Precisao)?;theta_hi*=2;
    if theta_lo<=0||theta_lo>theta_hi{return Err(ErroArcoCert::Precisao);}
    let rlo=Rational::from(1)/&theta_hi;let rhi=Rational::from(1)/&theta_lo;
    let r2=Rational::from(rug::Integer::from(e.raio2_pm2()));
    let raiz=if Rational::from(&rlo*&rlo)>r2{ValidadeRaio::Livre}else if Rational::from(&rhi*&rhi)<=r2{ValidadeRaio::Impedida}else{ValidadeRaio::Refinar};
    let mut x=rat(b.lateral,b.den)-rat(a.lateral,a.den);
    let mut y=rat(a.longitudinal,a.den)-rat(b.longitudinal,b.den);
    if k1<k0{x=-x;y=-y;}
    if x<0||y<0{return Err(ErroArcoCert::Angulo);}
    Ok(ArcoCertificado{raiz,delta_theta:(theta_lo,theta_hi),raio:(rlo.clone(),rhi.clone()),
        longitudinal:(Rational::from(&rlo*&x),Rational::from(&rhi*&x)),
        lateral:(Rational::from(&rlo*&y),Rational::from(&rhi*&y))})
}
/// Maior ângulo de destino possível em um pm, só pelo raio físico.
/// Em k>=k0, Δθ cresce estritamente; a validade de raio é aninhada.
/// Não usar o limite como prova de volume livre.
pub fn teto_curvatura(esc:EscalaAngular,k0:u64,e:Espessura)->Result<u64,ErroArcoCert>{
    if k0>esc.max(){return Err(ErroArcoCert::Angulo);}
    let(mut lo,mut hi)=(k0,esc.max());
    while lo<hi{
        let mid=lo+(hi-lo)/2+(hi-lo)%2;
        let mut r=ValidadeRaio::Refinar;
        for bits in [96,192,384]{r=certificar_arco(esc,k0,mid,e,bits)?.raiz;if r!=ValidadeRaio::Refinar{break;}}
        match r{ValidadeRaio::Livre=>lo=mid,ValidadeRaio::Impedida=>hi=mid-1,ValidadeRaio::Refinar=>return Err(ErroArcoCert::Precisao)}
    }Ok(lo)
}
/// S302: pertença material de um centro inteiro da grade ao
/// prefixo temporal do arco. Intervalos racionais fechados e
/// arredondamento dirigido apenas no seno/cosseno do prefixo.
/// O relógio do crescimento é distinto do de condução.
/// Uma incerteza NA fronteira exige refino, nunca concede ocupação.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum MateriaArco{Dentro,Fora,Refinar}
#[derive(Clone)]
struct I{lo:Rational,hi:Rational}
impl I{
    fn ex(x:Rational)->Self{Self{lo:x.clone(),hi:x}}
    fn ini(x:i64)->Self{Self::ex(Rational::from(x))}
    fn limites(r:(Rational,Rational))->Self{Self{lo:r.0,hi:r.1}}
    fn soma(&self,b:&Self)->Self{Self{lo:Rational::from(&self.lo+&b.lo),hi:Rational::from(&self.hi+&b.hi)}}
    fn sub(&self,b:&Self)->Self{Self{lo:Rational::from(&self.lo-&b.hi),hi:Rational::from(&self.hi-&b.lo)}}
    fn mul(&self,b:&Self)->Self{
        let xs=[Rational::from(&self.lo*&b.lo),Rational::from(&self.lo*&b.hi),Rational::from(&self.hi*&b.lo),Rational::from(&self.hi*&b.hi)];
        Self{lo:xs.iter().min().unwrap().clone(),hi:xs.iter().max().unwrap().clone()}
    }
    fn quadrado(&self)->Self{
        if self.lo>=0{Self{lo:Rational::from(&self.lo*&self.lo),hi:Rational::from(&self.hi*&self.hi)}}
        else if self.hi<=0{Self{lo:Rational::from(&self.hi*&self.hi),hi:Rational::from(&self.lo*&self.lo)}}
        else{Self{lo:0.into(),hi:Rational::from(&self.lo*&self.lo).max(Rational::from(&self.hi*&self.hi))}}
    }
}
/// Candidato geométrico a face do disco (a exposição ainda é
/// consultada na matéria do universo). Em grade de centros, a
/// aresta corpo→exterior atravessa o plano do cap; o ponto dessa
/// interseção deve pertencer ao disco cheio. No caso coplanar
/// (borda do disco) o centro corpo pode estar no próprio disco.
/// Retorna Refinar se o sinal ou a seção não forem provados.
fn cruzamento_disco(a:[I;3],b:[I;3],ce:&I,se:&I,dx:&I,dy:&I,raio2:&I)->MateriaArco{
    let a=[a[0].sub(dx),a[1].sub(dy),a[2].clone()];
    let b=[b[0].sub(dx),b[1].sub(dy),b[2].clone()];
    let ga=ce.mul(&a[0]).soma(&se.mul(&a[1]));let gb=ce.mul(&b[0]).soma(&se.mul(&b[1]));
    let classificar=|v:I|if v.hi<=raio2.lo{MateriaArco::Dentro}else if v.lo>raio2.hi{MateriaArco::Fora}else{MateriaArco::Refinar};
    if ga.lo==0&&ga.hi==0&&gb.lo==0&&gb.hi==0{
        return classificar(a[0].quadrado().soma(&a[1].quadrado()).soma(&a[2].quadrado()));
    }
    if ga.lo>0||gb.hi<0{return MateriaArco::Fora;}
    if ga.hi>0||gb.lo<=0{return MateriaArco::Refinar;}
    let den=gb.sub(&ga);if den.lo<=0{return MateriaArco::Refinar;}
    let num=I::ini(0).sub(&ga);
    let f=I::limites((Rational::from(&num.lo/&den.hi),Rational::from(&num.hi/&den.lo)));
    let v=std::array::from_fn::<_,3,_>(|i|a[i].soma(&f.mul(&b[i].sub(&a[i]))));
    classificar(v[0].quadrado().soma(&v[1].quadrado()).soma(&v[2].quadrado()))
}
pub(crate) fn cruzamento_disco_reto(a:([Rational;3],[Rational;3]),b:([Rational;3],[Rational;3]),c:&Rational,s:&Rational,comprimento:&Rational,raio2:&Rational)->MateriaArco{
    let conv=|(l,h):([Rational;3],[Rational;3])|std::array::from_fn(|i|I::limites((l[i].clone(),h[i].clone())));
    cruzamento_disco(conv(a),conv(b),&I::ex(c.clone()),&I::ex(s.clone()),&I::ex(Rational::from(c*comprimento)),&I::ex(Rational::from(s*comprimento)),&I::ex(raio2.clone()))
}
fn trig_prefixo(angulo:&I,bits:u32)->Result<(I,I),ErroArcoCert>{
    let l=Float::with_val_round(bits,&angulo.lo,Round::Down).0;
    let h=Float::with_val_round(bits,&angulo.hi,Round::Up).0;
    // Nosso intervalo está em [0,90°]; seno crescente, cosseno decrescente.
    // Se limite superior pode passar pi/2 (extremo exato), usar
    // 1 e 0 respectivamente como limites conservadores.
    let mut pi2=Float::with_val_round(bits,rug::float::Constant::Pi,Round::Down).0;pi2/=2;
    let (mut sl,mut sh,mut cl,mut ch)=(l.clone(),h.clone(),h.clone(),l.clone());
    sl.sin_round(Round::Down);ch.cos_round(Round::Up);
    if h<=pi2{sh.sin_round(Round::Up);cl.cos_round(Round::Down);}
    else{sh.assign(1);cl.assign(0);}
    Ok((I::limites((sl.to_rational().ok_or(ErroArcoCert::Precisao)?,sh.to_rational().ok_or(ErroArcoCert::Precisao)?)),
        I::limites((cl.to_rational().ok_or(ErroArcoCert::Precisao)?,ch.to_rational().ok_or(ErroArcoCert::Precisao)?))))
}
/// Entrada [u,v,w] são coordenadas inteiras no plano local ortogonal
/// do começo do arco, neste controle. Para plano 3D oblíquo há
/// transformação racional S300; não arredondar a posição de voxel.
/// Certificar a seção e setor efetivo até elapsed/total do quantum.
pub fn materia_prefixo(esc:EscalaAngular,k0:u64,k1:u64,e:Espessura,local:[i64;3],elapsed:u128,total:u128,bits:u32)->Result<MateriaArco,ErroArcoCert>{
    if total==0||elapsed>total{return Err(ErroArcoCert::Capacidade);}
    let a=esc.tangente(k0).map_err(|_|ErroArcoCert::Angulo)?;
    let b=esc.tangente(k1).map_err(|_|ErroArcoCert::Angulo)?;
    let arco=certificar_arco(esc,k0,k1,e,bits)?;
    if arco.raiz!=ValidadeRaio::Livre{return Ok(MateriaArco::Refinar);}
    let c0=I::ex(rat(a.longitudinal,a.den));let s0=I::ex(rat(a.lateral,a.den));
    let (u,v,w)=(I::ini(local[0]),I::ini(local[1]),I::ini(local[2]));
    let raio2=I::ex(Rational::from(rug::Integer::from(e.raio2_pm2())));
    let inicio=c0.mul(&u).soma(&s0.mul(&v));
    if inicio.hi<0{return Ok(MateriaArco::Fora);}
    if inicio.lo==0&&inicio.hi==0{
        // Disco inicial compartilhado: identidade exata, não uma
        // sobreposição volumétrica de dois trechos.
        let norma=u.quadrado().soma(&v.quadrado()).soma(&w.quadrado());
        return Ok(if norma.hi<=raio2.lo{MateriaArco::Dentro}else{MateriaArco::Fora});
    }
    if elapsed==0{return Ok(MateriaArco::Fora);}
    if inicio.lo<0{return Ok(MateriaArco::Refinar);}
    let r=I::limites(arco.raio);let sg=I::ini(if k1>k0{1}else{-1});
    let (ce,se)=if elapsed==total{(I::ex(rat(b.longitudinal,b.den)),I::ex(rat(b.lateral,b.den)))}
    else{
        let ang=I::limites(arco.delta_theta).mul(&I::ex(rat(elapsed,total)));
        let (sen,cos)=trig_prefixo(&ang,bits)?;
        (c0.mul(&cos).sub(&sg.mul(&s0).mul(&sen)),s0.mul(&cos).soma(&sg.mul(&c0).mul(&sen)))
    };
    // Plano terminal: produto da tangente final pela diferença
    // voxel - centro analítico do disco final. O setor não inclui
    // material ainda prospectivo além deste plano.
    let dx=sg.mul(&r).mul(&se.sub(&s0));
    let dy=sg.mul(&r).mul(&c0.sub(&ce));
    let fim=ce.mul(&u.sub(&dx)).soma(&se.mul(&v.sub(&dy)));
    if fim.lo>0{return Ok(MateriaArco::Fora);}
    if fim.hi>0{return Ok(MateriaArco::Refinar);}
    // Coordenadas radiais relativas ao centro analítico do arco.
    let x=u.soma(&sg.mul(&r).mul(&s0));let y=v.sub(&sg.mul(&r).mul(&c0));
    let s=x.quadrado().soma(&y.quadrado());let r2=r.quadrado();
    let l=s.soma(&r2).soma(&w.quadrado()).sub(&raio2);
    if l.hi<=0{return Ok(MateriaArco::Dentro);}
    if l.lo<0{return Ok(MateriaArco::Refinar);}
    let a=l.quadrado().sub(&I::ini(4).mul(&r2).mul(&s));
    if a.hi<=0{Ok(MateriaArco::Dentro)}else if a.lo>0{Ok(MateriaArco::Fora)}else{Ok(MateriaArco::Refinar)}
}
/// Primeiro quantum não anterior à inclusão material, por
/// prefixos aninhados do mesmo arco físico; não força decisão
/// numa fronteira intervalar. Referência, não agenda real.
pub fn primeiro_quantum_material(esc:EscalaAngular,k0:u64,k1:u64,e:Espessura,p:[i64;3],total:u128,bits:u32)->Result<Option<u128>,ErroArcoCert>{
    let class=|t|materia_prefixo(esc,k0,k1,e,p,t,total,bits);
    match class(total)?{MateriaArco::Fora=>return Ok(None),MateriaArco::Refinar=>return Err(ErroArcoCert::Precisao),_=>{}}
    let(mut lo,mut hi)=(0,total);
    while lo<hi{let t=lo+(hi-lo)/2;match class(t)?{
        MateriaArco::Dentro=>hi=t,MateriaArco::Fora=>lo=t+1,MateriaArco::Refinar=>return Err(ErroArcoCert::Precisao)
    }}
    Ok(Some(lo))
}
/// S342: expressão angular exata numa base fixa, como combinação
/// convexa de ângulos da escala. Um corte preserva sua fração
/// racional de arco; cortes sucessivos não arredondam k e não
/// acumulam ângulos em float. Pesos canônicos tornam explícita
/// a igualdade estrutural entre expressões.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct AnguloAnalitico{pesos:std::collections::BTreeMap<u64,Rational>}
impl AnguloAnalitico{
    pub(super) fn pesos_checkpoint(&self)->&std::collections::BTreeMap<u64,Rational>{&self.pesos}
    pub(super) fn de_pesos_checkpoint(pesos:std::collections::BTreeMap<u64,Rational>,esc:EscalaAngular)->Option<Self>{
        if pesos.is_empty()||pesos.iter().any(|(&k,v)|k>esc.max()||*v<=0)||pesos.values().fold(Rational::from(0),|a,b|a+b)!=1{return None;}Some(Self{pesos})
    }
    pub fn grade(k:u64)->Self{Self{pesos:std::collections::BTreeMap::from([(k,Rational::from(1))])}}
    pub fn interpolar(&self,b:&Self,elapsed:u128,total:u128)->Result<Self,ErroArcoCert>{
        if total==0||elapsed>total{return Err(ErroArcoCert::Capacidade);}
        let f=rat(elapsed,total);let a=Rational::from(1)-&f;
        let mut pesos=std::collections::BTreeMap::<u64,Rational>::new();
        for (&k,p) in &self.pesos{*pesos.entry(k).or_default()+=Rational::from(p*&a);}
        for (&k,p) in &b.pesos{*pesos.entry(k).or_default()+=Rational::from(p*&f);}
        pesos.retain(|_,p|*p!=0);Ok(Self{pesos})
    }
    pub(super) fn grau_exato(&self)->Option<u64>{
        if self.pesos.len()!=1{return None;}let (&k,p)=self.pesos.first_key_value()?;(*p==1).then_some(k)
    }
    fn theta(&self,esc:EscalaAngular,bits:u32)->Result<I,ErroArcoCert>{
        if bits<32{return Err(ErroArcoCert::Precisao);}
        let mut v=I::ini(0);
        for (&k,p) in &self.pesos{
            if k>esc.max()||*p<0{return Err(ErroArcoCert::Angulo);}
            if k==0{continue;}
            let x=rat(u128::from(k),u128::from(esc.max()));
            let mut lo=Float::with_val_round(bits,&x,Round::Down).0;lo.atan_round(Round::Down);
            let mut hi=Float::with_val_round(bits,&x,Round::Up).0;hi.atan_round(Round::Up);
            let a=I::limites((lo.to_rational().ok_or(ErroArcoCert::Precisao)?*2,hi.to_rational().ok_or(ErroArcoCert::Precisao)?*2));
            v=v.soma(&a.mul(&I::ex(p.clone())));
        }
        Ok(v)
    }
    /// Produto de tangentes no MESMO quadro. Positividade
    /// certificada só dá condição suficiente, nunca colisão.
    pub(super) fn produto_positivo(&self,b:&Self,esc:EscalaAngular,bits:u32)->Result<bool,ErroArcoCert>{
        let(s,c)=self.trig(esc,bits)?;let(t,d)=b.trig(esc,bits)?;
        Ok(s.mul(&t).soma(&c.mul(&d)).lo>0)
    }
    fn trig(&self,esc:EscalaAngular,bits:u32)->Result<(I,I),ErroArcoCert>{
        // Preservar os extremos racionais exatos já conhecidos.
        if self.pesos.len()==1{
            let (&k,p)=self.pesos.first_key_value().ok_or(ErroArcoCert::Angulo)?;
            if *p!=1{return Err(ErroArcoCert::Angulo);}
            let t=esc.tangente(k).map_err(|_|ErroArcoCert::Angulo)?;
            return Ok((I::ex(rat(t.lateral,t.den)),I::ex(rat(t.longitudinal,t.den))));
        }
        trig_prefixo(&self.theta(esc,bits)?,bits)
    }
    fn delta(&self,b:&Self,esc:EscalaAngular,bits:u32)->Result<I,ErroArcoCert>{
        // Subtrair pesos antes de avaliar os intervalos evita
        // dependência artificial do mesmo ângulo simbólico.
        let mut p=b.pesos.clone();
        for (&k,x) in &self.pesos{*p.entry(k).or_default()-=x;}
        let mut d=I::ini(0);
        for (k,x) in p{if x!=0{d=d.soma(&Self::grade(k).theta(esc,bits)?.mul(&I::ex(x)));}}
        Ok(d)
    }
}
/// S303: cache de geometria intervalar de um prefixo e classificação
/// de CAIXAS de centros. Se uma caixa cruza fronteira, subdividir.
/// ApenasNovo exclui o disco inicial da NOVA matéria, sem abrir
/// semi-espaço físico: disco compartilhado permanece ocupado.
pub struct ArcoMaterialCert{c0:I,s0:I,ce:I,se:I,sg:I,r:I,raio2:I,dx:I,dy:I,vazio:bool}
impl ArcoMaterialCert{
    pub fn novo(esc:EscalaAngular,k0:u64,k1:u64,e:Espessura,elapsed:u128,total:u128,bits:u32)->Result<Self,ErroArcoCert>{
        if total==0||elapsed>total{return Err(ErroArcoCert::Capacidade);}
        let a=esc.tangente(k0).map_err(|_|ErroArcoCert::Angulo)?;let b=esc.tangente(k1).map_err(|_|ErroArcoCert::Angulo)?;
        let arco=certificar_arco(esc,k0,k1,e,bits)?;
        if arco.raiz!=ValidadeRaio::Livre{return Err(ErroArcoCert::Angulo);}
        let c0=I::ex(rat(a.longitudinal,a.den));let s0=I::ex(rat(a.lateral,a.den));
        let sg=I::ini(if k1>k0{1}else{-1});let r=I::limites(arco.raio);
        let (ce,se)=if elapsed==0{(c0.clone(),s0.clone())}
        else if elapsed==total{(I::ex(rat(b.longitudinal,b.den)),I::ex(rat(b.lateral,b.den)))}
        else{let ang=I::limites(arco.delta_theta).mul(&I::ex(rat(elapsed,total)));let (sen,cos)=trig_prefixo(&ang,bits)?;
            (c0.mul(&cos).sub(&sg.mul(&s0).mul(&sen)),s0.mul(&cos).soma(&sg.mul(&c0).mul(&sen)))};
        let dx=sg.mul(&r).mul(&se.sub(&s0));let dy=sg.mul(&r).mul(&c0.sub(&ce));
        Ok(Self{c0,s0,ce,se,sg,r,raio2:I::ex(Rational::from(rug::Integer::from(e.raio2_pm2()))),dx,dy,vazio:elapsed==0})
    }
    /// S342: arco de comprimento racional correspondente a
    /// total fs, em regime basal. O raio mantém R=L/|Δθ| e
    /// R>raio da seção. Não usar se giro zero (reta distinta)
    /// nem se o sinal de giro/raio exige refinamento.
    pub fn novo_angular(esc:EscalaAngular,a:&AnguloAnalitico,b:&AnguloAnalitico,e:Espessura,elapsed:u128,total:u128,bits:u32)->Result<Self,ErroArcoCert>{
        use super::upro_crescimento_tempo::FS_PM_BASAL;
        if total==0||elapsed>total{return Err(ErroArcoCert::Capacidade);}
        if a==b{return Err(ErroArcoCert::Angulo);}
        let delta=a.delta(b,esc,bits)?;
        let (sg,d)=if delta.lo>0{(I::ini(1),delta)}
            else if delta.hi<0{(I::ini(-1),I::limites((-delta.hi,-delta.lo)))}
            else{return Err(ErroArcoCert::Precisao);};
        let l=rat(total,FS_PM_BASAL);
        let r=I::limites((Rational::from(&l/&d.hi),Rational::from(&l/&d.lo)));
        let raio2=I::ex(Rational::from(Integer::from(e.raio2_pm2())));
        let r2=r.quadrado();
        if r2.hi<=raio2.lo{return Err(ErroArcoCert::Angulo);}
        if r2.lo<=raio2.hi{return Err(ErroArcoCert::Precisao);}
        let(s0,c0)=a.trig(esc,bits)?;
        let fim=a.interpolar(b,elapsed,total)?;
        let(se,ce)=fim.trig(esc,bits)?;
        let dx=sg.mul(&r).mul(&se.sub(&s0));let dy=sg.mul(&r).mul(&c0.sub(&ce));
        Ok(Self{c0,s0,ce,se,sg,r,raio2,dx,dy,vazio:elapsed==0})
    }
    /// S341: posição e tangente do MESMO disco terminal
    /// analítico, não estimativa independente ou centro arredondado.
    pub(super) fn pose_local(&self)->[(Rational,Rational);4]{
        [&self.dx,&self.dy,&self.ce,&self.se].map(|x|(x.lo.clone(),x.hi.clone()))
    }
    pub(super) fn raio2_terminal(&self)->Result<u128,ErroArcoCert>{self.raio2.hi.clone().ceil().numer().to_u128().ok_or(ErroArcoCert::Capacidade)}
    /// Envolvente justa pelo maior componente do raio da seção
    /// normal durante a curva. Centro da seção percorre <=1 pm
    /// monotonicamente nos eixos preferência/lateral. Limites de
    /// centros de voxel arredondados PARA DENTRO do intervalo já
    /// provado (ceil do mínimo, floor do máximo). Nenhum voxel
    /// fora desta caixa pode pertencer ao tubo.
    pub fn envolvente_local(&self,e:Espessura,apenas_novo:bool)->Result<([i64;3],[i64;3]),ErroArcoCert>{
        let r=crate::medidas::raiz_inteira_teto(e.raio2_pm2());let R=Rational::from(Integer::from(r));
        if self.vazio&&apenas_novo{return Ok(([1,0,0],[0,0,0]));}
        let max_s=self.s0.hi.clone().max(self.se.hi.clone());
        let max_c=self.c0.hi.clone().max(self.ce.hi.clone());
        let x=Rational::from(&R*&max_s);let y=Rational::from(&R*&max_c);
        let mut lo=[-x.clone(),-y.clone(),-R.clone()];
        if self.s0.lo==0&&self.s0.hi==0&&self.c0.lo==1&&self.c0.hi==1{
            lo[0]=Rational::from(if apenas_novo{1}else{0});
        }
        let hi=[x+self.dx.hi.clone(),y+self.dy.hi.clone(),R];
        let(mut a,mut b)=([0;3],[0;3]);
        for i in 0..3{
            a[i]=lo[i].clone().ceil().numer().to_i64().ok_or(ErroArcoCert::Capacidade)?;
            b[i]=hi[i].clone().floor().numer().to_i64().ok_or(ErroArcoCert::Capacidade)?;
        }
        Ok((a,b))
    }
    /// Limites contínuos antes da projeção mundial; só arredondar após a rotação.
    pub fn envolvente_continua(&self,e:Espessura,apenas_novo:bool)->Result<([Rational;3],[Rational;3]),ErroArcoCert>{
        let r=crate::medidas::raiz_inteira_teto(e.raio2_pm2());let R=Rational::from(Integer::from(r));
        if self.vazio&&apenas_novo{return Ok(([1,0,0].map(Rational::from),[0,0,0].map(Rational::from)));}
        let max_s=self.s0.hi.clone().max(self.se.hi.clone());
        let max_c=self.c0.hi.clone().max(self.ce.hi.clone());
        let x=Rational::from(&R*&max_s);let y=Rational::from(&R*&max_c);
        let mut lo=[-x.clone(),-y.clone(),-R.clone()];
        if self.s0.lo==0&&self.s0.hi==0&&self.c0.lo==1&&self.c0.hi==1{
            lo[0]=Rational::from(0);
        }
        let hi=[x+self.dx.hi.clone(),y+self.dy.hi.clone(),R];
        Ok((lo,hi))
    }
    pub fn face_terminal_local(&self,a:([Rational;3],[Rational;3]),b:([Rational;3],[Rational;3]))->MateriaArco{
        let conv=|(l,h):([Rational;3],[Rational;3])|std::array::from_fn(|i|I::limites((l[i].clone(),h[i].clone())));
        cruzamento_disco(conv(a),conv(b),&self.ce,&self.se,&self.dx,&self.dy,&self.raio2)
    }
    pub fn caixa_local(&self,lo:[i64;3],hi:[i64;3],apenas_novo:bool)->Result<MateriaArco,ErroArcoCert>{
        if (0..3).any(|i|lo[i]>hi[i]){return Err(ErroArcoCert::Capacidade);}
        self.caixa_racional(lo.map(Rational::from),hi.map(Rational::from),apenas_novo)
    }
    /// Coordenadas locais exatas ou limites conservadores após
    /// projeção de uma caixa 3D em plano oblíquo. Sem arredondar voxel.
    pub fn caixa_racional(&self,lo:[Rational;3],hi:[Rational;3],apenas_novo:bool)->Result<MateriaArco,ErroArcoCert>{
        if (0..3).any(|i|lo[i]>hi[i]){return Err(ErroArcoCert::Capacidade);}
        let u=I::limites((lo[0].clone(),hi[0].clone()));let v=I::limites((lo[1].clone(),hi[1].clone()));let w=I::limites((lo[2].clone(),hi[2].clone()));
        let inicio=self.c0.mul(&u).soma(&self.s0.mul(&v));
        if inicio.hi<0||apenas_novo&&inicio.hi<=0{return Ok(MateriaArco::Fora);}
        if inicio.lo==0&&inicio.hi==0{
            if apenas_novo{return Ok(MateriaArco::Fora);}
            let norma=u.quadrado().soma(&v.quadrado()).soma(&w.quadrado());
            return Ok(if norma.hi<=self.raio2.lo{MateriaArco::Dentro}else if norma.lo>self.raio2.hi{MateriaArco::Fora}else{MateriaArco::Refinar});
        }
        if self.vazio{return Ok(if inicio.lo>0||apenas_novo{MateriaArco::Fora}else{MateriaArco::Refinar});}
        let fim=self.ce.mul(&u.sub(&self.dx)).soma(&self.se.mul(&v.sub(&self.dy)));
        if fim.lo>0{return Ok(MateriaArco::Fora);}
        let x=u.soma(&self.sg.mul(&self.r).mul(&self.s0));let y=v.sub(&self.sg.mul(&self.r).mul(&self.c0));
        let s=x.quadrado().soma(&y.quadrado());let r2=self.r.quadrado();
        let l=s.soma(&r2).soma(&w.quadrado()).sub(&self.raio2);
        let dentro=if l.hi<=0{true}else{
            let a=l.quadrado().sub(&I::ini(4).mul(&r2).mul(&s));
            if l.lo>=0&&a.lo>0{return Ok(MateriaArco::Fora);}
            a.hi<=0
        };
        let inicio_certo=if apenas_novo{inicio.lo>0}else{inicio.lo>=0};
        if dentro&&inicio_certo&&fim.hi<=0{Ok(MateriaArco::Dentro)}else{Ok(MateriaArco::Refinar)}
    }
}
/// S343: cilindro retilíneo em tangente simbólica (não precisa
/// fingir que a direção pertence à grade angular). Mesmas
/// inequações axial/radial e mesma seção física; intervalos só
/// dão certeza quando as desigualdades estão provadas.
pub struct RetaAngularCert{c:I,s:I,comprimento:Rational,dx:I,dy:I,raio2:I}
impl RetaAngularCert{
    fn novo(esc:EscalaAngular,a:&AnguloAnalitico,e:Espessura,elapsed:u128,total:u128,bits:u32)->Result<Self,ErroArcoCert>{
        use super::upro_crescimento_tempo::FS_PM_BASAL;
        if total==0||elapsed>total{return Err(ErroArcoCert::Capacidade);}
        let(s,c)=a.trig(esc,bits)?;let comprimento=rat(elapsed,FS_PM_BASAL);
        let l=I::ex(comprimento.clone());let dx=c.mul(&l);let dy=s.mul(&l);
        Ok(Self{c,s,comprimento,dx,dy,raio2:I::ex(Rational::from(Integer::from(e.raio2_pm2())))})
    }
    fn pose_local(&self)->[(Rational,Rational);4]{[&self.dx,&self.dy,&self.c,&self.s].map(|x|(x.lo.clone(),x.hi.clone()))}
    fn envolvente_continua(&self,e:Espessura,apenas_novo:bool)->([Rational;3],[Rational;3]){
        if self.comprimento==0&&apenas_novo{return ([1,0,0].map(Rational::from),[0,0,0].map(Rational::from));}
        let r=Rational::from(Integer::from(crate::medidas::raiz_inteira_teto(e.raio2_pm2())));
        let x=Rational::from(&r*&self.s.hi);let y=Rational::from(&r*&self.c.hi);
        ([-x.clone(),-y.clone(),-r.clone()],[x+self.dx.hi.clone(),y+self.dy.hi.clone(),r])
    }
    fn caixa_racional(&self,lo:[Rational;3],hi:[Rational;3],apenas_novo:bool)->Result<MateriaArco,ErroArcoCert>{
        if (0..3).any(|i|lo[i]>hi[i]){return Err(ErroArcoCert::Capacidade);}
        let a=std::array::from_fn::<_,3,_>(|i|I::limites((lo[i].clone(),hi[i].clone())));
        let axial=self.c.mul(&a[0]).soma(&self.s.mul(&a[1]));
        if axial.hi<0||apenas_novo&&axial.hi<=0||axial.lo>self.comprimento{return Ok(MateriaArco::Fora);}
        let radial=I::ini(0).sub(&self.s).mul(&a[0]).soma(&self.c.mul(&a[1])).quadrado().soma(&a[2].quadrado());
        if radial.lo>self.raio2.hi{return Ok(MateriaArco::Fora);}
        if (if apenas_novo{axial.lo>0}else{axial.lo>=0})&&axial.hi<=self.comprimento&&radial.hi<=self.raio2.lo{Ok(MateriaArco::Dentro)}else{Ok(MateriaArco::Refinar)}
    }
    fn face_terminal_local(&self,a:([Rational;3],[Rational;3]),b:([Rational;3],[Rational;3]))->MateriaArco{
        let conv=|(l,h):([Rational;3],[Rational;3])|std::array::from_fn(|i|I::limites((l[i].clone(),h[i].clone())));
        cruzamento_disco(conv(a),conv(b),&self.c,&self.s,&self.dx,&self.dy,&self.raio2)
    }
}
/// Representação geométrica comum para passo de comprimento
/// racional, com início/fim em expressão angular exata.
pub enum MaterialAngularCert{Arco(ArcoMaterialCert),Reta(RetaAngularCert)}
impl MaterialAngularCert{
    pub fn novo(esc:EscalaAngular,a:&AnguloAnalitico,b:&AnguloAnalitico,e:Espessura,elapsed:u128,total:u128,bits:u32)->Result<Self,ErroArcoCert>{
        if a==b{Ok(Self::Reta(RetaAngularCert::novo(esc,a,e,elapsed,total,bits)?))}
        else{Ok(Self::Arco(ArcoMaterialCert::novo_angular(esc,a,b,e,elapsed,total,bits)?))}
    }
    pub(super) fn pose_local(&self)->[(Rational,Rational);4]{match self{Self::Arco(a)=>a.pose_local(),Self::Reta(a)=>a.pose_local()}}
    pub(super) fn raio2_terminal(&self)->Result<u128,ErroArcoCert>{match self{Self::Arco(a)=>a.raio2_terminal(),Self::Reta(a)=>a.raio2.hi.clone().ceil().numer().to_u128().ok_or(ErroArcoCert::Capacidade)}}
    pub fn envolvente_continua(&self,e:Espessura,apenas_novo:bool)->Result<([Rational;3],[Rational;3]),ErroArcoCert>{
        match self{Self::Arco(a)=>a.envolvente_continua(e,apenas_novo),Self::Reta(a)=>Ok(a.envolvente_continua(e,apenas_novo))}
    }
    pub fn caixa_racional(&self,l:[Rational;3],h:[Rational;3],apenas_novo:bool)->Result<MateriaArco,ErroArcoCert>{
        match self{Self::Arco(a)=>a.caixa_racional(l,h,apenas_novo),Self::Reta(a)=>a.caixa_racional(l,h,apenas_novo)}
    }
    pub fn face_terminal_local(&self,a:([Rational;3],[Rational;3]),b:([Rational;3],[Rational;3]))->MateriaArco{
        match self{Self::Arco(x)=>x.face_terminal_local(a,b),Self::Reta(x)=>x.face_terminal_local(a,b)}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s342_arco_continua_angulo_fracionario_sem_arredondar(){
        use super::super::upro_crescimento_tempo::FS_PM_BASAL;
        use MateriaArco::*;
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let total=FS_PM_BASAL;
        let a=AnguloAnalitico::grade(0);let b=AnguloAnalitico::grade(1);
        let m=a.interpolar(&b,total/2,total).unwrap();
        assert_eq!(m,a.interpolar(&b,1,2).unwrap());
        assert_ne!(m,a);assert_ne!(m,b);
        let q=m.interpolar(&b,1,2).unwrap();
        assert_eq!(q,a.interpolar(&b,3,4).unwrap());
        let d0=a.delta(&m,esc,192).unwrap();let d1=m.delta(&b,esc,192).unwrap();
        assert_eq!((d0.lo,d0.hi),(d1.lo,d1.hi));
        let old=ArcoMaterialCert::novo(esc,0,1,e,total,total,192).unwrap();
        let ini=ArcoMaterialCert::novo_angular(esc,&a,&m,e,total/2,total/2,192).unwrap();
        let seg=ArcoMaterialCert::novo_angular(esc,&m,&b,e,total/2,total/2,192).unwrap();
        let prefixo=ArcoMaterialCert::novo(esc,0,1,e,total/2,total,192).unwrap();
        for (x,y) in [(&ini.ce,&seg.c0),(&ini.se,&seg.s0)]{assert_eq!((&x.lo,&x.hi),(&y.lo,&y.hi));}
        for (x,y) in [(&ini.dx,&prefixo.dx),(&ini.dy,&prefixo.dy),(&ini.r,&seg.r),(&old.r,&seg.r)]{assert!(x.lo<=y.hi&&y.lo<=x.hi);}
        let x=ini.dx.soma(&seg.dx);let y=ini.dy.soma(&seg.dy);
        assert!(x.lo<=old.dx.hi&&old.dx.lo<=x.hi&&y.lo<=old.dy.hi&&old.dy.lo<=y.hi);
        let mut iguais=0;let mut refinar=0;
        for x in [-2,-1,0,1,2]{for y in [-400001,-400000,-100000,0,100000,400000,400001]{for z in [-1,0,1]{
            let p=[x,y,z];let a=old.caixa_local(p,p,true).unwrap();
            let c=ini.caixa_local(p,p,true).unwrap();
            let (lo,hi)=([Rational::from(x)-&ini.dx.hi,Rational::from(y)-&ini.dy.hi,Rational::from(z)],[Rational::from(x)-&ini.dx.lo,Rational::from(y)-&ini.dy.lo,Rational::from(z)]);
            let d=seg.caixa_racional(lo,hi,true).unwrap();
            let uniao=if c==Dentro||d==Dentro{Dentro}else if c==Fora&&d==Fora{Fora}else{Refinar};
            if a!=Refinar&&uniao!=Refinar{assert_eq!(a,uniao,"{p:?}");iguais+=1;}else{refinar+=1;}
        }}}
        assert!(iguais>50);assert!(seg.ce.lo<1);
        println!("S342 corte e continuação exatos da mesma curva: {} consultas materiais decisivas iguais, {} exigem refino; continuidade simbólica de tangentes, raio preservado",iguais,refinar);
        // Novo arco para retornar da metade ao grau zero, com a
        // mesma seção e comprimento de um pm completo.
        let retorno=ArcoMaterialCert::novo_angular(esc,&m,&a,e,total,total,192).unwrap();
        assert_eq!(retorno.c0.lo,ini.ce.lo);assert_eq!(retorno.s0.hi,ini.se.hi);
        assert_eq!(retorno.ce.lo,1);assert_eq!(retorno.se.hi,0);
    }
    #[test]
    fn s302_prefixos_material_primeiro_fs(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let total=super::super::upro_crescimento_tempo::FS_PM_BASAL;
        use MateriaArco::*;
        for p in [[0,0,0],[0,-400000,0],[0,400000,0],[0,400001,0],[-1,0,0]]{
            let a=materia_prefixo(esc,0,1,e,p,0,total,96).unwrap();
            let b=materia_prefixo(esc,0,1,e,p,total,total,192).unwrap();
            assert_eq!(a,b);assert_eq!(a,if p[0]==0&&p[1].abs()<=400000{Dentro}else{Fora});
        }
        let p=[1,-100000,0];
        assert_eq!(materia_prefixo(esc,0,1,e,p,total/2,total,96).unwrap(),Fora);
        assert_eq!(materia_prefixo(esc,0,1,e,p,total,total,96).unwrap(),Dentro);
        let a=primeiro_quantum_material(esc,0,1,e,p,total,96).unwrap().unwrap();let b=primeiro_quantum_material(esc,0,1,e,p,total,192).unwrap().unwrap();
        assert_eq!(a,b);assert!(a>0&&a<=total);
        assert_eq!(materia_prefixo(esc,0,1,e,p,a-1,total,192).unwrap(),Fora);
        assert_eq!(materia_prefixo(esc,0,1,e,p,a,total,192).unwrap(),Dentro);
        let mut ns=0;
        for x in [-1,0,1,2]{for y in [-400001,-400000,-100000,0,100000,400000,400001]{for z in [-1,0,1]{
            let p=[x,y,z];let mut anterior=Fora;
            for f in 0..=8{let t=total*f/8;let a=materia_prefixo(esc,0,1,e,p,t,total,96).unwrap();let b=materia_prefixo(esc,0,1,e,p,t,total,192).unwrap();
                if a!=Refinar{assert_eq!(a,b);}
                if anterior==Dentro{assert!(b!=Fora);}if b!=Refinar{anterior=b;}ns+=1;
            }
        }}}
        println!("S302 {} consultas de prefixos materiais aninhados; voxel {:?} nasce em {} fs, anterior fora e quantum dentro a 96/192 bits",ns,p,a);
    }
    #[test]
    fn s303_caixas_de_materia_curva_nao_concedem_colisao(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let total=super::super::upro_crescimento_tempo::FS_PM_BASAL;
        use MateriaArco::*;
        let(mut n,mut fora,mut dentro,mut inconc)=(0,0,0,0);
        for t in [0,total/2,total]{let a=ArcoMaterialCert::novo(esc,0,1,e,t,total,128).unwrap();
            for x in [-2,-1,0,1,2]{for y in [-400001,-400000,-100000,0,100000,400000,400001]{for z in [-1,0,1]{
                let l=[x,y,z];let h=[x+1,y+1,z+1];
                for apenas in [false,true]{
                    let cls=a.caixa_local(l,h,apenas).unwrap();
                    match cls{Dentro=>dentro+=1,Fora=>fora+=1,Refinar=>inconc+=1}
                    for i in l[0]..=h[0]{for j in l[1]..=h[1]{for k in l[2]..=h[2]{
                        let mut ex=materia_prefixo(esc,0,1,e,[i,j,k],t,total,192).unwrap();
                        if apenas&&i==0{ex=Fora;}
                        if cls!=Refinar&&ex!=Refinar{assert_eq!(cls,ex);}
                        let ponto=a.caixa_local([i,j,k],[i,j,k],apenas).unwrap();
                        if ponto!=Refinar&&ex!=Refinar{assert_eq!(ponto,ex);}
                        n+=1;
                    }}}
                }
            }}}
        }
        assert!(fora>0&&inconc>0);
        println!("S303 {} centros contra prova de caixas: {} fora, {} dentro, {} refinar; disco inicial não é nova matéria",n,fora,dentro,inconc);
    }
    #[test]
    fn s301_um_pm_e_raio_sem_inventar_posicao(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let d=esc.max();
        let mut n=0;let mut impedidos=0;
        for k in [0,1,2,100,d/100,d/4,d/2,d-100,d-2,d-1]{
            for passo in [1,2,3,17]{
                if k+passo>d{continue;}
                for (a,b) in [(k,k+passo),(k+passo,k)]{
                    let x=certificar_arco(esc,a,b,e,96).unwrap();let y=certificar_arco(esc,a,b,e,192).unwrap();
                    assert_eq!(x.raiz,y.raiz);
                    for (a,b) in [(&x.delta_theta,&y.delta_theta),(&x.raio,&y.raio),(&x.longitudinal,&y.longitudinal),(&x.lateral,&y.lateral)]{
                        assert!(a.0<=b.0&&a.1>=b.1);
                    }
                    let rev=certificar_arco(esc,b,a,e,192).unwrap();assert_eq!(y,rev);
                    assert!(y.longitudinal.0>=0&&y.lateral.0>=0);
                    // Chord <= 1 pm, arc is exact 1 pm by definition.
                    assert!(Rational::from(&y.longitudinal.1*&y.longitudinal.1)+Rational::from(&y.lateral.1*&y.lateral.1)<=1);
                    if passo==1{assert_eq!(y.raiz,ValidadeRaio::Livre);}
                    if y.raiz==ValidadeRaio::Impedida{impedidos+=1;}
                    n+=1;
                }
            }
        }
        assert!(impedidos>0);let a=certificar_arco(esc,0,1,e,192).unwrap();
        assert!(a.longitudinal.0>0&&a.longitudinal.1<1&&a.lateral.0>0&&a.lateral.1<1);
        println!("S301 {} arcos de comprimento 1pm certificados 96/192 bits; {} ângulos fisicamente impedidos pelo raio do corpo; retorno angular conserva deslocamento positivo",n,impedidos);
    }
}
