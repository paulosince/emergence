//! Réguas e relógios: conversões inteiras exatas e leituras com resto explícito.
//! Uma unidade de escala não altera o voxel ou o tick fundamentais.
use crate::tempo::Duracao;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnidadeEspacial {
    Picometro,
    Nanometro,
    Micrometro,
    Milimetro,
    Centimetro,
    Metro,
    Quilometro,
}

impl UnidadeEspacial {
    pub const fn picometros(self) -> i128 {
        match self {
            Self::Picometro => 1,
            Self::Nanometro => 1_000,
            Self::Micrometro => 1_000_000,
            Self::Milimetro => 1_000_000_000,
            Self::Centimetro => 10_000_000_000,
            Self::Metro => 1_000_000_000_000,
            Self::Quilometro => 1_000_000_000_000_000,
        }
    }
}

/// Medida espacial assinada em picômetros; comprimento negativo pode representar
/// coordenada ou deslocamento. Não é uma posição tridimensional por si só.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Comprimento(i128);

impl Comprimento {
    /// Falha explicitamente se a conversão exceder a capacidade.
    pub fn de_unidades(valor: i128, unidade: UnidadeEspacial) -> Option<Self> {
        valor.checked_mul(unidade.picometros()).map(Self)
    }

    pub const fn picometros(self) -> i128 { self.0 }

    /// Retorna unidades inteiras e resto assinado em picômetros.
    /// valor_original = unidades * fator + resto; divisão truncada em direção a zero.
    pub fn em_unidades(self, unidade: UnidadeEspacial) -> (i128, i128) {
        let fator = unidade.picometros();
        (self.0 / fator, self.0 % fator)
    }

    /// Índice de voxel para a representação atual; None se não couber em i64.
    /// O alcance global definitivo segue em aberto.
    pub fn indice_voxel(self) -> Option<i64> { i64::try_from(self.0).ok() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnidadeTemporal {
    Femtossegundo,
    Picossegundo,
    Nanossegundo,
    Microssegundo,
    Milissegundo,
    Segundo,
    Minuto,
    Hora,
}

impl UnidadeTemporal {
    pub const fn femtossegundos(self) -> u128 {
        match self {
            Self::Femtossegundo => 1,
            Self::Picossegundo => 1_000,
            Self::Nanossegundo => 1_000_000,
            Self::Microssegundo => 1_000_000_000,
            Self::Milissegundo => 1_000_000_000_000,
            Self::Segundo => 1_000_000_000_000_000,
            Self::Minuto => 60_000_000_000_000_000,
            Self::Hora => 3_600_000_000_000_000_000,
        }
    }
}

impl Duracao {
    pub fn de_unidades(valor: u128, unidade: UnidadeTemporal) -> Option<Self> {
        valor.checked_mul(unidade.femtossegundos()).map(Self::de_femtossegundos)
    }

    /// Retorna unidades inteiras e resto em femtossegundos, sem arredondar.
    pub fn em_unidades(self, unidade: UnidadeTemporal) -> (u128, u128) {
        let fator = unidade.femtossegundos();
        (self.femtossegundos() / fator, self.femtossegundos() % fator)
    }
}


/// S110: régua de distância entre dois índices de voxel. A métrica
/// é uma propriedade explicitamente solicitada, não uma regra de caminho.
/// Distância geométrica ao quadrado e distância ortogonal são distintas.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DistanciaEntreVoxels {
    quadrado_pm2:u128,
    ortogonal_pm:u128,
}
/// Raiz inteira inferior (nenhum float, nenhuma aproximação para disparo).
pub(crate) fn raiz_inteira(x:u128)->u128{
    let(mut lo,mut hi)=(0u128,1u128<<64);
    while hi-lo>1{let m=lo+(hi-lo)/2;if m<=x/m{lo=m;}else{hi=m;}}
    lo
}
pub(crate) fn raiz_inteira_teto(x:u128)->u128{
    let r=raiz_inteira(x);
    r+u128::from(r*r!=x)
}

/// Régua refinada por resto inteiro. Retorna [floor,ceil] de raiz(x)*2^b
/// sem construir x*2^(2b). Falha de capacidade não vira medida.
pub(crate) fn raiz_limites_escalada(x:u128,bits:u32)->Option<(u128,u128)>{
    let mut r=raiz_inteira(x);let mut rem=x-r*r;
    for _ in 0..bits{
        rem=rem.checked_mul(4)?;r=r.checked_mul(2)?;
        let candidato=r.checked_mul(2)?.checked_add(1)?;
        if rem>=candidato{r=r.checked_add(1)?;rem-=candidato;}
    }
    let hi=r.checked_add(u128::from(rem>0))?;
    Some((r,hi))
}

impl DistanciaEntreVoxels{
    pub fn medir(a:crate::Voxel,b:crate::Voxel)->Option<Self>{
        let d=[i128::from(a.x)-i128::from(b.x),i128::from(a.y)-i128::from(b.y),i128::from(a.z)-i128::from(b.z)].map(|v|v.unsigned_abs());
        let mut q=0u128;let mut m=0u128;
        for v in d{q=q.checked_add(v.checked_mul(v)?)?;m=m.checked_add(v)?;}
        Some(Self{quadrado_pm2:q,ortogonal_pm:m})
    }
    pub const fn quadrado_pm2(self)->u128{self.quadrado_pm2}
    pub const fn ortogonal_pm(self)->u128{self.ortogonal_pm}
    /// Preservar o quadrado como medida exata; devolver limites em pm
    /// para consumidores que precisem de uma leitura inteira.
    pub fn limites_euclidianos_pm(self)->(u128,u128){
        (raiz_inteira(self.quadrado_pm2),raiz_inteira_teto(self.quadrado_pm2))
    }
}


/// S231: ponto inteiro mais próximo de alvo em uma caixa e plano
/// primitivo n·x=rhs, com coeficientes -1,0,1. Minimiza distância²
/// exatamente por projeção separável: troca de sinal, saturação
/// comum e acréscimos residuais de custo marginal igual.
/// Domínio local de coordenadas cabe folgadamente em i128.
pub(crate) fn proximo_plano_primitivo(n:[i8;3],l:[i128;3],h:[i128;3],alvo:[i128;3],rhs:i128)->Option<[i128;3]>{
    let mut v=[0i128;3];let mut a=[0;3];let mut b=[0;3];let mut t=[0;3];let mut ids=[0usize;3];let mut nids=0;
    for i in 0..3{
        if l[i]>h[i]||!(-1..=1).contains(&n[i]){return None;}
        if n[i]==0{v[i]=alvo[i].clamp(l[i],h[i]);continue;}
        let s=i128::from(n[i]);a[i]=(s*l[i]).min(s*h[i]);b[i]=(s*l[i]).max(s*h[i]);t[i]=s*alvo[i];
        ids[nids]=i;nids+=1;
    }
    let ids=&ids[..nids];
    if ids.is_empty()||ids.iter().map(|&i|a[i]).sum::<i128>()>rhs||ids.iter().map(|&i|b[i]).sum::<i128>()<rhs{return None;}
    let soma=|d:i128|ids.iter().map(|&i|(t[i]+d).clamp(a[i],b[i])).sum::<i128>();
    let(mut lo,mut hi)=(ids.iter().map(|&i|a[i]-t[i]).min()?,ids.iter().map(|&i|b[i]-t[i]).max()?);
    while lo<hi{let mid=lo+(hi-lo)/2+(hi-lo)%2;if soma(mid)<=rhs{lo=mid;}else{hi=mid-1;}}
    let mut resto=rhs-soma(lo);
    for &i in ids{
        let z=(t[i]+lo).clamp(a[i],b[i]);let prox=(t[i]+lo+1).clamp(a[i],b[i]);
        let k=if resto>0&&prox>z{resto-=1;z+1}else{z};v[i]=k*i128::from(n[i]);
    }
    (resto==0).then_some(v)
}

#[cfg(test)]
mod distancia_testes{
    use super::*;
    use crate::Voxel;
    #[test]
    fn regua_distingue_metricas_e_capacidade(){
        let a=Voxel::novo(0,0,0);
        let b=Voxel::novo(21_000_000,21_000_000,21_000_000);
        let d=DistanciaEntreVoxels::medir(a,b).unwrap();
        assert_eq!(d.quadrado_pm2(),1_323_000_000_000_000);
        assert_eq!(d.ortogonal_pm(),63_000_000);
        assert_eq!(d.limites_euclidianos_pm(),(36_373_066,36_373_067));
        assert_eq!(DistanciaEntreVoxels::medir(a,b),DistanciaEntreVoxels::medir(b,a));
        let x=Voxel::novo(i64::MIN,i64::MIN,i64::MIN);
        let y=Voxel::novo(i64::MAX,i64::MAX,i64::MAX);
        assert_eq!(DistanciaEntreVoxels::medir(x,y),None);
        assert_eq!(raiz_inteira_teto(u128::MAX),1u128<<64);
    }
}
