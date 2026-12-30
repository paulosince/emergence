//! S129: cálculo candidato de prazo/velocidade de CRESCIMENTO da Upro.
//! S04 basal 0,8 µm/min (75.000.000.000 fs/pm); S10 teto 58 µm/h
//! (62.068.965.518 fs/pm, teto conservador). Separado da condução S74.
//! S05: piso de tempo por unidade para cumprir prazo, respeitar S10/S13.
//! Não cria trajetória nem presume a distância a uma região desconhecida.
use crate::{Instante,Duracao,medidas::raiz_limites_escalada};
use super::{parametros::{EXPLORACAO,CONTATO},upro_geometria::RamoGeometricoCandidato};
pub const FS_PM_BASAL:u128=75_000_000_000;
pub const FS_PM_MAIS_RAPIDO:u128=62_068_965_518;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AjusteCrescimento{
    JaNaRegiao,
    Basal{fs_pm:u128},
    Ajustado{fs_pm:u128},
    InviavelNoPrazo,
    Indeterminado,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroCrescimentoTempo{Capacidade,Prazo}
/// Ausência de trajetória não é comprovação de chegada.
pub enum PlanoDistancia<'a>{JaNaRegiaoConfirmada,Trajeto(&'a RamoGeometricoCandidato),Desconhecido}
/// Prazo de procura vem do processo constitutivo efetivo; esta função
/// somente reserva a exploração e o contato conforme S06/S07/S08,
/// mantendo a marca com vencimento independente e estritamente posterior.
pub fn prazo_chegada(prazo_procura:Instante,fim_marca:Instante,agora:Instante)->Result<Instante,ErroCrescimentoTempo>{
    if prazo_procura>=fim_marca{return Err(ErroCrescimentoTempo::Prazo);}
    let reserva=EXPLORACAO.femtossegundos().checked_add(CONTATO.femtossegundos()).ok_or(ErroCrescimentoTempo::Capacidade)?;
    let t=prazo_procura.femtossegundos().checked_sub(reserva).ok_or(ErroCrescimentoTempo::Prazo)?;
    let t=Instante::de_femtossegundos(t);
    if t<agora{return Err(ErroCrescimentoTempo::Prazo);}
    Ok(t)
}
/// Determinar intervalo inteiro máximo admissível por pm geométrico
/// no trajeto fornecido: floor(tempo/comprimento_real). Obter limites
/// inferiores/superiores conservadores da divisão pela soma de raízes.
/// Clamping basal e teste de teto usam esses limites; se inconclusivo,
/// refinar sem arredondar arbitrariamente a distância e sem acelerar
/// acima da literatura. O plano não comprova que caminho está livre.
pub fn ajustar(plano:PlanoDistancia<'_>,agora:Instante,chegada:Instante)->Result<AjusteCrescimento,ErroCrescimentoTempo>{
    let tempo=chegada.femtossegundos().checked_sub(agora.femtossegundos()).ok_or(ErroCrescimentoTempo::Prazo)?;
    let r=match plano{PlanoDistancia::JaNaRegiaoConfirmada=>return Ok(AjusteCrescimento::JaNaRegiao),PlanoDistancia::Desconhecido=>return Ok(AjusteCrescimento::Indeterminado),PlanoDistancia::Trajeto(r)=>r};
    let qs:Vec<_>=r.trechos().iter().map(|t|t.distancia().quadrado_pm2()).collect();
    let mut algum=false;
    for b in [0,8,16,24,32,48,64]{
        let calc=(||->Option<(u128,u128)>{
            let escala=1u128.checked_shl(b)?;let mut lo=0u128;let mut hi=0u128;
            for &q in &qs{let (x,y)=raiz_limites_escalada(q,b)?;lo=lo.checked_add(x)?;hi=hi.checked_add(y)?;}
            if lo==0{return None;}
            let n=tempo.checked_mul(escala)?;Some((n/hi,n/lo))
        })();
        if let Some((lo,hi))=calc{
            algum=true;
            if hi<FS_PM_MAIS_RAPIDO{return Ok(AjusteCrescimento::InviavelNoPrazo);}
            if lo>=FS_PM_BASAL{return Ok(AjusteCrescimento::Basal{fs_pm:FS_PM_BASAL});}
            if lo==hi&&lo>=FS_PM_MAIS_RAPIDO{
                return Ok(AjusteCrescimento::Ajustado{fs_pm:lo});
            }
        }
    }
    if algum{Ok(AjusteCrescimento::Indeterminado)}else{Err(ErroCrescimentoTempo::Capacidade)}
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::Voxel;
    use super::super::upro_geometria::Espessura;
    fn ramo(p:Voxel)->RamoGeometricoCandidato{RamoGeometricoCandidato::nova(1,2,Espessura::inicial(),vec![Voxel::novo(0,0,0),p]).unwrap()}
    #[test]
    fn velocidade_nao_ultrapassa_teto_nem_desce_do_piso(){
        let r=ramo(Voxel::novo(1_000_000,0,0));let a=Instante::ZERO;
        let t=|n|Instante::de_femtossegundos(n);
        assert_eq!(ajustar(PlanoDistancia::Trajeto(&r),a,t(FS_PM_BASAL*1_000_000)),Ok(AjusteCrescimento::Basal{fs_pm:FS_PM_BASAL}));
        assert_eq!(ajustar(PlanoDistancia::Trajeto(&r),a,t(70_000_000_000*1_000_000+1)),Ok(AjusteCrescimento::Ajustado{fs_pm:70_000_000_000}));
        assert_eq!(ajustar(PlanoDistancia::Trajeto(&r),a,t(FS_PM_MAIS_RAPIDO*1_000_000-1)),Ok(AjusteCrescimento::InviavelNoPrazo));
        assert_eq!(ajustar(PlanoDistancia::JaNaRegiaoConfirmada,a,a),Ok(AjusteCrescimento::JaNaRegiao));
        assert_eq!(ajustar(PlanoDistancia::Desconhecido,a,a),Ok(AjusteCrescimento::Indeterminado));
        // Teto S10: 58 micrometros por hora -> 3,6e18 fs / 58e6 pm.
        assert!(FS_PM_MAIS_RAPIDO*58_000_000>=3_600_000_000_000_000_000);
        assert!((FS_PM_MAIS_RAPIDO-1)*58_000_000<3_600_000_000_000_000_000);
    }
    #[test]
    fn marca_e_procura_independentes_com_reserva(){
        let h=Duracao::de_femtossegundos(3_600_000_000_000_000_000);
        let prazo=Instante::ZERO.somar(h).unwrap().somar(EXPLORACAO).unwrap().somar(CONTATO).unwrap();
        let fim=prazo.somar(Duracao::de_femtossegundos(1)).unwrap();
        assert_eq!(prazo_chegada(prazo,fim,Instante::ZERO),Ok(Instante::ZERO.somar(h).unwrap()));
        assert_eq!(prazo_chegada(prazo,prazo,Instante::ZERO),Err(ErroCrescimentoTempo::Prazo));
    }
    #[test]
    fn matriz_de_prazos_para_oraculo(){
        use std::fmt::Write;
        let mut s=String::from("UPRO_CRESCIMENTO_REF/1\n");let mut n=0;
        for i in 1..=200i64{
            let p=Voxel::novo(i*31001,i*17003,-i*7109);
            let r=ramo(p);
            for tempo in [1_000_000_000_000_000u128,1_000_000_000_000_000_000,24_000_000_000_000_000_000]{
                let q=r.trechos()[0].distancia().quadrado_pm2();let m=ajustar(PlanoDistancia::Trajeto(&r),Instante::ZERO,Instante::de_femtossegundos(tempo)).unwrap();
                let (k,v)=match m{AjusteCrescimento::Basal{fs_pm}=>("B",fs_pm),AjusteCrescimento::Ajustado{fs_pm}=>("A",fs_pm),AjusteCrescimento::InviavelNoPrazo=>("I",0),AjusteCrescimento::Indeterminado=>("?",0),_=>panic!("trajeto nao vazio")};
                writeln!(s,"{}\t{}\t{}\t{}",q,tempo,k,v).unwrap();n+=1;
            }
        }
        if let Ok(p)=std::env::var("UPRO_CRESC_TRACE"){std::fs::write(p,s).unwrap();}
        println!("S129 planos_temporais={}",n);
    }
}
