# V0.19 — Correção 06 (organização glial): proposta de mecanismo, alternativas, instrumentação e minuta de pré-registro

> **Renumeração [R 01/12]:** a correção da glia passou a ser a **07**; a 06 é a ocupação do espaço ([investigação](investigacao-tamanhos-e-ocupacao.md)). O nome do arquivo fica como está, para preservar o rastro.

**01/12/2026 · Claudia.** Segue a [diretriz](V19-correcao-06-glia.md) e a [auditoria](auditoria-correcao-06-glia.md).

**Estado: PROPOSTA, revisão 1**, para avaliação de Paulo e Clara. Nada foi implementado nem rodado.

**Revisão 2 (01/12): mecanismo decidido por Paulo** [R]. A regra abaixo **substitui a proposta A** das seções 2–4, que ficam como registro do caminho.
- **Gatilho:** a comparação numa Ustr pede uma Uint nova, e essa Uint não tem onde ser registrada (registro da Ustr mais próxima cheio, ou nenhuma Ustr a até 3 cubos). Nesse instante nasce Ustr nova ("Isso mesmo"). Nenhuma Uint existe sem Ustr.
  - Dado que apoia [M]: na Planar encurtada (rodada 3), nenhuma das 10.039 Uints fora do registro virou membro de par; entre as registradas, 37% viraram.
- **Sem marca de demanda:** sem limiar, decaimento nem espera ("Sem marca").
- **Alcance de uma Ustr:** 3 cubos ("3 cubos").
- **Posição:** a Ustr nova nasce da que estourou, na direção em que as Uints estão nascendo, seguindo a coordenada da Uint com distâncias preestabelecidas. Com D = distância da mãe à Uint:
  - nascem n = arredondar para cima (D ÷ 6) Ustr, espaçadas por igual no segmento;
  - com n = 1, no meio do caminho;
  - cada Ustr fica a no máximo 3 cubos da Uint ou da vizinha ("Isso mesmo").
- **Ressalva da Clara** (não pressupor que contagem, distância ou carga, sozinhas, bastem). Resposta registrada: o estouro só acontece quando a atividade (uma coincidência) pede Uint nova e não há onde registrá-la. Esse é o equivalente do sinal dos neurônios no modelo neurobiológico, e não foi encontrado mecanismo que exija regra a mais. Fica para a Clara conferir.
- **Em aberto:**
  - repartição do território (decisão 4: pares partidos). A posição no segmento sugere que os membros antigos ficam onde estão, mas isso não foi decidido;
  - teto, ablações, nomes, janela.
- **Cubo ocupado → nova correção antes da 06** [R]. A exclusividade de uma unidade por cubo foi escolha de engenharia, sem decisão registrada. Paulo decidiu:
  - definir uma medida espacial mínima, em que cada unidade ocupa o volume do seu tamanho;
  - manter o cubo de 20 µm como unidade de medida, com frações onde for preciso ("1,43 m³");
  - pesquisar os tamanhos antes;
  - fazer essa correção **antes** da 06.

**Revisão 1 (01/12):** incorpora a [orientação complementar sobre a proliferação local de Ustr](orientacao-correcao-06-proliferacao-ustr.md) [R]. Nenhum mecanismo para reduzir a proliferação: a queda, se houver, deve emergir. O que mudou:
- seção 2.2: a linha da janela de proliferação;
- seção 2.4: espera e teto passam a ser só parâmetros operacionais;
- seção 2.5 (nova): de onde vem a demanda e as incompatibilidades com a orientação;
- seção 4: o risco 1;
- seção 5: novos registros por janela de tempo;
- seção 6: G3 vira uma cadeia de previsões e entram as regras de interpretação;
- seção 7: a duração da janela.

Marcas: [L] literatura (com o nível de leitura); [M] medido; [R] decisão do responsável; [A] proposta da Claudia, a decidir.

**Nomes:** a proposta descreve os elementos por extenso ("divisão da Ustr", "demanda não atendida"). Não são nomes de termos aprovados; ficam assim até Paulo decidir os nomes.

## 1. O que o modelo neurobiológico mostra [L]

| Achado | Fonte e leitura | Confiança |
|---|---|---|
| A maior fonte de astrócitos no córtex pós-natal é a **divisão local de astrócitos já diferenciados**; as células novas se integram à rede glial existente | Ge et al. 2012, *Nature* — **só resumo** (o texto integral não abriu: captcha no PMC) | média |
| Astrócitos vizinhos dividem o espaço com pouca sobreposição (0–5 µm na borda); os autores propõem **inibição ou competição entre vizinhos** | Stork et al. 2014, *Neuron* (mosca) — texto integral, pela ferramenta | alta |
| Removidos quase todos os astrócitos, os que sobram **crescem ~1,9 vez** e ocupam o espaço vago; com ~73% removidos, os restantes compensam quase toda a cobertura. Divisão depois da remoção: **não examinada** | Stork et al. 2014 — idem | alta |
| A entrada dos astrócitos na região de sinapses é guiada por **sinais vindos dos neurônios** (FGF), que agem à distância como pistas de direção | Stork et al. 2014 — idem | média-alta |
| **Na via auditiva:** a proliferação de células novas no núcleo do corpo trapezoide sobe até um platô (P2–P12) e cai bruscamente perto do início da audição (P12–P15). A remoção das **duas** cócleas **reduziu** a proliferação em P6, P10 e P13; a de uma só, não. Os autores propõem um sinal da periferia que sustenta a proliferação | Saliu et al. 2014, *J Comp Neurol* — texto integral, pela ferramenta | alta para os números; mecanismo não identificado |
| Na mesma região, a glia passa de ~1:1 para ~1,5 glia por neurônio entre P3 e P6, na janela de crescimento e poda do cálice de Held. Quem mais cresce é a linhagem dos oligodendrócitos (×2,3); os astrócitos, ×1,1 | Brandebura et al. 2018, *Dev Neurobiol* — texto integral, pela ferramenta | alta |
| Bloquear a atividade espontânea reduziu os astrócitos em ~19% (cultura), **sem mudar a proliferação**: a atividade agiu no número e na maturação, via ATP → LIF | Cohen e Fields 2008, *Neuron Glia Biol* — texto integral, pela ferramenta; só in vitro | média |
| O número de glias acompanha o tamanho do que elas servem | Investigação de 22/11 ([densidade glial](investigacao-densidade-glial.md)) | média-alta |

**Leitura [A]:**
1. **No lugar, por divisão:** a glia nova surge onde já há glia, e não de uma reserva distante, pelo menos no córtex.
2. **Território por vizinhança:** cada glia ocupa o que os vizinhos deixam. Se falta glia, os vizinhos crescem para a lacuna.
3. **Guiada pela atividade:** o que chama a glia é o sinal dos neurônios. Na via auditiva, a proliferação depende da entrada da periferia.
4. **Janela de tempo:** a proliferação tem uma fase e depois cai (P12–P15 na via auditiva). É **referência biológica, não curva a reproduzir** [R 01/12].
   - A orientação cita Ge e colegas (2012) para essa queda no córtex. Eu só li o resumo deles, que não fala da queda. Então, na proposta, a queda fica apoiada em Saliu e colegas (2014), que li no texto integral.

## 2. Proposta de mecanismo [A]

### 2.1 Uma regra local para densificação e expansão

- **Toda Uint nova pertence à Ustr mais próxima**, sem janela fixa de busca. Ela é **atendida** se estiver ao alcance da Ustr e houver vaga no registro (32).
- **Se não houver vaga ou alcance**, a Uint pertence, mas fica **não atendida**. Isso acaba com o índice sentinela: nenhuma Uint fica sem Ustr.
- **Cada fracasso de um membro não atendido** é demanda não atendida da Ustr. Ela acumula uma marca, que decai com o tempo.
- **Quando a marca passa de um limiar, a Ustr se divide:**
  - **quem detecta:** a própria Ustr, que já recebe os fracassos do seu território;
  - **onde nasce a nova:** no cubo livre mais próximo do centro dos membros não atendidos;
  - **território:** os membros da mãe são repartidos entre mãe e filha por proximidade. Só eles; nenhum outro território muda.
- **Densificação e expansão são a mesma regra.** Muda só o motivo do não atendimento (registro cheio ou fora do alcance), e esse motivo fica registrado em cada fracasso.

Por que isso evita a circularidade da diretriz: a primeira Ustr de uma região nova nasce de uma Ustr vizinha, que já tinha adotado as Uints dali como não atendidas. Não é preciso existir glia na região para que a demanda seja percebida.

### 2.2 Equivalências e perdas declaradas [A]

| No modelo neurobiológico | Na proposta | O que se perde |
|---|---|---|
| Sinal dos neurônios guia e sustenta a glia | Fracassos não comparados (atividade que não pôde ser servida) | O sinal real é químico e difuso; aqui é uma contagem por Ustr |
| Divisão local de glia diferenciada | Divisão da Ustr | O ciclo celular leva horas; aqui, instantâneo |
| Vizinhos crescem para a lacuna | A Ustr mais próxima adota a Uint distante | Sem morfologia: adotar é instantâneo e sem custo |
| Janela de proliferação (queda com o desenvolvimento) | **Não entra, por diretriz** [R 01/12]: nada de curva de maturação, redução programada ou inibição extra | Nenhuma: a pergunta é se a queda emerge das dinâmicas que já existem |
| Escala de tempo de horas a dias | Escala da rodada (~20 min de som) | A mesma perda declarada da camada lenta da marca |

### 2.3 Preservar o que existe [A]

- **Uints, ramos, pares e forças não mudam** na divisão. Só muda a qual território cada membro pertence.
- **Par com os dois membros no mesmo território novo:** segue sendo comparado normalmente.
- **Par com os membros em territórios diferentes:** o par e sua Uint continuam existindo, mas novas coincidências entre os dois deixam de ser comparadas.
  - Isso é uma perda. Proponho contar esses pares.
  - Alternativa: manter a comparação desses pares ligada à Ustr mãe.
- **Fracassos vivos:** ficam válidos e passam a ser comparados no território novo do membro.

### 2.4 Controles [A]

- **Parâmetros operacionais da divisão** [R 01/12: distintos de um mecanismo de redução]:
  - a filha nasce com a marca zerada;
  - a mãe zera a dela e espera um intervalo fixo antes de poder se dividir de novo. O intervalo é constante: não cresce com o tempo nem com a população;
  - esses parâmetros só definem como uma divisão acontece. Não são regras para frear a proliferação.
- **Teto computacional de Ustr:** proteção de máquina, não regra do Sdom.
  - Cada acionamento é registrado.
  - Uma estabilização com o teto acionado **não conta** como estabilização espontânea.
- **Contra duplicação:** cada fracasso é comparado num só território, o do membro no instante do fracasso.
- **Contra dependência da ordem:** a divisão é um evento na mesma fila do motor, com desempate determinístico (menor índice). O motor continua determinístico.
- **Contra perda silenciosa:** todo fracasso não comparado é contado, por motivo.

### 2.5 De onde vem a demanda, e por que ela pode cair ou não [A, revisão 1]

A orientação pede que eu aponte incompatibilidades, em especial na origem da demanda e no efeito da divisão sobre a reutilização. São quatro.

1. **A demanda vem de membros não atendidos, não da criação de Uints.**
   - Um membro não atendido continua gerando demanda a cada fracasso, mesmo sem Uint nova nascendo, inclusive durante a reutilização.
   - A demanda cai quando esses membros passam a ser atendidos (depois de uma divisão), e quando param de nascer membros novos não atendidos.
   - Pela regra, então, a demanda deve seguir a **população não atendida**, com atraso, e não a taxa de criação de Uints. Isso é compatível com a hipótese, mas não a garante.
2. **A divisão pode mexer na própria criação de Uints.**
   - Na Planar e na Planar encurtada, ~16% das Uints estão hoje fora do registro, e seus fracassos não são comparados.
   - Atendê-las cria comparações que não existiam. Isso gera coincidências, pares novos e possivelmente Uints novas.
   - A correção pode, portanto, **aumentar** a criação de Uints logo depois de cada divisão. É o terceiro caso da seção 5 da orientação: a interferência precisa ser medida antes de ler a trajetória glial.
3. **A divisão não toca na reutilização de ramos tal como ela é medida hoje.**
   - A reutilização (Previsão 1) é a passagem por ramos já existentes, e a divisão não cria nem remove ramos.
   - Efeito indireto possível: pares partidos deixam de ganhar coincidências, e o crescimento dos seus ramos depende delas. Os pares partidos ficam registrados.
4. **Realimentação.** Mais Ustr dão mais comparações, mais Uints e mais demanda. Se isso acontecer, a proliferação pode não cair sozinha. O resultado vale como resposta e não deve ser corrigido para convergir com a hipótese.

Nada disso exige mudar o mecanismo A. Mas fica declarado que a regra liga a demanda aos membros não atendidos, e não à criação de Uints.

## 3. Alternativas [A]

| | Gatilho | A favor | Contra |
|---|---|---|---|
| **A (proposta)** | Marca de demanda não atendida (atividade) | Uma regra só para os dois casos; guiada pela atividade, como no modelo neurobiológico; resolve o sentinela | Mais parâmetros (limiar, decaimento, alcance, espera) |
| B | Contagem do registro (estrutura): dividir quando enche | Mais simples | A diretriz alerta que a contagem sozinha pode não bastar; não resolve a expansão |
| C | Vizinhos absorvem, sem Ustr nova (o território cresce) | Imita o crescimento dos vizinhos visto por Stork e colegas | Não cria Ustr; só desloca o limite; a capacidade de 32 continua estourando |
| D | Reserva de Ustr latentes espalhadas pelo espaço | Barata | É a grade global que a diretriz exclui |

## 4. Riscos [A]

1. **Realimentação** (seção 2.5, item 4). Mais Ustr dão mais comparações, mais coincidências e mais Uints, o que gera mais demanda.
   - A espera e o teto são operacionais, não freio.
   - Se o teto for acionado, a proliferação **não** se estabilizou sozinha.
2. **Pares partidos** pela divisão perdem comparação futura (seção 2.3).
3. **Custo.** Repartir um território mexe em `mem`, `nmem` e `pslot` daquela Ustr. É local, mas a frequência importa.
4. **Na Planar, as Ustr iniciais ficam todas num plano.** As filhas nascerão fora dele. Isso muda a geometria da Planar, e é parte do efeito a medir.
5. **Parâmetros.** O limiar, o decaimento e o alcance não têm número no modelo neurobiológico. Proponho ancorá-los nos dados da auditoria, sem escolher pelo resultado.

## 5. Plano de instrumentação [A]

Entra com a correção, ligado também na referência estática, para comparar igual com igual:

1. Registro de cada Ustr nova: instante, posição, mãe, motivo e quantos membros recebeu.
2. Fracassos não comparados, por Ustr, por motivo (registro cheio, fora do alcance) e por apresentação.
3. Ocupação de cada território ao fim de cada apresentação.
4. Distância de cada Uint nova à sua Ustr.
5. Pares partidos por divisão.
6. Um contador separado para "sem Ustr" (deve ficar em 0).
7. Tempo e memória por braço, separados dos contadores.
8. **Por janela de tempo** [R 01/12, orientação seção 4]. Duração proposta [A, a aprovar]: 10 s de som; os mesmos instantes na estática e na dinâmica.
   - Número e taxa de criação de Uints.
   - Ustr criadas e população de Ustr e de Uints.
   - Demanda não atendida, separada por origem:
     - expansão (membro fora do alcance);
     - saturação (registro cheio);
     - pares partidos (comparações perdidas em territórios já existentes).
   - Acionamentos do teto.
9. **Reutilização:** pela definição vigente (passagens por ramos que existiam no início da apresentação), por apresentação, como na Previsão 1. A definição não muda.

A classificação por origem só registra. Ela não muda o comportamento do motor: a regra A usa os membros não atendidos dos dois tipos do mesmo jeito.

## 6. Minuta de pré-registro [A]

- **Referência estática:** a rodada 3 (código `35baab0`, `V19_CORR=territorio,integracao,marca`).
  - Se a instrumentação mudar o motor, a estática roda de novo com a instrumentação e sem a correção. Ela deve dar resultado igual bit a bit à rodada 3.
- **Correção:** um bit novo em `V19_CORR`, acumulado sobre os três atuais.
- **Desenho:** estática × dinâmica nas três configurações já testadas (Planar, Planar encurtada, Volumétrica encurtada). Mesmos estímulos, ordem e parâmetros. O motor é determinístico, então não há sementes.
- **Hipóteses** (a aprovar; direção do efeito nas representações deixada em aberto, como pede a diretriz):
  - **G1:** na Planar e na Planar encurtada, os fracassos não comparados por registro cheio caem mais de 90% em relação à estática.
  - **G2:** na Volumétrica encurtada, surgem Ustr novas na fronteira da expansão (fora da caixa da grade inicial).
  - **G3 (cadeia da reutilização à proliferação)** [revisão 1], em cada braço com a dinâmica:
    - **G3a:** a criação de Uints por janela cai da 2ª para a 5ª apresentação. Essa propriedade já existe na estática; G3a testa se ela é preservada;
    - **G3b:** a demanda não atendida por janela cai da 2ª para a 5ª apresentação;
    - **G3c:** a criação de Ustr por janela cai da 2ª para a 5ª apresentação;
    - **G3d:** o teto nunca é acionado (condição para ler G3c como espontânea).
  - **G4:** "sem Ustr" = 0, e o teto não é atingido.
- **Interpretação** (fixada antes de rodar, conforme a seção 5 da orientação):
  - **G3a, G3b, G3c e G3d confirmam:** compatível com a hipótese nas condições ensaiadas. Não demonstra causalidade nem suficiência geral.
  - **G3a confirma, G3c não:** investigar a demanda residual por origem, a reorganização territorial e a realimentação. Não ajustar o mecanismo para convergir.
  - **G3a refuta**, ou a reutilização da Previsão 1 cai mais de 1 ponto percentual sobre a estática: a correção interferiu na organização representacional, e isso se investiga antes de ler a trajetória glial.
  - **Teto acionado, entrada interrompida ou perda de atendimento:** não se classifica como autorregulação.
- **Relatado, sem previsão:** Uints, pares, ramos, disparos, reuso, as medidas pré-registradas (Previsões 1 e 2), especificidade frente ao nulo, distribuição 3D, pares partidos, tempo e memória.
- **Ablações** (só se o mecanismo permitir, e ele permite, porque o motivo fica registrado):
  - só densificação na Planar encurtada;
  - só expansão na Volumétrica encurtada.
- **Testes de fumaça:** registrados à parte, como nas rodadas anteriores.

## 7. Decisões que faltam ao responsável

1. **Mecanismo:** A (proposta), B, C ou outro.
2. **Alcance de atendimento** de uma Ustr. Referência medida: a mediana até o centro é de 1,4 cubo na Volumétrica e de 2,4 na Planar; o máximo é 8,6.
3. **Limiar e decaimento da marca de demanda**, e a **espera** depois da divisão.
4. **Pares partidos:** contar e aceitar a perda, ou manter a comparação na mãe.
5. **Teto computacional** de Ustr.
6. **Ablações:** entram nesta campanha ou ficam para depois.
7. **Nomes** dos elementos novos (divisão, demanda não atendida, atendida/não atendida).
8. **Janela de análise** (proposta: 10 s de som) e o limiar de 1 ponto percentual para a interferência na reutilização.
