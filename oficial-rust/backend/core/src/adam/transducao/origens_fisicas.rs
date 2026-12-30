//! S142 — catálogo de raízes potenciais das Upros transdutivas.
//! Reutiliza a geometria espiral bilateral V20 (arquivo V19 de referência)
//! e a convenção histórica bandix[faixa][ponto] do controle de crescimento.
//! A posição é hardware candidato do robô, não anatomia medida nem Upro
//! constituída. Não usa limiar, evento ou conteúdo para escolher voxel.
//! Origem local à cabeça; nenhuma rotação ou dinâmica de pose é presumida.
use std::collections::{BTreeMap,BTreeSet};
use crate::Voxel;
use super::{hardware_v18::HardwareBordaV18,transdutor_candidato::{OrigemTransdutiva,UtrdAuditiva}};
const N_EAR:usize=21731;
const PM_MM:i64=1_000_000_000;
// Bancada V20 mapa-sdom.json: coordenadas RAS [direita, anterior, superior]
// das cócleas, [−42,0,10] e [+42,0,10] mm. Geometria de robô provisória,
// não marco neuroanatômico medido. Âncora do arquivo antigo = −49 mm.
const COCHLEA_LATERAL_MM:i64=42;
const COCHLEA_SUPERIOR_MM:i64=10;
const ANCHOR_X_MM:i64=-49;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroOrigemFisica{Formato,Quantidade,Faixa,Capacidade,CoordenadaNaoFinita,OrigemAusente,ColisaoDeCentro}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RaizTransdutivaCandidata{
    pub origem:OrigemTransdutiva,
    pub local_cabeca:Voxel,
    /// Índice da linha no arquivo de geometria; trilha de proveniência.
    pub indice_geometria:u32,
    pub bits_mm_referencia:[u32;3],
}
impl RaizTransdutivaCandidata{
    /// Só para pose neutra sem rotação: a dinâmica deverá usar a
    /// transformação de corpo do instante em que a origem é consultada.
    pub fn mundo_pose_neutra(self,centro_cabeca:Voxel)->Result<Voxel,ErroOrigemFisica>{
        centro_cabeca.deslocar(self.local_cabeca.x,self.local_cabeca.y,self.local_cabeca.z).ok_or(ErroOrigemFisica::Capacidade)
    }
}
#[derive(Clone,Debug)]
pub struct CatalogoRaizesCandidato{raizes:BTreeMap<OrigemTransdutiva,RaizTransdutivaCandidata>}
/// Converte o valor binário32 ORIGINAL em mm para o centro de voxel
/// mais próximo, empate par, usando apenas inteiros. A escolha de grade
/// representa um dado geométrico antigo de precisão finita, não uma
/// decisão temporal/causal e não aumenta sua precisão física.
fn mm_bits_para_pm(bits:u32)->Result<i64,ErroOrigemFisica>{
    let neg=bits>>31!=0;let exp=((bits>>23)&255) as i32;let frac=bits&0x7fffff;
    if exp==255{return Err(ErroOrigemFisica::CoordenadaNaoFinita);}
    let(m,e)=if exp==0{(u128::from(frac),-149)}else{(u128::from(frac|(1<<23)),exp-127-23)};
    let n=m.checked_mul(PM_MM as u128).ok_or(ErroOrigemFisica::Capacidade)?;
    let v=if e>=0{
        let f=1u128.checked_shl(e as u32).ok_or(ErroOrigemFisica::Capacidade)?;
        n.checked_mul(f).ok_or(ErroOrigemFisica::Capacidade)?
    }else{
        let s=(-e) as u32;
        if s>=128{0}else{
            let q=n>>s;let r=n&((1u128<<s)-1);let meio=1u128<<(s-1);
            q.checked_add(u128::from(r>meio||(r==meio&&(q&1)!=0))).ok_or(ErroOrigemFisica::Capacidade)?
        }
    };
    let signed=i128::try_from(v).map_err(|_|ErroOrigemFisica::Capacidade)?;
    i64::try_from(if neg{-signed}else{signed}).map_err(|_|ErroOrigemFisica::Capacidade)
}
impl CatalogoRaizesCandidato{
    pub fn ler_referencia_v20(bytes:&[u8],hardware:&HardwareBordaV18)->Result<Self,ErroOrigemFisica>{
        if bytes.len()!=N_EAR*13{return Err(ErroOrigemFisica::Formato);}
        if hardware.pontos.len()!=64||hardware.pontos.iter().map(Vec::len).sum::<usize>()!=N_EAR{return Err(ErroOrigemFisica::Quantidade);}
        let mut idx=[0u32;64];let mut raizes=BTreeMap::new();let mut centros=BTreeSet::new();
        for i in 0..N_EAR{
            let faixa=bytes[N_EAR*12+i] as usize;
            if faixa>=64{return Err(ErroOrigemFisica::Faixa);}
            let p=idx[faixa];idx[faixa]=p.checked_add(1).ok_or(ErroOrigemFisica::Capacidade)?;
            if p as usize>=hardware.pontos[faixa].len(){return Err(ErroOrigemFisica::Quantidade);}
            let raw:[u32;3]=std::array::from_fn(|a|u32::from_le_bytes(bytes[i*12+a*4..i*12+a*4+4].try_into().unwrap()));
            let right_ref=mm_bits_para_pm(raw[0])?;
            let up=mm_bits_para_pm(raw[1])?;
            let posterior=mm_bits_para_pm(raw[2])?;
            let xr=right_ref.checked_sub(ANCHOR_X_MM*PM_MM).ok_or(ErroOrigemFisica::Capacidade)?;
            // Eixos Rust: x anterior, y esquerda, z superior.
            // Cena V20: [direita, superior, posterior]. Reflexão bilateral
            // exata em inteiros, sem aplicar aritmética float ao mundo.
            let x=posterior.checked_neg().ok_or(ErroOrigemFisica::Capacidade)?;
            let yl=(COCHLEA_LATERAL_MM*PM_MM).checked_sub(xr).ok_or(ErroOrigemFisica::Capacidade)?;
            let z=(COCHLEA_SUPERIOR_MM*PM_MM).checked_add(up).ok_or(ErroOrigemFisica::Capacidade)?;
            for (utrd,y) in [(UtrdAuditiva::Esquerda,yl),(UtrdAuditiva::Direita,yl.checked_neg().ok_or(ErroOrigemFisica::Capacidade)?)]{
                let local=Voxel::novo(x,y,z);
                if !centros.insert((x,y,z)){return Err(ErroOrigemFisica::ColisaoDeCentro);}
                let origem=OrigemTransdutiva{utrd,faixa:faixa as u8,ponto:p};
                raizes.insert(origem,RaizTransdutivaCandidata{origem,local_cabeca:local,indice_geometria:i as u32,bits_mm_referencia:raw});
            }
        }
        if idx.iter().zip(&hardware.pontos).any(|(&a,b)|a as usize!=b.len())||raizes.len()!=2*N_EAR{return Err(ErroOrigemFisica::Quantidade);}
        Ok(Self{raizes})
    }
    pub fn consultar(&self,origem:OrigemTransdutiva)->Result<RaizTransdutivaCandidata,ErroOrigemFisica>{
        self.raizes.get(&origem).copied().ok_or(ErroOrigemFisica::OrigemAusente)
    }
    pub fn len(&self)->usize{self.raizes.len()}
    pub fn iter(&self)->impl Iterator<Item=RaizTransdutivaCandidata>+'_ {self.raizes.values().copied()}
    /// Distâncias entre centros abaixo do diâmetro basal de Upro.
    /// Necessária revisão geométrica caso apareça: não movimentar raiz
    /// para ajustar. A ausência NÃO certifica cilindro/trajeto material.
    pub fn pares_proximos(&self,dist_pm:i64)->Result<Vec<(OrigemTransdutiva,OrigemTransdutiva)>,ErroOrigemFisica>{
        if dist_pm<=0{return Err(ErroOrigemFisica::Formato);}
        let mut grid:BTreeMap<(i64,i64,i64),Vec<RaizTransdutivaCandidata>>=BTreeMap::new();
        let mut out=vec![];let d2=i128::from(dist_pm)*i128::from(dist_pm);
        for r in self.iter(){
            let v=r.local_cabeca;let cell=(v.x.div_euclid(dist_pm),v.y.div_euclid(dist_pm),v.z.div_euclid(dist_pm));
            for dx in -1..=1{for dy in -1..=1{for dz in -1..=1{
                let q=(cell.0.checked_add(dx).ok_or(ErroOrigemFisica::Capacidade)?,cell.1.checked_add(dy).ok_or(ErroOrigemFisica::Capacidade)?,cell.2.checked_add(dz).ok_or(ErroOrigemFisica::Capacidade)?);
                if let Some(outras)=grid.get(&q){for a in outras{
                    let w=a.local_cabeca;let delta=[i128::from(v.x)-i128::from(w.x),i128::from(v.y)-i128::from(w.y),i128::from(v.z)-i128::from(w.z)];
                    let n=delta.into_iter().try_fold(0i128,|s,x|x.checked_mul(x).and_then(|v|s.checked_add(v))).ok_or(ErroOrigemFisica::Capacidade)?;
                    if n<d2{out.push((a.origem,r.origem));}
                }}
            }}}
            grid.entry(cell).or_default().push(r);
        }
        Ok(out)
    }
}
/// S163: emissão de execução PROVISÓRIA, não certificada. Mantém
/// bits originais e o quantum candidato para confronto offline.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EmissaoNaRaizExecucao{
    evento:super::transdutor_candidato::EmissaoUtrdCandidata,
    raiz:RaizTransdutivaCandidata,
}
impl EmissaoNaRaizExecucao{
    pub fn evento(&self)->super::transdutor_candidato::EmissaoUtrdCandidata{self.evento}
    pub fn raiz(&self)->RaizTransdutivaCandidata{self.raiz}
}
impl CatalogoRaizesCandidato{
    pub fn localizar_execucao(&self,evento:super::transdutor_candidato::EmissaoUtrdCandidata)->Result<EmissaoNaRaizExecucao,ErroOrigemFisica>{
        let raiz=self.consultar(evento.origem)?;
        Ok(EmissaoNaRaizExecucao{evento,raiz})
    }
}
/// S143: uma emissão certificada localizada na sua raiz potencial.
/// A posição não é escolhida pelo conteúdo; consulta identidade fixa.
/// A emissão ainda não é repasse Upro e não possui destino Uint.
#[cfg(feature="certificacao-numerica")]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EmissaoNaRaizCandidata{
    evento:super::transdutor_certificado::EmissaoUtrdCertificada,
    raiz:RaizTransdutivaCandidata,
}
#[cfg(feature="certificacao-numerica")]
impl EmissaoNaRaizCandidata{
    pub fn evento(&self)->super::transdutor_certificado::EmissaoUtrdCertificada{self.evento}
    pub fn raiz(&self)->RaizTransdutivaCandidata{self.raiz}
}
#[cfg(feature="certificacao-numerica")]
impl CatalogoRaizesCandidato{
    pub fn localizar(&self,evento:super::transdutor_certificado::EmissaoUtrdCertificada)->Result<EmissaoNaRaizCandidata,ErroOrigemFisica>{
        let raiz=self.consultar(evento.origem())?;
        Ok(EmissaoNaRaizCandidata{evento,raiz})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn s142_referencia_todos_os_pontos_e_reflexao(){
        let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let bytes=std::fs::read(root.join("bancada-v20/v19-origens.bin")).unwrap();
        let b=std::fs::read(root.join("oficial-rust/ensaios/transducao-v18-rust/hardware/hardware-borda.bin")).unwrap();
        let hw=HardwareBordaV18::ler(&b).unwrap();
        let c=CatalogoRaizesCandidato::ler_referencia_v20(&bytes,&hw).unwrap();
        assert_eq!(c.len(),43462);
        for f in 0..64{for i in 0..hw.pontos[f].len(){
            let e=c.consultar(OrigemTransdutiva{utrd:UtrdAuditiva::Esquerda,faixa:f as u8,ponto:i as u32}).unwrap();
            let d=c.consultar(OrigemTransdutiva{utrd:UtrdAuditiva::Direita,faixa:f as u8,ponto:i as u32}).unwrap();
            assert_eq!(e.bits_mm_referencia,d.bits_mm_referencia);
            assert_eq!(e.local_cabeca,Voxel::novo(d.local_cabeca.x,-d.local_cabeca.y,d.local_cabeca.z));
            assert!(e.local_cabeca.y>0&&d.local_cabeca.y<0);
        }}
        let pares=c.pares_proximos(crate::adam::sdom::parametros::UPRO_DIAMETRO_INICIAL_PM).unwrap();
        println!("S142 catalogo={} pares_centros_abaixo_diametro={} (precondição, não certificado de ocupação)",c.len(),pares.len());
        let mut trace=String::new();use std::fmt::Write;
        for r in c.iter(){writeln!(trace,"{:?}\t{}\t{}\t{}\t{}\t{}\t{}",r.origem.utrd,r.origem.faixa,r.origem.ponto,r.indice_geometria,r.local_cabeca.x,r.local_cabeca.y,r.local_cabeca.z).unwrap();}
        if let Ok(path)=std::env::var("V21_ORIGENS_TRACE"){std::fs::write(path,trace).unwrap();}
        assert_eq!(mm_bits_para_pm(1.0f32.to_bits()),Ok(PM_MM));assert_eq!(mm_bits_para_pm((-0.5f32).to_bits()),Ok(-500_000_000));
    }
    #[test]
    fn s163_execucao_na_agenda_sem_certificador_com_trilha_offline(){
        use crate::adam::{transducao::{hardware_v18::{HardwareAuditivoV18,Leitor},transdutor_candidato::{TransdutorAuditivoCandidato,LoteUtrdCandidato}},
            sdom::{motor_candidato::{MotorCandidato,ErroMotor},
            ustr_transporte_candidato::{ProcessadorUstrCandidato,PlanoCandidato,RegraTempo},
            ustr_mapa_formas::MapaFormasCandidato,ustr_material_rede::RedeMaterialCandidata,
            ustr_enlaces_candidatos::EnlacesCandidatos,ustr_territorio_inicial::TerritorioInicialCandidato,
            uint_estado_candidato::EstadoUintsCandidato,ustr_ownership::RegraOwnership}};
        let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let h=root.join("oficial-rust/ensaios/transducao-v18-rust/hardware");
        let bytes=std::fs::read(root.join("bancada-v20/v19-origens.bin")).unwrap();
        let borda=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let catalogo=CatalogoRaizesCandidato::ler_referencia_v20(&bytes,&borda).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);
        let n=l.u32().unwrap() as usize;let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];assert!(l.fim());assert_eq!(n,7680);
        let mut trans=TransdutorAuditivoCandidato::novo(hw,borda).unwrap();
        let mut lotes=vec![];let mut esperado=vec![];
        for (ini,fim) in [(0,1920),(1920,3840),(3840,7680)]{
            let x=[p[0][ini..fim].to_vec(),p[1][ini..fim].to_vec()];
            let lote=trans.processar(&x,&x,500000).unwrap();
            for &e in &lote.emissoes{esperado.push(catalogo.localizar_execucao(e).unwrap());}
            lotes.push(lote);
        }
        let formas=MapaFormasCandidato::novo(vec![],25_000_000,1000).unwrap();
        let material=RedeMaterialCandidata::nova_inicial(&[],&[],25_000_000,1000).unwrap();
        let enlaces=EnlacesCandidatos::novo(&material);
        let territorio=TerritorioInicialCandidato::novo(vec![]).unwrap();
        let uints=EstadoUintsCandidato::novo(&formas,&territorio,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let plano=PlanoCandidato::novo(&formas,&enlaces,RegraTempo::TetoGeometricoDiretoFs).unwrap();
        let mut motor=MotorCandidato::novo(ProcessadorUstrCandidato::novo(plano),uints).unwrap();
        assert_eq!(motor.entrada_utrd_execucao(vec![LoteUtrdCandidato{inicio_amostras:1,fim_amostras:2,emissoes:vec![]}],&catalogo),Err(ErroMotor::LoteUtrdInvalido));
        motor.entrada_utrd_execucao(lotes,&catalogo).unwrap();
        assert_eq!(motor.entrada_utrd_execucao(vec![],&catalogo),Err(ErroMotor::UtrdJaInstalada));
        let mut obtido=Vec::new();
        while let Some(l)=motor.proximo().unwrap(){
            assert!(l.ustr.is_empty()&&l.uints.is_empty());
            for e in l.utrd_execucao{assert_eq!(e.evento().instante_candidato,l.instante);obtido.push(e);}
        }
        let chave=|e:&EmissaoNaRaizExecucao|(e.evento().instante_candidato,e.evento().origem,e.evento().instante_bits_v18);
        esperado.sort_by_key(chave);obtido.sort_by_key(chave);assert_eq!(esperado,obtido);assert_eq!(obtido.len(),349424);
        if let Ok(path)=std::env::var("V21_EXECUCAO_UTRD_TRACE"){
            use std::io::Write;
            let mut f=std::io::BufWriter::new(std::fs::File::create(path).unwrap());writeln!(f,"V21_UTRD_EXECUCAO/1\t0\t1920\t3840\t7680").unwrap();
            for e in &obtido{
                let v=e.evento();let p=e.raiz().local_cabeca;
                writeln!(f,"{:?}\t{}\t{}\t{}\t{:016x}\t{}\t{}\t{}\t{}\t{}",v.origem.utrd,v.origem.faixa,v.origem.ponto,v.instante_candidato.femtossegundos(),v.instante_bits_v18,u8::from(v.quantizacao_necessaria),v.magnitude_bruta,p.x,p.y,p.z).unwrap();
            }
            f.flush().unwrap();
        }
        println!("S163 {} emissões PROVISÓRIAS admitidas no relógio comum; auditoria certificada posterior necessária, não constitui Upro/Uint",obtido.len());
    }
    #[cfg(feature="certificacao-numerica")]
    #[test]
    fn s143_emissao_certificada_localizada_no_relogio_comum(){
        use crate::adam::{transducao::{hardware_v18::{HardwareAuditivoV18,Leitor},transdutor_certificado::TransdutorCertificado},
            sdom::{motor_candidato::{MotorCandidato,ErroMotor},
            ustr_transporte_candidato::{ProcessadorUstrCandidato,PlanoCandidato,RegraTempo},
            ustr_mapa_formas::MapaFormasCandidato,ustr_material_rede::RedeMaterialCandidata,
            ustr_enlaces_candidatos::EnlacesCandidatos,ustr_territorio_inicial::TerritorioInicialCandidato,
            uint_estado_candidato::EstadoUintsCandidato,ustr_ownership::RegraOwnership}};
        let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let h=root.join("oficial-rust/ensaios/transducao-v18-rust/hardware");
        let bytes=std::fs::read(root.join("bancada-v20/v19-origens.bin")).unwrap();
        let borda=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let catalogo=CatalogoRaizesCandidato::ler_referencia_v20(&bytes,&borda).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);
        let n=l.u32().unwrap() as usize;let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];assert!(l.fim());
        let p=[p[0][..512].to_vec(),p[1][..512].to_vec()];
        let trans=TransdutorCertificado::novo(hw,borda).unwrap();
        let lote=trans.certificar(&p,&p,96,4096,500000).unwrap();assert!(!lote.emissoes().is_empty());
        let mut esperado=lote.emissoes().iter().map(|&e|catalogo.localizar(e).unwrap()).collect::<Vec<_>>();
        let duplicado=lote.clone();
        let formas=MapaFormasCandidato::novo(vec![],25_000_000,1000).unwrap();
        let material=RedeMaterialCandidata::nova_inicial(&[],&[],25_000_000,1000).unwrap();
        let enlaces=EnlacesCandidatos::novo(&material);
        let territorio=TerritorioInicialCandidato::novo(vec![]).unwrap();
        let uints=EstadoUintsCandidato::novo(&formas,&territorio,RegraOwnership::Centro,25_000_000,1000).unwrap();
        let plano=PlanoCandidato::novo(&formas,&enlaces,RegraTempo::TetoGeometricoDiretoFs).unwrap();
        let mut motor=MotorCandidato::novo(ProcessadorUstrCandidato::novo(plano),uints).unwrap();
        motor.entrada_utrd_com_raizes(lote,&catalogo).unwrap();
        assert_eq!(motor.entrada_utrd_certificada(duplicado),Err(ErroMotor::UtrdJaInstalada));
        let mut obtido=Vec::new();
        while let Some(l)=motor.proximo().unwrap(){
            assert!(l.utrd_na_fronteira.is_empty()&&l.ustr.is_empty()&&l.uints.is_empty());
            for e in l.utrd_nas_raizes{
                assert_eq!(l.instante,e.evento().instante());assert_eq!(e.evento().origem(),e.raiz().origem);
                obtido.push(e);
            }
        }
        let chave=|e:&EmissaoNaRaizCandidata|(e.evento().instante(),e.evento().origem());
        esperado.sort_by_key(chave);obtido.sort_by_key(chave);assert_eq!(esperado,obtido);
        println!("S143 {} emissões certificadas de pressão binária congelada, localizadas nas próprias raízes Utrd, sem Upro fictícia",obtido.len());
    }

}
