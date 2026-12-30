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
        let mut captacoes=Vec::new();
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
                if matches!(certificar_direto(&ix,o.utrd,face,r.recepcao.receptor,&[tubo]).unwrap(),AcessoExtracelular::DiretoCertificado{..}){acessos+=1;if std::env::var_os("V21_TRACAR_REVEZAMENTO").is_some(){captacoes.push((r,sinal,o.utrd));}}
            }
        }
        if std::env::var_os("V21_TRACAR_REVEZAMENTO").is_some(){
            use super::super::{ustr_plano_regional::PlanoRegionalCandidato,ustr_transporte_candidato::{ProcessadorUstrCandidato,RegraTempo,Evento},
                ustr_encaminhamento::Recepcao};
            use crate::{tempo::agenda::Agenda,adam::pcrt::grupos_locais::{Localidade,RegistroPcrtLocal,BordaJanelaFonte}};
            let mut proc=ProcessadorUstrCandidato::novo_regional(PlanoRegionalCandidato::novo(ix.snapshot().clone(),RegraTempo::TetoGeometricoDiretoFs));
            let mut agenda=Agenda::nova();let mut recebido=std::collections::BTreeSet::new();
            let mut locais=BTreeMap::<(u64,u8,[i64;3]),RegistroPcrtLocal>::new();
            let mut espera=Vec::new();
            for (r,s,lado) in &captacoes{
                let p=r.recepcao.receptor.corpo;let t=r.recepcao.quantum_caracteristico;
                assert_eq!(catalogo.dados(*s).unwrap().fonte,r.recepcao.pacote.marca_fonte);
                let e=Evento::EntradaSuperficie{ustr:r.ustr,x:p.x,y:p.y,z:p.z,parte:r.parte,s:*s};
                agenda.agendar(t,e).unwrap();
                espera.push((r.ustr,*s,t.somar(r.caminho.atraso).unwrap(),*lado));
            }
            let mut revezadas=0;let mut grupos=0;let mut estimativas_compativeis=0;let mut primeira=None;
            let horizonte=espera.iter().map(|x|x.2).min().and_then(|t|t.somar(Duracao::de_femtossegundos(3_000_000_000_000_000)));
            let esc=super::super::ril_campo::EscalasRil::ler(&std::fs::read(h.join("ril-escalas.bin")).unwrap()).unwrap();
            while let Some(fim)=horizonte{
                let Some(t)=agenda.proximo()else{break;};if t>fim{break;}
                let l=agenda.abrir_proximo().unwrap().unwrap();let prep=proc.preparar(l.instante,l.eventos).unwrap();
                for &(d,e) in prep.futuros(){agenda.agendar(d,e).unwrap();}
                agenda.fechar().unwrap();
                for r in proc.confirmar(prep).unwrap(){
                    if r.encaminhar==Some(Recepcao::Encaminhar){
                        let Evento::ChegadaEstacao{ustr,s}=r.evento else{panic!()};
                        if primeira.is_none(){primeira=Some((ustr,s,r.tempo));}
                        recebido.insert((ustr,s,r.tempo));
                    }
                    if let Some(req)=r.dispersao{
                        // Apenas face candidata de um voxel terminal
                        // real na malha estática. Não provar ausência
                        // de todas as Upros que crescem nesse instante.
                        let p=req.voxel_referencia;let corpo=ix.material_local(p).unwrap();
                        assert!(corpo.unico().is_some_and(|v|v.unidade==req.fonte.ustr&&v.prolongamentos.contains(&req.fonte.prolongamento)));
                        let id=(*catalogo.dados(req.sinal).as_ref().unwrap());
                        let OrigemTransdutiva{utrd:lado,..}=match id.id.origem{crate::adam::pcrt::grupos_locais::OrigemPcrt::Utrd(o)=>o,_=>panic!()};
                        let mut face=None;
                        for (x,y,z) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
                            let ext=p.deslocar(x,y,z).unwrap();let e=ix.material_local(ext).unwrap();
                            if e.certos.is_empty()&&e.indeterminados.is_empty(){face=Some(FaceMaterial::nova(p,ext).unwrap());break;}
                        }
                        if let Some(face)=face{
                            let pacote=catalogo.pacote_de_revezamento(req,RegiaoFuncional(1),face).unwrap();
                            assert_eq!((pacote.marca_fonte,pacote.magnitude),(id.fonte,id.magnitude));
                            revezadas+=1;
                            // Sonda de marca local relativa a este
                            // revezamento estático, não recepção Uint.
                            let loc=Localidade::Ustr{id:req.fonte.ustr,ponta:req.fonte.prolongamento,voxel:p};
                            let k=(req.fonte.ustr,req.fonte.prolongamento,[p.x,p.y,p.z]);
                            let st=locais.entry(k).or_insert_with(||RegistroPcrtLocal::novo(loc));
                            let marca=catalogo.marca_local(req.sinal,RegiaoFuncional(1),r.tempo).unwrap();
                            st.receber_lote(loc,r.tempo,&[marca]).unwrap();
                            let gs=crate::adam::pcrt::ril_marcas_locais::projetar_grupos_locais(st,r.tempo,BordaJanelaFonte::AteLimite,c.campo(lado),&esc).unwrap();
                            grupos+=gs.len();estimativas_compativeis+=gs.iter().filter(|g|!g.relacoes_compativeis.is_empty()).count();
                        }
                    }
                }
            }
            for (ustr,s,t,_) in espera{assert!(recebido.iter().any(|(u,q,v)|*u==ustr&&*q==s&&*v<=t));}
            println!("S221 captacoes_diretas_instrumentais={} primeira_estacao={:?} revezamentos={} propostas_de_reliberacao={} grupos_locais={} compatibilidades_ril={} (observação 3s; sem outra matéria móvel, sem Uint)",captacoes.len(),primeira,recebido.len(),revezadas,grupos,estimativas_compativeis);
        }
        assert_eq!(pontas+barreiras+indeterminadas+sem_saida,primeiras.len());
        println!("S207 eventos primeira={} silêncio={} reapresentacao={} Upros_nascidas={} coorte={} reapresentadas={} pontas_axiais_guardadas={} barreiras={} indeterminadas={} antes_saida={} pacotes_controle={} testemunhos_captacao={} acesso_direto={} caixas={} (sem entrega efetiva, outras Upros móveis e Uint não incluídas)",n0,ns,n1,estado.quantidade(),coorte.len(),primeiras.len(),pontas,barreiras,indeterminadas,sem_saida,pacotes,cap,acessos,caixas);
    }
}
