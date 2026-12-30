//! S179: relógio da aproximação longitudinal sem guiamento pós-Cpro.
//! Paulo confirmou S04 basal (0,8 µm/min). Cada pm novo é material
//! no primeiro quantum correspondente. A condução soma o comprimento
//! geométrico Cpro + pm de aproximação ANTES do teto temporal.
//! Este contrato não demonstra espaço livre no núcleo nem guia local.
use crate::{Instante,Duracao,Voxel};
use super::{aproximacao_nucleo_ril::AproximacaoPotencial,upro_distal_ril::TemposCproCompleta,
    upro_crescimento_tempo::FS_PM_BASAL};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroAproximacaoTempo{Capacidade,AntesSaida,Tempo,Refino}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LugarAproximacao{DentroAproximacao,FronteiraNucleo}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EncontroAproximacao{pub instante:Instante,pub distancia_pm:u64,pub lugar:LugarAproximacao,pub voxel:Voxel,pub refinamentos:u32}
#[derive(Clone,Copy,Debug)]
pub struct RelogioAproximacao{p:AproximacaoPotencial,cpro:TemposCproCompleta,inicio:Instante,prazo:Instante}
impl RelogioAproximacao{
    pub fn novo(p:AproximacaoPotencial,cpro:TemposCproCompleta,nascimento:Instante)->Result<Self,ErroAproximacaoTempo>{
        if p.distancia_pm==0||p.saida.x!=p.primeiro_centro_no_nucleo.x||p.saida.z!=p.primeiro_centro_no_nucleo.z||p.saida.y.abs_diff(p.primeiro_centro_no_nucleo.y)!=p.distancia_pm{return Err(ErroAproximacaoTempo::Tempo);}
        let inicio=nascimento.somar(cpro.crescimento.duracao).ok_or(ErroAproximacaoTempo::Capacidade)?;
        let prazo=inicio.somar(Duracao::de_femtossegundos(u128::from(p.distancia_pm).checked_mul(FS_PM_BASAL).ok_or(ErroAproximacaoTempo::Capacidade)?)).ok_or(ErroAproximacaoTempo::Capacidade)?;
        Ok(Self{p,cpro,inicio,prazo})
    }
    pub fn inicio(&self)->Instante{self.inicio}
    pub fn prazo_fronteira(&self)->Instante{self.prazo}
    pub fn distancia_alcancada(&self,t:Instante)->Option<u64>{
        let dt=t.femtossegundos().checked_sub(self.inicio.femtossegundos())?;
        Some((dt/FS_PM_BASAL).min(u128::from(self.p.distancia_pm)) as u64)
    }
    fn voxel(&self,k:u64)->Result<Voxel,ErroAproximacaoTempo>{
        let k=i64::try_from(k).map_err(|_|ErroAproximacaoTempo::Capacidade)?;
        let sg=if self.p.primeiro_centro_no_nucleo.y>self.p.saida.y{1}else{-1};
        self.p.saida.deslocar(0,sg*k,0).ok_or(ErroAproximacaoTempo::Capacidade)
    }
    /// G = ceil(L*1e6/37) para Cpro => L em ((G-1)*37/1e6,G*37/1e6].
    /// Para condução de L+k, com 37/1e5 pm/fs, a abertura inferior
    /// permite floor(limite inferior) + 1. Só usar se os dois limites
    /// produzem o MESMO quantum; senão pedir comprimento certificado.
    pub fn atraso_total_limite(&self,k:u64)->Result<Option<Duracao>,ErroAproximacaoTempo>{
        if k==0{return Ok(Some(self.cpro.conducao.duracao));}
        let g=self.cpro.crescimento.duracao.femtossegundos();
        let x=u128::from(k).checked_mul(1_000_000).ok_or(ErroAproximacaoTempo::Capacidade)?;
        let hi=g.checked_mul(37).and_then(|v|v.checked_add(x)).ok_or(ErroAproximacaoTempo::Capacidade)?;
        let lo=hi.checked_sub(37).ok_or(ErroAproximacaoTempo::Tempo)?;
        let a=lo/370+1;let b=hi/370+u128::from(hi%370!=0);
        Ok(if a==b{Some(Duracao::de_femtossegundos(a))}else{None})
    }
    /// Encontrar o primeiro pm onde a incidência chega antes do
    /// nascimento do pm seguinte. Se os quanta coincidirem, o novo
    /// voxel existe nesse quantum (não fabricar ordem subquantum).
    /// Na fronteira devolve evento de passagem, NÃO uma Uint ou uma
    /// decisão de que o ramo deixará de crescer.
    pub fn encontro<F>(&self,fonte:Instante,mut refinar:F)->Result<EncontroAproximacao,ErroAproximacaoTempo>
    where F:FnMut(u64)->Result<Duracao,ErroAproximacaoTempo>{
        let t=fonte.somar(self.cpro.conducao.duracao).ok_or(ErroAproximacaoTempo::Capacidade)?;
        if t<self.inicio{return Err(ErroAproximacaoTempo::AntesSaida);}
        let mut refinamentos=0u32;
        let mut chegada=|k:u64|->Result<Instante,ErroAproximacaoTempo>{
            let d=match self.atraso_total_limite(k)?{Some(a)=>a,None=>{
                refinamentos=refinamentos.checked_add(1).ok_or(ErroAproximacaoTempo::Capacidade)?;refinar(k)?
            }};
            fonte.somar(d).ok_or(ErroAproximacaoTempo::Capacidade)
        };
        let(mut lo,mut hi)=(0,self.p.distancia_pm);
        while lo<hi{
            let m=lo+(hi-lo)/2;
            let prox=self.inicio.somar(Duracao::de_femtossegundos(u128::from(m+1)*FS_PM_BASAL)).ok_or(ErroAproximacaoTempo::Capacidade)?;
            if chegada(m)?<prox{hi=m;}else{lo=m+1;}
        }
        let k=lo;let instante=chegada(k)?;
        if instante<self.inicio.somar(Duracao::de_femtossegundos(u128::from(k)*FS_PM_BASAL)).ok_or(ErroAproximacaoTempo::Capacidade)?{return Err(ErroAproximacaoTempo::Tempo);}
        if k<self.p.distancia_pm&&self.distancia_alcancada(instante)!=Some(k){return Err(ErroAproximacaoTempo::Tempo);}
        Ok(EncontroAproximacao{instante,distancia_pm:k,lugar:if k==self.p.distancia_pm{LugarAproximacao::FronteiraNucleo}else{LugarAproximacao::DentroAproximacao},voxel:self.voxel(k)?,refinamentos})
    }
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{upro_tempo::{AtrasoCertificado,LimitesComprimento},aproximacao_nucleo_ril::aproximacao,ril_configuracao::carregar_fixture,cpro_hardware_candidato::{GeometriaCproCandidata,ler_tempos}};
    use crate::{adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva},medidas::DistanciaEntreVoxels,espaco::influencia::VelocidadeLimite as V};
    #[test]
    fn s179_busca_do_voxel_ponta_contra_exaustivo(){
        let o=OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:0,ponto:1};
        let d=|n|AtrasoCertificado{duracao:Duracao::de_femtossegundos(n),precisao_bits:0};
        // L = 37.000pm exatos: cresce 1e9fs, conduz 1e8fs.
        let c=TemposCproCompleta{crescimento:d(1_000_000_000),conducao:d(100_000_000)};
        let p=AproximacaoPotencial{origem:o,saida:Voxel::novo(0,0,0),primeiro_centro_no_nucleo:Voxel::novo(0,100,0),distancia_pm:100};
        let r=RelogioAproximacao::novo(p,c,Instante::ZERO).unwrap();
        let atraso=|k:u64|{let n=(37_000+u128::from(k))*100_000;Duracao::de_femtossegundos(n/37+u128::from(n%37!=0))};
        for k in 0..=100u64{
            let instante=r.inicio().somar(Duracao::de_femtossegundos(u128::from(k)*FS_PM_BASAL)).unwrap();
            let e=Instante::de_femtossegundos(instante.femtossegundos()-100_000_000);
            let x=r.encontro(e,|k|Ok(atraso(k))).unwrap();
            let esperado=(0..=100).find(|&k|{
                k==100||e.somar(atraso(k)).unwrap()<r.inicio().somar(Duracao::de_femtossegundos(u128::from(k+1)*FS_PM_BASAL)).unwrap()
            }).unwrap();
            assert_eq!(x.distancia_pm,esperado);
        }
    }
    #[test]
    fn s179_aproximacoes_reais_relogios_e_refino(){
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let g=GeometriaCproCandidata::ler(&c,&std::fs::read(h.join("guias-distais-s159.bin")).unwrap(),&std::fs::read(h.join("saidas-s172.bin")).unwrap(),&std::fs::read(h.join("fan-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        // Uma origem por faixa/orelha (ponto 0 declarado antes de
        // observar o resultado), várias idades da aproximação.
        let mut n=0;let mut refinamentos=0;let(mut dentro,mut frente)=(0,0);
        for lado in [UtrdAuditiva::Esquerda,UtrdAuditiva::Direita]{for faixa in 0..64{
            let o=OrigemTransdutiva{utrd:lado,faixa,ponto:0};
            let p=aproximacao(&c,g.distal().saidas(),o).unwrap();let t=tempos[&o];
            let r=RelogioAproximacao::novo(p,t,Instante::ZERO).unwrap();
            let caminho=g.percurso(o).unwrap();
            let q=caminho.windows(2).map(|p|DistanciaEntreVoxels::medir(p[0],p[1]).unwrap().quadrado_pm2()).collect::<Vec<_>>();
            let cache=LimitesComprimento::novo(&q);
            let refinar=|k:u64|cache.atraso_com(&[u128::from(k).pow(2)],V::CONDUCAO_UPRO).map(|x|x.duracao).map_err(|_|ErroAproximacaoTempo::Refino);
            for h in [0,1,3,5,8]{
                let t0=r.inicio().femtossegundos()+h*3_600_000_000_000_000_000;
                let fonte=Instante::de_femtossegundos(t0-t.conducao.duracao.femtossegundos());
                let e=r.encontro(fonte,refinar).unwrap();
                assert_eq!(e.instante,fonte.somar(refinar(e.distancia_pm).unwrap()).unwrap());
                if e.distancia_pm>0{
                    let antes=fonte.somar(refinar(e.distancia_pm-1).unwrap()).unwrap();
                    assert!(antes>=r.inicio().somar(Duracao::de_femtossegundos(u128::from(e.distancia_pm)*FS_PM_BASAL)).unwrap());
                }
                n+=1;refinamentos+=e.refinamentos;
                match e.lugar{LugarAproximacao::DentroAproximacao=>dentro+=1,LugarAproximacao::FronteiraNucleo=>frente+=1}
            }
        }}
        println!("S179 encontros={} dentro={} fronteira={} consultas_de_refino={} (sem destino Uint nem espaço livre presumido)",n,dentro,frente,refinamentos);
    }
}
