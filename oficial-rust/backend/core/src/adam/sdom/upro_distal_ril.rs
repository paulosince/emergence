//! S160: trilhos potenciais individuais na parte distal de cada Cpro.
//! Se o eixo é gráfico (x,z)(y) com inclinação transversal <= K,
//! duas cópias transladadas por offsets transversais d têm distância
//! geométrica mínima >= |d| / sqrt(1+K²), inclusive entre segmentos
//! distintos. Empacotar por esse limite, não apenas pelos centros das
//! saídas. Não cria Upro, não resolve o fan individual raiz-tronco.
use std::collections::BTreeMap;
use crate::{Voxel,Duracao,medidas::{DistanciaEntreVoxels,raiz_inteira_teto},espaco::influencia::VelocidadeLimite as V};
use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
use super::{corredores_ril::{CorredoresRilCandidatos,CorredorCandidato,ErroCorredor,ProximidadesCorredores},
    saidas_upro_cpro::{SaidasUprosCandidatas,ErroSaidaUpro},ril_configuracao::ConfiguracaoRilCandidata,
    upro_tempo::{atraso_por_quadrados,ErroTempoUpro},parametros::UPRO_DIAMETRO_INICIAL_PM,
    separacao_upro::{separar,EnvelopeSegmento,SeparacaoMaterial}};
const TRONCO:usize=14;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroDistal{Capacidade,NaoMonotono,Corredor(ErroCorredor),Saida(ErroSaidaUpro),Tempo(ErroTempoUpro),Ausente}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct LimiteDistal{pub inclinacao2_num:u128,pub inclinacao2_den:u128,pub passo_minimo_pm:i64,pub crescimento:Duracao,pub conducao:Duracao}
fn abs2(x:i128)->Result<u128,ErroDistal>{x.unsigned_abs().checked_pow(2).ok_or(ErroDistal::Capacidade)}
fn limite(g:&CorredorCandidato)->Result<LimiteDistal,ErroDistal>{
    if g.pontos.len()<=TRONCO+1{return Err(ErroDistal::Ausente);}
    let mut num=0u128;let mut den=1u128;let mut sentido=0;
    let mut q=Vec::new();
    for p in g.pontos[TRONCO..].windows(2){
        let dy=i128::from(p[1].y)-i128::from(p[0].y);
        if dy==0||sentido!=0&&dy.signum()!=sentido{return Err(ErroDistal::NaoMonotono);}
        sentido=dy.signum();
        let n=abs2(i128::from(p[1].x)-i128::from(p[0].x))?.checked_add(abs2(i128::from(p[1].z)-i128::from(p[0].z))?).ok_or(ErroDistal::Capacidade)?;
        let d=abs2(dy)?;
        if n.checked_mul(den).ok_or(ErroDistal::Capacidade)?>num.checked_mul(d).ok_or(ErroDistal::Capacidade)?{num=n;den=d;}
        q.push(DistanciaEntreVoxels::medir(p[0],p[1]).ok_or(ErroDistal::Capacidade)?.quadrado_pm2());
    }
    let d=UPRO_DIAMETRO_INICIAL_PM as u128;
    // p² > D²(1+K²). Teto racional primeiro, raiz inteira teto,
    // +1 pm fornece desigualdade estrita sem float.
    let v=d.checked_pow(2).and_then(|x|x.checked_mul(num.checked_add(den)?)).ok_or(ErroDistal::Capacidade)?;
    let v=v/den+u128::from(v%den!=0);
    let passo=i64::try_from(raiz_inteira_teto(v).checked_add(1).ok_or(ErroDistal::Capacidade)?).map_err(|_|ErroDistal::Capacidade)?;
    Ok(LimiteDistal{inclinacao2_num:num,inclinacao2_den:den,passo_minimo_pm:passo,
        crescimento:atraso_por_quadrados(&q,V::CRESCIMENTO_GUIADO_CPRO).map_err(ErroDistal::Tempo)?.duracao,
        conducao:atraso_por_quadrados(&q,V::CONDUCAO_UPRO).map_err(ErroDistal::Tempo)?.duracao})
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct AuditoriaRefinadaDistal{
    pub pares_de_envelopes_distais:u64,pub pares_de_envelopes_com_fan:u64,
    pub pares_individuais:u64,pub caixas:u64,pub capsulas:u64,
    pub proximos:u64,pub indeterminados:u64,
    pub conflitos:Vec<(OrigemTransdutiva,usize,OrigemTransdutiva,usize)>,
}
pub struct GuiasDistaisCandidatas{
    guias:CorredoresRilCandidatos,saidas:SaidasUprosCandidatas,
    limites:BTreeMap<(UtrdAuditiva,u8),LimiteDistal>,
}
impl GuiasDistaisCandidatas{
    pub fn novo(c:&ConfiguracaoRilCandidata,bytes:&[u8])->Result<Self,ErroDistal>{
        let s=SaidasUprosCandidatas::novo(c).map_err(ErroDistal::Saida)?;
        let g=CorredoresRilCandidatos::ler(bytes,c,&s).map_err(ErroDistal::Corredor)?;
        let mut limites=BTreeMap::new();
        for p in g.iter(){limites.insert((p.lado,p.faixa),limite(p)?);}
        let passos=limites.iter().map(|(&k,l)|(k,l.passo_minimo_pm)).collect();
        let saidas=SaidasUprosCandidatas::novo_com_passos(c,&passos).map_err(ErroDistal::Saida)?;
        // Recalcular envelopes com os raios da nova disposição. A
        // prova S159 anterior não pode ser reaproveitada sem teste.
        let guias=CorredoresRilCandidatos::ler(bytes,c,&saidas).map_err(ErroDistal::Corredor)?;
        Ok(Self{guias,saidas,limites})
    }
    pub fn limite(&self,o:OrigemTransdutiva)->Option<LimiteDistal>{self.limites.get(&(o.utrd,o.faixa)).copied()}
    pub fn centro_guia(&self,o:OrigemTransdutiva,i:usize)->Option<Voxel>{
        self.guias.iter().find(|g|g.lado==o.utrd&&g.faixa==o.faixa)?.pontos.get(i).copied()
    }
    pub fn pontos_n(&self,o:OrigemTransdutiva)->Option<usize>{
        self.guias.iter().find(|g|g.lado==o.utrd&&g.faixa==o.faixa).map(|g|g.pontos.len()-TRONCO)
    }
    pub fn ponto(&self,o:OrigemTransdutiva,i:usize)->Result<Voxel,ErroDistal>{
        let s=self.saidas.consultar(o).ok_or(ErroDistal::Ausente)?;
        let g=self.guias.iter().find(|g|g.lado==o.utrd&&g.faixa==o.faixa).ok_or(ErroDistal::Ausente)?;
        let p=g.pontos.get(i.checked_add(TRONCO).ok_or(ErroDistal::Capacidade)?).ok_or(ErroDistal::Ausente)?;
        let f=s.saida_local_cabeca;let c=s.porta.local_cabeca;
        p.deslocar(f.x.checked_sub(c.x).ok_or(ErroDistal::Capacidade)?,0,f.z.checked_sub(c.z).ok_or(ErroDistal::Capacidade)?).ok_or(ErroDistal::Capacidade)
    }
    /// Refinar S160 somente onde os envelopes coletivos não provam
    /// separação. Todos os outros pares individuais estão contidos
    /// em cápsulas coletivas já disjuntas. Não usar centros de guia
    /// como se fossem trajetos do fan raiz-tronco.
    pub fn auditar_distais_refinado(&self)->Result<AuditoriaRefinadaDistal,ErroDistal>{
        let r=self.auditar_envelopes()?;
        let mut out=AuditoriaRefinadaDistal{pares_de_envelopes_distais:0,pares_de_envelopes_com_fan:0,
            pares_individuais:0,caixas:0,capsulas:0,proximos:0,indeterminados:r.indeterminados,conflitos:vec![]};
        let raio2=(UPRO_DIAMETRO_INICIAL_PM as u128/2).pow(2);
        let segs=|lado,faixa,ix|->Result<Vec<_>,ErroDistal>{
            let mut v=vec![];
            for s in self.saidas.iter().filter(|s|s.origem.utrd==lado&&s.origem.faixa==faixa){
                let o=s.origem;let p=self.ponto(o,ix)?;let q=self.ponto(o,ix+1)?;
                v.push((o,EnvelopeSegmento{inicio:p,fim:q,raio2_pm2:raio2}));
            }Ok(v)
        };
        for (l,a,i,m,b,j) in r.proximidades{
            if i<TRONCO||j<TRONCO{out.pares_de_envelopes_com_fan+=1;continue;}
            out.pares_de_envelopes_distais+=1;
            let aa=segs(l,a,i-TRONCO)?;let bb=segs(m,b,j-TRONCO)?;
            for &(x,p) in &aa{for &(y,q) in &bb{
                out.pares_individuais+=1;
                match separar(p,q){
                    SeparacaoMaterial::SeparadaPorCaixas=>out.caixas+=1,
                    SeparacaoMaterial::SeparadaPorCapsulas=>out.capsulas+=1,
                    SeparacaoMaterial::EnvelopesTangentesOuSobrepostos=>{out.proximos+=1;out.conflitos.push((x,i,y,j));},
                    SeparacaoMaterial::Indeterminada=>{out.indeterminados+=1;out.conflitos.push((x,i,y,j));},
                }
            }}
        }
        Ok(out)
    }
    pub fn auditar_envelopes(&self)->Result<ProximidadesCorredores,ErroDistal>{self.guias.auditar_envelopes().map_err(ErroDistal::Corredor)}
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ril_configuracao::carregar_fixture;
    #[test]
    fn s161_refinar_envelopes_dos_trajetos_individuais(){
        let Ok(path)=std::env::var("V21_GUIAS_RIL_BIN")else{return;};
        let c=carregar_fixture();let g=GuiasDistaisCandidatas::novo(&c,&std::fs::read(path).unwrap()).unwrap();
        let r=g.auditar_distais_refinado().unwrap();
        assert_eq!(r.pares_de_envelopes_distais+r.pares_de_envelopes_com_fan,36);
        assert_eq!(r.pares_individuais,r.caixas+r.capsulas+r.proximos+r.indeterminados);
        println!("S161 envelopes_distais={} envelopes_com_fan={} pares_individuais={} caixas={} capsulas={} proximos={} indeterminados={}",r.pares_de_envelopes_distais,r.pares_de_envelopes_com_fan,r.pares_individuais,r.caixas,r.capsulas,r.proximos,r.indeterminados);
        if let Ok(path)=std::env::var("V21_GUIAS_RIL_TRACE"){std::fs::write(path,format!("{:?}",r)).unwrap();}
    }
    #[test]
    fn s160_guias_individuais_distais_separacao_por_inclinacao(){
        let Ok(path)=std::env::var("V21_GUIAS_RIL_BIN")else{return;};
        let c=carregar_fixture();let g=GuiasDistaisCandidatas::novo(&c,&std::fs::read(path).unwrap()).unwrap();
        let mut grupos=BTreeMap::<_,Vec<_>>::new();
        let mut t=String::new();use std::fmt::Write;
        for s in g.saidas.iter(){
            let o=s.origem;let n=g.pontos_n(o).unwrap();let p=g.ponto(o,0).unwrap();let q=g.ponto(o,n-1).unwrap();
            assert_eq!(q,s.saida_local_cabeca);
            let l=g.limite(o).unwrap();let k=(o.utrd,o.faixa);
            grupos.entry(k).or_default().push(q);
            writeln!(t,"{:?}\t{}\t{}\t{:?}\t{:?}\t{}\t{}\t{}",o.utrd,o.faixa,o.ponto,p,q,l.passo_minimo_pm,l.crescimento.femtossegundos(),l.conducao.femtossegundos()).unwrap();
        }
        // Verificar cada par na seção final (todos os offsets) contra
        // a desigualdade que prova separação dos percursos completos.
        let mut pares=0u64;let mut falhas=0;
        for (k,ps) in grupos{
            let l=g.limites[&k];let d=UPRO_DIAMETRO_INICIAL_PM as u128;
            let rhs=d*d*(l.inclinacao2_num+l.inclinacao2_den);
            for (i,p) in ps.iter().enumerate(){for q in &ps[i+1..]{
                let d2=DistanciaEntreVoxels::medir(*p,*q).unwrap().quadrado_pm2();
                if d2*l.inclinacao2_den<=rhs{falhas+=1;}
                pares+=1;
            }}
        }
        assert_eq!(falhas,0);assert_eq!(g.saidas.iter().count(),43462);
        let r=g.auditar_envelopes().unwrap();
        let min=g.limites.values().map(|l|l.passo_minimo_pm).min().unwrap();
        let max=g.limites.values().map(|l|l.passo_minimo_pm).max().unwrap();
        let rm=g.guias.iter().map(|p|p.raio_envelope_pm).max().unwrap();
        println!("S160 individuais=43462 pares_intrabanda={} falhas={} passo_pm={}..{} raio_max_pm={} interbanda_caixas={} interbanda_capsulas={} proximidades={} indeterminados={}",pares,falhas,min,max,rm,r.separados_caixa,r.separados_capsula,r.envelopes_proximos,r.indeterminados);
        if let Ok(p)=std::env::var("V21_GUIAS_RIL_TRACE"){std::fs::write(p,t).unwrap();}
        // O resultado interbanda é diagnóstico; sem aprovação por
        // sucesso estatístico. Não confundir com o fan individual.
    }
}
