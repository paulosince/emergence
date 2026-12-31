//! S140: driver de transdução certificado da pressão ao quantum Utrd.
//! Processa sessão física desde repouso (offline); não promete streaming
//! de baixa latência. Cada faixa independente pode recalcular sua história
//! sob demanda; se algum quantum ficar indefinido, o lote inteiro falha
//! fechado e nenhuma emissão parcial é liberada ao Sdom.
use std::collections::BTreeMap;
use crate::Instante;
use super::{hardware_v18::{HardwareAuditivoV18,HardwareBordaV18},transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva},
    numerica_certificada::{Intervalo,ErroNumerico},coclea_certificada::{reflexo,comando},
    utrd_certificada::certificar_faixa};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EmissaoUtrdCertificada{origem:OrigemTransdutiva,instante:Instante}
impl EmissaoUtrdCertificada{
    pub fn origem(&self)->OrigemTransdutiva{self.origem}
    pub fn instante(&self)->Instante{self.instante}
    pub fn magnitude_bruta(&self)->u8{1}
    /// Somente leitura de checkpoint íntegro do universo já certificado.
    /// A prova original e o hash do insumo precisam ser verificados pelo
    /// coordenador; isto não calcula nem certifica novo cruzamento.
    pub(crate) fn de_checkpoint(origem:OrigemTransdutiva,instante:Instante)->Self{Self{origem,instante}}
}
#[derive(Clone,Debug)]
pub struct LoteUtrdCertificado{
    emissoes:Vec<EmissaoUtrdCertificada>,pub precisao_faixas:[[u32;64];2],pub reservas_bloqueadas:u64,
    pub n_amostras:usize,
}
impl LoteUtrdCertificado{
    pub fn emissoes(&self)->&[EmissaoUtrdCertificada]{&self.emissoes}
    pub(crate) fn tomar_emissoes(self)->Vec<EmissaoUtrdCertificada>{self.emissoes}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FalhaCertificacao{pub ouvido:usize,pub faixa:usize,pub erro:ErroNumerico}
pub struct TransdutorCertificado{hw:HardwareAuditivoV18,borda:HardwareBordaV18}
impl TransdutorCertificado{
    pub fn novo(hw:HardwareAuditivoV18,borda:HardwareBordaV18)->Result<Self,ErroNumerico>{
        if hw.coclea.faixas.len()!=64||hw.reflexo.faixas.len()!=64||borda.pontos.len()!=64
            ||borda.pontos.iter().map(Vec::len).sum::<usize>()!=21731{return Err(ErroNumerico::Dados);}
        Ok(Self{hw,borda})
    }
    pub fn certificar(&self,pre:&[Vec<f64>;2],micro:&[Vec<f64>;2],inicial:u32,maximo:u32,cap_faixa:usize)->Result<LoteUtrdCertificado,FalhaCertificacao>{
        let n=pre[0].len();
        if n==0||pre.iter().chain(micro).any(|v|v.len()!=n||v.iter().any(|x|!x.is_finite())){
            return Err(FalhaCertificacao{ouvido:0,faixa:0,erro:ErroNumerico::Dados});
        }
        // Reutilizar a história comum do reflexo por precisão; não
        // reutilizar aproximados em uma etapa de maior precisão.
        let mut niveis:BTreeMap<u32,Vec<Intervalo>>=BTreeMap::new();
        let mut lote=LoteUtrdCertificado{emissoes:vec![],precisao_faixas:[[0;64];2],reservas_bloqueadas:0,n_amostras:n};
        for ear in 0..2{for faixa in 0..64{
            let falha=|erro|FalhaCertificacao{ouvido:ear,faixa,erro};
            let out=certificar_faixa(&self.borda.pontos[faixa],self.borda.calibracao,inicial,maximo,cap_faixa,|p|{
                if !niveis.contains_key(&p){niveis.insert(p,reflexo(&self.hw.reflexo,pre,p)?);}
                comando(&self.hw.coclea,&self.hw.reflexo,faixa,&micro[ear],&niveis[&p],p)
            }).map_err(falha)?;
            lote.precisao_faixas[ear][faixa]=out.precisao_bits;
            lote.reservas_bloqueadas=lote.reservas_bloqueadas.checked_add(out.bloqueadas_reserva).ok_or_else(||falha(ErroNumerico::Capacidade))?;
            lote.emissoes.try_reserve(out.emissoes.len()).map_err(|_|falha(ErroNumerico::Capacidade))?;
            let utrd=if ear==0{UtrdAuditiva::Esquerda}else{UtrdAuditiva::Direita};
            for e in out.emissoes{
                lote.emissoes.push(EmissaoUtrdCertificada{origem:OrigemTransdutiva{utrd,faixa:faixa as u8,ponto:e.ponto()},instante:e.instante()});
            }
        }}
        Ok(lote)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::adam::transducao::{hardware_v18::Leitor,transdutor_candidato::TransdutorAuditivoCandidato};
    #[test]
    fn s209_auditoria_independente_do_novo_relogio_amostral(){
        let Ok(path)=std::env::var("V21_S209_AUDITORIA")else{return;};
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let mut a=TransdutorAuditivoCandidato::novo_relogio_amostral(hw.clone(),b.clone()).unwrap();
        let lote=a.processar(&p,&p,500000).unwrap();
        let mut m=BTreeMap::<OrigemTransdutiva,Vec<Instante>>::new();
        for e in lote.emissoes{m.entry(e.origem).or_default().push(e.instante_candidato);}
        let r=TransdutorCertificado::novo(hw,b).unwrap().certificar(&p,&p,96,4096,500000).unwrap();
        let mut cert=BTreeMap::<OrigemTransdutiva,Vec<Instante>>::new();for e in r.emissoes(){cert.entry(e.origem()).or_default().push(e.instante());}
        let mut ids=std::collections::BTreeSet::new();ids.extend(m.keys().copied());ids.extend(cert.keys().copied());
        let(mut faltam,mut sobram,mut dif,mut max)=(0usize,0usize,0usize,0u128);
        let mut tab=String::from("lado\tfaixa\tponto\tordinal\texecucao_fs\tcertificado_fs\n");use std::fmt::Write;
        for o in ids{
            let a=m.entry(o).or_default();let b=cert.entry(o).or_default();a.sort_unstable();b.sort_unstable();
            faltam+=b.len().saturating_sub(a.len());sobram+=a.len().saturating_sub(b.len());
            for i in 0..a.len().max(b.len()){
                if a.get(i)!=b.get(i){
                    if let (Some(a),Some(b))=(a.get(i),b.get(i)){dif+=1;max=max.max(a.femtossegundos().abs_diff(b.femtossegundos()));}
                    let fs=|x:Option<&Instante>|x.map_or("-".into(),|t|t.femtossegundos().to_string());
                    writeln!(tab,"{:?}\t{}\t{}\t{}\t{}\t{}",o.utrd,o.faixa,o.ponto,i,fs(a.get(i)),fs(b.get(i))).unwrap();
                }
            }
        }
        std::fs::write(path,tab).unwrap();
        println!("S209 execução_amostral={} certificado={} faltam={} sobram={} diferencas_fs={} max_fs={} (auditoria, não valida rodada)",m.values().map(Vec::len).sum::<usize>(),r.emissoes().len(),faltam,sobram,dif,max);
    }
    #[test]
    fn s164_certificar_trilha_de_execucao_congelada_offline(){
        let Ok(trace)=std::env::var("V21_EXECUCAO_UTRD_TRACE")else{return;};
        use crate::adam::transducao::origens_fisicas::CatalogoRaizesCandidato;
        let raiz=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let h=raiz.join("oficial-rust/ensaios/transducao-v18-rust/hardware");
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let catalogo=CatalogoRaizesCandidato::ler_referencia_v20(&std::fs::read(raiz.join("bancada-v20/v19-origens.bin")).unwrap(),&b).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);
        let n=l.u32().unwrap() as usize;let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];assert!(l.fim());
        // A trilha de execução é evidência independente. Validar
        // schema, identidade, magnitude, posição e timestamp de borda
        // antes da comparação. Nunca reescrever o trace bruto.
        let mut old=BTreeMap::<OrigemTransdutiva,Vec<Instante>>::new();
        let dados=std::fs::read_to_string(trace).unwrap();let mut linhas=dados.lines();
        assert_eq!(linhas.next(),Some("V21_UTRD_EXECUCAO/1\t0\t1920\t3840\t7680"));assert_eq!(n,7680);
        for line in linhas{
            let f=line.split('\t').collect::<Vec<_>>();assert_eq!(f.len(),10);
            let utrd=match f[0]{"Esquerda"=>UtrdAuditiva::Esquerda,"Direita"=>UtrdAuditiva::Direita,_=>panic!("lado")};
            let origem=OrigemTransdutiva{utrd,faixa:f[1].parse().unwrap(),ponto:f[2].parse().unwrap()};
            let t=Instante::de_femtossegundos(f[3].parse().unwrap());
            let bits=u64::from_str_radix(f[4],16).unwrap();let q=crate::adam::transducao::quanta::teto_fs(bits).unwrap();
            assert_eq!(t,q.instante);assert_eq!(f[5].parse::<u8>().unwrap(),u8::from(q.arredondado));assert_eq!(f[6],"1");
            let v=catalogo.consultar(origem).unwrap().local_cabeca;
            assert_eq!([v.x,v.y,v.z],[f[7].parse::<i64>().unwrap(),f[8].parse::<i64>().unwrap(),f[9].parse::<i64>().unwrap()]);
            old.entry(origem).or_default().push(t);
        }
        let r=TransdutorCertificado::novo(hw,b).unwrap().certificar(&p,&p,96,4096,500000).unwrap();
        let mut new=BTreeMap::<OrigemTransdutiva,Vec<Instante>>::new();
        for e in r.emissoes(){assert_eq!(e.magnitude_bruta(),1);new.entry(e.origem()).or_default().push(e.instante());}
        let mut origens=std::collections::BTreeSet::new();origens.extend(old.keys().copied());origens.extend(new.keys().copied());
        let mut diferencas=String::from("lado\tfaixa\tponto\tordinal\texecucao_fs\tcertificado_fs\n");
        use std::fmt::Write;
        let(mut faltam,mut sobram,mut diferentes,mut max_delta)=(0usize,0usize,0usize,0u128);
        for o in origens{
            let v=old.entry(o).or_default();let w=new.entry(o).or_default();v.sort_unstable();w.sort_unstable();
            faltam+=w.len().saturating_sub(v.len());sobram+=v.len().saturating_sub(w.len());
            for i in 0..v.len().max(w.len()){
                if v.get(i)!=w.get(i){
                    if let (Some(a),Some(b))=(v.get(i),w.get(i)){diferentes+=1;max_delta=max_delta.max(a.femtossegundos().abs_diff(b.femtossegundos()));}
                    let tr=|x:Option<&Instante>|x.map_or("-".into(),|t|t.femtossegundos().to_string());
                    writeln!(diferencas,"{:?}\t{}\t{}\t{}\t{}\t{}",o.utrd,o.faixa,o.ponto,i,tr(v.get(i)),tr(w.get(i))).unwrap();
                }
            }
        }
        let igual=faltam==0&&sobram==0&&diferentes==0;
        println!("S164 offline certificados={} execução={} faltam={} sobram={} instantes_diferentes={} delta_max_fs={} igualdade_exata={} (divergência exige investigação causal antes de validar rodada)",r.emissoes().len(),old.values().map(Vec::len).sum::<usize>(),faltam,sobram,diferentes,max_delta,igual);
        if let Ok(path)=std::env::var("V21_AUDITORIA_DIFF"){std::fs::write(path,diferencas).unwrap();}
        // Não assertar igualdade como se a execução já fosse certificada:
        // a saída é relatório de divergências, a rodada NÃO é validada.
    }
    #[test]
    fn s140_pressao_ate_quantum_certificado(){
        let (Ok(fp),Ok(bp))=(std::env::var("V18_FILTRO_REFERENCIA"),std::env::var("V18_HARDWARE_BORDA"))else{return;};
        let dados=std::fs::read(fp).unwrap();let mut l=Leitor::novo(&dados);
        let hw=HardwareAuditivoV18::ler_prefixo(&mut l).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(bp).unwrap()).unwrap();
        assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let n=std::env::var("V18_AMOSTRAS_CERTIFICAR").ok().map(|s|s.parse::<usize>().unwrap()).unwrap_or(n);
        let p=[p[0][..n].to_vec(),p[1][..n].to_vec()];
        let mut legado=TransdutorAuditivoCandidato::novo(hw.clone(),b.clone()).unwrap();
        let velho=legado.processar(&p,&p,500000).unwrap();
        let trans=TransdutorCertificado::novo(hw,b).unwrap();
        let inicial=std::env::var("V18_BITS_INICIAIS").ok().map(|s|s.parse::<u32>().unwrap()).unwrap_or(96);
        let r=trans.certificar(&p,&p,inicial,4096,500000).unwrap();
        println!("S140 amostras={} certificados={} legado={} bloqueadas={} precisao={:?}",n,r.emissoes.len(),velho.emissoes.len(),r.reservas_bloqueadas,r.precisao_faixas);
        assert!(!r.emissoes.is_empty());
        let mut old=BTreeMap::<OrigemTransdutiva,Vec<Instante>>::new();
        let mut new=BTreeMap::<OrigemTransdutiva,Vec<Instante>>::new();
        for e in velho.emissoes{old.entry(e.origem).or_default().push(e.instante_candidato);}
        for e in &r.emissoes{new.entry(e.origem()).or_default().push(e.instante());}
        let (mut dif_origem,mut dif_len,mut dif_t,mut max_t)=(0,0,0,0);
        for(k,v)in &new{
            if let Some(o)=old.get(k){dif_len+=usize::from(v.len()!=o.len());for(a,b)in v.iter().zip(o){
                let d=a.femtossegundos().abs_diff(b.femtossegundos());dif_t+=usize::from(d!=0);max_t=max_t.max(d);
            }}else{dif_origem+=1;}
        }
        dif_origem+=old.keys().filter(|k|!new.contains_key(k)).count();
        println!("S140 contraste legado: origem_ausente={} contagem_origem_diff={} instante_diff={} max_delta_fs={}",dif_origem,dif_len,dif_t,max_t);
        // Não é condição para aprovar o resultado: diferenças históricas
        // são objeto do relatório, não alvo de ajuste de parâmetros.
        if let Ok(path)=std::env::var("V18_CERT_TRACE"){
            use std::io::Write;
            let mut f=std::io::BufWriter::new(std::fs::File::create(path).unwrap());
            for e in &r.emissoes{writeln!(f,"{:?}\t{}\t{}\t{}",e.origem.utrd,e.origem.faixa,e.origem.ponto,e.instante.femtossegundos()).unwrap();}
        }
        // S141: mesmo lote certificado na agenda única já existente,
        // com Sdom vazio. Não inventar nascimento, ligação ou chegada Uint.
        use crate::adam::sdom::{motor_candidato::{MotorCandidato,ErroMotor},
            ustr_transporte_candidato::{ProcessadorUstrCandidato,PlanoCandidato,RegraTempo},
            ustr_mapa_formas::MapaFormasCandidato,ustr_material_rede::RedeMaterialCandidata,
            ustr_enlaces_candidatos::EnlacesCandidatos,ustr_territorio_inicial::TerritorioInicialCandidato,
            uint_estado_candidato::EstadoUintsCandidato,ustr_ownership::RegraOwnership};
        let formas=MapaFormasCandidato::novo(vec![],25_000_000,1000).unwrap();
        let material=RedeMaterialCandidata::nova_inicial(&[],&[],25_000_000,1000).unwrap();
        let enlaces=EnlacesCandidatos::novo(&material);
        let territorio=TerritorioInicialCandidato::novo(vec![]).unwrap();
        let uints=EstadoUintsCandidato::novo(&formas,&territorio,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let plano=PlanoCandidato::novo(&formas,&enlaces,RegraTempo::TetoGeometricoDiretoFs).unwrap();
        let mut motor=MotorCandidato::novo(ProcessadorUstrCandidato::novo(plano),uints).unwrap();
        let mut esperado=r.emissoes.clone();let duplicado=r.clone();
        motor.entrada_utrd_certificada(r).unwrap();
        assert_eq!(motor.entrada_utrd_certificada(duplicado),Err(ErroMotor::UtrdJaInstalada));
        let mut obtido=vec![];let mut ultimo=None;
        while let Some(lote)=motor.proximo().unwrap(){
            assert!(ultimo.is_none_or(|t|t<lote.instante));ultimo=Some(lote.instante);
            assert!(lote.ustr.is_empty()&&lote.uints.is_empty());
            for e in lote.utrd_na_fronteira{assert_eq!(lote.instante,e.instante());obtido.push(e);}
        }
        // Ordem dentro do mesmo quantum não produz ordem causal.
        esperado.sort_by_key(|e|(e.instante(),e.origem()));
        obtido.sort_by_key(|e|(e.instante(),e.origem()));
        assert_eq!(esperado,obtido);
        println!("S141 relógio comum recebeu {} emissões certificadas sem inventar repasse Upro",obtido.len());
    }
}
