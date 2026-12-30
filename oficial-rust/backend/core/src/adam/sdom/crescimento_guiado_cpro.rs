//! S153: relógio do crescimento guiado DENTRO da Cpro. 0,037 m/s,
//! aprovado por Paulo em 30/12 13h06. A condução continua 0,37 m/s.
//! Caminho candidato explícito; não cria matéria automaticamente. O
//! prefixo temporal pode ser consultado por voxel sem instalar o resto
//! do trajeto. A certificação de volume livre é responsabilidade separada.
use crate::{Instante,Duracao,Voxel,medidas::raiz_limites_escalada,espaco::influencia::VelocidadeLimite as V};
use super::{upro_geometria::{RamoGeometricoCandidato,ErroUproGeom},upro_tempo::{atraso_por_quadrados,ErroTempoUpro,AtrasoCertificado}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroGuiado{Tempo(ErroTempoUpro),Geometria(ErroUproGeom),Capacidade,AntesNascimento,TrajetoInvalido,Indeterminado}
pub struct CrescimentoGuiadoCandidato{
    ramo:RamoGeometricoCandidato,nascimento:Instante,chegada:Instante,vertices:Vec<Instante>,conducao_total:AtrasoCertificado,
}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->Result<i128,ErroGuiado>{a.into_iter().zip(b).try_fold(0i128,|s,(x,y)|x.checked_mul(y).and_then(|v|s.checked_add(v)).ok_or(ErroGuiado::Capacidade))}
fn ceil_div(n:u128,d:u128)->Option<u128>{
    if d==0{return None;}(n/d).checked_add(u128::from(n%d!=0))
}
/// Tempo de ocupação de um centro na direção axial do trecho.
/// Coordenada axial h/sqrt(nn); somar a extensão real dos trechos
/// anteriores ANTES do teto temporal. Refinar limites, não arredondar
/// distância ao pm para decidir a ocupação.
pub(crate) fn tempo_prefixo(qs:&[u128],h:u128,nn:u128)->Result<Duracao,ErroGuiado>{
    if h>nn||nn==0{return Err(ErroGuiado::TrajetoInvalido);}
    let(num,den)=V::CRESCIMENTO_GUIADO_CPRO.razao_pm_fs();
    for b in [0,8,16,24,32,40,48,56,64]{
        let tentativa=(||->Option<(u128,u128)>{
            let scale=1u128.checked_shl(b)?;
            let mut lo=0u128;let mut hi=0u128;
            for &q in qs{let(a,z)=raiz_limites_escalada(q,b)?;lo=lo.checked_add(a)?;hi=hi.checked_add(z)?;}
            let(a,z)=raiz_limites_escalada(nn,b)?;
            if h==nn{lo=lo.checked_add(a)?;hi=hi.checked_add(z)?;}
            else if h>0{
                // h/raiz(nn) em pm, limites em pm*scale. Se o
                // intermediário extrapolar capacidade, não aceitar.
                let n=h.checked_mul(scale)?.checked_mul(scale)?;
                lo=lo.checked_add(n/z)?;hi=hi.checked_add(ceil_div(n,a)?)?;
            }
            let div=u128::from(num).checked_mul(scale)?;
            Some((ceil_div(lo.checked_mul(u128::from(den))?,div)?,ceil_div(hi.checked_mul(u128::from(den))?,div)?))
        })();
        if let Some((a,b))=tentativa{if a==b{return Ok(Duracao::de_femtossegundos(a));}}
    }
    Err(ErroGuiado::Indeterminado)
}
impl CrescimentoGuiadoCandidato{
    /// Só recebe uma trajetória proposta já identificada na Cpro.
    /// Verificar raiz e saída na criação do plano; não a usar no Sdom
    /// como matéria antes de obter a prova de não colisão.
    pub fn novo(ramo:RamoGeometricoCandidato,nascimento:Instante)->Result<Self,ErroGuiado>{
        let mut qs=Vec::new();let mut vertices=vec![nascimento];
        for t in ramo.trechos(){
            qs.push(t.distancia().quadrado_pm2());
            let d=atraso_por_quadrados(&qs,V::CRESCIMENTO_GUIADO_CPRO).map_err(ErroGuiado::Tempo)?;
            vertices.push(nascimento.somar(d.duracao).ok_or(ErroGuiado::Capacidade)?);
        }
        let chegada=*vertices.last().ok_or(ErroGuiado::TrajetoInvalido)?;
        if chegada<=nascimento||vertices.windows(2).any(|x|x[0]>=x[1]){return Err(ErroGuiado::TrajetoInvalido);}
        let conducao_total=atraso_por_quadrados(&qs,V::CONDUCAO_UPRO).map_err(ErroGuiado::Tempo)?;
        Ok(Self{ramo,nascimento,chegada,vertices,conducao_total})
    }
    pub fn nascimento(&self)->Instante{self.nascimento}
    pub fn chegada(&self)->Instante{self.chegada}
    pub fn vertices(&self)->&[Instante]{&self.vertices}
    pub fn conducao_total(&self)->Duracao{self.conducao_total.duracao}
    /// Instante candidato em que o avanço alcança o centro do voxel.
    /// Se a rota fizer uma sobreposição consigo própria, devolve o
    /// primeiro instante de reivindicação; NÃO autoriza sobreposição.
    pub fn tempo_voxel(&self,p:Voxel)->Result<Option<Instante>,ErroGuiado>{
        let mut qs=Vec::new();let mut primeiro=None;
        for t in self.ramo.trechos(){
            let nn=t.distancia().quadrado_pm2();
            if t.contem(p).map_err(ErroGuiado::Geometria)?{
                let h=u128::try_from(dot(delta(t.inicio(),t.fim()),delta(t.inicio(),p))?).map_err(|_|ErroGuiado::TrajetoInvalido)?;
                let d=tempo_prefixo(&qs,h,nn)?;
                let at=self.nascimento.somar(d).ok_or(ErroGuiado::Capacidade)?;
                primeiro=Some(primeiro.map_or(at,|a:Instante|a.min(at)));
            }
            qs.push(nn);
        }
        Ok(primeiro)
    }
    pub fn reivindicacao_ate(&self,p:Voxel,agora:Instante)->Result<bool,ErroGuiado>{
        if agora<self.nascimento{return Ok(false);}
        Ok(self.tempo_voxel(p)?.is_some_and(|at|at<=agora))
    }
    /// Interseção da incidência com a ponta MÓVEL enquanto ambas
    /// percorrem a mesma trajetória material (somente se ela existir).
    /// vg=vc/10, então t−nascimento = (emissao−nascimento)*10/9
    /// até a saída; após a saída, emissão + atraso do caminho total.
    /// Retornar só o primeiro quantum não anterior. Não liberar
    /// sinal, não inventar Ustr, não alterar reservas entre eventos.
    pub fn quantum_chegada_ponta(&self,emissao:Instante)->Result<Instante,ErroGuiado>{
        let dt=emissao.femtossegundos().checked_sub(self.nascimento.femtossegundos()).ok_or(ErroGuiado::AntesNascimento)?;
        let ate_intersecao=dt.checked_add(ceil_div(dt,9).ok_or(ErroGuiado::Capacidade)?).ok_or(ErroGuiado::Capacidade)?;
        let movel=self.nascimento.somar(Duracao::de_femtossegundos(ate_intersecao)).ok_or(ErroGuiado::Capacidade)?;
        let fixo=emissao.somar(self.conducao_total.duracao).ok_or(ErroGuiado::Capacidade)?;
        Ok(movel.min(fixo))
    }
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::upro_geometria::{Espessura,RamoGeometricoCandidato};
    #[test]
    fn s153_dois_relogios_em_37_mm_sem_teleporte(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(37_000_000_000,0,0);
        let r=RamoGeometricoCandidato::nova(1,1,Espessura::inicial(),vec![a,Voxel::novo(18_500_000_000,0,0),b]).unwrap();
        let z=Instante::ZERO;let p=CrescimentoGuiadoCandidato::novo(r,z).unwrap();
        let t=|fs|Instante::de_femtossegundos(fs);
        assert_eq!(p.chegada(),t(1_000_000_000_000_000));
        assert_eq!(p.conducao_total().femtossegundos(),100_000_000_000_000);
        assert_eq!(p.vertices()[1],t(500_000_000_000_000));
        assert!(!p.reivindicacao_ate(b,t(999_999_999_999_999)).unwrap());
        assert!(p.reivindicacao_ate(b,p.chegada()).unwrap());
        let m=Voxel::novo(9_250_000_000,400_000,0);
        assert_eq!(p.tempo_voxel(m).unwrap(),Some(t(250_000_000_000_000)));
        assert_eq!(p.tempo_voxel(Voxel::novo(m.x,m.y+1,0)).unwrap(),None);
        assert!(!p.reivindicacao_ate(m,t(249_999_999_999_999)).unwrap());
        assert!(p.reivindicacao_ate(m,t(250_000_000_000_000)).unwrap());
        assert_eq!(p.quantum_chegada_ponta(t(0)).unwrap(),t(0));
        assert_eq!(p.quantum_chegada_ponta(t(1)).unwrap(),t(2));
        assert_eq!(p.quantum_chegada_ponta(t(450_000_000_000_000)).unwrap(),t(500_000_000_000_000));
        assert_eq!(p.quantum_chegada_ponta(t(1_000_000_000_000_000)).unwrap(),t(1_100_000_000_000_000));
        println!("S153 37 mm: crescimento 1 s, condução 100 ms; ponta e prefixo temporais preservados, sem materializar caminho");
    }
    #[test]
    fn s153_comprimento_geometrico_nao_soma_tetos_de_passos(){
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(1,1,0);let c=Voxel::novo(2,2,0);
        let curto=RamoGeometricoCandidato::nova(1,1,Espessura::inicial(),vec![a,c]).unwrap();
        let dois=RamoGeometricoCandidato::nova(1,1,Espessura::inicial(),vec![a,b,c]).unwrap();
        let x=CrescimentoGuiadoCandidato::novo(curto,Instante::ZERO).unwrap();
        let y=CrescimentoGuiadoCandidato::novo(dois,Instante::ZERO).unwrap();
        assert_eq!(x.chegada(),y.chegada());assert_eq!(x.conducao_total(),y.conducao_total());
        assert_eq!(x.tempo_voxel(b).unwrap(),y.tempo_voxel(b).unwrap());
    }
}
