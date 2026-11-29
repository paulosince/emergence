# V0.19 — Análise científica independente de Clara: A01–J08

**29/11/2026.** Análise retrospectiva solicitada pelo responsável para confronto com análise independente de Claudia. Não consultei sua futura análise, não executei motor, não modifiquei V18/V19/TEMPO nem solicitei novos estímulos. Base de resultados: commit `5fe2b9a2a7cbda53476bd3879ee65b9f9524b69c`; motor `965cb88`; plano de 100 itens `b978abac7b87bdb81f63356364264916c7d7b5c5`. O relatório não substitui a decisão do responsável. R/P/L/N são estados analíticos, não aprovação de hipóteses.

## 0. Fontes e limites

- S1 [pré-registro](preregistro-rodada-principal.md).
- S2 [resultado principal](resultado-rodada-principal.md).
- S3 [motor congelado](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v19/motor/sdom_c.py), [executor](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v19/motor/teste_c.py).
- S4 [metadados](https://github.com/paulosince/emergence/blob/5fe2b9a2a7cbda53476bd3879ee65b9f9524b69c/toy-experiments/v19/visual/principal.json), [medida principal](motor/medida_principal.py), [exportação](motor/exportar_c.py), [medida afastamento](motor/medida_afastamento.py), [contar bandas](motor/contar_bandas.py).
- S5 [plano/capacidades](plano-rodada-principal.md).
- S6 [exclusão dados](motor/.gitignore); árvore Git não contém npz/pkl/logs da rodada.
- S7 [teste 60s](teste-60s-tres-bracos.md), [duas gravações](teste-duas-gravacoes.md).
- S8 [V18 motor](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v18/borda/motor.py), [calibração](https://github.com/paulosince/emergence/blob/965cb88/toy-experiments/v18/borda/calibracao.json), [encerramento](../v18/encerramento-transducao.md).
- S9 [auditoria de coordenadas](auditoria-coordenadas.md).
- S10 documento do projeto CLEAR_Arquitetura_Unidades_Consolidacao_2026-11-13 (leitura direta do DOCX, especialmente D17/D17a e seção 5); [decisões V19](decisoes-em-construcao.md).
- S11 [proposta V17 ramos e Upros](../v17/proposta-ramos-e-upros.md), [rastreamento de inovação](../../docs/innovation-tracking.md), [metodologia](../../docs/program-methodology.md).
- S12 [estímulos e licenças](estimulos/README.md).
- S13 [levantamento de antecedentes](../../docs/mcm-prior-art-v0.1.md) e [parecer de 29/11](parecer-cientifico-e-plano-de-encerramento-2026-11-29.md).

A tentativa de ler principal-compacta263.bin com fetch_file base64 retornou conteúdo vazio; fetch_blob falhou em decodificação UTF-8. Download direto no ambiente falhou em resolução DNS. Não inspecionei os binários nem dados brutos locais. Metadados JSON são derivados do mesmo experimento, não réplica independente. Calculei resultados agregados em JavaScript a partir do JSON e tabela de S2, sem executar simulador. As fórmulas abaixo permitem repetir os cálculos. R=respondido no escopo explicitado; P=parcial; L=depende de arquivo/exportação local; N=não identificável com o esquema de registros inspecionado (se não houver registro adicional). Em todos os casos limitações são parte do resultado. **100 itens examinados: 19 R, 48 P, 29 L, 4 N.** Não equivale a 100 análises empíricas concluídas.

## 1. Resultados quantitativos recalculados

Ordem de braços em todo o texto: faixa790 / faixa263 / compacta263. Ordem de gravações: Alciatore / Baiocchi / Kolodin / Coleman / Chaconne. Durações 183,588571 / 184 / 184 / 184 / 184 s; total de som 919,588571 s, fim da quinta 1159,588571 s. Carga externa aproximada (milhões) 210/201/121/159/365 = 1.056 M. Valores normalizados por carga são aproximados porque S2 arredonda a entrada. Passagens e disparos não são o mesmo tipo de evento.

| Medida | 790 | 263 | compacta |
|---|---:|---:|---:|
| Uints | 55.030 | 62.032 | 41.588 |
| Ramos registrados | 435.646 | 501.919 | 343.291 |
| Disparos | 4.857.448 | 6.420.932 | 1.961.241 |
| Passagens | 10.534.163.383 | 11.899.286.044 | 10.006.422.341 |
| Passagens por disparo agregado | 2168,66 | 1853,20 | 5102,09 |
| Pares | 103.298 | 119.304 | 71.733 |
| Pares entrada-entrada | 21.764 | 23.397 | 24.457 |
| Pares com ao menos uma Uint | 81.534 | 95.907 | 47.276 |
| Uints por Ustr (média) | 9,91 | 11,17 | 6,17 |
| Uints além da face | 77,41% | 77,76% | 96,62% |

Totais: 158.650 Uints, 1.280.856 ramos, 13.239.621 disparos, 32.439.871.768 passagens. Somas de Uints/ramos/disparos por sessão coincidem com o JSON. Não somar braços como se fossem uma única malha nem réplicas independentes.

### 1.1. Normalizações por sessão

| Medida/braço | Alciatore | Baiocchi | Kolodin | Coleman | Chaconne |
|---|---:|---:|---:|---:|---:|
| Uints novas/M entrada 790 | 123,35 | 78,86 | 38,84 | 13,69 | 17,53 |
| Uints novas/M entrada 263 | 202,15 | 50,45 | 20,31 | 12,70 | 13,60 |
| Uints novas/M entrada compacta | 142,56 | 30,48 | 10,14 | 6,36 | 9,00 |
| Disparos/M entrada 790 | 1339,65 | 6212,88 | 14317,08 | 6391,07 | 1585,72 |
| Disparos/M entrada 263 | 4841,65 | 7614,11 | 15631,01 | 8222,42 | 1849,41 |
| Disparos/M entrada compacta | 1429,57 | 2500,88 | 4406,49 | 2190,12 | 758,75 |
| Disparos/mil passagens 790 | 0,2649 | 0,5479 | 1,1209 | 0,5180 | 0,1570 |
| Disparos/mil passagens 263 | 0,5424 | 0,6220 | 1,1800 | 0,6373 | 0,1726 |
| Disparos/mil passagens compacta | 0,1920 | 0,2391 | 0,3839 | 0,1983 | 0,0867 |
| Passagens/entrada 790 | 5,056 | 11,339 | 12,773 | 12,338 | 10,098 |
| Passagens/entrada 263 | 8,926 | 12,241 | 13,247 | 12,902 | 10,712 |
| Passagens/entrada compacta | 7,446 | 10,459 | 11,479 | 11,044 | 8,755 |

A Chaconne tem a maior carga externa, maior total de passagens, mas menos disparos que CADA retorno em todos os braços. Disparos por incidência na Chaconne são 16,15/16,19/24,10% da taxa das duas voltas agregadas. Disparos por mil passagens caem ~86/85/77% de Kolodin a Chaconne. Isso é dissociação descritiva propagação/integração; não é probabilidade de integração ou teste de identificação de obra.

| Chaconne vs Kolodin+Coleman (taxa normalizada pela carga externa agregada) | 790 | 263 | compacta |
|---|---:|---:|---:|
| Razão Uints novas | 0,714 | 0,850 | 1,126 |
| Razão Uints em território virgem | 5,46 | 10,91 | 6,64 |
| Razão passagens em ramos não antigos | 8,37 | 4,18 | 3,83 |
| Razão disparos | 0,162 | 0,162 | 0,241 |

Passagens em ramos não antigos = total × (1 − fração antiga) (arredondamento ao inteiro). Kolodin/Coleman/Chaconne:
- 790: 25.942.754 / 17.576.018 / 474.616.748.
- 263: 24.113.646 / 14.384.829 / 209.580.391.
- compacta: 15.702.173 / 11.036.218 / 133.496.491.

Nova constituição total na Chaconne só supera a taxa agregada das voltas na compacta, porém expansão em territórios virgens e uso de caminhos recém-habilitados aumentam em todos. O contraste é pós-hoc. Oportunidades virgens e disponibilidade histórica não foram normalizadas. P2c mede número de Uints em território anteriormente virgem, não número de territórios. P2b mede alguma passagem, com 36 bandas comuns, uma exclusiva e 27 não classificadas; falha 790 mantida. Critérios 11/12 satisfeitos, sem inferência estatística de 12 testes independentes.

### 1.2. Coincidência, disponibilidade e crescimento do nervo

| Medida | 790 | 263 | compacta |
|---|---:|---:|---:|
| Pares possíveis entrada-entrada | 31.988 | 31.988 | 33.794 |
| Ambos prontos | 21.770 | 23.397 | 24.486 |
| Coincidiram | 21.764 | 23.397 | 24.457 |
| Coincidiram / prontos | 99,9724% | 100% | 99,8816% |
| Pares interbandas possíveis | 670 | 670 | 26.083 |
| Interbandas realizados | 416 | 459 | 19.649 |

A arquitetura territorial, não uma seletividade temporal de conteúdo demonstrada, domina a distribuição dos primeiros pares externos disponíveis ao fim. Quase todo par pronto coincide pelo menos uma vez; medir recorrência e consequências integrativas antes de atribuir especificidade.

**Novos limites retrospectivos:** cada Upro pronta na faixa 790 tem 10 marcas (a cada 948 eventos até 9.480), na 263 tem 11 (a cada 315 até 3.150 e última em 3.156). JSON registra 159.008 e 183.634 marcas, respectivamente. Limite superior de prontas = piso(marcas / marcas por pronta): 15.900 e 16.694. Cada ponto da faixa pertence a território de até 4 pontos, grau externo máximo 3; logo limite inferior = teto(2 × pares ambos prontos / 3): 14.514 e 15.598. Compacta tem as mesmas condições de crescimento de nervo que 263, mesmas marcas em número, e entrada comum por desenho; igualdade de identidade ainda precisa de ap_tr. Sob essas condições e registros fiéis:
- 790: 66,79–73,17% dos 21.731 pontos prontos.
- 263: 71,78–76,82%.
- Consumo mínimo no 790 = 159008×948 = 150.739.584; máximo acrescenta (21731−14514)×947 = 157.574.083.
- Consumo mínimo no 263 = 183634×315−309×16694 = 52.686.264; máximo = 183634×315−309×15598+(21731−15598)×314 = 54.950.690.
- Respectivamente ~14,27–14,92% e ~4,99–5,20% das entradas arredondadas de 1,056 bi; cont[17] local dá valor exato.

Limites condicionais, não contagens exatas de Upros prontas. As marcas de log_t podem ser truncadas silenciosamente, porém limite teórico 21.731×11=239.041 < capacidade planejada 600.000. Confirmar manifesto efetivo. O máximo de 4 pontos por território faixa é dado pela auditoria geométrica, não máximo de membros depois de constituir Uints. Relação de perda com integridade da execução depende de ausência de cap/heap abort. Faixa 263 em relação a 790: menor custo de crescimento, maior tempo de exposição à malha; a diferença de atraso comum não explica isoladamente contraste entre pares externos.

## 2. Novos pontos de auditoria, por gravidade

**Bloqueantes potenciais:** A08 (origem incorreta se membro não registrado), A11/E05 (sem exigência explícita de duas origens/emissões distintas, precedência arquitetural a resolver), A09 (colisão de marcas modulares). São defeitos ou riscos estáticos, não comprovação de efeito na execução. A integridade dos resultados depende de evidência local; não corrigir retroativamente V19.

**Outros achados:** (i) cap do ring pode apagar chegadas ainda vivas; (ii) cont[15]/[18] saturam junto com log, aviso inoperante para detectar excedente, embora números publicados abaixo dos limites planejados; (iii) variantes podem não se habilitar após p_nv=8; supr base compartilhado não é sucesso do par nem sucesso de qualquer variante; (iv) regra de crescimento usa contagem por par, um ramo compartilhado pode habilitar com repetição de outro par, variantes nascem com passos retroativamente registrados no mesmo instante; (v) falhas são verificadas após dmax+0,9ms, mas compara timestamp da emissão/ponta e apenas último fracasso de cada membro; ordem de avaliação não é necessariamente ordem de fr_t. Coincidência não é medida de todos os pares de eventos nem convergência real no destino; (vi) borda contínua processa evento com interpolação entre amostras t_i−dt e t_i; na fronteira de bloco o primeiro evento pode ter timestamp anterior à fronteira já processada. Piloto mostra equivalência 5 vs 20 s no escopo testado, não garantia universal; (vii) P2b classificação primeira ancestralidade e P2c território final podem herdar problemas de A08. (viii) Contagem de pares que reutilizam Uint usa comparação estrita de timestamps, não ordem de criação. Discrepância 172/173/38 compatível com pares simultâneos; confirmar. (ix) Emissão forte isolada pode satisfazer limiar (força sem teto explícito); a distinção funcional de Uint depende de qual regra vigente for confirmada.

## 3. Matriz dos 100 itens

| ID | Estado | Fonte | Resultado, interpretação ou lacuna |
|---|---|---|---|
| A01 | P | S1,S2,S3 | Protocolo e resultado identificam 965cb88; li motor e executor desse commit. Sem manifesto de execução, binário/versões Python, Numba, NumPy, ffmpeg e cache efetivo não estão autenticados. Conferir log e hashes locais. |
| A02 | P | S1,S3,S5 | 3 braços, cond=2, 790/263/263, esquerda, V19_BORDA=continua, bloco 5 s, duração máx.184 s, limites planejados 200 mil Uints, 2M pares, 6M ramos, 12M passos e 32M disparos. FORCA0, V19_CAP e demais variáveis configuráveis: não há dump efetivo. Padrão do executor é blocos/20 s, não contínua/5 s; confirmar comando. |
| A03 | P | S3 | Inicialização limpa: ne=N=21.731 vagas, npar=nr=0, tr_cnt=0, r_head=-1, lastf=-1e9, Ustr atribuídas, sem Uint. Mas CK existente retoma inclusive estado final; não há prova local da inexistência de checkpoint principal anterior ao início. Não confundir arrays reservados com instâncias operacionais. |
| A04 | P | S2,S6,S12 | Git fixa fontes textuais; npz/pkl/logs e estímulos excluídos. Licença de Coleman não confirmada, demais declaradas no README (Alciatore domínio público, Baiocchi CC0, Kolodin BY-SA 4.0, Goldstein BY-SA 3.0). Não redistribuir Coleman nem pressupor licença de derivados. Hashes SHA-256 e proveniência efetiva ainda ausentes. |
| A05 | P | S1,S2,S5,S7 | Pré-registro relata 28/11 22:08 Paris; execução 22:09 a 29/11 02:22, monitor travado após conclusão. Sondagem anterior autorizada e não usou métricas previstas segundo relato. Conferência temporal independente dos processos e retomadas reais depende dos logs. Teste de retomada 25 s com 2 pausas e 45 saídas idênticas é evidência prévia, não prova da rodada principal. |
| A06 | P | S3,S4,S5,S8 | Contagens exportadas inferiores aos limites declarados. Borda V18 tem assert contra estouro cap por banda/bloco. Heap: guarda somente no topo do loop, não em cada push; se interrompe, glob[1] avança por nev, não j, e executor continua: possível perda. log_s/log_t incrementam só se houver espaço, logo aviso final c>len é inoperante nesses casos; abaixo dos limites planejados aqui, verificar valores efetivos. Ring 64 sobrescreve chegadas; sem contador de descarte vivo. Float32: ULP 0,122 ms a 1159 s (0,061 ms antes de 1024 s), relevante para 0,3 ms. ID de Uint <2^24 é exato. |
| A07 | P | S3,S9 | Inicialmente máx. 4 membros faixa, 12 compacta. Cap local 32. Médias finais de Uints por Ustr 9,91/11,17/6,17; não garantem ausência de saturação. O teto planejado de Uints baseado em 32 por território não é garantido pelo código: criação antecede tentativa de associação. Exigir cont[11], histograma e fora de mem. |
| A08 | P | S3 | Defeito estático condicional: eu[uint]=bu mesmo se não inscrita em mem. Se emite e fracassa, k começa em 0; não encontrado, usa membro 0 como se fosse origem. bu=-1 indexa última Ustr em NumPy/Numba (ou comportamento dependente de compilação). pslot pode atribuir par falso. Não há demonstração de ocorrência; verificar eu>=0, unicidade, pertencimento, p_a/p_b e pslot. |
| A09 | P | S3 | IDs externos começam 0; internos 2^40; integ indexa 2^24 resíduos. Colisão aritmética garantida entre IDs com mesmo resíduo, mas erro exige coexistência relevante. A ~1–2M entradas/s ciclo externo 8–17 s; interno cruza os mesmos resíduos em outro ritmo. Quantificar intervalos de vida e resets; sem trace não contar colisões ativas. |
| A10 | P | S3 | Cadeia estática: borda→tr_cnt→chegada→falha→último fracasso de outros membros→primeiro par→busca espacial→Uint (ou reutilização)→dois ramos→repetições→habilitação→integração. Nenhum par particular inicial dado. Não há registro integral de falhas/argumentos por evento; p_t e p_a/b/u permitem rastrear constituição parcial. Pcrt implementada como operação territorial, não como objeto explícito. |
| A11 | P | S3,S10,S11 | Documento 13/11 D17/D17a: ≥2 Upros e origens distintas; mesma origem só mais recente. Histórico V17 relata distinção por emissão e soma de ramos da mesma emissão; decisões 27/11 força×magnitude não resolvem inequivocamente precedência. Motor soma todas as chegadas vivas sem gate de origens/emissões. Pode disparar com uma única contribuição forte. Refratariedade de borda implementada; saídas Uint: intervalo mínimo 1,1 ms por pendência+refratariedade, sem trava própria extra da Upro. Entre sessões avança 0,2 s e salta 60 s; heap residual pode sobreviver. Filtros e Borda reinicializados por obra. |
| A12 | P | S1,S3,S10 | Diferidos: poda, Utad, inibição/troca de sinal, multiplicação e articulação glial, crescimento lento; topologia potencial restrita por territórios fixos, caixa ±3 e face; Ustr da cóclea conceituais, tr_cnt executa crescimento. Variantes limitadas a 8, j crescente, formas de integração e parâmetros provisórios no piloto. Confrontar com aprovação de 24/27/28, não chamar todo diferimento de defeito. |
| B01 | P | S2,S4 | Entrada arredondada (milhões): 210/201/121/159/365. 36 bandas comuns 275Hz–3,1kHz; única exclusiva Gym 200Hz (0,52% vs 0,03%); 27 fora. JSON bandas-incidencias local não disponível; sem distribuição integral por sessão. |
| B02 | L | S3,S8 | 21.731 pontos; offset por banda preserva identidade. Não há vetores de contagens por ponto no JSON; tr_cnt é truncado ao limiar de crescimento, não contagem total. Exigir fluxo ou exportação de histogramas existentes; se não preservado, reprocessamento de transdução separado e autorizado. |
| B03 | L | S3,S8 | Magnitude é reserva g, não amplitude física diretamente. Calibração g após 20/100/1000: 0,899/0,620/0,310. A distribuição das magnitudes musicais não está no exportado; caches de microfone não são magnitudes. |
| B04 | P | S8 | Recrutamento cumulativo dos pontos theta<x, três sensibilidades +20/+10/0 dB. Utrd acumula excesso saturado×reserva; refratariedade e disponibilidade alteram repasses. Não deduzir número efetivamente recrutado da contagem total. |
| B05 | P | S2,S4 | Taxas médias aproximadas 1,144/1,092/0,658/0,864/1,984 M incidências/s. Média global por vaga não é taxa de ponto ativo. Intervalos/autocorrelação não disponíveis. |
| B06 | L | S8 | Pontos da mesma banda compartilham comando e limiares aninhados; forte dependência plausível por construção, não independência Poisson. Sem timestamps por ponto, correlação real não medida. |
| B07 | L | S8,S9 | Filtros adjacentes sobrepostos e entrada comum podem induzir correlações. Pares constitutivos por banda não medem correlação transdutiva. Precisamos de correlação cruzada por atraso e taxa, controlando dependências do filtro. |
| B08 | P | S8 | V18 encerrada: frequência por lugar/tempo, pausa, direção, intensidade, ordem e duas fontes satisfizeram critérios reportados; saturação da área sensível, intensidade por áreas menos sensíveis, sem ruído interno e adaptação incompleta. V19 não testou preservação dessas diferenças após crescimento e integração; distinguir teto de informação da leitura efetiva. |
| B09 | L | S4,S8 | Sem os vetores de 64 bandas por gravação não se calcula cosseno/JSD espectral, muito menos por ponto e tempo. Usar magnitudes, taxas normalizadas e alinhamento por obra explicitamente, sem fazer média de uma métrica de cinco apresentações com pseudo-réplicas. |
| B10 | R | S1,S2,S8,S12 | Confundimento estrutural demonstrável pelo desenho: obra e instrumento mudam juntos (piano vs violino); intérprete, duração original, tempo de execução, silêncios e normalização do pico por arquivo também variam; Chaconne 184/750 s. Calibração do pico não equipara RMS, espectro ou trechos. Não há identificação independente do efeito obra. |
| C01 | P | S3,S4,S7 | Piloto 60s: prontas 1.167/8.275/8.275. Rodada principal: limites derivados 14.514–15.900 (790) e 15.598–16.694 (263), sob fidelidade da entrada e dos registros; ver seção quantitativa. Contagem exata por sessão e iniciadas requer ap_tr. |
| C02 | P | S4,S9 | Distribuição geométrica inicial e bandas disponíveis conhecidas; prontas por banda/posição não exportadas como tabela. Pares com ambos prontos: 21.770/23.397/24.486; isso não é número de fibras. |
| C03 | P | S4,S7 | Primeiro par com ambas prontas 54,084/19,425/19,450 s; primeira coincidência 54,142/19,447/19,474 s. Não são primeira Upro nem a mediana de maturação. Piloto primeira Upro ~54/19,4/19,4 s. Distribuição requer log_t. |
| C04 | L | S3,S8 | Crescimento conta eventos e, portanto, depende de taxa e sensibilidade; não há regressão por banda/limiar disponível. Ajustar tempo de exposição/área e relatar censura para Upros não prontas. |
| C05 | P | S3,S4 | Limites de incidências consumidas no crescimento: 150,740–157,574 milhões (790), 52,686–54,951 milhões (263). Equivale a ~14,27–14,92% e 4,99–5,20% da carga arredondada de 1,056 bi. Cont[17] e ap_tr permitem valor exato. Não chamar diferença de perda sensorial empírica. |
| C06 | P | S4,S9 | Pares iniciais possíveis/prontos: 31.988/21.770, 31.988/23.397, 33.794/24.486. Proporção 68,06%, 73,14%, 72,46%. Disponibilidade progressiva por sessão não determinada; ap_tr permite max dos instantes de conclusão. |
| C07 | R | S3,S7 | Atraso comum 52,667 ms vs 17,533 ms, diferença 35,133 ms; custos 9.480 vs 3.156 eventos, fator 3,004. Um atraso aditivo comum não altera diferença temporal entre duas emissões externas equivalentes depois de prontas, mas muda cronologia em relação à dinâmica interna; custo muda exposição. O piloto 21,6% vs 95,0% de reuso na segunda sessão ilustra confusão com maturação, não causalidade isolada. |
| D01 | R | S2,S4 | Uints por apresentação: 25.903/15.851/4.700/2.177/6.399; 42.451/10.140/2.458/2.020/4.963; 29.937/6.127/1.227/1.011/3.286. Total conferido. Série fina não disponível sem log_u; resolução por sessão satisfaz apenas descrição agregada. |
| D02 | L | S3 | u_nin final identifica disparo zero; log_u idade, log_f primeiro disparo. Total disparos não informa quantas Uints dispararam. Não usar ausência na amostra visual como nunca disparou. |
| D03 | P | S2,S3,S4 | Ramos candidatos totais 435.646/501.919/343.291. Média 7,92/8,09/8,25 por Uint. Operacionais r_ok/r_born, percorridos r_ch>0, participantes r_part>0; sem arrays, não determinar frações. Passagens não são número de ramos ativos. |
| D04 | L | S3 | r_born é habilitação, log_r também. p_t registra primeiro par, mas ramo-base compartilhado pode anteceder par, variante não tem timestamp explícito de criação; log_s aproxima início observável. Tempo exato criação→habilitação de todos os ramos não garantido. |
| D05 | L | S3 | log_u e log_f completos locais permitem idade até primeiro disparo (censura para silenciosas); amostra visual não serve. Checar float32 e unidade do índice. |
| D06 | P | S3 | p_nv máximo 8, variantes discretizadas por 66,7 µs, faixa extrema observada arredondada; ordem crescente privilegia j negativos se faixa maior que teto; p_dmin/max e p_vr do estado final permitem distribuição. Não afirmar variação verdadeira sem separar atrasos de emissão e chegada. |
| D07 | P | S3 | r_sem, r_part identificam variantes participantes. Defeito lógico condicional: ativação das variantes fica dentro de if not supr AND p_nv<MAXVAR; ao atingir 8, variantes ainda inativas podem jamais ativar. supr usa participação dos bases, não das próprias variantes, e base compartilhado pode ter participado por outra combinação. Não corresponde estritamente a sucesso de candidata do par; impacto desconhecido. |
| D08 | R | S2,S4 | Pares totais 103.298/119.304/71.733 menos Uints 55.030/62.032/41.588 implicam 48.268/57.272/30.145 pares adicionais se cada Uint tem exatamente um primeiro par. Exportação conta 48.096/57.099/30.107, diferenças 172/173/38. Código usa p_t>log_u[pu,0]+1e-12; empate temporal de pares adicionais os omite. É explicação compatível e, sob invariante, suficiente; confirmar nos arrays, não corrigir silenciosamente. |
| D09 | P | S4 | Entrada-entrada 21.764/23.397/24.457; demais 81.534/95.907/47.276 (78,93/80,39/65,91%). Não separa entrada-Uint de Uint-Uint. Mesmo essa contagem depende de integridade de p_a/b (A08). |
| D10 | P | S4 | Média 9,91/11,17/6,17 Uints/território; no interior relativo à face 42.598/48.235/40.184. Distribuição e gerações requerem eu e pares; localização de Uint escolhida não é função derivada. |
| D11 | R | S2,S4 | Taxas por milhão de incidências e razões calculadas na seção quantitativa. Oportunidades de pares prontos apenas totais; não normalizar constituições derivadas por pares exclusivamente externos. Chaconne vs volta agregada: 0,714/0,850/1,126 em Uints por incidência. |
| D12 | P | S3 | Cadeia estática documentada em A10; não há trace de cada falha, coincidência repetida, ID, força e integração. p_cnt final/cont resumido ajudam mas não reconstituem trajetória exata. Marcar indisponível onde faltar. |
| E01 | L | S3 | Diferenças de ap_u_nin com coorte por log_u fornecem total de antigas/novas. Os totais de disparos por sessão não identificam unidade. Não confundir UInt recém-criada com recém-ativa. |
| E02 | L | S3 | Diferenças ap_r_part, r_born<início; contagens podem contar múltiplas contribuições de mesma emissão. Passagens antigas não são participações antigas. |
| E03 | P | S2,S4 | Total de disparos 4.857.448/6.420.932/1.961.241; média aritmética por candidata 88,27/103,51/47,16 em todo o histórico (idade desigual). Não informa identidades nem mediana; ap_u_nin local. |
| E04 | N | S3 | Não há trace de contribuições por disparo. Ring final guarda últimos 64, não integrações anteriores. r_part agregado não determina quantas origens contribuíram a cada disparo. Se não existir outro registro, requer instrumentação e execução futura autorizada. |
| E05 | N | S3,S10 | Soma sem gate de origens ou dedup de emissão; força inicial 0,326, 5 contribuições rápidas de magnitude 1 ultrapassam 1,5; força de um ramo pode superar limiar após 181 promoções líquidas sem punição. Não sabemos quantas integrações ocorreram com uma origem; não simular frequência. Janela .9 ms < intervalo mínimo entre limiares 1,1 ms, logo não há reuso de mesma chegada em dois limiares ordinários; isso não resolve duplicação dentro de um. |
| E06 | L | S3 | r_f final existe em npz; sem arrays não determinar quantis por idade/origem/sem. Força positiva sem teto explícito (adição e punição proporcional). |
| E07 | L | S3 | ap_r_part por sessão permite promoções; cada chegada elegível na janela do limiar é promovida, não somente o conjunto mínimo suficiente. Validar cont[8] contra soma r_part. |
| E08 | L | S3 | Resumo local tem cont[9] por sessão. Punições por ramo e tempo não são registradas explicitamente. Uma chegada pode ser punida e logo promovida na mesma integração; amplitude da chegada foi calculada antes, na emissão. |
| E09 | L | S3 | r_f[r_part==0], separar r_ok e idade. Sem participação, força pode ser inicial ou menor por punição; não inferir valor por falta de disparo. |
| E10 | L | S3 | Força final x atraso x participação é associação, não trajetória. Para causalidade, força anterior ao evento não está gravada. Usar idade, exposição e comparação entre variantes. |
| E11 | P | S2,S3 | Disparos por sessão e por carga na tabela. Intervalo mínimo teórico entre disparos da mesma Uint 1,1 ms; logs float32 limitam análise de fase e contagem de empates submilissegundo. Intervalos empíricos exigem log_f completo. |
| E12 | P | S3,S8 | Reserva de saída por Uint (q,s; fG≈0,0110, tcG25ms, tdG2s) recupera por fórmula fechada; efeito por todos os ramos m*r_f. Integração rápida 0,3ms, lenta 0,9ms, limiar 1,5, disparo +0,6ms, refratário 0,5ms. Chegadas durante pendência/refratariedade entram no ring e podem participar depois; efeito quantitativo não medido. |
| E13 | L | S3 | Gini/entropia sobre vetor ap_u_nin, inclui zeros da coorte e normalização por duração/exposição. Média de E03 não permite inferir dispersão; usar distribuição e concentração top-1/5/10%. |
| F01 | P | S4,S9 | Proporções para dentro da face 77,41/77,76/96,62%. Só eixo x relativo ao limite: não prova volumetria funcional. Meio-esfera limita entrada, não todo nascimento; busca B não verifica raio. Auditar xyz, radial, espessura e volume fora da esfera. |
| F02 | L | S3 | Profundidade espacial não é número de transformações causais. Derivar profundidade de criação pelo par ancestral (ordem p_t/ID) e profundidade funcional por caminhos ativos; logs de participação por disparo faltam. |
| F03 | P | S3 | Crescimento L=Chebyshev; atraso base=Euclidiana×66,7µs; variantes somam abs(j) aos dois. Distância diagonal custa menos passos que tempo de percurso proporcional; trajetória é abstração, não caminho discreto real. Distribuição de atrasos precisa de r_atr, não r_len visual uint8. |
| F04 | L | S3 | Grau de entrada distinto por r_src e r_dst entre r_ok; separar número de ramos, fontes e emissões. Grau não garante simultaneidade nem participação. |
| F05 | L | S3 | Grau de saída único por origem→destino e número de ramos; versão operacional/participante. r_src exportado visual é coordenada, não ID; usar npz. |
| F06 | L | S3 | Grafo não é necessariamente DAG: reutilização de Uint pode ligar entidades antigas, inclusive potencial autolaço. SCC sobre r_ok, separar autolaços e pares candidatos. Não inferir ciclos por posição. |
| F07 | N | S3 | Mesmo SCC ativo e r_part>0 em cada ramo não demonstram uma travessia causal fechada; exige trace temporal/causal por emissão e integração. Indícios de atividade em SCC calculáveis, percurso real não. |
| F08 | L | S3 | Ancestralidade criadora pelo primeiro par não coincide com grafo final; para profundidade histórica, usar ordem de criação e p_a/b; para alcance funcional, r_ok e participação. Evitar recursão circular de ancestralidade posterior. |
| F09 | P | S3,S4 | Ramos/Uint 7,92/8,09/8,25 e pares adicionais/Uint indicam multiplicidade estrutural, não redundância funcional. Ramos-base reutilizados quando src/dst iguais, variantes podem ser duplicadas entre pares distintos. Dedupe de src,dst,atr e uso necessário. |
| F10 | R | S4,S9 | Pares iniciais interbandas realizados 416/459/19.649, 1,91/1,96/80,34% de entrada-entrada. Compacta permite até afastamento 4 mas nenhum pronto nessa classe; máximo observado 3. Descendentes não são classificados por atividade causal corrente; dado agregado limitado aos pares de entrada. |
| F11 | L | S3 | Idade x grau x força x participação por sessão, coorte e exposição. Sem poda/decaimento temporal explícito na V19, sedimentação não pode ser inferida da mera acumulação. Teste de consolidação exigirá mecanismo e critério próprios. |
| G01 | P | S3,S4 | Passagens agregadas e antigas por sessão disponíveis (tabela); vetor de ramo por sessão = diff ap_rch. Não dá para obter cosseno/Jaccard a partir de total e fração. |
| G02 | L | S3 | Vetores diff ap_u_nin, mesma ordem de IDs, zeros apenas para candidatas existentes. Dados locais. Reuso de caminho não garante mesmo Uint ativo. |
| G03 | L | S3 | Vetores diff ap_r_part; r_born e r_ok para separar disponibilidade. Não confundir r_part com evento distinto. |
| G04 | P | S2,S3 | Antes da sessão 3: 41.754/52.591/36.064 Uints; 296.300/388.393/282.746 ramos candidatos. Coorte de ramos efetivamente habilitados menor ou igual; identificar pelo r_born. Sem vetores, não calcular similaridade. |
| G05 | L | S3 | Janelas de log_f completas e alinhamento entre interpretações por tempo físico e posição musical como análises distintas. Não usar alinhamento que force similaridade por construção; para tempo da relação, manter timestamps. Amostra sistemática visual enviesada por ordem de evento. |
| G06 | L | S3 | Seletividade por taxa em coorte fixa, exposição e disponibilidade. Com uma obra diferente e quatro execuções da mesma obra, não inferir população de obras nem generalização fora da amostra. |
| G07 | P | S2,S4 | Ramos antigos usados Chaconne nas classes: comuns 97,5/97,8/98,7%; exclusivos 98,8/89,3/94,4%; mistos 82,9/81,4/87,5%. Isso identifica classes, não identidade de estruturas compartilhadas; nome 'genérico' é operacional da previsão, não conteúdo genérico comprovado. |
| G08 | L | S3 | Preferência exige vetores por identidade e controle por entrada. Contraste agregado de disparos mostra dissociação, não preferência de unidades. |
| G09 | P | S3 | Medida original usa bandas do primeiro par da Uint, não aferência corrente. Etiqueta misto inclui conjunto de bandas fora de comuns/exclusivas; comentário 0 sem classificação não corresponde ao código para ramos antigos. Preservar original, reclassificar por grafo de aferências à data; trace necessário para ancestralidade funcional. |
| G10 | P | S2 | Chaconne 3,2–7kHz chega a 2,4% por banda, fraco Gym; 27 bandas não classificadas. Classificação simétrica candidata (exclusiva de B também), definir limiares antes de cálculo exploratório, não reclassificar previsão original. |
| G11 | P | S2,S3 | Uints novas em territórios virgens: Chaconne/volta 2.646/372; 1.721/121; 1.436/166. Por milhão de entradas razões 5,46/10,91/6,64. São unidades, não territórios distintos. Denominador de oportunidades precisa de eu, datas e disponibilidade; erro de associação A08 pode afetar inclusive classe -1. |
| G12 | L | S3,S8 | Sem vetores de entrada e saída não confrontar similaridades; nulo ponderado por taxa e disponibilidade e nulo que preserva dependência espectral precisam de dados. Contagem agregada não é evidência discriminativa. |
| H01 | R | S3,S4,S7 | Faixa 263 vs 790: 12,72% mais Uints, 15,21% mais ramos, 32,19% mais disparos; na primeira sessão 63,88% mais Uints e 3,61x disparos. Atraso comum e custo de maturação variam juntos. Piloto confirma grande diferença em disponibilidade; não atribuir tudo ao atraso. |
| H02 | R | S4,S9 | Compacta tem 33.794 vs 31.988 pares possíveis (+5,65%), mas 26.083 vs 670 interbandas (38,93x), e 24.457 vs 23.397 pares realizados (+4,53%). No total, 41.588 vs 62.032 Uints e 1.961.241 vs 6.420.932 disparos. O ganho de diversidade espectral é geométrico e realizado em pares, não prova integração. |
| H03 | P | S4,S9 | Compacta 6.739 vs 5.552 Ustr (+21,38%); entrada média 3,22 vs 3,91; 396 territórios vazios e 49 com ≥9 chegadas na compacta. Distribuição final/saturação indisponível. Densidade e geometria variam juntas (decisão aprovada); braço densidade pareada só se necessário futuro. |
| H04 | N | S3 | Diversidade de origens por disparo não registrada. Grau de entrada estrutural calculável com raw; não substitui integração real. |
| H05 | R | S4 | Pares envolvendo Uint: 81.534/95.907/47.276. Compacta vs faixa263 49,29%; proporção 65,91 vs 80,39%; oportunidade de pares derivados não medida. Grande parte do total é derivada estruturalmente, conteúdo não demonstrado. |
| H06 | P | S2,S4 | Compacta/263: 67,04% das Uints, 68,40% dos ramos, 60,13% dos pares, 30,54% dos disparos e 84,09% das passagens. Disparos por mil passagens totais 0,196 vs 0,540. Redução de redundância, seletividade ou prejuízo permanecem concorrentes; nada permite hierarquizar arquitetura. |
| H07 | R | S2,S5 | Tempo máquina 7.787/8.328/7.414 s, fator 8,47/9,06/8,06 por s de som (919,589 s); passagens/s máquina ≈1,353/1,429/1,350 M. Soma 23.529 s ≈6h32 de máquina, parede relatada 4h13 com paralelo. Memória principal não publicada, sondagem ~5GB dois processos. Não extrapolar complexidade assintótica. |
| I01 | P | S2,S3 | Reuso pode resultar de ramos antigos disponíveis, ativos para todas as emissões de uma origem; teste adequado compara observado com passagens previstas a partir de atividade de origem, r_head e tempos de habilitação. Contagem agregada insuficiente para afastar nulo. |
| I02 | P | S2,S4 | Sobreposição espectral forte e efeito teto em 2b; uma única banda exclusiva. O 790 falha apesar de 98,8% de exclusivos usados. Não confundir ausência de espectro com ausência de passagem (atividade interna pode alcançar ramo ancestral exclusivo). |
| I03 | P | S3,S4,S8 | Entre pares externos prontos, 99,972/100/99,882% coincidiram. No caso Poisson independente estacionário, 2W fA fB T é número esperado aproximado de pares próximos, não nulo do motor (última falha, correlação, supressão por integração). Quase saturação sugere baixa seletividade inicial; estimar nulo condicionado, não assumir coincidência informativa. |
| I04 | R | S2,S3 | 2b binário 'alguma passagem' próximo do teto e classe pequena; diferença comum−exclusivo -1,3/+8,5/+4,3 pontos percentuais, não medida de intensidade ou discriminação. 2a maioria fácil com acumulação. Preservar teste original e propor taxa, uso integrativo e intensidade como explorações. |
| I05 | R | S1,S2 | Ordem fixa: mesma obra quatro vezes e obra diferente por último; maturação, disponibilidade e punição mudam com a história. Não há contrafactual ordem invertida. Nem os três braços nem as cinco sessões são repetições independentes para inferência estatística de estímulo. |
| I06 | R | S2,S4 | Chaconne 365M vs 121+159=280M nas duas voltas juntas, taxa externa aproximadamente 2,60× a média das voltas. Chaconne gera mais Uints brutas que Coleman, mas normalização por entrada muda conclusão contra volta agregada nas faixas. Não equiparar pico calibrado a exposição igual. |
| I07 | R | S3,S9 | Partição inicial, pares no território, viés de equidistância, raio de busca, desempate, força inicial, variantes e regras de crescimento são fornecidos. Instâncias são determinadas por eventos, mas não toda a organização possível é livre; autonomia delimitada pelo desenho. Isso não é circularidade automaticamente; explicitar o que foi dado. |
| I08 | R | S1,S3 | Contraexemplo lógico: se toda via disponível se propaga quando origem dispara e todas as fontes de uma banda têm eventos correlacionados, reuso e formação de pares podem ocorrer sem discriminação de obra; uma Uint pode integrar intensidade comum sem especificar conteúdo. Critério de representação exige adicionalmente organização especificadora, fundamentação e determinação autônoma, com controles de referente vs canal. Não é refutação da teoria; é refutação da inferência automática. |
| J01 | R | S1,S2 | P1 e 2a/2c passam em todos, 2b falha no 790. 11/12 avaliações de critérios, não testes independentes. Todos os cálculos de taxas, diferenças, nulos e hipóteses deste relatório são retrospectivos. |
| J02 | P | S2,S3,S7 | Negativo formal 2b faixa790; resultado exploratório de falta de disparo no piloto 790 aos 60s; limitações de cap, territorialidade, crescimento, possíveis defeitos documentados. Dados e logs locais de execuções interrompidas não auditados. |
| J03 | R | S3,S4,S12 | Inventário das lacunas: arquivos locais existentes de estado e agregados por sessão; fluxo completo de entrada e trace evento→participação não demonstrados como preservados; visual binário inacessível, não substitui raw. Distinção L vs N no presente relatório; não preencher valores faltantes. |
| J04 | P | S13 | Parecer de anterioridade existente e docs de 09/11: GWR (Marsland 2002), Gerstner 1996, Izhikevich 2006, HOTS, GNG temporal, aprendizagem de atraso; crescimento e coincidência não inéditos. Não realizei nova revisão sistemática nesta etapa independente de dados; revisar integralmente métodos/resultados antes de reivindicação. Referências e escopo no parecer. |
| J05 | R | S1–S13 | Matriz de reivindicações ao fim: constituição operacional candidata, reuso de caminhos, crescimento dependente de estímulo/história, relação com tempo operacional; não demonstra especificidade de conteúdo, suficiência representacional, memória funcional, aprendizagem contínua em tarefa ou consciência. |
| J06 | P | S2,S3,S12 | Código congelado e manifestos parciais públicos, arquivo de estímulos com fontes declaradas. Falta pacote raw verificável, ambiente, comandos, hashes, parâmetros, licença e logs. Não chamar reprodução independente de realizada. |
| J07 | P | S1–S13 | Parecer independente estático/quantitativo entregue; revisão humana e comparação com análise de Claudia pendentes. Não encerrar V19 até avaliar A08/A09/A11/D07 e coorte funcional G04. |
| J08 | R | S1,S3 | Proposta de decisão: primeiro dados locais, esclarecer regra de origem/emissão e erros; se relevantes, nova versão corretiva separada, teste pré-registrado; se íntegros, investigar especificidade temporal/funcional antes de expansão. V20 glial continua candidata, não autorizada neste relatório. |

## 4. Matriz de reivindicações e decisão

| Reivindicação | Evidência disponível | Estatuto |
|---|---|---|
| A V19 pode instanciar concretamente Uints/ramos a partir da dinâmica e factories fornecidas | Código e registros agregados; estado inicial lógico sem Uints/ramos | Candidata a demonstração computacional condicionada à auditoria de execução e invariantes |
| A organização pode ser percorrida posteriormente | P1/2a, percentuais e contagens | Sim, reuso de passagens nas condições testadas; não acesso representacional estabelecido |
| A constituição depende da história e disponibilidade | Crescimento e retenção, pilotos e sequência fixa | Consistente com mecanismo e observação; contrafactual histórico não realizado |
| Há constituições envolvendo estruturas anteriores | Pares derivados majoritários | Evidência estrutural condicional à integridade dos pares; sem comprovação de conteúdo derivado |
| Geometria 3D aumenta diversidade de pares interbandas | Auditoria + 19.649 pares realizados | Sim, efeito conjunto geometria/território; integração e especificidade desconhecidas |
| A Chaconne evoca menos disparos apesar de maior carga/passagens | Contagens recalculadas | Observação robusta nos três braços, seletividade candidata, não reconhecimento |
| As malhas representam obra, timbre, nota ou melodia | Nenhum teste suficiente de especificidade/individuação/controle referente vs canal | Não demonstrado |
| O tempo é conteúdo representacional e não apenas parâmetro causal | Atrasos operacionalizados, coincidências e variantes | Hipótese aberta; não confundir atraso implementado com conteúdo |
| A V19 demonstra consciência | Nenhuma medida apropriada | Não |
| A arquitetura é necessária ou mínima | Nenhuma ablação suficiente | Não |
| A V19 tem novidade científica por crescer menos e voltar a crescer | Antecedentes GWR e aprendizagem temporal | Não reivindicar; possível novidade de combinação depende de revisão |

**Próximo passo estritamente analítico:** obter as três saídas principal-*-esq.npz, estados finais e logs; preferir exportações textuais/npz sem dados pessoais e sem distribuir estímulos com licença incerta. No estado, conferir ne/npar/nr, cont, glob, mem, nmem, eu, pslot, r_, p_, tr_cnt. No npz, verificar invariantes e snapshots cumulativos ap1..5_tr/rch/u_nin/r_part; calcular coortes fixas e matrizes. Para comparação com Claudia, usar os mesmos denominadores e distinguir arquivos locais medidos de inferências. Se houver divergência, investigar origem no código/dados, não votação entre assistentes. Não é necessário executar novos experimentos para extrair esses vetores. Não abrir resultados de Claudia antes desta entrega; qualquer complementação posterior será identificada como análise cruzada.

## 5. Fórmulas reproduzíveis

Para braço a, sessão s: U_s, R_s, D_s são contagens de S2; E_s é a entrada arredondada de S2 em milhões; P_s e f_s são passagens e fração antiga de S4. U/M=U_s/E_s; D/M=D_s/E_s; D/mil passagens=1000D_s/P_s; P/entrada=P_s/(10^6 E_s); novas passagens=round(P_s(1−f_s)); razão Chaconne/volta para grandeza X=(X_5/E_5)/((X_3+X_4)/(E_3+E_4)); pares derivados=pares totais−soma(coincidiram) em afastamento; pares adicionais=pares totais−n_uints (condicional à correspondência 1 criação/Uint). As tabelas não são dados empíricos novos: derivam de contagens registradas. Cálculo em aritmética double, valores exibidos arredondados. As inferências de crescimento são demonstradas na seção 1.2.

**Conclusão:** a V19 é promissora enquanto investigação da constituição determinística/autônoma de relações a partir de incidências. A observação mais relevante é a dissociação entre propagação e integração, juntamente com a grande proporção de constituições estruturais derivadas. O maior risco imediato é atribuir a estas operações uma condição de representação não testada, especialmente se as integrações não satisfazem as regras de origem vigentes. Recomendação: congelar execução, auditar dados locais, resolver divergências e só depois deliberar sobre V19.x ou V20.
