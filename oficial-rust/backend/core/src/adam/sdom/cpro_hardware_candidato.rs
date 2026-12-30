//! S175: carregar geometria candidata congelada S172 e relógios
//! próprios de cada raiz. Não rerotear, sortear, procurar parceiro,
//! instalar matéria ou afirmar uma rodada validada.
use std::collections::BTreeMap;
use crate::{Voxel,Duracao,Instante,adam::transducao::transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
use super::{ril_configuracao::ConfiguracaoRilCandidata,upro_distal_ril::{GuiasDistaisCandidatas,ErroDistal,TemposCproCompleta},
    upro_tempo::{AtrasoCertificado,LimitesComprimento},upro_geometria::{TrechoUpro,Espessura,ErroUproGeom},
    crescimento_guiado_cpro::{tempo_prefixo,ErroGuiado},cpro_estado_candidato::EstadoCproCandidato};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroHardwareCpro{Formato,Capacidade,Raiz,Distal(ErroDistal),Trajeto,Identidade,Geometria(ErroUproGeom),Tempo(ErroGuiado)}
fn n32(b:&[u8])->u32{u32::from_le_bytes(b.try_into().unwrap())}
fn n64(b:&[u8])->i64{i64::from_le_bytes(b.try_into().unwrap())}
fn n128(b:&[u8])->u128{u128::from_le_bytes(b.try_into().unwrap())}
fn o(b:&[u8])->Result<OrigemTransdutiva,ErroHardwareCpro>{
    let utrd=match b[0]{0=>UtrdAuditiva::Esquerda,1=>UtrdAuditiva::Direita,_=>return Err(ErroHardwareCpro::Identidade)};
    Ok(OrigemTransdutiva{utrd,faixa:b[1],ponto:n32(&b[2..6])})
}
pub struct GeometriaCproCandidata{distal:GuiasDistaisCandidatas,fan:BTreeMap<OrigemTransdutiva,Vec<Voxel>>}
impl GeometriaCproCandidata{
    pub fn ler(c:&ConfiguracaoRilCandidata,guias:&[u8],saidas:&[u8],fan:&[u8])->Result<Self,ErroHardwareCpro>{
        let distal=GuiasDistaisCandidatas::ler_fixas(c,guias,saidas).map_err(ErroHardwareCpro::Distal)?;
        if fan.len()<12||&fan[..8]!=b"V21FAN01"||n32(&fan[8..12]) as usize!=c.raizes().len(){return Err(ErroHardwareCpro::Formato);}
        let mut pos=12;let mut ret=BTreeMap::new();
        while pos<fan.len(){
            let head=fan.get(pos..pos+10).ok_or(ErroHardwareCpro::Formato)?;pos+=10;
            let o=o(head)?;let n=n32(&head[6..10]) as usize;
            if n<2||n>100000{return Err(ErroHardwareCpro::Formato);}
            let end=pos.checked_add(n.checked_mul(24).ok_or(ErroHardwareCpro::Capacidade)?).ok_or(ErroHardwareCpro::Capacidade)?;
            let b=fan.get(pos..end).ok_or(ErroHardwareCpro::Formato)?;pos=end;
            let ps=b.chunks_exact(24).map(|x|Voxel::novo(n64(&x[..8]),n64(&x[8..16]),n64(&x[16..24]))).collect::<Vec<_>>();
            let r=c.raizes().consultar(o).map_err(|_|ErroHardwareCpro::Raiz)?;
            let t=distal.ponto(o,0).map_err(ErroHardwareCpro::Distal)?;let q=distal.ponto(o,1).map_err(ErroHardwareCpro::Distal)?;
            let sg=(i128::from(q.y)-i128::from(t.y)).signum();
            if ps[0]!=r.local_cabeca||ps.last()!=Some(&t)||sg==0||ps.windows(2).any(|x|(i128::from(x[1].y)-i128::from(x[0].y)).signum()!=sg){return Err(ErroHardwareCpro::Trajeto);}
            if ret.insert(o,ps).is_some(){return Err(ErroHardwareCpro::Identidade);}
        }
        if ret.len()!=c.raizes().len(){return Err(ErroHardwareCpro::Identidade);}
        Ok(Self{distal,fan:ret})
    }
    pub fn fan(&self,o:OrigemTransdutiva)->Option<&[Voxel]>{self.fan.get(&o).map(Vec::as_slice)}
    pub fn distal(&self)->&GuiasDistaisCandidatas{&self.distal}
    /// Percurso candidato recuperado sob demanda; tronco comum entre
    /// fan/distal aparece uma única vez. Não ocupa o percurso inteiro.
    pub fn percurso(&self,o:OrigemTransdutiva)->Result<Vec<Voxel>,ErroHardwareCpro>{
        let mut p=self.fan(o).ok_or(ErroHardwareCpro::Raiz)?.to_vec();
        let n=self.distal.pontos_n(o).ok_or(ErroHardwareCpro::Raiz)?;
        for i in 1..n{p.push(self.distal.ponto(o,i).map_err(ErroHardwareCpro::Distal)?);}
        Ok(p)
    }
    /// S178: instante da primeira reivindicação do centro de um voxel
    /// pelo prefixo físico, somente se o nascimento consta do registro.
    /// A comprovação global de separação das guias é externa à API;
    /// não usar como oráculo para reservar matéria de outros tipos.
    pub fn tempo_voxel(&self,estado:&EstadoCproCandidato,o:OrigemTransdutiva,p:Voxel)->Result<Option<Instante>,ErroHardwareCpro>{
        let Some(u)=estado.estado(o)else{return Ok(None);};
        let caminho=self.percurso(o)?;let mut qs=Vec::new();let mut primeiro=None;
        for v in caminho.windows(2){
            let s=TrechoUpro::novo(v[0],v[1],Espessura::inicial()).map_err(ErroHardwareCpro::Geometria)?;
            let nn=s.distancia().quadrado_pm2();
            if s.contem(p).map_err(ErroHardwareCpro::Geometria)?{
                let w=[i128::from(p.x)-i128::from(v[0].x),i128::from(p.y)-i128::from(v[0].y),i128::from(p.z)-i128::from(v[0].z)];
                let d=[i128::from(v[1].x)-i128::from(v[0].x),i128::from(v[1].y)-i128::from(v[0].y),i128::from(v[1].z)-i128::from(v[0].z)];
                let h=w.into_iter().zip(d).try_fold(0i128,|s,(a,b)|s.checked_add(a.checked_mul(b)?)).ok_or(ErroHardwareCpro::Capacidade)?;
                let h=u128::try_from(h).map_err(|_|ErroHardwareCpro::Trajeto)?;
                let dur=tempo_prefixo(&qs,h,nn).map_err(ErroHardwareCpro::Tempo)?;
                let t=u.nascimento.somar(dur).ok_or(ErroHardwareCpro::Capacidade)?;
                if t==u.nascimento{return Ok(Some(t));}
                primeiro=Some(primeiro.map_or(t,|x:Instante|x.min(t)));
            }
            qs.push(nn);
        }Ok(primeiro)
    }
    pub fn ocupa_ate(&self,estado:&EstadoCproCandidato,o:OrigemTransdutiva,p:Voxel,t:Instante)->Result<bool,ErroHardwareCpro>{
        Ok(self.tempo_voxel(estado,o,p)?.is_some_and(|n|n<=t))
    }
    pub fn tempos_offline(&self,c:&ConfiguracaoRilCandidata)->Result<BTreeMap<OrigemTransdutiva,TemposCproCompleta>,ErroHardwareCpro>{
        self.distal.tempos_cpro_completa(c,&self.fan).map_err(ErroHardwareCpro::Distal)
    }
}
/// S180: limites estáticos das normas geométricas, necessários
/// quando uma nova distância deve ser somada sem arredondar os
/// relógios de Cpro e da aproximação separadamente.
pub struct ComprimentosCproFixos{m:BTreeMap<OrigemTransdutiva,LimitesComprimento>}
impl ComprimentosCproFixos{
    pub fn preparar_offline(c:&ConfiguracaoRilCandidata,g:&GeometriaCproCandidata)->Result<Self,ErroHardwareCpro>{
        Ok(Self{m:g.distal.comprimentos_cpro_completa(c,&g.fan).map_err(ErroHardwareCpro::Distal)?})
    }
    pub fn serializar(&self)->Result<Vec<u8>,ErroHardwareCpro>{
        let mut b=b"V21LEN01".to_vec();b.extend(u32::try_from(self.m.len()).map_err(|_|ErroHardwareCpro::Capacidade)?.to_le_bytes());
        for (&o,l) in &self.m{
            b.push(if o.utrd==UtrdAuditiva::Esquerda{0}else{1});b.push(o.faixa);b.extend(o.ponto.to_le_bytes());
            b.push(u8::try_from(l.intervalos().len()).map_err(|_|ErroHardwareCpro::Capacidade)?);
            for &(p,a,z) in l.intervalos(){b.push(u8::try_from(p).map_err(|_|ErroHardwareCpro::Capacidade)?);b.extend(a.to_le_bytes());b.extend(z.to_le_bytes());}
        }Ok(b)
    }
    pub fn ler(c:&ConfiguracaoRilCandidata,b:&[u8],tempos:&BTreeMap<OrigemTransdutiva,TemposCproCompleta>)->Result<Self,ErroHardwareCpro>{
        if b.len()<12||&b[..8]!=b"V21LEN01"||n32(&b[8..12]) as usize!=c.raizes().len(){return Err(ErroHardwareCpro::Formato);}
        let mut pos=12;let mut m=BTreeMap::new();
        while pos<b.len(){
            let h=b.get(pos..pos+7).ok_or(ErroHardwareCpro::Formato)?;pos+=7;let o=o(h)?;
            c.raizes().consultar(o).map_err(|_|ErroHardwareCpro::Raiz)?;
            let fim=pos+(h[6] as usize)*33;
            let es=b.get(pos..fim).ok_or(ErroHardwareCpro::Formato)?.chunks_exact(33).map(|r|(u32::from(r[0]),n128(&r[1..17]),n128(&r[17..33]))).collect();pos=fim;
            let l=LimitesComprimento::de_intervalos(es).map_err(|_|ErroHardwareCpro::Formato)?;
            use crate::espaco::influencia::VelocidadeLimite as V;
            let a=l.atraso_com(&[],V::CRESCIMENTO_GUIADO_CPRO).map_err(|_|ErroHardwareCpro::Trajeto)?;
            let d=l.atraso_com(&[],V::CONDUCAO_UPRO).map_err(|_|ErroHardwareCpro::Trajeto)?;
            if tempos.get(&o)!=Some(&TemposCproCompleta{crescimento:a,conducao:d})||m.insert(o,l).is_some(){return Err(ErroHardwareCpro::Identidade);}
        }
        if m.len()!=c.raizes().len(){return Err(ErroHardwareCpro::Identidade);}Ok(Self{m})
    }
    /// Tempo da MESMA condução com extensão adicional reta de k pm,
    /// antes de arredondar. Não saltar o trajeto nem assumir que foi
    /// constituído; o mecanismo de crescimento valida k.
    pub(crate) fn limites_cpro(&self,o:OrigemTransdutiva)->Result<LimitesComprimento,ErroHardwareCpro>{self.m.get(&o).cloned().ok_or(ErroHardwareCpro::Identidade)}
    pub fn conducao_com_distancia(&self,o:OrigemTransdutiva,k:u64)->Result<Duracao,ErroHardwareCpro>{
        use crate::espaco::influencia::VelocidadeLimite as V;
        self.m.get(&o).ok_or(ErroHardwareCpro::Raiz)?.atraso_com(&[u128::from(k).pow(2)],V::CONDUCAO_UPRO).map(|a|a.duracao).map_err(|_|ErroHardwareCpro::Trajeto)
    }
}
pub fn serializar_tempos(m:&BTreeMap<OrigemTransdutiva,TemposCproCompleta>)->Result<Vec<u8>,ErroHardwareCpro>{
    let mut b=b"V21CLK01".to_vec();b.extend(u32::try_from(m.len()).map_err(|_|ErroHardwareCpro::Capacidade)?.to_le_bytes());
    for (&o,t) in m{
        b.push(if o.utrd==UtrdAuditiva::Esquerda{0}else{1});b.push(o.faixa);b.extend(o.ponto.to_le_bytes());
        for a in [t.crescimento,t.conducao]{b.extend(a.duracao.femtossegundos().to_le_bytes());b.extend(a.precisao_bits.to_le_bytes());}
    }Ok(b)
}
/// Carga de perfis estáticos previamente verificados. O manifesto
/// externo deve corresponder à geometria do mundo da sessão.
pub fn ler_tempos(c:&ConfiguracaoRilCandidata,b:&[u8])->Result<BTreeMap<OrigemTransdutiva,TemposCproCompleta>,ErroHardwareCpro>{
    if b.len()<12||&b[..8]!=b"V21CLK01"||n32(&b[8..12]) as usize!=c.raizes().len()||b.len()!=12+c.raizes().len()*46{return Err(ErroHardwareCpro::Formato);}
    let mut ret=BTreeMap::new();
    for r in b[12..].chunks_exact(46){
        let o=o(r)?;c.raizes().consultar(o).map_err(|_|ErroHardwareCpro::Raiz)?;
        let a=|p|AtrasoCertificado{duracao:Duracao::de_femtossegundos(n128(&r[p..p+16])),precisao_bits:n32(&r[p+16..p+20])};
        let t=TemposCproCompleta{crescimento:a(6),conducao:a(26)};
        let x=t.crescimento.duracao.femtossegundos();let y=t.conducao.duracao.femtossegundos();let max=y.checked_mul(10).ok_or(ErroHardwareCpro::Capacidade)?;
        if x==0||y==0||x>max||max-x>9{return Err(ErroHardwareCpro::Trajeto);}
        if ret.insert(o,t).is_some(){return Err(ErroHardwareCpro::Identidade);}
    }Ok(ret)
}
#[cfg(test)]
mod tests{
    use super::*;use super::super::{ril_configuracao::carregar_fixture,upro_tempo::atraso_por_quadrados,saidas_upro_cpro::AssociacaoSaidas};
    use crate::{medidas::DistanciaEntreVoxels,espaco::influencia::VelocidadeLimite as V};
    #[test]
    fn s180_intervalos_reutilizaveis_dos_trajetos_finais(){
        let Ok(out)=std::env::var("V21_CPRO_COMPRIMENTOS_BIN")else{return;};
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let g=GeometriaCproCandidata::ler(&c,&std::fs::read(h.join("guias-distais-s159.bin")).unwrap(),&std::fs::read(h.join("saidas-s172.bin")).unwrap(),&std::fs::read(h.join("fan-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let a=ComprimentosCproFixos::preparar_offline(&c,&g).unwrap();let b=a.serializar().unwrap();
        let l=ComprimentosCproFixos::ler(&c,&b,&tempos).unwrap();assert_eq!(l.serializar().unwrap(),b);
        let mut n=0;let mut pendentes=0;
        for o in c.raizes().iter().map(|r|r.origem){
            let d=super::super::aproximacao_nucleo_ril::aproximacao(&c,g.distal().saidas(),o).unwrap().distancia_pm;
            for k in [0,d/3,2*d/3,d]{
                let t=l.conducao_com_distancia(o,k);
                // Não forçar resolução quando os intervalos fixos
                // não bastam: registrar necessidade de referência.
                match t{
                    Ok(t)=>{
                        if k==0{assert_eq!(t,tempos[&o].conducao.duracao);}
                        assert!(t>=tempos[&o].conducao.duracao);n+=1;
                    },Err(ErroHardwareCpro::Trajeto)=>pendentes+=1,Err(e)=>panic!("{e:?}")
                }
            }
        }
        assert_eq!(n+pendentes,43462*4);std::fs::write(out,&b).unwrap();
        println!("S180 origens=43462 consultas_com_extensao={} refino_adicional={} bytes_intervalos={} (manifesto geométrico obrigatório)",n,pendentes,b.len());
    }
    #[test]
    fn s178_prefixo_fisico_todas_as_raizes_sem_ocupar_futuro(){
        let c=carregar_fixture();let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let g=std::fs::read(h.join("guias-distais-s159.bin")).unwrap();let s=std::fs::read(h.join("saidas-s172.bin")).unwrap();let f=std::fs::read(h.join("fan-s172.bin")).unwrap();
        let x=GeometriaCproCandidata::ler(&c,&g,&s,&f).unwrap();
        let mut estado=EstadoCproCandidato::novo(ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap()).unwrap();
        let mut n=0u128;let mut trace=String::new();use std::fmt::Write;
        for r in c.raizes().iter(){
            let o=r.origem;assert_eq!(x.tempo_voxel(&estado,o,r.local_cabeca).unwrap(),None);
            let a=Instante::de_femtossegundos(n+1);let u=estado.iniciar(o,a).unwrap();
            let saida=x.distal().saidas().consultar(o).unwrap().saida_local_cabeca;
            assert_eq!(x.tempo_voxel(&estado,o,r.local_cabeca).unwrap(),Some(a));
            let q=x.tempo_voxel(&estado,o,saida).unwrap();
            assert_eq!(q,Some(u.prazo_saida));
            assert!(q.unwrap()>a);
            writeln!(trace,"{:?}\t{}\t{}\t{}\t{}",o.utrd,o.faixa,o.ponto,a.femtossegundos(),q.unwrap().femtossegundos()).unwrap();
            n+=1;
        }assert_eq!(n,43462);
        println!("S178 {} raízes e saídas, registro somente após nascimento, nenhuma saída reivindicada antes de prazo",n);
        if let Ok(p)=std::env::var("V21_CPRO_PREFIXO_TRACE"){std::fs::write(p,trace).unwrap();}
    }
    #[test]
    fn s176_sessao_real_duas_apresentacoes_encontro_ponta(){
        let Ok(out)=std::env::var("V21_CPRO_EVENTOS_TRACE")else{return;};
        use crate::adam::{transducao::{hardware_v18::{HardwareAuditivoV18,HardwareBordaV18,Leitor},transdutor_candidato::TransdutorAuditivoCandidato},
            sdom::{motor_candidato::MotorCandidato,ustr_transporte_candidato::{ProcessadorUstrCandidato,PlanoCandidato,RegraTempo},
            ustr_mapa_formas::MapaFormasCandidato,ustr_material_rede::RedeMaterialCandidata,ustr_enlaces_candidatos::EnlacesCandidatos,
            ustr_territorio_inicial::TerritorioInicialCandidato,uint_estado_candidato::EstadoUintsCandidato,ustr_ownership::RegraOwnership,
            cpro_estado_candidato::{EstadoCproCandidato,LugarPonta,EncontroPonta,IncidenciaCpro}}};
        use crate::Instante;
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=carregar_fixture();let perfis=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);
        let n=l.u32().unwrap() as usize;let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];assert!(l.fim());
        let pausa=[vec![0.;96000],vec![0.;96000]];
        let mut trans=TransdutorAuditivoCandidato::novo(hw,b).unwrap();
        let mut lotes=vec![];let mut entrada=vec![];
        // Duas apresentações da mesma pressão congelada, separadas
        // por 2s de silêncio REAL de entrada, não saltar o estado do
        // transdutor. Não é rodada oficial nem estímulo de reconhecimento.
        for s in [&p,&pausa,&p]{
            let lote=trans.processar(s,s,2_000_000).unwrap();
            entrada.extend(lote.emissoes.iter().copied());lotes.push(lote);
        }
        entrada.sort_by_key(|e|(e.instante_candidato,e.origem,e.instante_bits_v18));
        let mut mapa=BTreeMap::<OrigemTransdutiva,(Instante,u64)>::new();let mut esperado=vec![];
        for e in entrada{
            let o=e.origem;let t=e.instante_candidato;let p=perfis[&o];
            let u=mapa.entry(o).or_insert((t,0));let nascimento=u.0;
            let dt=t.femtossegundos()-nascimento.femtossegundos();
            let a=nascimento.femtossegundos()+(10*dt+8)/9;let b=t.femtossegundos()+p.conducao.duracao.femtossegundos();
            let encontro=Instante::de_femtossegundos(a.min(b));
            let limite=nascimento.somar(p.crescimento.duracao).unwrap();
            esperado.push(EncontroPonta{incidencia:IncidenciaCpro{origem:o,ordinal:u.1,fonte:t,magnitude:u64::from(e.magnitude_bruta)},
                instante:encontro,lugar:if encontro<limite{LugarPonta::DentroCpro}else{LugarPonta::NaSaidaCpro}});
            u.1+=1;
        }
        let formas=MapaFormasCandidato::novo(vec![],25_000_000,1000).unwrap();
        let material=RedeMaterialCandidata::nova_inicial(&[],&[],25_000_000,1000).unwrap();
        let enlaces=EnlacesCandidatos::novo(&material);
        let territorio=TerritorioInicialCandidato::novo(vec![]).unwrap();
        let uints=EstadoUintsCandidato::novo(&formas,&territorio,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let plano=PlanoCandidato::novo(&formas,&enlaces,RegraTempo::TetoGeometricoDiretoFs).unwrap();
        let mut motor=MotorCandidato::novo(ProcessadorUstrCandidato::novo(plano),uints).unwrap();
        let ref_aprox=if std::env::var_os("V21_INCLUI_APROXIMACAO").is_some(){
            use super::super::{aproximacao_agenda_candidata::PlanoAproximacaoVaziaCandidato,saidas_upro_cpro::SaidasUprosCandidatas};
            let s=SaidasUprosCandidatas::ler_fixas(&c,&std::fs::read(h.join("saidas-s172.bin")).unwrap()).unwrap();
            let b=std::fs::read(h.join("comprimentos-s172.bin")).unwrap();
            let a=PlanoAproximacaoVaziaCandidato::novo(&c,&s,perfis.clone(),ComprimentosCproFixos::ler(&c,&b,&perfis).unwrap()).unwrap();
            let r=PlanoAproximacaoVaziaCandidato::novo(&c,&s,perfis.clone(),ComprimentosCproFixos::ler(&c,&b,&perfis).unwrap()).unwrap();
            motor.instalar_cpro_candidata(EstadoCproCandidato::novo(perfis).unwrap()).unwrap();
            motor.instalar_aproximacao_vazia(a).unwrap();Some(r)
        }else{motor.instalar_cpro_candidata(EstadoCproCandidato::novo(perfis).unwrap()).unwrap();None};
        motor.entrada_utrd_execucao(lotes,c.raizes()).unwrap();
        let mut nascimentos=BTreeMap::new();let mut obtido=Vec::new();let mut marcos=vec![];let mut encontros_aprox=vec![];
        while let Some(l)=motor.proximo().unwrap(){
            assert!(l.ustr.is_empty()&&l.uints.is_empty());
            for i in l.cpro_inicios{assert_eq!(i.instante,l.instante);assert!(nascimentos.insert(i.origem,i.instante).is_none());}
            for e in l.cpro_encontros{assert_eq!(e.instante,l.instante);obtido.push(e);}
            for m in l.aproximacao_marcos{assert_eq!(m.instante,l.instante);marcos.push(m);}
            for e in l.aproximacao_encontros{assert_eq!(e.encontro.instante,l.instante);encontros_aprox.push(e);}
        }
        assert_eq!(nascimentos.len(),mapa.len());
        for (o,(t,_)) in mapa{assert_eq!(nascimentos[&o],t);}
        let chave=|e:&EncontroPonta|(e.incidencia.origem,e.incidencia.ordinal);
        esperado.sort_by_key(chave);obtido.sort_by_key(chave);assert_eq!(esperado,obtido);
        let dentro=obtido.iter().filter(|e|e.lugar==LugarPonta::DentroCpro).count();let saida=obtido.len()-dentro;
        if let Some(r)=ref_aprox{
            use super::super::{aproximacao_agenda_candidata::TipoMarcoAproximacao,aproximacao_tempo::LugarAproximacao};
            let mut m=nascimentos.iter().flat_map(|(&o,&t)|r.marcos(o,t).unwrap()).collect::<Vec<_>>();
            let k=|m:&super::super::aproximacao_agenda_candidata::MarcoAproximacao|(m.origem,m.instante);
            m.sort_by_key(k);marcos.sort_by_key(k);assert_eq!(m,marcos);assert_eq!(m.len(),2*nascimentos.len());
            let mut a=obtido.iter().filter(|e|e.lugar==LugarPonta::NaSaidaCpro).map(|&e|r.encontro(e,nascimentos[&e.incidencia.origem]).unwrap()).collect::<Vec<_>>();
            let k=|e:&super::super::aproximacao_agenda_candidata::RegistroAproximacao|(e.incidencia.origem,e.incidencia.ordinal);
            a.sort_by_key(k);encontros_aprox.sort_by_key(k);assert_eq!(a,encontros_aprox);assert_eq!(a.len(),saida);
            let fronteiras=marcos.iter().filter(|m|m.tipo==TipoMarcoAproximacao::Fronteira).count();
            let ult=marcos.iter().map(|m|m.instante.femtossegundos()).max().unwrap();
            let dentro_approx=a.iter().filter(|e|e.encontro.lugar==LugarAproximacao::DentroAproximacao).count();
            println!("S182 marcos={} fronteiras={} ultimo_fs={} mesma_incidencia_em_aproximacao={} dentro={} (sem matéria glial, sem Uints)",marcos.len(),fronteiras,ult,a.len(),dentro_approx);
            if let Ok(p)=std::env::var("V21_APROX_EVENTOS_TRACE"){
                use std::io::Write;
                let mut tr=std::io::BufWriter::new(std::fs::File::create(p).unwrap());
                for m in marcos{writeln!(tr,"M\t{:?}\t{}\t{}\t{}\t{:?}",m.origem.utrd,m.origem.faixa,m.origem.ponto,m.instante.femtossegundos(),m.tipo).unwrap();}
                for e in encontros_aprox{let i=e.incidencia;let x=e.encontro;writeln!(tr,"E\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}",i.origem.utrd,i.origem.faixa,i.origem.ponto,i.ordinal,i.fonte.femtossegundos(),x.instante.femtossegundos(),x.distancia_pm,x.voxel,x.lugar).unwrap();}
                tr.flush().unwrap();
            }
        }else{assert!(marcos.is_empty()&&encontros_aprox.is_empty());}

        assert!(dentro>0&&saida>0);
        use std::io::Write;
        let mut tr=std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        for e in obtido{let i=e.incidencia;writeln!(tr,"{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}",i.origem.utrd,i.origem.faixa,i.origem.ponto,i.ordinal,i.fonte.femtossegundos(),e.instante.femtossegundos(),i.magnitude,e.lugar).unwrap();}
        tr.flush().unwrap();
        println!("S176 nascimentos_por_primeira_emissao={} encontros_dentro={} encontros_saida={} repasses_uint=0 repasses_ustr=0 (execução provisória, não material efetivo)",nascimentos.len(),dentro,saida);
    }
    #[test]
    fn s175_carregar_geometria_congelada_e_todos_os_relogios(){
        let Ok(out)=std::env::var("V21_CPRO_TEMPOS_BIN")else{return;};
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let c=carregar_fixture();let g=std::fs::read(h.join("guias-distais-s159.bin")).unwrap();
        let s=std::fs::read(h.join("saidas-s172.bin")).unwrap();let f=std::fs::read(h.join("fan-s172.bin")).unwrap();
        let x=GeometriaCproCandidata::ler(&c,&g,&s,&f).unwrap();
        let recomputado=GuiasDistaisCandidatas::novo_com_associacao(&c,&g,AssociacaoSaidas::CustoQuadratico).unwrap();
        let a=x.tempos_offline(&c).unwrap();
        let mut n=0;let mut alterados=0;let mut segs=0;
        for r in c.raizes().iter(){
            let o=r.origem;let ps=x.fan(o).unwrap();segs+=ps.len()-1;if ps.len()>2{alterados+=1;}
            assert_eq!(x.distal.saidas().consultar(o),recomputado.saidas().consultar(o));
            let mut q=ps.windows(2).map(|p|DistanciaEntreVoxels::medir(p[0],p[1]).unwrap().quadrado_pm2()).collect::<Vec<_>>();
            let v=(0..x.distal.pontos_n(o).unwrap()).map(|i|x.distal.ponto(o,i).unwrap()).collect::<Vec<_>>();
            for p in v.windows(2){q.push(DistanciaEntreVoxels::medir(p[0],p[1]).unwrap().quadrado_pm2());}
            let t=TemposCproCompleta{crescimento:atraso_por_quadrados(&q,V::CRESCIMENTO_GUIADO_CPRO).unwrap(),conducao:atraso_por_quadrados(&q,V::CONDUCAO_UPRO).unwrap()};
            assert_eq!(t,a[&o]);n+=1;
        }
        assert_eq!(n,43462);assert_eq!(segs,43963);
        let b=serializar_tempos(&a).unwrap();assert_eq!(ler_tempos(&c,&b).unwrap(),a);
        std::fs::write(out,&b).unwrap();println!("S175 raízes={} segmentos_fan={} trajetos_com_detorno={} relógios_comparados={} bytes={} (nenhuma Upro criada)",n,segs,alterados,n*2,b.len());
    }
}
