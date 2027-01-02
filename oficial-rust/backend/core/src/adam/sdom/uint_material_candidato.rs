//! S121: registro candidato de somas Uint, separado de PCRT/ownership.
//! Verifica volume contra Ustrs candidatas e outras Uints do mapa;
//! NÃO prova espaço livre global (Upros e bordas ainda ausentes).
//! Não cria Uints de antemão; apenas uma chamada explícita pode registrar
//! uma forma candidata. Conflito ou indeterminação nunca vira aceite.
use std::collections::BTreeMap;
use crate::{Voxel,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use super::{parametros::UINT_DIAMETRO_PM,ustr_mapa_formas::MapaFormasCandidato,
    ustr_volume_uint::{consultar_volume_uint,VolumeCandidato,ErroVolume}};
const R:i128=(UINT_DIAMETRO_PM/2) as i128;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SomaUintCandidata{pub id:u64,pub centro:Voxel}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum RegistroSoma{
    Registrada(SomaUintCandidata),JaRegistrada(SomaUintCandidata),
    InterferenciaUstr(VolumeCandidato),ColisaoUint{uint:u64,voxel:Voxel},
    IndeterminadoUint{uint:u64},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroSoma{Identidade,Espaco,Indice(ErroIndice),Volume(ErroVolume),Ausente}
fn delta(a:Voxel,b:Voxel)->[i128;3]{[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)]}
fn dot(a:[i128;3],b:[i128;3])->i128{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn ocupa(a:Voxel,p:Voxel)->bool{let d=delta(a,p);d.iter().all(|x|x.abs()<=R)&&dot(d,d)<=R*R}
pub(crate) enum Par{Livre,Colisao(Voxel),Indeterminado}
/// Separação analítica estrita implica ausência de voxel compartilhado.
/// Na fronteira ou interseção, exigir testemunho de índice inteiro;
/// sem prova retornar indeterminado. Não tratar tangência contínua como
/// automaticamente igual ao contato discreto.
pub(crate) fn comparar(a:Voxel,b:Voxel)->Par{
    let d=delta(a,b);if d.iter().any(|x|x.abs()>2*R)||dot(d,d)>4*R*R{return Par::Livre;}
    let av=[i128::from(a.x),i128::from(a.y),i128::from(a.z)];
    let m=std::array::from_fn::<_,3,_>(|i|av[i]+d[i].div_euclid(2));
    for x in -1..=1{for y in -1..=1{for z in -1..=1{
        let (Ok(x),Ok(y),Ok(z))=(i64::try_from(m[0]+x),i64::try_from(m[1]+y),i64::try_from(m[2]+z))else{continue;};
        let p=Voxel::novo(x,y,z);if ocupa(a,p)&&ocupa(b,p){return Par::Colisao(p);}
    }}}
    Par::Indeterminado
}
pub struct MapaSomasCandidato<'a>{
    ustrs:&'a MapaFormasCandidato,somas:BTreeMap<u64,SomaUintCandidata>,indice:IndiceEspacial,
}
impl<'a> MapaSomasCandidato<'a>{
    pub fn novo(ustrs:&'a MapaFormasCandidato,lado:i64,limite:u64)->Result<Self,ErroSoma>{
        Ok(Self{ustrs,somas:BTreeMap::new(),indice:IndiceEspacial::novo(lado,limite).map_err(ErroSoma::Indice)?})
    }
    fn caixa(c:Voxel)->Result<Caixa,ErroSoma>{Caixa::ponto(c).expandir(R as u128).map_err(|_|ErroSoma::Espaco)}
    /// Registro auditável, não nascimento PCRT. Sem Upro/limites do
    /// Sdom não deve ser chamado pelo motor para autorizar criação real.
    /// Consulta de material e alterações do índice antecedem publicação.
    pub fn registrar_candidato(&mut self,id:u64,centro:Voxel)->Result<RegistroSoma,ErroSoma>{
        if let Some(&s)=self.somas.get(&id){if s.centro!=centro{return Err(ErroSoma::Identidade);}return Ok(RegistroSoma::JaRegistrada(s));}
        let volume=consultar_volume_uint(self.ustrs,centro).map_err(ErroSoma::Volume)?;
        if volume!=VolumeCandidato::LivreQuantoAsUstrsCandidatas{return Ok(RegistroSoma::InterferenciaUstr(volume));}
        let caixa=Self::caixa(centro)?;let mut inc=None;
        for id in self.indice.consultar(caixa).map_err(ErroSoma::Indice)?{
            match comparar(centro,self.somas[&id].centro){
                Par::Colisao(voxel)=>return Ok(RegistroSoma::ColisaoUint{uint:id,voxel}),
                Par::Indeterminado=>{inc.get_or_insert(id);},
                Par::Livre=>{},
            }
        }
        if let Some(uint)=inc{return Ok(RegistroSoma::IndeterminadoUint{uint});}
        self.indice.inserir_ou_atualizar(id,caixa).map_err(ErroSoma::Indice)?;
        let s=SomaUintCandidata{id,centro};self.somas.insert(id,s);Ok(RegistroSoma::Registrada(s))
    }
    pub fn consultar(&self,p:Voxel)->Result<Vec<u64>,ErroSoma>{
        Ok(self.indice.consultar(Caixa::ponto(p)).map_err(ErroSoma::Indice)?.into_iter().filter(|id|ocupa(self.somas[id].centro,p)).collect())
    }
    /// Remoção explicitamente determinada por outro mecanismo; não poda.
    pub fn retirar_candidato(&mut self,id:u64)->Result<SomaUintCandidata,ErroSoma>{
        if !self.somas.contains_key(&id){return Err(ErroSoma::Ausente);}
        self.indice.remover(id).map_err(ErroSoma::Indice)?;
        Ok(self.somas.remove(&id).expect("invariante"))
    }
    pub fn soma(&self,id:u64)->Option<&SomaUintCandidata>{self.somas.get(&id)}
    pub fn quantidade(&self)->usize{self.somas.len()}
}

/// S449: corpo local no raio realmente alcançado DEPOIS do
/// desprendimento. Não cria receptor nem muda estado integrado;
/// é o contrato geométrico a usar após uma publicação causal.
/// Maturidade dimensional e constituição da ligação são diferentes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct SomaUintEmCrescimento{
    pub id:u64,pub centro:Voxel,raio_pm:i64,pub instante:crate::Instante,
}
impl SomaUintEmCrescimento{
    pub(crate) fn nova(id:u64,centro:Voxel,raio_pm:i64,instante:crate::Instante)->Option<Self>{
        (super::parametros::UINT_SEMENTE_DIAMETRO_PM/2..=UINT_DIAMETRO_PM/2).contains(&raio_pm)
            .then_some(Self{id,centro,raio_pm,instante})
    }
    pub(crate) fn ocupa(&self,p:Voxel)->bool{
        let d=delta(self.centro,p);let r=i128::from(self.raio_pm);
        d.iter().all(|x|x.abs()<=r)&&dot(d,d)<=r*r
    }
    pub(crate) fn raio_pm(&self)->i64{self.raio_pm}
    /// Limite inferior de tempo de um comprimento já conhecido
    /// EM CRUZEIRO. Não cronômetro da rota efetiva nem de
    /// crescimento; pausas, aceleração/frenagem e desvio são
    /// separados. Overflow jamais vira zero.
    pub(crate) fn duracao_cruzeiro(comprimento_pm:u128)->Option<crate::Duracao>{
        comprimento_pm.checked_mul(super::parametros::UINT_MIGRACAO_CRUZEIRO_FS_PM).map(crate::Duracao::de_femtossegundos)
    }
    /// Testemunho LOCAL de contato de disco de um trecho reto.
    /// Exige face compartilhada com o corpo de raio presente,
    /// matéria do próprio trecho em seu disco terminal, normal
    /// concordante e exterior não ocupado pelo mesmo trecho.
    /// Ainda exige prova da matéria efetiva/exclusiva de TODAS
    /// as outras unidades, pertencimento do trecho ao ramo ativo
    /// no instante e regra do aceite. Não cria aderência.
    pub(crate) fn contato_disco_reto(&self,trecho:super::upro_geometria::TrechoUpro,
        disco:crate::adam::pcrt::disco_terminal::DiscoTerminal,
        face:crate::adam::pcrt::dispersao::FaceMaterial,instante:crate::Instante)
        ->Result<bool,super::upro_geometria::ErroUproGeom>{
        use crate::adam::pcrt::dispersao::FaceMaterial;
        if instante!=self.instante||trecho.fim()!=disco.centro||trecho.espessura().raio2_pm2()!=disco.raio2_pm2
            ||FaceMaterial::nova(face.corpo,face.exterior).is_err(){return Ok(false);}
        let d=delta(trecho.inicio(),trecho.fim());let n=disco.normal.componentes().map(i128::from);
        let cr=[d[1]*n[2]-d[2]*n[1],d[2]*n[0]-d[0]*n[2],d[0]*n[1]-d[1]*n[0]];
        if cr!=[0;3]||dot(d,n)<=0||dot(delta(face.corpo,face.exterior),n)<=0{return Ok(false);}
        Ok(disco.contem(face.corpo)&&trecho.contem(face.corpo)?&&!trecho.contem(face.exterior)?
            &&self.ocupa(face.exterior)&&!self.ocupa(face.corpo))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::ustr_morfologia::{FormaUstr,Prolongamento,Extremidade};
    fn mapa()->MapaFormasCandidato{
        let c=Voxel::novo(0,0,0);
        let mut e=vec![[21_000_000,0,0],[-21_000_000,0,0],[0,21_000_000,0],[0,-21_000_000,0],[0,0,21_000_000],[0,0,-21_000_000]];
        for x in [-10_500_000,10_500_000]{for y in [-10_500_000,10_500_000]{for z in [-10_500_000,10_500_000]{e.push([x,y,z]);}}}
        let f=FormaUstr::nova(c,e.into_iter().enumerate().map(|(i,v)|Prolongamento{id:i as u8,extremidade:Extremidade::Livre{ponta:Voxel::novo(v[0],v[1],v[2])}}).collect()).unwrap();
        MapaFormasCandidato::novo(vec![(1,f)],25_000_000,1000).unwrap()
    }

    #[test]
    fn s449_contato_no_raio_presente_nao_exige_maturidade(){
        use crate::adam::pcrt::{disco_terminal::DiscoTerminal,dispersao::FaceMaterial};
        use super::super::{upro_geometria::{TrechoUpro,Espessura},upro_avanco_tempo::DirecaoLocal};
        let t=crate::Instante::ZERO;
        let c=Voxel::novo(10_000_000,0,0);
        let s=SomaUintEmCrescimento::nova(9,c,500_000,t).unwrap();
        let madura=SomaUintEmCrescimento::nova(9,c,7_500_000,t).unwrap();
        let e=Espessura::inicial();let p=Voxel::novo(9_499_999,0,0);let q=Voxel::novo(9_500_000,0,0);
        let tr=TrechoUpro::novo(Voxel::novo(8_000_000,0,0),p,e).unwrap();
        let d=DiscoTerminal{centro:p,normal:DirecaoLocal::nova([1,0,0]).unwrap(),raio2_pm2:e.raio2_pm2()};
        let f=FaceMaterial::nova(p,q).unwrap();
        assert!(s.contato_disco_reto(tr,d,f,t).unwrap());
        assert!(!madura.contato_disco_reto(tr,d,f,t).unwrap()); // sobreposição, NÃO contato
        let maior=SomaUintEmCrescimento::nova(9,c,500_001,t).unwrap();
        assert!(!maior.contato_disco_reto(tr,d,f,t).unwrap()); // raio mudou: reavaliar a ligação
        let distante=SomaUintEmCrescimento::nova(9,Voxel::novo(10_000_001,0,0),500_000,t).unwrap();
        assert!(!distante.contato_disco_reto(tr,d,f,t).unwrap()); // lacuna 1pm
        assert!(!s.contato_disco_reto(tr,d,f,crate::Instante::de_femtossegundos(1)).unwrap());
        assert!(!s.contato_disco_reto(tr,DiscoTerminal{normal:DirecaoLocal::nova([-1,0,0]).unwrap(),..d},f,t).unwrap());
        assert!(SomaUintEmCrescimento::nova(9,c,499_999,t).is_none());
        assert!(SomaUintEmCrescimento::nova(9,c,7_500_001,t).is_none());
        assert_eq!(s.raio_pm(),500_000);
        for i in [0u128,1,10,20]{assert_eq!(SomaUintEmCrescimento::duracao_cruzeiro(i*1_000_000).unwrap().femtossegundos(),i*60_000_000_000_000_000);}
        assert!(SomaUintEmCrescimento::duracao_cruzeiro(u128::MAX).is_none());
        println!("S449 contato face a face no raio da semente, maturidade não é condição; lacuna, sobreposição, face invertida e instante anterior rejeitados; cruzeiro exato");
    }

    #[test]
    fn mapa_somas_nao_sobrepoe_voxels_inteiros(){
        let m=mapa();let mut us=MapaSomasCandidato::novo(&m,10_000_000,1000).unwrap();
        let a=Voxel::novo(100_000_000,0,0);
        assert_eq!(us.quantidade(),0);
        assert!(matches!(us.registrar_candidato(9,Voxel::novo(20_000_000,0,0)).unwrap(),RegistroSoma::InterferenciaUstr(VolumeCandidato::ColisaoCertificada{..})));
        assert_eq!(us.quantidade(),0);
        assert!(matches!(us.registrar_candidato(10,a).unwrap(),RegistroSoma::Registrada(_)));
        assert!(matches!(us.registrar_candidato(11,Voxel::novo(115_000_000,0,0)).unwrap(),RegistroSoma::ColisaoUint{uint:10,..}));
        assert_eq!(us.quantidade(),1);
        assert!(matches!(us.registrar_candidato(11,Voxel::novo(115_000_001,0,0)).unwrap(),RegistroSoma::Registrada(_)));
        assert_eq!(us.consultar(Voxel::novo(107_500_000,0,0)).unwrap(),vec![10]);
        assert_eq!(us.consultar(Voxel::novo(107_500_001,0,0)).unwrap(),vec![11]);
        assert_eq!(us.registrar_candidato(11,a),Err(ErroSoma::Identidade));
        assert_eq!(us.retirar_candidato(10).unwrap().centro,a);
        assert!(us.consultar(a).unwrap().is_empty());
        println!("S121 corpos_candidatos_sem_sobreposicao; registracao_explicita");
    }
}

/// S495: motor do relógio de expansão RADIAL independente do
/// deslocamento. O tempo do primeiro pm não é anterior à
/// fronteira de desprendimento + 120e9 fs. A matéria só cresce
/// se a guarda do volume temporal inteiro for confirmada.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct RelogioExpansaoUint{
    epoca:crate::adam::pcrt::intervalo_causal::TempoDependente,
    raio_base:u64,raio:u64,pausado:bool,
}
impl RelogioExpansaoUint{
    pub(super) fn novo(desprendimento:crate::adam::pcrt::intervalo_causal::TempoDependente)->Self{
        let r=(super::parametros::UINT_SEMENTE_DIAMETRO_PM/2)as u64;
        Self{epoca:desprendimento,raio_base:r,raio:r,pausado:false}
    }
    pub(super) fn raio(self)->u64{self.raio}
    pub(super) fn epoca(self)->crate::adam::pcrt::intervalo_causal::TempoDependente{self.epoca}
    pub(super) fn pausada(self)->bool{self.pausado}
    pub(super) fn proximo(self)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{
        if self.pausado||self.raio>=super::parametros::UINT_DIAMETRO_PM as u64/2{return None;}
        let passo=(self.raio.checked_sub(self.raio_base)?.checked_add(1)? as u128).checked_mul(super::parametros::UINT_EXPANSAO_RAIO_FS_PM)?;
        self.epoca.somar(crate::Duracao::de_femtossegundos(passo)).ok()
    }
    /// Não contabilizar expansão durante bloqueio. Um salto em
    /// várias camadas é somente uma PROPOSTA, sujeita à prova
    /// material do volume varrido em todo o intervalo.
    pub(super) fn limite_proposto<E:Copy+Eq>(&self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<u64>{
        if self.pausado{return Some(self.raio);}let (l,h)=a.diferenca_limites(self.epoca,t).ok()?;
        let taxa=super::parametros::UINT_EXPANSAO_RAIO_FS_PM;let max=(super::parametros::UINT_DIAMETRO_PM/2)as u128;
        let cap=|d:i128|((self.raio_base as u128).checked_add(d.max(0)as u128/taxa)?).min(max).try_into().ok();
        let x:u64=cap(l)?;let y:u64=cap(h)?;if x==y&&x>=self.raio{Some(x)}else{None}
    }
    pub(super) fn confirmar<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente,r:u64,mut guarda:impl FnMut(u64,u64)->bool)->bool{
        if self.pausado||self.limite_proposto(a,t)!=Some(r)||r<self.raio||!guarda(self.raio,r){return false;}
        self.raio=r;true
    }
    /// Pausar apenas no próximo passo impedido, sem inventar
    /// matéria na espera. A retomada reinicia o relógio desse
    /// passo a partir da liberação física, não recupera backlog.
    pub(super) fn pausar<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->bool{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        let Some(p)=self.proximo()else{return false;};if a.ordem(p,t).ok()!=Some(OrdemProvada::MesmoQuantum){return false;}
        self.pausado=true;self.epoca=t;self.raio_base=self.raio;true
    }
    pub(super) fn retomar<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->bool{
        use crate::adam::pcrt::intervalo_causal::OrdemProvada;
        if !self.pausado||!matches!(a.ordem(self.epoca,t).ok(),Some(OrdemProvada::Antes|OrdemProvada::MesmoQuantum)){return false;}self.epoca=t;self.raio_base=self.raio;self.pausado=false;true
    }
    pub(super) fn checkpoint(self)->Vec<u8>{
        use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::put_t;
        let mut b=b"V21EXP01".to_vec();put_t(&mut b,self.epoca);b.extend(self.raio_base.to_le_bytes());b.extend(self.raio.to_le_bytes());b.push(u8::from(self.pausado));b
    }
    pub(super) fn restaurar_checkpoint(d:&[u8])->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::get_t;
        let mut l=LeitorSinal::novo(d);if l.ler(8)?!=b"V21EXP01"{return None;}
        let epoca=get_t(&mut l)?;let raio_base=l.u64()?;let raio=l.u64()?;let pausado=match l.u8()?{0=>false,1=>true,_=>return None};
        if raio_base<super::parametros::UINT_SEMENTE_DIAMETRO_PM as u64/2||raio_base>raio||raio>super::parametros::UINT_DIAMETRO_PM as u64/2||pausado&&raio!=raio_base{return None;}
        l.fim().then_some(Self{epoca,raio_base,raio,pausado})
    }
}
#[test]
fn s495_relogio_expansao_uint(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    use super::parametros::{UINT_EXPANSAO_RAIO_FS_PM,UINT_DIAMETRO_PM};
    let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let a0=BaseTemporal(0);let mut a=AgendaDependente::<u64>::nova();a.base(a0,IntervaloInstante::novo(t(1),t(800000000000)).unwrap()).unwrap();
    let ini=TempoDependente{base:a0,atraso:dt(0)};let mut r=RelogioExpansaoUint::novo(ini);
    let first=r.proximo().unwrap();assert_eq!(first.atraso.femtossegundos(),UINT_EXPANSAO_RAIO_FS_PM);
    let before=ini.somar(dt(UINT_EXPANSAO_RAIO_FS_PM-1)).unwrap();assert_eq!(r.limite_proposto(&a,before),Some(500000));assert_eq!(r.limite_proposto(&a,first),Some(500001));
    let end=ini.somar(dt(840_000_000_000_000_000)).unwrap();assert_eq!(r.limite_proposto(&a,end),Some(UINT_DIAMETRO_PM as u64/2));
    assert!(!r.confirmar(&a,first,500001,|_,_|false));assert_eq!(r.raio(),500000);
    assert!(r.pausar(&a,first));assert_eq!(r.limite_proposto(&a,end),Some(500000));assert!(r.proximo().is_none());
    r=RelogioExpansaoUint::restaurar_checkpoint(&r.checkpoint()).unwrap();assert!(r.retomar(&a,end));let next=r.proximo().unwrap();assert_eq!(next.atraso.femtossegundos(),end.atraso.femtossegundos()+UINT_EXPANSAO_RAIO_FS_PM);
    assert!(r.confirmar(&a,next,500001,|a,b|(a,b)==(500000,500001)));assert_eq!(r.raio(),500001);
    println!("S495 expansão do diâmetro em 14 minutos sem obstáculos, pausa preserva raio e não acumula crescimento");
}

#[cfg(feature="certificacao-numerica")]
/// S510: parametrização candidata de um trecho local já
/// identificado, com partida e chegada suaves. A duração
/// vem do comprimento e do teto aprovado de velocidade,
/// não de um destino pré-programado nem de uma aceleração
/// escolhida por conveniência. Não reiniciar a curva a cada pm.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct MigracaoSuaveUint{
    inicio:crate::adam::pcrt::intervalo_causal::TempoDependente,
    origem:Voxel,direcao:super::upro_avanco_tempo::DirecaoLocal,passos:u64,
    duracao:u128,confirmados:u64,
    segunda:Option<(u64,super::upro_avanco_tempo::DirecaoLocal)>,
}
#[cfg(feature="certificacao-numerica")]
impl MigracaoSuaveUint{
    pub(super) fn nova(inicio:crate::adam::pcrt::intervalo_causal::TempoDependente,origem:Voxel,direcao:super::upro_avanco_tempo::DirecaoLocal,passos:u64)->Option<Self>{
        if passos==0{return None;}direcao.ponto(origem,passos).ok()?;
        let q=u128::from(passos).checked_mul(u128::from(passos))?.checked_mul(direcao.norma2())?;
        // f(u)=3u²-2u³, max f'=3/2. Logo T=ceil(1,5 L/v)
        // garante velocidade contínua <= cruzeiro, zero nos extremos.
        let den=u64::try_from(super::parametros::UINT_MIGRACAO_CRUZEIRO_FS_PM.checked_mul(3)?).ok()?;
        let vel=crate::espaco::influencia::VelocidadeLimite::nova(2,den).ok()?;
        let duracao=super::upro_tempo::atraso_por_quadrados(&[q],vel).ok()?.duracao.femtossegundos();
        Some(Self{inicio,origem,direcao,passos,duracao,confirmados:0,segunda:None})
    }
    /// S747: dois segmentos com um único relógio por comprimento
    /// físico. Objeto candidato: não escolher direção nem provar
    /// liberdade do percurso a partir da curva.
    pub(super) fn nova_virada(inicio:crate::adam::pcrt::intervalo_causal::TempoDependente,origem:Voxel,
        d1:super::upro_avanco_tempo::DirecaoLocal,p1:u64,d2:super::upro_avanco_tempo::DirecaoLocal,p2:u64)->Option<Self>{
        if p1==0||p2==0||d1==d2{return None;}
        let v=d1.ponto(origem,p1).ok()?;d2.ponto(v,p2).ok()?;
        let q1=u128::from(p1).checked_mul(u128::from(p1))?.checked_mul(d1.norma2())?;
        let q2=u128::from(p2).checked_mul(u128::from(p2))?.checked_mul(d2.norma2())?;
        let den=u64::try_from(super::parametros::UINT_MIGRACAO_CRUZEIRO_FS_PM.checked_mul(3)?).ok()?;
        let vel=crate::espaco::influencia::VelocidadeLimite::nova(2,den).ok()?;
        let duracao=super::upro_tempo::atraso_por_quadrados(&[q1,q2],vel).ok()?.duracao.femtossegundos();
        Some(Self{inicio,origem,direcao:d1,passos:p1.checked_add(p2)?,duracao,confirmados:0,segunda:Some((p1,d2))})
    }
    /// Comparação exata de A√n1+B√n2 >= 0. Quando os sinais
    /// divergem, elevar ambos módulos ao quadrado preserva ordem.
    fn atingiu_virada(self,elapsed:u128,k:u64)->Option<bool>{
        use rug::Integer;
        let (p1,d2)=self.segunda?;if k>self.passos{return None;}
        let p2=self.passos.checked_sub(p1)?;let t=elapsed.min(self.duracao);
        let mut num=Integer::from(t);num*=Integer::from(t);let mut r=Integer::from(self.duracao);r*=3;r-=Integer::from(t)*2;num*=r;
        let mut den=Integer::from(self.duracao);den*=Integer::from(self.duracao);den*=Integer::from(self.duracao);
        let mut x=num.clone();x*=p1;let mut y=den.clone();y*=k.min(p1);x-=y;
        let mut z=num;z*=p2;den*=k.saturating_sub(p1);z-=den;
        if x>=0&&z>=0{return Some(true);}
        if x<=0&&z<=0{return Some(false);}
        let mut xx=x.clone();xx*=x.clone();xx*=self.direcao.norma2();
        let mut zz=z.clone();zz*=z;zz*=d2.norma2();
        Some(if x>0{xx>=zz}else{zz>=xx})
    }
    fn passos_em(self,elapsed:u128)->Option<u64>{
        if self.segunda.is_some(){let(mut lo,mut hi)=(0,self.passos);while lo<hi{let mid=lo+(hi-lo+1)/2;if self.atingiu_virada(elapsed,mid)?{lo=mid;}else{hi=mid-1;}}return Some(lo);}
        use rug::Integer;let t=elapsed.min(self.duracao);
        let mut num=Integer::from(self.passos);num*=Integer::from(t);num*=Integer::from(t);
        let mut r=Integer::from(self.duracao);r*=3;r-=Integer::from(t)*2;num*=r;
        let mut den=Integer::from(self.duracao);den*=Integer::from(self.duracao);den*=Integer::from(self.duracao);
        num/=den;num.to_u64()
    }
    pub(super) fn tempo_passo(self,k:u64)->Option<crate::adam::pcrt::intervalo_causal::TempoDependente>{
        if k>self.passos{return None;}let mut lo=0;let mut hi=self.duracao;
        while lo<hi{let mid=lo+(hi-lo)/2;if if self.segunda.is_some(){self.atingiu_virada(mid,k)?}else{self.passos_em(mid)?>=k}{hi=mid;}else{lo=mid+1;}}
        self.inicio.somar(crate::Duracao::de_femtossegundos(lo)).ok()
    }
    pub(super) fn limite_proposto<E:Copy+Eq>(self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente)->Option<u64>{
        let(l,h)=a.diferenca_limites(self.inicio,t).ok()?;let x=self.passos_em(l.max(0)as u128)?;let y=self.passos_em(h.max(0)as u128)?;
        (x==y&&x>=self.confirmados).then_some(x)
    }
    pub(super) fn centro(self)->Option<Voxel>{self.centro_no_passo(self.confirmados)}
    pub(super) fn centro_no_passo(self,k:u64)->Option<Voxel>{if k>self.passos{return None;}if let Some((p,d))=self.segunda{if k>p{return d.ponto(self.direcao.ponto(self.origem,p).ok()?,k-p).ok();}}self.direcao.ponto(self.origem,k).ok()}
    pub(super) fn curva(self)->bool{self.segunda.is_some()}
    /// Vértice intermediário do caminho, se já abrangido pelo prefixo.
    pub(super) fn virada_ate(self,k:u64)->Option<Voxel>{let (p,_)=self.segunda?;if k<p{return None;}self.centro_no_passo(p)}
    /// S749: caixa conservadora de todos centros do prefixo,
    /// incluindo explicitamente o vértice; não afirma ocupação.
    pub(super) fn caixa_percurso_ate(self,k:u64,raio:u128)->Option<crate::espaco::influencia::Caixa>{
        use crate::espaco::influencia::Caixa;
        let c=self.centro_no_passo(k)?;let o=self.origem;let v=self.virada_ate(k).unwrap_or(o);
        Caixa::nova(Voxel::novo(c.x.min(o.x).min(v.x),c.y.min(o.y).min(v.y),c.z.min(o.z).min(v.z)),
            Voxel::novo(c.x.max(o.x).max(v.x),c.y.max(o.y).max(v.y),c.z.max(o.z).max(v.z))).ok()?.expandir(raio).ok()
    }
    pub(super) fn total_passos(self)->u64{self.passos}
    pub(super) fn passos_confirmados(self)->u64{self.confirmados}
    pub(super) fn destino_candidato(self)->Option<Voxel>{self.centro_no_passo(self.passos)}
    // O consumidor prova a varredura do corpo completo, inclusive
    // raio variável e tempo, antes de chamar confirmar. Não
    // concluir ausência de obstáculos a partir da curva matemática.
    pub(super) fn confirmar<E:Copy+Eq>(&mut self,a:&crate::adam::pcrt::intervalo_causal::AgendaDependente<E>,t:crate::adam::pcrt::intervalo_causal::TempoDependente,
        k:u64,guarda:impl FnOnce(Self,u64,u64)->bool)->bool{
        if self.limite_proposto(a,t)!=Some(k)||!guarda(*self,self.confirmados,k){return false;}self.confirmados=k;true
    }
    pub(super) fn checkpoint(self)->Vec<u8>{
        use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::put_t;
        let mut b=if self.segunda.is_some(){b"V21MIG02".to_vec()}else{b"V21MIG01".to_vec()};put_t(&mut b,self.inicio);for x in [self.origem.x,self.origem.y,self.origem.z]{b.extend(x.to_le_bytes());}
        for x in self.direcao.componentes(){b.push(x as u8);}b.extend(self.passos.to_le_bytes());b.extend(self.duracao.to_le_bytes());b.extend(self.confirmados.to_le_bytes());if let Some((p,d))=self.segunda{b.extend(p.to_le_bytes());for x in d.componentes(){b.push(x as u8);}}b
    }
    pub(super) fn restaurar_checkpoint(d:&[u8])->Option<Self>{
        use super::ustr_encaminhamento::LeitorSinal;use crate::adam::pcrt::intervalo_causal::checkpoint_intervalos::get_t;
        let mut l=LeitorSinal::novo(d);let magic=l.ler(8)?;let curva=magic==b"V21MIG02";if !curva&&magic!=b"V21MIG01"{return None;}
        let inicio=get_t(&mut l)?;let origem=Voxel::novo(l.i64()?,l.i64()?,l.i64()?);
        let direcao=super::upro_avanco_tempo::DirecaoLocal::nova([l.u8()? as i8,l.u8()? as i8,l.u8()? as i8]).ok()?;
        let passos=l.u64()?;let duracao=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);let confirmados=l.u64()?;
        let mut r=if curva{let p1=l.u64()?;let d2=super::upro_avanco_tempo::DirecaoLocal::nova([l.u8()? as i8,l.u8()? as i8,l.u8()? as i8]).ok()?;Self::nova_virada(inicio,origem,direcao,p1,d2,passos.checked_sub(p1)?)?}else{Self::nova(inicio,origem,direcao,passos)?};if r.duracao!=duracao||confirmados>passos||!l.fim(){return None;}r.confirmados=confirmados;Some(r)
    }
}
#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s747_relogio_global_de_virada(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    use super::upro_avanco_tempo::DirecaoLocal;
    let ini=TempoDependente{base:BaseTemporal(0),atraso:crate::Duracao::de_femtossegundos(0)};
    let mut a=AgendaDependente::<u64>::nova();a.base(ini.base,IntervaloInstante::novo(crate::Instante::de_femtossegundos(1),crate::Instante::de_femtossegundos(1000000000000)).unwrap()).unwrap();
    let o=Voxel::novo(0,0,0);
    let dx=DirecaoLocal::nova([1,0,0]).unwrap();
    for d in [[0,1,0],[1,1,0],[1,1,1],[-1,1,0]]{
        let dd=DirecaoLocal::nova(d).unwrap();
        let mut m=MigracaoSuaveUint::nova_virada(ini,o,dx,7,dd,11).unwrap();
        assert_eq!(m.centro_no_passo(7),Some(Voxel::novo(7,0,0)));
        assert_eq!(m.centro_no_passo(18),dd.ponto(Voxel::novo(7,0,0),11).ok());
        let mut ultimo=0;
        for k in 1..=18{
            let tk=m.tempo_passo(k).unwrap();let fs=tk.atraso.femtossegundos();assert!(fs>ultimo);ultimo=fs;
            assert_eq!(m.atingiu_virada(fs,k),Some(true));assert_eq!(m.atingiu_virada(fs-1,k),Some(false));
            if dd.norma2()==dx.norma2(){let r=MigracaoSuaveUint::nova(ini,o,dx,18).unwrap();assert_eq!(r.tempo_passo(k),Some(tk));}
            assert!(m.confirmar(&a,tk,k,|_,l,h|l+1==h));
            let c=m.caixa_percurso_ate(k,5).unwrap();
            let vs=(0..=k).map(|i|m.centro_no_passo(i).unwrap()).collect::<Vec<_>>();
            assert_eq!(c.min(),Voxel::novo(vs.iter().map(|p|p.x).min().unwrap()-5,vs.iter().map(|p|p.y).min().unwrap()-5,vs.iter().map(|p|p.z).min().unwrap()-5));
            assert_eq!(c.max(),Voxel::novo(vs.iter().map(|p|p.x).max().unwrap()+5,vs.iter().map(|p|p.y).max().unwrap()+5,vs.iter().map(|p|p.z).max().unwrap()+5));
            assert_eq!(MigracaoSuaveUint::restaurar_checkpoint(&m.checkpoint()),Some(m));
        }
        assert_eq!(ultimo,m.duracao);
    }
    println!("S749 72 fronteiras e caixas de prefixo em relógio global, mistura de comprimentos sqrt1/sqrt2/sqrt3, primeiro quantum e checkpoint; apenas candidato");
}

#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s510_migracao_suave_relogio(){
    use crate::adam::pcrt::intervalo_causal::{AgendaDependente,BaseTemporal,TempoDependente,IntervaloInstante};
    let t=crate::Instante::de_femtossegundos;let dt=crate::Duracao::de_femtossegundos;
    let b=BaseTemporal(0);let ini=TempoDependente{base:b,atraso:dt(0)};
    let mut a=AgendaDependente::<u64>::nova();a.base(b,IntervaloInstante::novo(t(1),t(1000000000000)).unwrap()).unwrap();
    for direcao in [[1,0,0],[1,-1,0],[-1,1,1]]{
        let dir=super::upro_avanco_tempo::DirecaoLocal::nova(direcao).unwrap();
        let mut r=MigracaoSuaveUint::nova(ini,Voxel::novo(0,0,0),dir,100).unwrap();
        assert_eq!(r.passos_em(0),Some(0));assert_eq!(r.passos_em(r.duracao),Some(100));
        let mut ultimo=0;for k in 1..=100{let t=r.tempo_passo(k).unwrap().atraso.femtossegundos();assert!(t>ultimo);assert!(r.passos_em(t).unwrap()>=k&&r.passos_em(t-1).unwrap()<k);ultimo=t;}
        let fim=r.tempo_passo(100).unwrap();assert_eq!(fim.atraso.femtossegundos(),r.duracao);
        assert!(!r.confirmar(&a,fim,100,|_,_,_|false));assert_eq!(r.centro(),Some(Voxel::novo(0,0,0)));
        assert!(r.confirmar(&a,fim,100,|_,l,h|l==0&&h==100));assert_eq!(r.centro(),dir.ponto(Voxel::novo(0,0,0),100).ok());
        assert_eq!(MigracaoSuaveUint::restaurar_checkpoint(&r.checkpoint()),Some(r));
    }
    println!("S510 curva de deslocamento suave candidata: 300 quantas de passos certificados, velocidade limitada, guarda física obrigatória");
}

/// S662: mínimo geométrico de uma face exterior da esfera inteira
/// no raio efetivo, em relação a UM testemunho de fonte. A prova
/// não abrange outras faces da fonte nem declara recepção física.
#[cfg(feature="certificacao-numerica")]
pub(super) fn buscar_face_esfera<F>(centro:Voxel,raio:u64,fonte:Voxel,max_d2:u128,max:u64,mut prova:F)
    ->Option<crate::adam::pcrt::disco_terminal::BuscaFace>
where F:FnMut(crate::adam::pcrt::dispersao::FaceMaterial)->crate::adam::pcrt::disco_terminal::Exposicao{
    use std::{cmp::Reverse,collections::BinaryHeap};
    use crate::adam::pcrt::{disco_terminal::{BuscaFace,FaceMinima,Exposicao},dispersao::FaceMaterial};
    let xyz=|p:Voxel|[p.x,p.y,p.z];let v=|x:[i64;3]|Voxel::novo(x[0],x[1],x[2]);
    let dirs=[[1i64,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
    let c=xyz(centro);let s=xyz(fonte);let r=i64::try_from(raio).ok()?;let r2=u128::from(raio).pow(2);
    let l=xyz(centro.deslocar(-r,-r,-r)?);let h=xyz(centro.deslocar(r,r,r)?);
    let sq=|a:[i64;3],b:[i64;3]|(0..3).fold(0u128,|d,i|d.saturating_add(u128::from(a[i].abs_diff(b[i])).pow(2)));
    let dentro=|a:[i64;3]|sq(a,c)<=r2;
    let global=crate::medidas::raiz_inteira_teto(sq(s,c));
    // ceil(dist)-1 <= dist; exterior da esfera a no máximo r+1.
    let global=global.saturating_sub(u128::from(raio)+2).pow(2);
    let mut fila=BinaryHeap::new();let mut melhor=None::<FaceMinima>;let mut inc=None::<u128>;let mut caixas=0u64;
    let chave=|k:usize,l:[i64;3],h:[i64;3]|->Option<Option<(u128,[i64;3])>>{
        let d=dirs[k];let perto=std::array::from_fn(|i|c[i].clamp(l[i],h[i]));
        if sq(c,perto)>r2{return Some(None);}
        let mut q=[0;3];let mut ext=[0;3];let mut longe=[0;3];
        for i in 0..3{
            let a=l[i].checked_add(d[i])?;let b=h[i].checked_add(d[i])?;
            longe[i]=if c[i].abs_diff(a)>c[i].abs_diff(b){a}else{b};
            q[i]=s[i].checked_sub(d[i])?.clamp(l[i],h[i]);ext[i]=q[i].checked_add(d[i])?;
        }
        if sq(c,longe)<=r2{return Some(None);}
        let lb=sq(s,ext).max(global);Some((lb<=max_d2).then_some((lb,q)))
    };
    for k in 0..6{if let Some((d,q))=chave(k,l,h)?{fila.push(Reverse((d,k,l,h,q)));}}
    while let Some(Reverse((d,k,l,h,q)))=fila.pop(){
        if melhor.is_some_and(|m|d>=m.distancia2_pm){break;}
        if caixas>=max{inc=Some(inc.map_or(d,|x|x.min(d)));break;}caixas+=1;
        let b=v(q);let dir=dirs[k];let ex=b.deslocar(dir[0],dir[1],dir[2])?;
        let real=sq(s,xyz(ex));
        if dentro(q)&&!dentro(xyz(ex))&&real<=max_d2{
            let f=FaceMaterial::nova(b,ex).ok()?;
            match prova(f){
                Exposicao::Livre=>{
                    // q é o ponto da caixa que minimiza a distância.
                    // O limite global deve ser efetivamente inferior.
                    if real<d{return None;}
                    if melhor.is_none_or(|m|real<m.distancia2_pm){melhor=Some(FaceMinima{face:f,distancia2_pm:real});}
                    continue;
                }
                Exposicao::Indeterminada if l==h=>{inc=Some(inc.map_or(real,|x|x.min(real)));continue;}
                _=>{}
            }
        }
        if l==h{continue;}
        let i=(0..3).max_by_key(|&i|l[i].abs_diff(h[i]))?;
        let mid=i64::try_from(i128::from(l[i])+i128::from(l[i].abs_diff(h[i])/2)).ok()?;
        let(mut he,mut ld)=(h,l);he[i]=mid;ld[i]=mid.checked_add(1)?;
        for (a,b) in [(l,he),(ld,h)]{if let Some((d,q))=chave(k,a,b)?{if melhor.is_none_or(|m|d<m.distancia2_pm){fila.push(Reverse((d,k,a,b,q)));}}}
    }
    Some(BuscaFace{melhor,provada:inc.is_none_or(|x|melhor.is_some_and(|m|x>=m.distancia2_pm)),caixas,menor_pendente:inc})
}
#[cfg(all(test,feature="certificacao-numerica"))]
#[test]
fn s662_face_esfera_contra_enumeracao(){
    use crate::adam::pcrt::disco_terminal::Exposicao;
    let c=Voxel::novo(10,-20,30);let dirs=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];
    let sq=|a:Voxel,b:Voxel|u128::from(a.x.abs_diff(b.x)).pow(2)+u128::from(a.y.abs_diff(b.y)).pow(2)+u128::from(a.z.abs_diff(b.z)).pow(2);
    for r in 1i64..=5{for f in [c,c.deslocar(8,0,0).unwrap(),c.deslocar(-8,3,-4).unwrap(),c.deslocar(5,5,5).unwrap()]{
        for limite in [0u128,9,400]{for bloqueio in [false,true]{
            let livre=|p:Voxel|!bloqueio||p.y>=c.y;
            let mut ref_min=None;for x in -r..=r{for y in -r..=r{for z in -r..=r{
                let b=c.deslocar(x,y,z).unwrap();if sq(b,c)>u128::from(r as u64).pow(2){continue;}
                for d in dirs{let ex=b.deslocar(d[0],d[1],d[2]).unwrap();let q=sq(f,ex);if sq(ex,c)>u128::from(r as u64).pow(2)&&q<=limite&&livre(ex){ref_min=Some(ref_min.map_or(q,|v:u128|v.min(q)));}}
            }}}
            let b=buscar_face_esfera(c,r as u64,f,limite,100000,|p|if livre(p.exterior){Exposicao::Livre}else{Exposicao::Impedida}).unwrap();
            assert!(b.provada);assert_eq!(b.melhor.map(|x|x.distancia2_pm),ref_min);
        }}
    }}
    let f=c.deslocar(500_002,0,0).unwrap();let b=buscar_face_esfera(c,500_000,f,1,10000,|_|Exposicao::Livre).unwrap();
    assert!(b.provada);assert_eq!(b.melhor.unwrap().distancia2_pm,1);
    let b=buscar_face_esfera(c,500_000,f,1,10000,|_|Exposicao::Indeterminada).unwrap();assert!(!b.provada&&b.melhor.is_none());
    println!("S662 120 controles exaustivos da superfície inteira, face do raio real 1µm e incerteza separada");
}
