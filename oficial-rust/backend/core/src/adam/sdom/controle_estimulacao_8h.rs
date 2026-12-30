//! S207: controle constitutivo de estímulo REAL, silêncio 8h e
//! reapresentação. Todos os eventos Utrd entram nos relógios
//! individuais S176, mas o recorte de 1 origem já nascida por faixa
//! observa apenas a aproximação axial que permanece não impedida.
//! Se houver barreira, entregar a necessidade de dinâmica local;
//! NÃO presumir ponta parada/nem sua posição depois da barreira.
//! SPP de controle só nasce numa ponta móvel localizada e guardada
//! quanto à matéria inicial Ustr. Não é rodada oficial: não inclui
//! ainda trajetórias desviadas de outras Upros, Uint ou matéria móvel
//! durante a dispersão. Captação é testemunho, não entrega efetiva.
#[cfg(test)]
mod tests{
    use std::collections::BTreeMap;
    use crate::{Instante,Duracao,medidas::DistanciaEntreVoxels,adam::{
        transducao::{hardware_v18::{HardwareAuditivoV18,HardwareBordaV18,Leitor},transdutor_candidato::{TransdutorAuditivoCandidato,OrigemTransdutiva,EmissaoUtrdCandidata,UtrdAuditiva}},
        pcrt::{catalogo_sinais::{CatalogoSinais,RegiaoFuncional},dispersao::{PacotePlasticidade,FaceMaterial,SinalPlasticidade}}}};
    use super::super::{ril_configuracao::carregar_fixture,cpro_hardware_candidato::{GeometriaCproCandidata,ler_tempos},cpro_estado_candidato::{EstadoCproCandidato,EncontroPonta,LugarPonta},aproximacao_nucleo_ril::aproximacao,
        malha_snapshot_ril::SnapshotMalhaCandidata,malha_snapshot_indice::MalhaRegionalIndexada,upro_barreira_axial::{primeira_barreira_blocos,BarreiraAxial},
        upro_avanco_tempo::{AvancoLocalGuardado,DirecaoLocal,ResultadoEncontro},upro_tempo::LimitesComprimento,upro_crescimento_tempo::FS_PM_BASAL,
        upro_geometria::{TrechoUpro,Espessura},ustr_superficie_ril::{testemunhos_superficies,ErroSuperficieToda},acesso_extracelular_ril::{certificar_direto,AcessoExtracelular}};
    type Coorte=BTreeMap<(UtrdAuditiva,u8),OrigemTransdutiva>;
    fn admitir(estado:&mut EstadoCproCandidato,mut es:Vec<EmissaoUtrdCandidata>,mut observar:impl FnMut(EncontroPonta)){
        es.sort_by_key(|e|(e.instante_candidato,e.origem));
        let mut i=0;
        while i<es.len(){
            let t=es[i].instante_candidato;let n=i+es[i..].partition_point(|e|e.instante_candidato==t);
            let entradas=es[i..n].iter().map(|e|(e.origem,u64::from(e.magnitude_bruta))).collect::<Vec<_>>();
            let p=estado.preparar_lote(t,&entradas).unwrap();
            let (_,encontros)=estado.confirmar_lote(p).unwrap();
            for e in encontros{observar(e);}i=n;
        }
    }
    #[test]
    fn s207_pressao_real_apos_crescimento_ate_ponta_e_captacao_possivel(){
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let h=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ensaios/transducao-v18-rust/hardware");
        let hw=HardwareAuditivoV18::ler(&std::fs::read(h.join("hardware-coclea.bin")).unwrap()).unwrap();
        let b=HardwareBordaV18::ler(&std::fs::read(h.join("hardware-borda.bin")).unwrap()).unwrap();
        let p=std::fs::read(h.join("pressao-fixture.bin")).unwrap();let mut l=Leitor::novo(&p);
        assert_eq!(&l.bytes::<8>().unwrap(),b"V18PRS01");assert_eq!(l.u32().unwrap(),2);let n=l.u32().unwrap() as usize;
        let p=[l.f64s(n).unwrap(),l.f64s(n).unwrap()];
        let mut t=TransdutorAuditivoCandidato::novo_relogio_amostral(hw,b).unwrap();
        let c=carregar_fixture();let g=GeometriaCproCandidata::ler(&c,&std::fs::read(h.join("guias-distais-s159.bin")).unwrap(),&std::fs::read(h.join("saidas-s172.bin")).unwrap(),&std::fs::read(h.join("fan-s172.bin")).unwrap()).unwrap();
        let tempos=ler_tempos(&c,&std::fs::read(h.join("relogios-s172.bin")).unwrap()).unwrap();
        let mut estado=EstadoCproCandidato::novo(tempos).unwrap();
        let inicial=t.processar(&p,&p,500000).unwrap();let n0=inicial.emissoes.len();
        let mut coorte=Coorte::new();
        // Regra prévia, sem escolher por captação: menor origem ativa
        // da primeira apresentação em cada faixa/orelha.
        for e in &inicial.emissoes{coorte.entry((e.origem.utrd,e.origem.faixa)).and_modify(|o|*o=(*o).min(e.origem)).or_insert(e.origem);}
        admitir(&mut estado,inicial.emissoes,|_|{});
        let salt=t.silencio_com_salto_exato(8*3600*48000,4096,30*48000,500000).unwrap();
        assert!(salt.saltadas>0);let ns=salt.lote.emissoes.len();
        admitir(&mut estado,salt.lote.emissoes,|_|{});
        let nova=t.processar(&p,&p,500000).unwrap();let n1=nova.emissoes.len();
        let mut primeiras=BTreeMap::<OrigemTransdutiva,EncontroPonta>::new();
        admitir(&mut estado,nova.emissoes,|e|{
            let o=e.incidencia.origem;if coorte.get(&(o.utrd,o.faixa))==Some(&o){primeiras.entry(o).or_insert(e);}
        });
        let ids=c.raizes().iter().enumerate().map(|(i,r)|(r.origem,i as u64)).collect::<BTreeMap<_,_>>();
        let (mut pontas,mut barreiras,mut indeterminadas,mut sem_saida,mut caixas,mut pacotes,mut cap,mut acessos)=(0,0,0,0,0,0,0,0);
        let mut catalogo=CatalogoSinais::novo();
        // S213: recorte diagnóstico pré-declarado dos primeiros casos
        // impedidos em ordem de origem; orçamento não é regra física.
        let contornos_limite=std::env::var("V21_CONTORNOS_DIAGNOSTICO").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(0);
        let mut contornos=0;
        for (o,e) in &primeiras{
            if e.lugar!=LugarPonta::NaSaidaCpro{sem_saida+=1;continue;}
            let u=estado.estado(*o).unwrap();
            let a=aproximacao(&c,g.distal().saidas(),*o).unwrap();let sg=if a.primeiro_centro_no_nucleo.y>a.saida.y{1i8}else{-1};
            let caminho=g.percurso(*o).unwrap();
            let qs=caminho.windows(2).map(|x|DistanciaEntreVoxels::medir(x[0],x[1]).unwrap().quadrado_pm2()).collect::<Vec<_>>();
            // Horizonte apenas de cálculo; o futuro não é ocupado.
            let prazo=e.instante.somar(Duracao::de_femtossegundos(10_000_000_000_000)).unwrap();
            let passos=u64::try_from((prazo.femtossegundos()-u.prazo_saida.femtossegundos())/FS_PM_BASAL+1).unwrap();
            if passos==0{sem_saida+=1;continue;}
            let av=AvancoLocalGuardado::novo(a.saida,DirecaoLocal::nova([0,sg,0]).unwrap(),passos,u.prazo_saida,LimitesComprimento::novo(&[]),LimitesComprimento::novo(&qs),FS_PM_BASAL).unwrap();
            let ResultadoEncontro::Ponta{instante,voxel,passo}=av.encontro(e.incidencia.fonte).unwrap()else{panic!("horizonte insuficiente");};
            let (mut bar,n)=primeira_barreira_blocos(&ix,a.saida,voxel,100_000).unwrap();caixas+=n;
            if std::env::var_os("V21_REFINAR_BARREIRA").is_some()&&matches!(bar,BarreiraAxial::Indeterminada{..}){
                let (b,n)=primeira_barreira_blocos(&ix,a.saida,voxel,1_000_000).unwrap();bar=b;caixas+=n;
            }
            match bar{
                BarreiraAxial::Primeira{pm,..}=>{
                    barreiras+=1;
                    if pm>1&&contornos<contornos_limite{
                        use super::super::{upro_bloco_contorno::{observar_contorno,ContornoObservado},upro_direcao_local::ChaveEmpate};
                        let chave=ChaveEmpate{semente:0x53444f4d,upro:ids[o],ramo:0,decisao:0};
                        let x=observar_contorno(&ix,o.utrd,a.saida,sg,pm-1,u.prazo_saida,e.incidencia.fonte,LimitesComprimento::novo(&qs),chave,2048);
                        match x{
                            Ok(ContornoObservado::Encontro{instante,voxel,passos,blocos,mudancas,pontos})=>{
                                assert!(mudancas>0);println!("S213 origem={:?} primeira_barreira={} encontro_fs={} voxel={:?} passos_locais={} blocos={} mudanças={} vertices={} (controle Ustr estática)",o,pm,instante.femtossegundos(),voxel,passos,blocos,mudancas,pontos.len());
                            },
                            Ok(ContornoObservado::Pendente{passos,blocos,mudancas,voxel,motivo})=>println!("S213 origem={:?} primeira_barreira={} pendente voxel={:?} passos_locais={} blocos={} mudanças={} motivo={:?} (sem presumir ponta futura)",o,pm,voxel,passos,blocos,mudancas,motivo),
                            Err(err)=>println!("S213 origem={:?} falha_fechada={:?} (não liberar ponta)",o,err),
                        }
                        contornos+=1;
                    }
                    continue;
                },
                BarreiraAxial::Indeterminada{..}=>{indeterminadas+=1;continue;},
                BarreiraAxial::LivreAte{pm}=>assert_eq!(pm,passo),
            }
            pontas+=1;
            let ext=voxel.deslocar(0,i64::from(sg),0).unwrap();
            let at=ix.material_local(ext).unwrap();if !at.certos.is_empty()||!at.indeterminados.is_empty(){continue;}
            let face=FaceMaterial::nova(voxel,ext).unwrap();
            let sinal=catalogo.registrar_incidencia(ids[o],0,e.incidencia,RegiaoFuncional(1)).unwrap();
            let pacote=PacotePlasticidade::novo(SinalPlasticidade::from(sinal),e.incidencia.fonte,instante,e.incidencia.magnitude,face).unwrap();pacotes+=1;
            let tubo=TrechoUpro::novo(a.saida,voxel,Espessura::inicial()).unwrap();
            assert!(tubo.contem(voxel).unwrap()&&!tubo.contem(ext).unwrap());
            let r=match testemunhos_superficies(&ix,o.utrd,pacote){
                Ok(r)=>r,Err(ErroSuperficieToda::EmissorOcupado)=>panic!("face incoerente"),Err(e)=>panic!("{e:?}")
            };
            cap+=r.testemunhos.len();
            for r in r.testemunhos{
                assert_eq!(r.recepcao.pacote,pacote);
                if matches!(certificar_direto(&ix,o.utrd,face,r.recepcao.receptor,&[tubo]).unwrap(),AcessoExtracelular::DiretoCertificado{..}){acessos+=1;}
            }
        }
        assert_eq!(pontas+barreiras+indeterminadas+sem_saida,primeiras.len());
        println!("S207 eventos primeira={} silêncio={} reapresentacao={} Upros_nascidas={} coorte={} reapresentadas={} pontas_axiais_guardadas={} barreiras={} indeterminadas={} antes_saida={} pacotes_controle={} testemunhos_captacao={} acesso_direto={} caixas={} (sem entrega efetiva, outras Upros móveis e Uint não incluídas)",n0,ns,n1,estado.quantidade(),coorte.len(),primeiras.len(),pontas,barreiras,indeterminadas,sem_saida,pacotes,cap,acessos,caixas);
    }
}
