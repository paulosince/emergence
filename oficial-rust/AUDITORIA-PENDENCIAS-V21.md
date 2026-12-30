# V21 · auditoria de regras e organização do backend Rust

**29/12/2026 · inspeção documental e do código; não é implementação, nem aceite de teste.** Paulo confirmou cubos sobrepostos, distribuição aleatória de Ustrs e expansão da malha astrocitária quando necessário. O candidato são os quatro mapas RIL/RIP/ILN/ILP; retain RIL como comparação. Não se decidiu ainda a densidade absoluta em unidades de espaço do núcleo real nem a regra causal local que transforma os mapas em possibilidade de constituição. O observador não cria Uints, identifica fonemas ou escolhe alvos com base em clusters. Ver E20–E25 do [log experimental](LOG-EXPERIMENTAL.md).

## 1. Pendências de especificação científica e operacional

🟢 princípio definido; 🟡 falta formalização/seleção; 🔴 impedimento para integrar. A lista não reabre valores aprovados em [S-01–74](../docs/settings-fontes.md) e não transforma propostas novas em decisões.

| ID | Regra a resolver | O que já foi definido | Precisamos fechar |
|---|---|---|---|
| P01 | Campo e região de integração | 🟢 Quatro organizações sobrepostas, Ustr sorteadas/aleatórias, expansão local quando necessário; 1.728–2.197 pontos no proxy E16/E22 | 🔴 Transformar propriedades e convergências temporais em regras locais, sem usar coordenadas calculadas por observador ou criar destinos/Uints predefinidos. Definir transformação entre mapas analíticos e o volume físico, escala/tipologia e densidade inicial de Ustr, região/alcance, formação do grupo e primeiros marcadores. |
| P02 | Nascimento de Uint | 🟢 Ustr na região central, sorteio se várias (S-50–54), volume desocupado, corpo Uint 15 µm e Ustr 8 µm | 🔴 Resolver nascimento próximo à Ustr sem sobreposição dos corpos (S-51/S-52/S-72), e como o sinal local autoriza primeira constituição sem exigir um disparo prévio inexistente. |
| P03 | Reutilização de Uint | 🟢 Contato/tangência permite avaliar aceite, S-66; distinguir Upro/ramo/origem/emissão; hipótese de polivalência | 🔴 Quando/como o mesmo conjunto de regras permite aceitar novos ramos numa Uint existente ou criar outra; evitar inferir equivalência por origem ou fundir grupos de propósito. Testar contribuições reais, tempo, mistura e perda de discriminações. |
| P04 | Expansão e plasticidade Ustr | 🟢 Rede inicial aleatória, territórios 50 µm, ligação por sobreposição estrita, sinal 60 µm/s, dispersão; S-58–65 | 🔴 Critério local de necessidade, onde nascer próxima Ustr, evitar sobreposição de corpos sem lacuna de cobertura; plasticidade de enlaces e horizonte de propagação. |
| P05 | Crescimento, contato e conflitos Upro | 🟢 Marca 24h, procura distinta, velocidades 0,8 µm/min–58 µm/h, exploração 60 min, contato 1 min, filopódios 3 µm, tubos retos entre Ustrs e aceite antes de desvio em Uint; desempate comprimento maior, sinal mais antigo, sorteio com semente. | 🔴 Formalização do desvio após encostar, trajetória concorrente e conflito simultâneo, recuo e ramificação; Pcrt não seleciona parceiro globalmente. Preservar distinção entre crescimento provisório e ligação constituída. |
| P06 | Sobrevivência parcial | 🟢 S-50/53/55 nascimento sob demanda e prazo de procura; ligação parcial preservada segundo decisão S-55 | 🔴 Definir precedência quando parte conecta mas não há confirmação por disparo até fim do prazo. |
| P07 | Plasticidade da ligação | 🟢 Janela de aceite 100ms; estabilidade inicial 0,1–0,5, τ33ms; confiança inicial 0,1; marca da primeira emissão, repetições antes do aceite não alteram; classes por confiança×estabilidade; autapse permitida, autoevitação em Upro↔Upro | 🟡 Revezamento efetivo, revisão de confiança (confirmar/contrariar sem oráculo), efeitos simultâneos, regras de extinção e poda, trânsito após morte, conversões e curvas inteiras. Preservar parâmetros de calibração como tais. |
| P08 | Dinâmica de acesso | 🟢 Integração instrumental, limiar estrito, contribuições por intervalos, refratariedade e consumo nos casos aceitos | 🔴 Contrato de magnitude e sinal, duração, modulação, identidade, emissão com efeito local, preparação e acesso endógeno; fechamento de como PCRT e dinâmica de acesso interagem através de eventos causais sem misturar fabricação e uso. |

**Princípio de arquitetura:** fornecer factories e mecanismos não equivale a instalar instâncias representacionais. A seleção concreta deve emergir de regras locais. A comparação observacional por cubos não equivale à própria constituição. Nenhuma alteração no motor foi feita nesta auditoria.

## 2. Backend Rust: módulos efetivamente exportados

```text
oficial-rust/backend/core/
  Cargo.toml
  src/
    lib.rs
    espaco.rs          Voxel i64³, deslocamento verificado
    tempo.rs           Instante e Duracao u128
    medidas.rs         Comprimento i128; unidades, resto
    universo.rs        relógio comum; sem agenda geral
    adam/
      mod.rs
      corpo/
        mod.rs
        geometria.rs   casca estática, pose neutra
      endogeno/
        mod.rs         reservado, sem implementação
      sdom/
        mod.rs
        integracao.rs  Uint instrumental
        parametros.rs  conversões de alguns parâmetros S
        ensaio.rs      cadastro/entrega manual de incidências
```

Inspecionados [lib.rs](backend/core/src/lib.rs), [medidas.rs](backend/core/src/medidas.rs), [espaco.rs](backend/core/src/espaco.rs), [tempo.rs](backend/core/src/tempo.rs), [universo.rs](backend/core/src/universo.rs), [geometria.rs](backend/core/src/adam/corpo/geometria.rs), [sdom/mod.rs](backend/core/src/adam/sdom/mod.rs), [integracao.rs](backend/core/src/adam/sdom/integracao.rs), [parametros.rs](backend/core/src/adam/sdom/parametros.rs) e [ensaio.rs](backend/core/src/adam/sdom/ensaio.rs). A estrutura oficial não simula ainda ambiente, Utrd, PCRT, crescimento de Upro, Ustr, propagação, dinâmica endógena, ocupação, agenda causal geral ou contrato de dados com frontend. O código antigo ou bancadas observacionais não equivalem ao core oficial.

## 3. Separação de responsabilidades: três quesitos

| Quesito | Estado | Evidência e pendência |
|---|---|---|
| Inteiros versus float | 🟡 Parcial | Voxel, tempo, medidas, magnitudes e integração atuais são inteiros. `checked_add/sub/mul` protegem operações específicas. `Tick=u128` e `Magnitude=u64` são aliases instrumentais, não contratos completos de grandezas; `geometria.rs` duplica mm→pm com multiplicação direta de constantes. Não existe módulo compartilhado exclusivo para fronteiras float/int ou inventário completo de usos nos futuros mecanismos. Floats dos ensaios observacionais não determinam disparos do core. |
| Réguas / escalas sob demanda | 🟡 Parcial | `medidas.rs` converte unidades espaciais e temporais quando o chamador escolhe, com resto explícito e overflow verificado. Falta seleção de régua conforme grandeza/precisão, política adaptativa de cálculo/refinamento, razões/resíduos de taxas e decisões de arredondamento por mecanismo. 48 kHz = 62.500.000.000/3 fs; um intervalo arredondado repetido cria deriva. Fundamental 1 pm/1 fs não é escala mutável. |
| PCRT versus dinâmica de acesso | 🔴 Não implementada como fronteira operacional | `integracao.rs` fornece transformação local Uint; `ensaio.rs` instancia manualmente, não constitui. Nenhum módulo PCRT, Utrd, Ustr ou Upro. Não há comportamento de acesso representacional completo; um disparo isolado ainda não demonstra acesso de conteúdo. A fronteira depende de mecanismos/eventos, e Pcrt pode atuar antes de existir Sdom. |

### Proposta de destino arquitetural (a aprovar; não é estrutura atual)

```text
core/src/
  numerico/           operações sensíveis exatas, fronteiras float/int certificadas
  medidas/            conversões, regras de escala e resíduos
  espaco/             posição, ocupação, geometria/consulta espacial
  tempo/              instantes, duração, taxas e agenda causal comum
  universo/           estado físico e coordenação
  ambiente/           sala, caixas, fenômenos físicos
  adam/
    corpo/            partes, sensores, atuadores
    transducao/       mecanismos Utrd e entrada sensorial
    pcrt/             predisposição e operações de constituição
    sdom/
      unidades/        Uint, Upro, Ustr; estado e invariantes
      dinamica/        propagação, integração, emissão, preparação e acesso
    endogeno/          processos corporais fora do Sdom
  observacao/         eventos/dados exportados sem alterar dinâmica
```

Localização exata de Utrd/PCRT depende de suas fronteiras científicas: colocá-las exclusivamente sob um Sdom constituído pode introduzir circularidade; a divisão proposta é funcional, sem obrigar fluxo em camadas. PCRT deve solicitar criação/alteração por contratos explícitos e locais, usando a mesma infraestrutura numérica que a dinâmica; acesso opera sobre relações já constituídas, e eventos de ambos podem informar o outro mecanismo quando previsto pelas regras. A integração local é capacidade de Uint, não um classificador de representação. Não duplicar implementação da integração entre PCRT e acesso. A unidade responsável por um estado é autoridade única; eventos são registrados para observador, jamais interpretados para criar artificialmente o resultado. 

O frontend permanece independente, no caminho histórico `oficial-rust/interface/`; não faz parte do backend nem decide constituição.

## 4. Ordem de execução recomendada

1. Fechar P01–P03 e P04, sem transformar os mapas observacionais em alvos; depois P05/P06/P07 e P08. Recuperar regras válidas e preservar proveniência. 
2. Definir contratos numéricos, régua/taxa/retorno de resto e arredondamentos por mecanismo. Centralizar conversões críticas e demonstrar exatidão/certificação onde decisões possam mudar (IN01–IN06).
3. Integrar mundo, agenda causal bilateral, transdução, unidades, PCRT e dinâmica local por interfaces estreitas; sem valores inventados ou mistura indevida de responsabilidades.
4. Validar nascimento, contato, conexão parcial, renovação, poda, trânsito e localidade (T25–30, T52–56); avaliar sobreposição contra RIL, medir interferência e custos, preservar relações. 
5. Congelar a revisão do backend antes da sequência P01–P06 do [protocolo V21](https://github.com/paulosince/emergence/blob/auditoria/checklist-rust-20261229/oficial-rust/V21-ETAPAS-EXPERIMENTAIS.md). Os IDs P01–P08 deste documento são os desta auditoria, não as etapas experimentais do protocolo.

Não confundir prova da integridade do instrumento com confirmação de constituição representacional. Nenhum job ou teste novo foi necessário para esta conferência. 

## 5. Atualização de decisões — 29/12/2026, 18h14 BRT
**8/8 frentes conceituais discutidas e decididas**, P08 4/4; isso não é um placar de implementação/testes. S-75 raio de criação 25 µm; S-76 8 Uints/Ustr (4 e 14 alternativas); S-77 refratariedade absoluta inicial 0,7 ms; S-78 origem única permitida no acesso; S-79 limiar inicial exato 3/10 da referência constitutiva; S-80 duração inicial 1 ms independente da defasagem. P01–P07: quatro organizações sobrepostas com grupos distintos preservados (ABC ≠ ABD; generalização posterior); nascimento junto da Ustr respeitando espaço e capacidade; expansão local quando necessário; contorno de obstáculos; sobrevivência parcial sem disparo assegurado; reforço por participação efetiva, ausência não punida e dessincronia sujeita à consolidação. O [log](LOG-EXPERIMENTAL.md) registra o raciocínio, decisões e evidências. Permanecem as pendências operacionais da seção 1, especialmente densidade física inicial e transformação local dos mapas; referência constitutiva; quantificação da atribuição e do decaimento por dessincronia; limites numéricos e agenda causal. Este adendo substitui o estado de discussão conceitual anterior, não os requisitos ainda não implementados. V21 não iniciada.

## 6. Atualização — 29/12/2026, 20h50 BRT

S-81–94 consolidadas em [settings-fontes](../docs/settings-fontes.md), incluindo 14 protuberâncias fixas por Ustr, somas imóveis, setores direcionais deformáveis, contato físico e grau territorial até 14; [9.072 casos geometricamente compatíveis](RESULTADO-USTR-DIRECIONAL.md) e vídeo demonstrativo. Não é implementação do crescimento. Três pendências de geometria Ustr: (a) formalizar comprimento/forma de protuberâncias e contato material sem invadir soma (o intervalo antigo 10–25 µm falhou nos quatro eixos de 13.638 casos); (b) determinar como a ligação anterior é substituída por intermediária, continuidade dos sinais e atrasos, sem assumir equivalência; (c) definir escala/densidade e extensão direcional do alcance, manter ≤14, capacidade 8 Uints, volume livre e evitar colisão/suporte perdido em Uints/Upros preexistentes. Separadamente: emissão e propagação exterior de plasticidade, regra causal local dos quatro cubos, referência constitutiva local e parametrização de dessincronia/poda. Na branch de auditoria: protótipos de envelope conservador, índice espacial, agenda causal, geometria inicial, serialização e encaminhamento sem recirculação; ainda não integrados ao motor oficial. Escopo dos testes: 24/70 critérios históricos; 0/26 pré-rodada completos no motor integrado, com T25/T26 parciais. Não confundir número de bancadas aprovadas com critérios concluídos. Próximo foco: resolver geometria/contato físico e então completar e validar cadeia Utrd→Upro→Uint, PCRT versus acesso, integridade numérica, persistência e freeze V21.


## 7. Atualização — 29/12/2026, 21h07 BRT

Ustr, 1/3 decisões operacionais: S-95 aprovado, mínimo radial4,5 µm (0,5 µm exposto), máximo25 µm. [Sensibilidade](RESULTADO-USTR-COMPRIMENTOS.md): 2.540 casos compatíveis com critérios geométricos ampliados. Não é validação material/temporal. Próxima decisão: continuidade causal da conexão na inserção de intermediária; depois densidade inicial e expansão. Placar de testes integrados inalterado.


## 8. Correção — 30/12/2026, 08h03 BRT

S-96: uma ligação Ustr–Ustr funcional não é gatilho para nascimento intermediário. A questão 2/3 de substituição automática A–B por A–C–B foi retirada; resultados S94/S95 e vídeo não validam essa operação causal. S-95 segue como calibração inicial, não demonstra necessidade em expansões válidas. A próxima questão relevante é identificar a necessidade local que leva à expansão (S-59), localizar espaço realmente desassistido ou demanda de suporte não atendida, e verificar se a deformação acomoda a nova Ustr sem romper contatos funcionais injustificadamente. A geometria precisa passar pela auditoria material e causal antes da integração; nenhuma mudança no placar de motor integrado.


**08h06 BRT — S-97:** para nascer entre duas Ustrs, deve haver lacuna territorial que não possa ser coberta pela expansão das Ustrs existentes dentro do máximo da regra. Próxima bancada: distinguir lacunas solucionáveis por expansão de lacunas residuais, então testar nascimento necessário e viabilidade material da conexão. Não confundir lacuna territorial, volume material livre e capacidade de Uints. Nenhuma interposição automática.


**08h07 BRT — S-98:** os campos antigos, estendidos ao máximo antes do nascimento necessário em lacuna, acomodam-se depois em relação a C; somas fixos. Validar sequência causal, não apenas geometria final. A expansão que basta por si só deve terminar sem nascimento.

**08h19 BRT:** bancada geométrica local S97/S98 concluída [2.034 casos](RESULTADO-USTR-LACUNA-RESIDUAL.md), com distinção entre cobertura inicial, expansão suficiente e lacuna residual. Não fechar integração. Questão 3/3: escala e densidade iniciais; candidata BCC passo42µm com jitter±0,5µm/eixo, ~27 mil/mm³ nos volumes inicializados, ainda não fixada. [Justificativa geométrica e NB](../docs/literatura-densidade-ustr-2026-12-30.md).

**08h21 BRT — S-99:** referência BCC42µm, jitter±0,5µm/eixo aprovada como ponto de partida para comparar densidades. 3/3 decisões operacionais Ustr discutidas. Não confundir com 26 verificações integradas; implementar e validar geometrias, conexões, expansão, suporte e fronteiras numéricas em branch de auditoria; V21 oficial não iniciada.


**Atualização 30/12/2026 12h29 BRT — ordem de organização auditiva modificada pelo responsável:** Paulo escolheu começar pelo **RIL isolado**. As quatro organizações sobrepostas continuam registradas como hipótese de investigação posterior; não implementar a sobreposição como condição inicial obrigatória da primeira configuração RIL. Os testes analíticos de RIL, RIP, ILN, ILP permanecem observacionais; não exportar clusters ou endereços de Uints para PCRT. S142/S143 validaram raízes físicas candidatas, S144 domínio dos núcleos e orientação R, S146 régua de relações temporais locais de grupo. A materialização de I e L, rotas físicas Upro, nascimento/aceite e formação causal da convergência permanecem em aberto, mesmo no RIL isolado. Não declarar V21 pronta nem equivalência com a V18 por contagens.
