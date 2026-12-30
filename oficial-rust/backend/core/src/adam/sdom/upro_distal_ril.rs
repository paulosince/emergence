//! S160: trilhos potenciais individuais na parte distal de cada Cpro.
//! Se o eixo é gráfico (x,z)(y) com inclinação transversal <= K,
//! duas cópias transladadas por offsets transversais d têm distância
//! geométrica mínima >= |d| / sqrt(1+K²), inclusive entre segmentos
//! distintos. Empacotar por esse limite, não apenas pelos centros das
//! saídas. Não cria Upro, não resolve o fan individual raiz-tronco.
use std::collections::BTreeMap;
use crate::{Voxel,Duracao,Instante,medidas::{DistanciaEntreVoxels,raiz_inteira_teto},espaco::influencia::VelocidadeLimite as V};
use crate::adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva};
use super::{corredores_ril::{CorredoresRilCandidatos,CorredorCandidato,ErroCorredor,ProximidadesCorredores},
    saidas_upro_cpro::{SaidasUprosCandidatas,ErroSaidaUpro,AssociacaoSaidas},ril_configuracao::ConfiguracaoRilCandidata,
    upro_tempo::{atraso_por_quadrados,atrasos_prefixos,AtrasoCertificado,LimitesComprimento,ErroTempoUpro},parametros::UPRO_DIAMETRO_INICIAL_PM,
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
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TemposCproCompleta{
    pub crescimento:AtrasoCertificado,pub conducao:AtrasoCertificado,
}
/// Uma régua temporal estática por faixa, compartilhável apenas
/// PORQUE as linhas individuais são translações inteiras demonstradas.
/// Identidade, chegada, ponta e eventos continuam próprios de cada Upro.
pub struct PerfilTemporalDistal{
    pub lado:UtrdAuditiva,pub faixa:u8,
    crescimento:Vec<AtrasoCertificado>,conducao:Vec<AtrasoCertificado>,
}
impl PerfilTemporalDistal{
    pub fn vertices(&self)->usize{self.crescimento.len()}
    pub fn tempo_crescimento(&self,i:usize)->Option<Duracao>{self.crescimento.get(i).map(|a|a.duracao)}
    pub fn tempo_conducao(&self,i:usize)->Option<Duracao>{self.conducao.get(i).map(|a|a.duracao)}
    pub fn vertice_alcancado(&self,entrada:Instante,agora:Instante)->Option<usize>{
        let d=agora.femtossegundos().checked_sub(entrada.femtossegundos())?;
        Some(self.crescimento.partition_point(|a|a.duracao.femtossegundos()<=d)-1)
    }
    pub fn prazo(&self,entrada:Instante,i:usize)->Option<Instante>{entrada.somar(self.tempo_crescimento(i)?)}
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
        Self::novo_com_associacao(c,bytes,AssociacaoSaidas::Lexicografica)
    }
    pub fn novo_com_associacao(c:&ConfiguracaoRilCandidata,bytes:&[u8],associacao:AssociacaoSaidas)->Result<Self,ErroDistal>{
        let s=SaidasUprosCandidatas::novo(c).map_err(ErroDistal::Saida)?;
        let g=CorredoresRilCandidatos::ler(bytes,c,&s).map_err(ErroDistal::Corredor)?;
        let mut limites=BTreeMap::new();
        for p in g.iter(){limites.insert((p.lado,p.faixa),limite(p)?);}
        let passos=limites.iter().map(|(&k,l)|(k,l.passo_minimo_pm)).collect();
        let saidas=SaidasUprosCandidatas::novo_com_associacao(c,&passos,associacao).map_err(ErroDistal::Saida)?;
        // Recalcular envelopes com os raios da nova disposição. A
        // prova S159 anterior não pode ser reaproveitada sem teste.
        let guias=CorredoresRilCandidatos::ler(bytes,c,&saidas).map_err(ErroDistal::Corredor)?;
        Ok(Self{guias,saidas,limites})
    }
    /// S175: recuperar a geometria fixa e a associação efetivamente
    /// arquivada, sem Hungarian ou rerroteamento. Os limites são
    /// usados pela bancada offline para certificar perfis.
    pub fn ler_fixas(c:&ConfiguracaoRilCandidata,guias:&[u8],saidas:&[u8])->Result<Self,ErroDistal>{
        let saidas=SaidasUprosCandidatas::ler_fixas(c,saidas).map_err(ErroDistal::Saida)?;
        let guias=CorredoresRilCandidatos::ler(guias,c,&saidas).map_err(ErroDistal::Corredor)?;
        let mut limites=BTreeMap::new();
        for g in guias.iter(){limites.insert((g.lado,g.faixa),limite(g)?);}
        Ok(Self{guias,saidas,limites})
    }
    /// Relógios completos de candidatos raiz→fan→distal. Verifica
    /// identidades e continuidade geométrica. NÃO certifica colisões
    /// do fan nem instala Upro. O cache partilha só normas verificadas
    /// das translações distais, não o instante de nascimento.
    pub(crate) fn comprimentos_cpro_completa(&self,c:&ConfiguracaoRilCandidata,fan:&BTreeMap<OrigemTransdutiva,Vec<Voxel>>)->Result<BTreeMap<OrigemTransdutiva,LimitesComprimento>,ErroDistal>{
        if fan.len()!=c.raizes().len(){return Err(ErroDistal::Ausente);}
        let mut cache=BTreeMap::new();
        for g in self.guias.iter(){
            let q=g.pontos[TRONCO..].windows(2).map(|p|DistanciaEntreVoxels::medir(p[0],p[1]).map(|d|d.quadrado_pm2()).ok_or(ErroDistal::Capacidade)).collect::<Result<Vec<_>,_>>()?;
            cache.insert((g.lado,g.faixa),LimitesComprimento::novo(&q));
        }
        let mut ret=BTreeMap::new();
        for r in c.raizes().iter(){
            let o=r.origem;let ps=fan.get(&o).ok_or(ErroDistal::Ausente)?;
            if ps.len()<2||ps[0]!=r.local_cabeca||ps.last()!=Some(&self.ponto(o,0)?){return Err(ErroDistal::Ausente);}
            let sentido=(i128::from(self.ponto(o,1)?.y)-i128::from(self.ponto(o,0)?.y)).signum();
            let q=ps.windows(2).map(|p|{
                if (i128::from(p[1].y)-i128::from(p[0].y)).signum()!=sentido{return Err(ErroDistal::NaoMonotono);}
                DistanciaEntreVoxels::medir(p[0],p[1]).map(|d|d.quadrado_pm2()).ok_or(ErroDistal::Capacidade)
            }).collect::<Result<Vec<_>,_>>()?;
            let l=&cache[&(o.utrd,o.faixa)];
            ret.insert(o,l.com_prefixo(&q));
        }Ok(ret)
    }
    pub fn tempos_cpro_completa(&self,c:&ConfiguracaoRilCandidata,fan:&BTreeMap<OrigemTransdutiva,Vec<Voxel>>)->Result<BTreeMap<OrigemTransdutiva,TemposCproCompleta>,ErroDistal>{
        self.comprimentos_cpro_completa(c,fan)?.into_iter().map(|(o,l)|{
            Ok((o,TemposCproCompleta{crescimento:l.atraso_com(&[],V::CRESCIMENTO_GUIADO_CPRO).map_err(ErroDistal::Tempo)?,
                conducao:l.atraso_com(&[],V::CONDUCAO_UPRO).map_err(ErroDistal::Tempo)?}))
        }).collect()
    }
    /// Gerar tabelas offline (ou uma vez para bancada candidata),
    /// guardar separadamente do relógio de cada unidade.
    pub fn perfis_temporais(&self)->Result<BTreeMap<(UtrdAuditiva,u8),PerfilTemporalDistal>,ErroDistal>{
        let mut ret=BTreeMap::new();
        for g in self.guias.iter(){
            let q=g.pontos[TRONCO..].windows(2).map(|p|DistanciaEntreVoxels::medir(p[0],p[1]).map(|d|d.quadrado_pm2()).ok_or(ErroDistal::Capacidade)).collect::<Result<Vec<_>,_>>()?;
            let crescimento=atrasos_prefixos(&q,V::CRESCIMENTO_GUIADO_CPRO).map_err(ErroDistal::Tempo)?;
            let conducao=atrasos_prefixos(&q,V::CONDUCAO_UPRO).map_err(ErroDistal::Tempo)?;
            ret.insert((g.lado,g.faixa),PerfilTemporalDistal{lado:g.lado,faixa:g.faixa,crescimento,conducao});
        }Ok(ret)
    }
    pub fn limite(&self,o:OrigemTransdutiva)->Option<LimiteDistal>{self.limites.get(&(o.utrd,o.faixa)).copied()}
    pub fn saidas(&self)->&SaidasUprosCandidatas{&self.saidas}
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
    fn s170_cache_de_comprimento_completa_sem_soma_de_tetos(){
        let Ok(path)=std::env::var("V21_GUIAS_RIL_BIN")else{return;};
        let c=carregar_fixture();let g=GuiasDistaisCandidatas::novo_com_associacao(&c,&std::fs::read(path).unwrap(),AssociacaoSaidas::CustoQuadratico).unwrap();
        let fan=c.raizes().iter().map(|r|(r.origem,vec![r.local_cabeca,g.ponto(r.origem,0).unwrap()])).collect::<BTreeMap<_,_>>();
        let tempos=g.tempos_cpro_completa(&c,&fan).unwrap();
        let mut comparados=0;let mut ajustes=0;let mut tr=String::new();use std::fmt::Write;
        for p in g.guias.iter(){
            let distal=p.pontos[TRONCO..].windows(2).map(|v|DistanciaEntreVoxels::medir(v[0],v[1]).unwrap().quadrado_pm2()).collect::<Vec<_>>();
            for (o,f) in fan.range(OrigemTransdutiva{utrd:p.lado,faixa:p.faixa,ponto:0}..=OrigemTransdutiva{utrd:p.lado,faixa:p.faixa,ponto:u32::MAX}){
                let mut todos=f.windows(2).map(|v|DistanciaEntreVoxels::medir(v[0],v[1]).unwrap().quadrado_pm2()).collect::<Vec<_>>();
                todos.extend_from_slice(&distal);
                let a=atraso_por_quadrados(&todos,V::CRESCIMENTO_GUIADO_CPRO).unwrap();let b=atraso_por_quadrados(&todos,V::CONDUCAO_UPRO).unwrap();
                assert_eq!(tempos[o],TemposCproCompleta{crescimento:a,conducao:b});
                let fan_t=atraso_por_quadrados(&todos[..f.len()-1],V::CONDUCAO_UPRO).unwrap().duracao.femtossegundos();
                let distal_t=g.limite(*o).unwrap().conducao.femtossegundos();
                if fan_t+distal_t!=b.duracao.femtossegundos(){ajustes+=1;}
                writeln!(tr,"{:?}\t{}\t{}\t{}\t{}",o.utrd,o.faixa,o.ponto,a.duracao.femtossegundos(),b.duracao.femtossegundos()).unwrap();
                comparados+=2;
            }
        }
        assert_eq!(comparados,86924);
        println!("S170 relógios completos comparados={} somar_tetos_erraria={} (fan reto ainda candidato, sem material)",comparados,ajustes);
        if let Ok(p)=std::env::var("V21_GUIAS_RIL_TRACE"){std::fs::write(p,tr).unwrap();}
    }
    #[test]
    fn s166_perfis_cumulativos_equivalentes_e_identidade_preservada(){
        let Ok(path)=std::env::var("V21_GUIAS_RIL_BIN")else{return;};
        let c=carregar_fixture();let g=GuiasDistaisCandidatas::novo(&c,&std::fs::read(path).unwrap()).unwrap();
        let perfis=g.perfis_temporais().unwrap();assert_eq!(perfis.len(),128);
        let mut comparados=0u64;let mut tr=String::new();use std::fmt::Write;
        for guia in g.guias.iter(){
            let k=(guia.lado,guia.faixa);let p=&perfis[&k];let mut q=vec![];
            for (i,x) in guia.pontos[TRONCO..].windows(2).enumerate(){
                q.push(DistanciaEntreVoxels::medir(x[0],x[1]).unwrap().quadrado_pm2());
                let a=atraso_por_quadrados(&q,V::CRESCIMENTO_GUIADO_CPRO).unwrap();
                let b=atraso_por_quadrados(&q,V::CONDUCAO_UPRO).unwrap();
                assert_eq!(p.crescimento[i+1],a);assert_eq!(p.conducao[i+1],b);comparados+=2;
                writeln!(tr,"{:?}\t{}\t{}\t{}\t{}\t{}\t{}",guia.lado,guia.faixa,i+1,a.duracao.femtossegundos(),b.duracao.femtossegundos(),a.precisao_bits,b.precisao_bits).unwrap();
            }
        }
        let mut n=0;
        for r in g.saidas.iter(){
            let o=r.origem;let k=(o.utrd,o.faixa);let p=&perfis[&k];let l=g.limite(o).unwrap();
            assert_eq!(p.tempo_crescimento(p.vertices()-1),Some(l.crescimento));
            assert_eq!(p.tempo_conducao(p.vertices()-1),Some(l.conducao));
            // Entradas distintas no tempo: nunca substituir pelo
            // instante comum da faixa. São testes, não Upros nascidas.
            let a=Instante::de_femtossegundos(n+1);let z=p.prazo(a,p.vertices()-1).unwrap();
            assert_eq!(p.vertice_alcancado(a,Instante::ZERO),None);
            assert_eq!(p.vertice_alcancado(a,Instante::de_femtossegundos(z.femtossegundos()-1)),Some(p.vertices()-2));
            assert_eq!(p.vertice_alcancado(a,z),Some(p.vertices()-1));
            n+=1;
        }
        assert_eq!(n,43462);
        println!("S166 perfis=128 tempos_prefixo_comparados={} identidades_individuais={} (sem criar matéria)",comparados,n);
        if let Ok(t)=std::env::var("V21_GUIAS_RIL_TRACE"){std::fs::write(t,tr).unwrap();}
    }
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
