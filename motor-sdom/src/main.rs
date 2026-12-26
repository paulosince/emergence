//! Motor do Sdom, versão 0.1 (26/12/2026). Uso:
//!   sdom <dir_config> <incidencias.bin> <pontos_por_faixa.bin> <orelha: esq|dir> <dir_saida>
//! Módulo 13 · Protocolo: duas audições da mesma entrada, separadas pela espera do config.
mod config;
mod mundo;
mod quanta;
mod registro;
mod sdom;

use mundo::*;
use quanta::*;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::time::Instant;

struct Entrada { r: BufReader<File>, offset: Tick, cap_off: Vec<u32>, buf: Option<(Tick, u32, i64)>, esc: i64 }
impl Entrada {
    fn abrir(caminho: &str, offset: Tick, cap_off: Vec<u32>, esc: i64) -> Entrada {
        let mut e = Entrada { r: BufReader::with_capacity(1 << 22, File::open(caminho).unwrap()), offset, cap_off, buf: None, esc };
        e.avancar(); e
    }
    fn avancar(&mut self) {
        let mut b = [0u8; 16];
        self.buf = match self.r.read_exact(&mut b) {
            Ok(()) => {
                let t = f64::from_le_bytes(b[0..8].try_into().unwrap());
                let f = u16::from_le_bytes(b[8..10].try_into().unwrap()) as usize;
                let k = u16::from_le_bytes(b[10..12].try_into().unwrap()) as u32;
                let m = f32::from_le_bytes(b[12..16].try_into().unwrap()) as f64;
                // D-02: instante arredondado ao ns mais próximo; D-03: magnitude na escala 10^6
                let tick = (t * 1e9 + 0.5).floor() as i64 + self.offset;
                let mi = (m * self.esc as f64 + 0.5).floor() as i64;
                Some((tick, self.cap_off[f] + k, mi))
            }
            Err(_) => None,
        };
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir_conf, arq_in, arq_cap, orelha, saida) = (&a[1], &a[2], &a[3], &a[4], &a[5]);
    let relogio = Instant::now();
    let cfg = config::Config::ler(dir_conf);
    // ---- Módulo 1 · Quanta
    let q = cfg.m("quanta");
    assert_eq!(q.int("TICK_NS"), 1); assert_eq!(q.int("SPACE_UNIT_PM"), 100);
    let upu = q.int("UNITS_PER_UM"); let tms = q.int("TICKS_PER_MS");
    q.exige("MESMO_INSTANTE", "TODOS_JUNTOS"); q.exige("DESEMPATE", "MAIS_LONGA,SINAL_MAIS_ANTIGO,SORTEIO");
    let (se, sdr) = (q.int("SEMENTE_ESQ"), q.int("SEMENTE_DIR")); let semente = if orelha == "esq" { se } else { sdr } as u64;
    let min = 60 * 1000 * tms;
    // ---- Módulo 2 · Entrada
    let e = cfg.m("entrada");
    e.exige("ARREDONDAR_INSTANTE", "MAIS_PROXIMO");
    let esc = e.int("ESCALA_MAGNITUDE"); assert_eq!(e.int("UPROS_POR_PONTO"), 1);
    let passo = e.int("PASSO_ENTRADA_UM") * upu; let lado = e.int("LADO_PLACA_ENTRADA");
    let ordem_placa = e.texto("ORDEM_NA_PLACA"); let semente_placa = e.int("SEMENTE_PLACA") as u64;
    assert!(ordem_placa == "FAIXAS_EM_ORDEM_NO_EIXO_LONGO" || ordem_placa == "EMBARALHADA_COM_SEMENTE");
    // ---- Módulo 3 · Espaço
    let s = cfg.m("espaco");
    let a_long = s.um_em_quanta("SEMIEIXO_LONGO_UM", upu);
    let vol_mm3_milionesimos = s.decimal("VOLUME_MM3", 1_000_000); // mm³ × 10^6
    // V = 4/3 π a b² → b = sqrt(3V / (4 π a)); em quanta: 1 mm³ = 10^21 quanta³
    let vol_q3 = vol_mm3_milionesimos as u128 * 1_000_000_000_000_000u128; // ×10^21 / 10^6
    const PI_E12: u128 = 3_141_592_653_590; // π × 10^12, arredondado
    let b2 = 3 * vol_q3 * 1_000_000_000_000u128 / (4 * PI_E12 * a_long as u128);
    let b_curto = isqrt(b2) as i64;
    let nuc = Nucleo { a: a_long, b: b_curto };
    let y0 = -b_curto + s.um_em_quanta("ENTRADA_DISTANCIA_DA_BORDA_UM", upu);
    s.exige("EXTRAVASAR", "PERMITIDO_E_REGISTRADO");
    // ---- Módulo 4 · Ustr
    let u = cfg.m("ustr");
    let r_corpo = u.um_em_quanta("USTR_SOMA_DIAMETER_UM", upu) / 2;
    let r_terr = u.um_em_quanta("USTR_TERRITORY_DIAMETER_UM", upu) / 2;
    let sinal_tpu = u.int("USTR_SIGNAL_TICKS_PER_UNIT");
    u.exige("LIGACAO_USTR_FORMA", "TUBO_ENTRE_CORPOS");
    let r_tubo = u.um_em_quanta("LIGACAO_USTR_DIAMETRO_UM", upu) / 2;
    u.exige("REDE_INICIAL", "CUBICA_DE_CORPO_CENTRADO_DE_COBERTURA");
    let lado_rede = u.um_em_quanta("LADO_CELULA_REDE_UM", upu);
    u.exige("USTR_CRIA_USTR", "NAO");
    let t_rede = Instant::now();
    let rede = Rede::nova(&nuc, lado_rede, r_corpo, r_terr, r_tubo, y0);
    let t_rede = t_rede.elapsed().as_nanos();
    // ---- Módulo 5 · Upro
    let up = cfg.m("upro");
    let basal = up.int("BASAL_TICKS_PER_UNIT"); let teto = up.int("MIN_TICKS_PER_UNIT");
    let explora = up.int("EXPLORATION_TIME_MIN") * min; let contato = up.int("CONTACT_TIME_MIN") * min;
    let vida_marca = up.int("MARK_LIFETIME_H") * 60 * min;
    let procura_ini = up.int("RELOGIO_PROCURA_INICIAL_MIN") * min;
    let r_upro = up.um_em_quanta("UPRO_INITIAL_DIAMETER_UM", upu) / 2;
    let r_min = up.um_em_quanta("UPRO_MIN_DIAMETER_UM", upu) / 2;
    up.exige("DIVISAO", "UMA_POR_RESPOSTA_DE_UINT_DO_GRUPO"); up.exige("DIRECAO_INICIAL", "ENTRADA_DO_NERVO");
    up.exige("GUIAMENTO", "CAMINHO_DA_RESPOSTA_NA_REDE"); up.exige("DESVIO_GATILHO", "ENCOSTAR");
    up.exige("DESVIO_ALVO_UPRO_USTR_LIGACAO", "SO_DESVIA"); up.exige("DESVIO_ALVO_UINT", "AVALIA_ACEITE");
    let dpasso = up.int("DESVIO_ANGULO_PASSO_GRAUS") as usize; let dmax = up.int("DESVIO_ANGULO_MAX_GRAUS") as usize;
    up.exige("DESVIO_RETORNO", "INVERSO_DO_ANGULO_APOS_UM_QUANTUM"); up.exige("REVEZAMENTO_UPRO_UPRO", "NAO");
    up.exige("REGRESSAO", "REMOCAO_DO_RAMO");
    // ---- Módulo 6 · Filopódios
    let f = cfg.m("filopodio");
    let l_filo = f.um_em_quanta("FILOPODIUM_LENGTH_UM", upu); let r_filo = f.um_em_quanta("FILOPODIUM_DIAMETER_UM", upu) / 2;
    let filo_vida = (f.int("FILOPODIUM_LIFETIME_MIN_MIN") * min, f.int("FILOPODIUM_LIFETIME_MAX_MIN") * min);
    let filo_n = (f.int("FILOPODIA_COUNT_MIN"), f.int("FILOPODIA_COUNT_MAX"));
    f.exige("DIRECAO", "SORTEADA_CHANCE_IGUAL");
    // ---- Módulo 7 · Sinais
    let si = cfg.m("sinais");
    si.exige("MARCA", "PRIMEIRA_EMISSAO_NUNCA_RENOVADA"); si.exige("CAPTACAO", "USTR_CUJO_TERRITORIO_CONTEM_A_PONTA");
    si.exige("DISPERSAO", "PELA_REDE_DE_USTR");
    // ---- Módulo 8 · Criação
    let c = cfg.m("criacao");
    let janela = c.int("HEBBIAN_WINDOW_MS") * tms; let orig_min = c.int("ORIGENS_MINIMAS") as usize;
    c.exige("REGIAO_CENTRAL", "USTRS_QUE_CAPTARAM_O_GRUPO"); c.exige("ESCOLHA_DA_USTR", "SORTEIO");
    c.exige("POSICAO", "LIVRE_MAIS_PROXIMA_EM_DIRECAO_SORTEADA"); c.exige("VIDA", "PRAZO_DO_GRUPO");
    // ---- Módulo 9 · Aceite
    let ac = cfg.m("aceite");
    assert_eq!(ac.int("HEBBIAN_WINDOW_MS") * tms, janela);
    let s_min = ac.int("STABILITY_ACCEPT_MIN"); let s_max = ac.int("STABILITY_ACCEPT_MAX");
    let tau_aceite = ac.int("ACCEPT_TAU_MS") * tms; let conf_ini = ac.int("CONFIDENCE_INITIAL");
    assert_eq!(ac.int("TEMPO_DE_PROCESSAMENTO_NO_MODELO"), 0);
    // ---- Módulo 10 · Uint
    let ui = cfg.m("uint");
    let r_uint = ui.um_em_quanta("UINT_SOMA_DIAMETER_UM", upu) / 2;
    let x_uint = ui.int("X_DURACAO_CONTRIBUICAO_MS") * tms; let limiar = ui.int("LIMIAR"); let refr = ui.int("REFRATARIO_MS") * tms;
    ui.exige("MESMA_ORIGEM", "UMA_CONTRIBUICAO_POR_ORIGEM"); ui.exige("UPRO_DE_SAIDA", "NAO_NESTA_RODADA");
    // ---- Módulo 11 · Condução
    let co = cfg.m("conducao");
    let cond_u = co.int("CONDUCAO_UNIDADES"); let cond_t = co.int("CONDUCAO_TICKS");
    co.exige("ARREDONDAMENTO", "PARA_CIMA"); co.exige("COMPRIMENTO", "SOMA_DOS_TRECHOS_RETOS"); co.exige("TRECHO_FORA_DO_NUCLEO", "NAO_MODELADO");
    // ---- Módulo 12 · Estabilidade
    let es = cfg.m("estabilidade");
    assert_eq!(es.int("STABILITY_ONE"), 1_000_000);
    let _ = (es.int("CLASS_STABLE_MIN"), es.int("CLASS_CONSOLIDATED_MIN"));
    let ganho = (es.int("REINFORCEMENT_GAIN_NUM"), es.int("REINFORCEMENT_GAIN_DEN"));
    let refr_reforco = es.int("REFRACTORY_EPHEMERAL_MIN") * min; let sat_n = es.int("SATURATION_REINFORCEMENTS") as u32;
    let sat_janela = es.int("SATURATION_WINDOW_H") * 60 * min; let meia_vida = es.int("HALF_LIFE_EPHEMERAL_NS");
    es.exige("CONFIRMACAO_CONTRADICAO", "NAO_NESTA_RODADA");
    // ---- Módulo 13 · Protocolo
    let pr = cfg.m("protocolo");
    let audicoes = pr.int("AUDICOES"); let espera = pr.int("ESPERA_ENTRE_AUDICOES_S") * 1000 * tms;
    let cauda = pr.int("FIM_APOS_ULTIMA_AUDICAO_S") * 1000 * tms;
    // ---- Módulo 14 · Registro
    let rg = cfg.m("registro");
    rg.exige("FOTOGRAFIAS", "EM_MARCOS_FIXOS"); let amostra = rg.int("AMOSTRA_TRAJETORIA_UM") * upu;
    cfg.conferir_sobras();

    // Entradas: ponto (faixa, k) → origem; placa de 148 × 148 a cada 1 µm (D-05), faixas em ordem ao longo do eixo longo
    let mut cb = Vec::new(); File::open(arq_cap).unwrap().read_to_end(&mut cb).unwrap();
    let cap: Vec<u32> = cb.chunks(2).map(|x| u16::from_le_bytes([x[0], x[1]]) as u32).collect();
    let mut cap_off = vec![0u32; cap.len()];
    for i in 1..cap.len() { cap_off[i] = cap_off[i - 1] + cap[i - 1]; }
    let total: u32 = cap.iter().sum();
    let metade = lado * passo / 2;
    let mut lugar: Vec<i64> = (0..total as i64).collect();
    if ordem_placa == "EMBARALHADA_COM_SEMENTE" {
        // controle: cada ponto vai para um lugar sorteado da placa (Fisher–Yates com a semente do config); a ordem tonotópica some
        let mut sr = Sorteio::novo(semente_placa);
        for i in (1..lugar.len()).rev() { let j = sr.entre(0, i as i64) as usize; lugar.swap(i, j); }
    }
    let entradas: Vec<P3> = (0..total as usize).map(|o| { let i = lugar[o]; [ (i / lado) * passo - metade + passo / 2, y0, (i % lado) * passo - metade + passo / 2 ] }).collect();

    let par = sdom::Par { upu, tms, r_upro, r_min, r_uint, r_filo, l_filo, filo_vida, filo_n, basal, teto, explora, contato, vida_marca,
        procura_ini, janela, tau_aceite, s_min, s_max, conf_ini, x_uint, limiar, refr, cond_u, cond_t, sinal_tpu,
        desvio_passo: dpasso, desvio_max: dmax, orig_min, ganho, refr_reforco, sat_n, sat_janela, meia_vida, amostra };
    let mut reg = registro::Registro::novo(saida);
    for (i, us) in rede.ustr.iter().enumerate() { reg.tabela("ustr", "ustr,x,y,z", format!("{},{},{},{}", i, us.c[0], us.c[1], us.c[2])); }
    for (i, &(x, y)) in rede.tubos.iter().enumerate() { reg.tabela("ligacoes_ustr", "tubo,ustr_a,ustr_b", format!("{},{},{}", i, x, y)); }
    let mut sd = sdom::Sdom::novo(par, nuc, rede, entradas, semente, reg);
    sd.ajustar_entradas();
    eprintln!("[{}] núcleo a={} b={} quanta; {} Ustr; {} ligações entre Ustr; {} pontos", orelha, a_long, b_curto, sd.rede.ustr.len(), sd.rede.tubos.len(), total);

    let mut marcos: Vec<(Tick, &str)> = vec![(min, "1min"), (5 * min, "5min"), (10 * min, "10min"), (20 * min, "20min"), (30 * min, "30min"), (45 * min, "45min"), (60 * min, "1h"), (3 * 60 * min, "3h"), (12 * 60 * min, "12h")];
    let mut fim = 0;
    let mut n_inc = 0u64;
    let mut passos_laco = 0u64;
    let mut parou = false;
    let tocar_em: Tick = std::env::var("SDOM_TOCAR_NS").ok().and_then(|x| x.parse().ok()).unwrap_or(i64::MAX); // congelar e tocar num instante fixo (rodadas de controle)
    let ate: Tick = std::env::var("SDOM_ATE_NS").ok().and_then(|x| x.parse().ok()).unwrap_or(i64::MAX); // só para testes de equivalência
    let mut ultimo_relato = 0i64;
    let mut off_extra: Tick = 0; // D-31: deslocamento da 2ª audição quando a 1ª é encerrada antes do fim
    for h in 0..audicoes {
        let off = h * espera + off_extra;
        if h > 0 { marcos.push((off - 1, "antes_da_2a_audicao")); }
        let mut ent = Entrada::abrir(arq_in, off, cap_off.clone(), esc);
        let mut ultimo = off;
        loop {
            let ti = ent.buf.map(|x| x.0);
            let te = sd.proximo();
            let t = match (ti, te) { (Some(a), Some(b)) => a.min(b), (Some(a), None) => a, (None, Some(b)) => b, (None, None) => break };
            if ti.is_none() && h + 1 < audicoes && t >= (h + 1) * espera + off_extra { break; }
            if ti.is_none() && h + 1 == audicoes && t > ultimo + cauda { break; }
            while let Some(&(m, nome)) = marcos.first() { if m < t { fotografia(&mut sd, m, nome); marcos.remove(0); } else { break; } }
            let t0 = Instant::now();
            while let Some((tt, o, m)) = ent.buf { if tt != t { break; } sd.incidencia(tt, o, m); n_inc += 1; ultimo = tt; ent.avancar(); }
            *sd.tempos.entry("entrada").or_insert(0) += t0.elapsed().as_nanos();
            sd.instante(t);
            fim = t;
            passos_laco += 1;
            if t >= ate { parou = true; break; }
            if passos_laco % 1_000_000 == 0 && std::path::Path::new(&format!("{}/PARAR", saida)).exists() { eprintln!("[{}] parada pedida em t = {} ns", orelha, t); parou = true; break; }
            if h == 0 && ti.is_none() && !sd.congelado && (t >= tocar_em || (passos_laco % 1_000_000 == 0 && std::path::Path::new(&format!("{}/TOCAR", saida)).exists())) {
                // D-31: encerra a 1ª audição aqui (crescimento congelado) e toca a 2ª uma espera depois deste instante
                eprintln!("[{}] crescimento congelado em t = {} ns; 2ª audição em seguida", orelha, t);
                sd.congelar(t);
                fotografia(&mut sd, t, "congelado");
                off_extra = t + 1;
                break;
            }
            if relogio.elapsed().as_secs() / 20 != ultimo_relato as u64 { ultimo_relato = (relogio.elapsed().as_secs() / 20) as i64; let c: Vec<String> = sd.reg.contagem.iter().map(|(k, v)| format!("{}={}", k, v)).collect(); eprintln!("   {}", c.join(" ")); let tt: Vec<String> = sd.tempos.iter().map(|(k, v)| format!("{}={:.1}s", k, *v as f64 / 1e9)).collect(); eprintln!("   tempos {}", tt.join(" ")); eprintln!("[{}] t = {:.3} s do modelo; {} ramos; {} Uints; {} ligações; {:.0} s de máquina", orelha, t as f64 / 1e9, sd.ramos.len(), sd.uints.len(), sd.lig.len(), relogio.elapsed().as_secs_f64()); }
        }
        fotografia(&mut sd, fim, if parou { "parada_pedida" } else if h == 0 { "fim_da_1a_audicao_e_crescimento" } else { "fim" });
        if parou { break; }
        eprintln!("[{}] audição {} terminou; t = {} ns; {} incidências até aqui; {:.1} s de máquina", orelha, h + 1, fim, n_inc, relogio.elapsed().as_secs_f64());
    }
    // Tabelas finais
    for b in 0..sd.ramos.len() as u32 { sd.fechar_episodio(b); }
    for (i, l) in sd.lig.iter().enumerate() {
        sd.reg.tabela("ligacoes", "ligacao,ramo,origem,uint,comprimento_q,atraso_ns,estab,conf",
            format!("{},{},{},{},{},{},{},{}", i, l.ramo, l.origem, l.uint, l.comp, l.atraso, l.estab, l.conf));
    }
    let mut segs = 0usize;
    for (b, r) in sd.ramos.iter().enumerate() {
        segs += r.segs.len() + 1;
        sd.reg.tabela("ramos_final", "ramo,origem,pai,fase,comprimento_q,raio_q,alvo,x,y,z",
            format!("{},{},{},{:?},{},{},{},{},{},{}", b, r.origem, r.pai.map_or(-1, |x| x as i64), r.fase, r.comprimento(), r.r,
                r.alvo.map_or(-1, |x| x as i64), r.ponta[0], r.ponta[1], r.ponta[2]));
    }
    for (i, un) in sd.uints.iter().enumerate() {
        sd.reg.tabela("uints_final", "uint,viva,ligacoes,disparos,marca_ns,x,y,z", format!("{},{},{},{},{},{},{},{}", i, un.viva, un.ligacoes, un.disparos, un.marca, un.c[0], un.c[1], un.c[2]));
    }
    let maquina = relogio.elapsed().as_nanos();
    let soma_mod: u128 = sd.tempos.values().sum::<u128>() + t_rede;
    let mut tempos = String::new();
    tempos += &format!("modulo,ns_de_maquina\nrede_inicial,{}\n", t_rede);
    for (k, v) in &sd.tempos { tempos += &format!("{},{}\n", k, v); }
    tempos += &format!("total_de_maquina,{}\nfora_dos_modulos_medidos(leitura_registro_fila),{}\ntempo_do_modelo_ns,{}\ntempo_da_decisao_no_modelo_ns,0\n", maquina, maquina.saturating_sub(soma_mod), fim);
    std::fs::write(format!("{}/tempos.csv", saida), tempos).unwrap();
    let cont: Vec<String> = sd.reg.contagem.iter().map(|(k, v)| format!("\"{}\":{}", k, v)).collect();
    let resumo = format!("{{\"parada_pedida\":{},\"orelha\":\"{}\",\"incidencias\":{},\"ustr\":{},\"ligacoes_ustr\":{},\"ramos\":{},\"trechos\":{},\"uints\":{},\"uints_vivas\":{},\"ligacoes\":{},\"sorteios\":{},\"tempo_do_modelo_ns\":{},\"contagem\":{{{}}}}}",
        parou, orelha, n_inc, sd.rede.ustr.len(), sd.rede.tubos.len(), sd.ramos.len(), segs, sd.uints.len(), sd.uints.iter().filter(|u| u.viva).count(), sd.lig.len(), sd.sorteio.usados, fim, cont.join(","));
    std::fs::write(format!("{}/resumo.json", saida), resumo).unwrap();
    sd.reg.fechar();
    let _ = std::io::stderr().flush();
}

fn fotografia(sd: &mut sdom::Sdom, t: Tick, nome: &str) {
    let vivas = sd.uints.iter().filter(|u| u.viva).count();
    let mut por_fase = std::collections::BTreeMap::new();
    for r in &sd.ramos { *por_fase.entry(format!("{:?}", r.fase)).or_insert(0u64) += 1; }
    let fases: Vec<String> = por_fase.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
    sd.reg.tabela("fotografias", "t_ns,marco,uints_vivas,ligacoes,ramos_por_fase", format!("{},{},{},{},{}", t, nome, vivas, sd.lig.len(), fases.join(";")));
    for (b, r) in sd.ramos.iter().enumerate() {
        if r.fase == sdom::Fase::Morta { continue; }
        sd.reg.tabela("fotografias_pontas", "t_ns,marco,ramo,fase,x,y,z,raio_q", format!("{},{},{},{:?},{},{},{},{}", t, nome, b, r.fase, r.ponta[0], r.ponta[1], r.ponta[2], r.r));
    }
}
