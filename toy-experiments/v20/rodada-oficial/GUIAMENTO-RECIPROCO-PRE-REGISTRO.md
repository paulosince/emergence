# V20: guiamento seletivo e recíproco pelas Ustrs
**Estado:** inclusão na campanha oficial confirmada por Paulo em 12/12/2026, às 21h10 de São Paulo. Proposta de operacionalização; não é regra quantitativa congelada, implantação, resultado ou validação neurobiológica.

## O que está em teste

A atividade da Upro é detectada perto de uma Ustr. Uma perturbação pode propagar-se pela rede; onde chega, encontra (ou não) atividade local compatível. Uma resposta seletiva percorre vizinhanças de volta. Ao longo do trajeto, Ustrs alteram o campo direcional disponível a pontas em crescimento. Elas podem convergir sem que uma Uint esteja previamente instalada ou tenha seu endereço difundido. Mais de duas Upros podem participar; o par é uma contraprova de mecanismo, não a unidade de seleção. O nascimento de uma Uint e o acoplamento final são observações distintas do guiamento.

## Evidência NB e limite de transposição

| Questão | Medida em artigo primário | Limite para a V20 |
| --- | --- | --- |
| A atividade pode orientar crescimento remotamente por um canal glial? | Em cocultura hipocampal, [Hung e Colicos (2008), figs. 1–3](https://doi.org/10.1371/journal.pone.0003692) mediram frentes de Ca²⁺ a 2–17 µm/s (média 7, 10 ondas) e direção preferencial a 42 e 126 µm. Carbenoxolona atenuou a orientação a 126 µm, sem abolir a orientação a 42 µm. A observação de virada usou estímulo repetido por 30–60 min. | Precedente de orientação em preparação específica, não de seleção de parceiros, resposta de volta, sinal neuronal retransmitido com fidelidade ou velocidade das Ustrs no núcleo coclear. A taxa média implicaria aproximadamente 18 s em 126 µm nesse cálculo ilustrativo, sem converter isso em parâmetro da PCRT. |
| A leitura do sinal é local e sensível à história? | [Bindocci et al. (2017)](https://pubmed.ncbi.nlm.nih.gov/28522470/) observaram respostas de Ca²⁺ compartimentadas e pontos de resposta local correlacionados a atividade axonal. [Perea e Araque (2005), figs. 5–8](https://doi.org/10.1523/JNEUROSCI.3965-04.2005) observaram que entradas distintas e suas interações modificam a amplitude e a extensão de respostas em processos de astrócitos de CA1. [Stobart et al. (2018)](https://pubmed.ncbi.nlm.nih.gov/29706581/) reportaram respostas locais aproximadamente 120 ms após eventos neuronais no córtex somatossensorial. | Apoia estado local não reduzido ao corpo inteiro. Nenhuma dessas medidas demonstra comparar defasagens de 1 ms depois de vários saltos gliais. Latência de resposta local, resolução de discriminação e velocidade de propagação são grandezas diferentes. |
| A mensagem na rede é o mesmo sinal que orienta a ponta? | [Guthrie et al. (1999)](https://www.jneurosci.org/content/19/2/520) demonstraram um componente extracelular mediado por ATP na propagação em cultura cortical. [de Ceglia et al. (2023)](https://doi.org/10.1038/s41586-023-06502-w) identificaram liberação focal glutamatérgica em subpopulações de astrócitos em preparações específicas. | Separar detecção da Upro, transporte na rede e saída direcional. Não presumir que glutamato transmite a mensagem dentro da rede, que todas as Ustrs necessariamente usam glutamato na saída ou que o núcleo coclear apresenta o mesmo mecanismo. Unidades funcionais não são tipos celulares. |
| Atividade desenvolvimental continua sem som? | [Tritsch et al. (2007)](https://www.nature.com/articles/nature06233) observaram episódios endógenos decorrentes de células de suporte de cóclea pré-auditiva de rato. [Babola et al. (2018), figs. 1 e 3](https://pmc.ncbi.nlm.nih.gov/articles/PMC6100752/) mostraram atividade espacialmente estruturada no colículo inferior de camundongos antes da audição, dependente da entrada coclear. | Isso fundamenta investigar uma fase constitutiva separada, não adicionar rajadas do minuto 50 nem transformar eventos pré-auditivos em reapresentação acústica. Não instalar tonotopia ou conexão binaural representacional. |

## Implementação proposta, explícita e falsificável

1. **Estado de entrada por região da Ustr.** A incidência percorre apenas a Upro fisicamente construída e produz sinal na ponta quando o alcance é real. O setor acessado lê somente a história de sinal que chegou a ele e retém um estado transitório local. Separar a intensidade observada do tempo e da direção de chegada. Uma concentração instantânea não identifica a origem: fontes mais fortes/longínquas podem produzir o mesmo valor de fontes fracas/próximas. As coordenadas e IDs completos existem no observador, nunca como paisagem de destinos.
2. **Propagação e resposta são operações distintas.** A frente de ida só se transmite por contato ou sinal recebido, com tempos finitos. A regra seletiva candidata modula a resposta pelo estado local previamente formado pela atividade da Upro: sem evidência local, o sinal recebido não ganha a resposta que cria a pista. Dentro da Ustr, a região que recebeu mantém o sentido local de retorno enquanto a pista durar. Não recuperar uma rota centralizada, não retransmitir automaticamente como se fosse reciprocidade e não ler a janela hebbiana por fora do mecanismo. Preservar concorrência entre várias regiões sem corte artificial de candidaturas.
3. **Orientação e constituição.** A pista de volta pode modular a direção escolhida pela Upro nos locais realmente atingidos. Registrar a curvatura antes de qualquer Uint. A eventual Uint surge por regra local; contar separadamente convergência multi-origem, nascimento com suporte de uma única origem, detecção de ITS, contato físico, aceite, chegada e reuso. A orientação não calcula a geometria desejada, não escolhe uma Uint à distância e não instala uma conexão binaural.

### Verificações indispensáveis

- Trocar sequência temporal local preservando origem, energia total e oportunidades físicas. O braço seletivo precisa distinguir alguma diferença além do volume de atividade; se não, é um mecanismo permissivo por atividade, não demonstra compatibilidade temporal.
- Suprimir apenas a resposta recíproca conservando propagação da ida, presença de Ustrs e campos não relacionados. Uma frente que chega sem retorno ou sem modulação não conta como ciclo recíproco. Mudança distal anterior à chegada física denuncia efeito à distância.
- Igualar a concentração instantânea entre dois históricos distintos; verificar falsos reconhecimentos, mistura de múltiplas fontes, perda de informação e dependência de geometria. Mudar IDs de auditoria e ordem de serialização em timestamps iguais não pode mudar os estados físicos.
- Guardar denominadores: elegíveis na borda, nascidas, saídas físicas, pontas com atividade ao alcance de Ustrs, ida, oportunidade/evidência de resposta, retorno, orientação, convergência, constituição, contato, aceite, transmissão e reuso. Sem oportunidade física, ausência de retorno ou ligação é um resultado de alcance/tempo, não uma refutação de seletividade.
- Antes das quatro VMs, congelar a forma de retenção local, a variável de compatibilidade efetivamente acessível, as condições de saturação/expiração e o relógio. Justificar valores com leituras e registrar quais são escolhas instrumentais. A janela de seleção de incidências (1 ms, quando aplicável) não é janela, resolução ou velocidade da onda glial. Nenhuma nova fonte de atividade ou alteração dos estímulos aprovada neste documento.

O conjunto oficial de quatro VMs e oito condições permanece. Verificações de invariantes no código não são rodadas científicas adicionais. Não usar a V20.3 escalar nem ensaio intrafeixe como substituto de execução, do atlas oficial ou da análise.

## Forma candidata de captação no setor (implementada, não calibrada)

[`pcrt/estado_ustr.py`](pcrt/estado_ustr.py) usa duas retenções leaky do mesmo histórico de doses que alcançaram fisicamente um setor, em cada uma de duas entradas: campo próximo e chegada pela rede. As duas entradas são canais físicos, não identificação da Upro. Os tempos de relaxamento rápido e lento são explícitos, sem valor padrão. No instante da chegada, cada retenção decai como `exp(-Δt/τ)` e soma a dose do seu próprio canal. O contraste de cada canal é retenção rápida dividida pela lenta. Esse quociente discrimina *algumas* mudanças na ordem temporal que não mudam a dose acumulada, o valor lento, ou a amostra que chega agora. Duas histórias podem ter o mesmo par de retenções: o quociente não recupera uma sequência, um tempo de percorrimento ou uma origem.

A hipótese de comparação é que a distância entre os contrastes pode modular uma resposta local ao desafio que já chegou. Só há oportunidade se houver nova chegada e as duas leituras superarem o piso. A leitura local usa somente o estado anterior à chegada; uma exposição exatamente simultânea é guardada para as próximas chegadas e não vale retroativamente. A ordem de serialização de amostras no mesmo timestamp não aumenta o número de respostas. A modulação linear por distância normalizada é um **modelo de observação proposto**, não sinapse, endereço, memória de caminho, retorno físico já medido ou operação biológica demonstrada. O piso de observação não determina a janela hebbiana. Nenhum encaminhamento é instalado por esse módulo.

- **NB que sustenta a separação das medidas.** [Perea e Araque, figs. 2, 4, 5 e 8](https://doi.org/10.1523/JNEUROSCI.3965-04.2005) observaram combinação não aditiva dependente de estímulo e efeitos em territórios locais de processos; isso não informa nossa fórmula linear ou sua tolerância. [Bindocci et al.](https://doi.org/10.1126/science.aai8185) observaram eventos locais e cinética heterogênea; isso não significa que todo setor tenha exatamente duas constantes exponenciais.
- **Não tratar latência como retenção.** [Stobart et al.](https://doi.org/10.1016/j.neuron.2018.03.050) reportaram latência de cerca de 120 ms entre respostas neurais e gliais em córtex somatossensorial. [Parallel astrocyte calcium signaling, fig. 2F](https://pmc.ncbi.nlm.nih.gov/articles/PMC8147697/) mediu 3,12 ± 1,30 s para uma transição de 90% a 30% do pico glial no bulbo olfatório. [A spatial threshold for astrocyte calcium surge, fig. 5F](https://elifesciences.org/articles/90046) mediu 4,8 ± 0,2 s de 90% a 10% nas arborizações, em outra preparação e protocolo. Essas durações não são constantes τ por si e não medem a seletividade recíproca na via auditiva. Nenhum valor numérico foi importado para a V20 oficial a partir dessas medidas.
- **Vínculo físico já verificável.** [`pcrt/leitura_setores.py`](pcrt/leitura_setores.py) consome o lote do relógio e entrega cada exposição e cada chegada somente ao setor da porta instalada pela geometria. As identificações ficam no envelope do observador. Registra tempo, amplitudes, contraste e motivo (sem chegada, sem suporte, contrastes distintos ou oportunidade). Não transforma a oportunidade automaticamente em emissão.
- **Limites antes da VM.** Ainda faltam o vínculo da ponta pós-Cpro com a dose local, o atraso/atenuação e a regra física de emissão/retorno, a formação de Uints, os aceites e o reúso. Congelar os parâmetros antes do áudio oficial, enquanto ainda não há resultado para otimizar. Um contraste isolado separa histórias, não certifica reconhecimento de parceiro; registrar taxa de colisão de contrastes e oportunidade conhecida no controle pareado, sem mudar o estímulo. Não disparar a campanha com os números dos testes unitários.

Os testes verificam invariância à renomeação e à ordem do lote, causalidade da chegada e diferença de contraste com mesma dose total e mesma leitura lenta. Há caso que distingue contrastes sem exceder o limiar em nenhum dos braços: diferença detectada não é oportunidade de resposta por definição. Nenhum desses testes é uma nova bancada, traçado acústico ou resultado de guiamento.

### Fronteira ponta–campo–setor

[`pcrt/pos_cpro.py`](pcrt/pos_cpro.py) conta separadamente eventos na boca, na ponta intrafeixe, sem Upro e no empate com passo de crescimento. **Boca não produz dose automaticamente.** O produtor vivo deve confirmar que a incidência chegou à ponta no instante em questão, fornecendo a posição real no atlas. [`pcrt/campo_ponta.py`](pcrt/campo_ponta.py) usa coordenadas do atlas em mm para localizar as portas de captação já existentes; não instala geometrias. O alcance para indexação, a atenuação e o tempo de propagação são fornecidos pelo modelo de campo, sem valores padrão. O índice não representa difusão volumétrica por si só. As unidades apenas recebem amostras; o observador conta quantas portas estavam no alcance, quantas doses foram agendadas e captadas e quantos pulsos não encontraram nenhuma porta.

A dose agendada usa posição e instante de chegada explícitos. Se a porta mudar de posição em voo, a dose antiga não a segue por ID. Este envelope não estima a nova dose; no mundo com movimento ela deve vir da amostragem do campo volumétrico na nova posição. A verificação de contrato usa coordenadas instrumentais, nenhum parâmetro de tecido e nenhum áudio. O próximo vínculo é resolução da emissão/retorno e alimentação por geometria viva, com difusão, crescimento e condução pós-Cpro, antes de interpretar qualquer evento como guiamento. Executar os testes deste pacote com `PYTHONPATH=../entrada python -m unittest discover -p 'teste*.py'` no diretório `pcrt`.

### Condução distal no relógio compartilhado

[`pcrt/conducao_distal.py`](pcrt/conducao_distal.py) instala só as bocas cujo registro UPRO v1 confirma abertura, no instante do próprio registro, e mede o comprimento real dos trechos aceitos na cena. Recebe a incidência de `BOCA` como entrada **para percorrer** o trecho distal. No horário previsto de alcance, lê novamente a posição e o comprimento disponíveis. Se já houve avanço físico, a incidência segue em percurso até o novo alcance; ela não emite na coordenada antiga por causa de uma previsão desatualizada. O relógio guarda uma próxima verificação por tronco, não uma agenda de todos os pulsos a cada passo. As magnitudes continuam independentes. O índice da origem é usado somente para localizar o próprio trajeto e não está no pulso espacial de saída. Velocidade sem valor padrão, distinta do crescimento e da velocidade do atlas.

Se o horário de avanço coincidir exatamente com alcance, registra-se o empate separadamente e não se força uma liberação. Antes da execução oficial é preciso fixar explicitamente o tratamento dos empates caso ocorram; não interpretar empate omitido como ausência biológica de emissão. Um passo sem predecessor contíguo falha em vez de inventar distância ou pular espaço. O contrato termina na ponta de um tronco, não implementa Tiamat, apreensão por Uint, a geometria viva que decide cada passo, nem emissão de volta de Ustr. Testes de integração com a captação confirmam ordem, atraso e conservação de pulsos; os números são instrumentais e não são resultado experimental.

### Integração causal da ida e do retorno local

A captação de ponta em posição confirmada pode alimentar um contato existente
por uma conversão local explícita. O envio usa apenas a dose que realmente
chegou pelo campo; recepções pela rede e o retorno extracelular não são
realimentados automaticamente. Atrasos de transporte são os do contato.
Uma leitura seletiva habilita emissão posterior na posição da porta no
momento de produção. Sem porta, não há emissão. O retorno é um segundo
campo: a ponta pode amostrar a concentração na posição atual e na sua
microvizinhança, mas não lê a identidade, a posição exata do emissor,
nem um vetor que indique o destino. Concentração fora do suporte é nula
e o efeito a distância depende do meio, não de endereço ou alvo no pulso.
A implementação atual cobre um contato e o retorno ao campo local,
não instala transporte multissalto nem define como o alcance da onda
varia em rede. Tampouco fecha leis quantitativas, deslocamento, Tiamat
ou constituição de Uints. Testes de contrato não são resultados do áudio.

### Continuidade e exclusão no crescimento distal

A entrada da condução agora pode ser gerada pela geometria no mesmo
lote causal. Uma proposta começa na ponta física anterior, passa pela
máscara fornecida pela rodada e é comparada com os trechos existentes e
as outras propostas. O teste usa distância contínua entre segmentos,
inclusive cruzamento no interior, não apenas distância entre pontas.
A malha de busca é um índice, não uma escala de decisão. A vizinhança
imediata ao longo do próprio cabo é isenta por continuidade, mas a ponta
não pode retornar sobre o trecho pai. Propostas simultâneas em conflito
são retidas; essa política conservadora não afirma precedência biológica
e deve permanecer registrada, inclusive quando houver empates. Não se
escolhe vencedor por ordem do arquivo ou ID. Este contrato não define
raios, passo, proposta direcional, nascimento ou bifurcações; não
substitui a máscara do atlas nem garante exclusão contra trechos
intrafeixe ainda não registrados no produtor.

A montagem distal resolve cada lote no mesmo relógio: propostas passam pela
exclusão, só trechos aceitos mudam a condução, e o campo é amostrado na
vizinhança da ponta. A regra local recebe coordenadas, último deslocamento
e suporte físico, não a chave de origem nem o destino. Pode não crescer;
caso proponha, o deslocamento só é avaliado no instante futuro em que se
completa, com os obstáculos presentes naquele instante. Não há crescimento
por simplesmente abrir uma boca. A fonte de oportunidades, a lei de decisão
e o raio de sondagem precisam ser fornecidos pelo protocolo. Essa montagem
não instala constituição de Uint, Tiamat ou matriz de VMs.

### Sequência de brotamento distal autorizada em 13/12

A montagem usando montar_brotamento liga pulsos que atingiram a ponta
real à proposta de extensão. Abrir a boca ou receber um pulso que
permaneceu intrafeixe não causa uma proposta. A tangente inicial vem
do último segmento registrado da boca. Primeiro a ponta prolonga essa
tangente com uma componente lateral de afastamento ponderada pelos
deslocamentos físicos das pontas vizinhas. A consulta ao campo de
retorno é proibida até haver um trecho aceito e folga local. Isolamento
já satisfaz a folga, mas a ponta ainda dá o primeiro passo pela sua
tangente. Se não houver direção lateral resultante, a política não
escolhe um lado por ID. A geometria pode bloquear o passo.

Quando há espaço, amostras simétricas do campo dentro do raio local
podem orientar a ponta. Se o campo não apresentar gradiente acima do
piso definido pelo protocolo, a ponta continua pela direção já
observada; nenhum alvo é criado ou consultado. O afastamento não
substitui as verificações de colisão, e contar um passo proposto não
é contar movimento. A auditoria diferencia propostas e trechos aceitos
por etapa, com o vizinho mais próximo antes/depois quando observável.

Sagasti et al. (2005), DOI 10.1016/j.cub.2005.03.048, filmaram e
observaram repulsão direta entre axônios sensoriais periféricos em
zebrafish. Kapfhammer e Raper (1987, PMC6568850) observaram respostas
ao contato dependentes do tipo de neurito em cultura. Esses achados
motivam um mecanismo local, não demonstram um campo repulsivo por
distância, um raio ou essa sequência no núcleo coclear de mamífero.
Todas as escalas são entradas explícitas. Os testes injetam um meio
simples exclusivamente para verificar causalidade e ordem; não fixam
velocidade, raio, ganho, piso ou unidade biológica. A oportunidade no
código nesta montagem vem de pulsos efetivamente chegados, sem relógio
constitutivo basal nem rajadas artificiais. Nenhuma rodada oficial
foi lançada para essa verificação.
