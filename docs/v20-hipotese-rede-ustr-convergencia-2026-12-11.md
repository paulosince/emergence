# EMERGENCE — Consolidação de continuidade V20 e hipótese de orientação glial
**Data:** 11/12/2026 · **Estatuto:** registro científico de continuidade e proposta em investigação; não é implementação, protocolo aprovado nem resultado experimental.

## 1. Procedência e limites
Este registro consolida a discussão do responsável sobre a organização dos núcleos cocleares e a rede Ustr–Upro, além de apontar divergências documentais. Não presume que a documentação em `main` seja a mais recente. Foram lidos: `README.md`, `CONTINUITY.md`, `docs/decisions-log.md`, `docs/effects-v0.1.md`, `docs/regras-cientificas-e-continuidade-2026-11-11.md` em `main`; `toy-experiments/v20/README.md` e `toy-experiments/v20/decisao-orientacao-cortiana.md` em `clara/v20-base-auditavel`. Não foi feita auditoria integral dos códigos e documentos normativos da V20.

**Atenção aos ramos:** na comparação consultada, `main` e `clara/v20-base-auditavel` estão divergentes (490 commits à frente e 119 atrás, no sentido main → ramo). Não mesclar, sobrescrever nem declarar um deles canônico sem inventário e revisão dos conteúdos. O ramo V20 contém documentação normativa ausente do main, segundo o responsável; verificar integralmente plano, decisões do primeiro ensaio, prontidão, tempos e escala.

## 2. Estado científico a preservar
- Programa CLEAR V43; EMERGENCE como instrumento experimental; representação transdutiva determinística nesta etapa.
- Utrd transduz incidências; Upros propagam e crescem a partir das origens no Cpro (feixe de Upros potenciais, não feixe pré-preenchido); Uints integram; Ustrs são unidades estruturais/gliais distribuídas e interconectadas.
- Não pressupor Uint de destino para orientar as primeiras Upros; não impor organização em camadas, posição das Uints, tonotopia ou sucesso da hipótese.
- Incidências e relações temporais dentro da janela hebbiana oferecem candidaturas de convergência entre Upros, não destinos espaciais prontos. Compatibilidade temporal não é, isoladamente, prova de causalidade ou de conexão correta.
- A constituição de uma Uint ocorre associada à convergência de Upros; o responsável propõe que Ustrs participem de sua criação. O instante exato de criação e o papel de sinais locais como ITS exigem decisão experimental.
- A V20 teve dificuldades de aproximação/aceite de conexões quando Upros cresciam em trajetórias inicialmente retilíneas e eram orientadas a Uints. Isso é observação relatada em conversa, não auditoria nova dos logs.

## 3. Hipótese do responsável — comunicação recíproca seletiva na rede de Ustrs
**Origem:** proposta do responsável, 11/12/2026. **Estatuto:** hipótese constitutiva não implementada nem validada.

1. Uma Upro A ativa libera glutamato localmente durante crescimento; a Ustr em contato ou próxima detecta o sinal.
2. Essa Ustr comunica à rede uma informação sobre a atividade local. O estado do sinal (por exemplo, concentração) e a posição espacial da fonte/região participam da informação. Não se pressupõe um identificador simbólico global.
3. Ustrs vizinhas transmitem informação pela rede. A Ustr próxima de uma Upro B compara o sinal recebido com sua atividade local, respondendo **se houver compatibilidade** — analogia de chave/fechadura, não criptografia literal.
4. **Resposta não é retransmissão indiscriminada.** Uma ida encontra uma resposta de volta, podendo estabelecer uma ou várias trajetórias recíprocas em rede ramificada. A correspondência pode envolver A, B, C, D, J etc., e não apenas pares.
5. A rede modifica as condições locais de crescimento das Upros ao longo de trajetórias favorecidas; as Upros respondem localmente, podendo curvar seu crescimento e convergir. Ustrs não precisam calcular um caminho global nem ordenar “vá para nordeste”.
6. A Ustr pode participar da constituição de uma Uint perto da convergência, que então pode ajudar a etapa final. A Uint não é o alvo inicial predefinido.
7. A hipótese admite contato físico por prolongamentos gliais e/ou sinalização química; qual substância é liberada, onde, em que sequência e com qual polaridade ainda não está decidido. **Não afirmar que Ustrs necessariamente liberam glutamato atrativo**, nem confundir o glutamato detectado com o mediador efetor.

### Exemplo concreto discutido
Ustr local mede sinal relativo 0,80 de Upro A. Pela rede, recebe notícia de atividade 0,78 de Upro B a cinco cubos à direita. A proximidade numérica é **exemplo de correspondência candidata**, não prova de mesma idade ou de janela hebbiana satisfeita: difusão, distância à fonte, liberação repetida e mistura podem produzir o mesmo valor. O endereço da Ustr e a posição efetiva da Upro dentro de seu território são diferentes. Uma resposta seletiva deve preservar informação suficiente para discriminar atividades.

### Figura conceitual
A ilustração anotada pelo responsável em conversa mostra Upro A (laranja), Upro B (azul), Ustrs interligadas (verde), trajetórias recíprocas (vermelho) e Uint possível (roxo). A figura é explicativa e **não** resultado de execução. Preservar a imagem original na documentação visual futura, se incorporada ao repositório.

## 4. Perguntas fundamentais, não resolvidas
- Qual variável física permite reconhecer compatibilidade temporal em locais distintos? Uma concentração instantânea não determina univocamente o instante de liberação.
- Como uma Ustr diferencia fonte, idade, posição, sentido de chegada e múltiplos sinais sobrepostos sem receber pares já calculados?
- Que estado local, duração de memória e regras de resposta são suficientes? São necessários? Testar alternativas.
- Como a resposta preserva direção de origem e evita ativação difusa/loops, saturação, eco e reforço indiscriminado?
- A comunicação entre Ustrs tem escala temporal compatível com discriminações hebbianas em milissegundos? Uma fase constitutiva mais lenta pode preservar a relação temporal original?
- Como funcionam encontros grupais, competição por parceiras, múltiplos caminhos, bifurcações Tiamat e territórios que não se tocam?
- Quando a Uint é constituída, quais condições de aceite e como impedir duplicação mesma origem → mesma Uint?
- O que ocorre sem Ustr, com Ustr desconectadas, com topologia glial aleatória, com atividade não relacionada ou com sinal temporal embaralhado?
- A organização final apresenta ou não camadas, tonotopia e especificidade? Não transformar essas saídas em metas do motor.

## 5. Confronto neurobiológico — estatuto
Há precedentes experimentais de orientação de cones de crescimento por sinalização mediada por astrócitos e de contato por prolongamentos gliais; não há, neste registro, verificação bibliográfica nova que demonstre o mecanismo completo de reconhecimento recíproco seletivo em núcleos cocleares. O estudo “Astrocytic Ca²⁺ Waves Guide CNS Growth Cones to Remote Regions of Neuronal Activity” (2008, https://pmc.ncbi.nlm.nih.gov/articles/PMC2577300/) é precedente **parcial**, não validação da hipótese. Verificar integralmente métodos, organismo, preparação, farmacologia e limites antes de incorporar como fundamento normativo. Não generalizar liberação glutamatérgica a toda glia.

## 6. Divergências documentais auditadas
**D1 — V20 em ramo separado.** `docs/decisions-log.md` em main aponta para `clara/v20-base-auditavel/toy-experiments/v20/decisao-orientacao-cortiana.md`. O `toy-experiments/v20/README.md` nesse ramo descreve a base auditável e pendências de retomada/checkpoints. Necessário inventário completo de documentos normativos antes de consolidação final.

**D2 — continuidade obsoleta.** `CONTINUITY.md` data 10/11 e aponta `claude/zealous-hawking-sdw2w8`; `README.md` diz que o robô ainda não tem interface. Ambas as afirmações precisam ser contextualizadas como históricas, sem apagar registros antigos.

**D3 — magnitude.** `docs/effects-v0.1.md` (09/11) registra `m' = min(1, m × g)`, com ganho independente `g`. `docs/regras-cientificas-e-continuidade-2026-11-11.md` registra magnitude após Upro = confiança × modulação e retirada do ganho independente. **Conflito potencial real e explicitamente reconhecido**; não decidir por cronologia isolada. Verificar se os contratos pertencem a gerações/motores diferentes, semântica das variáveis, código efetivo e decisão do responsável. Não alterar código enquanto aberto.

## 7. Protocolo de consolidação pendente
1. Inventariar arquivos e hashes nos dois ramos; distinguir documentos normativos, código, interface e artefatos de experimento.
2. Montar matriz “decisão → data → fonte → escopo/versão → implementação → teste → conflito”.
3. Resolver D3 com o responsável; preservar as duas formulações até então.
4. Atualizar guia e README como **índices** do estado corrente, preservando histórico V1/V2 e negativos.
5. Elaborar pré-experimento específico para Ustrs, após aprovação, com hipóteses concorrentes e ablações: propagação indiscriminada; resposta seletiva; reciprocidade; memória temporal; sinais embaralhados; redes desconectadas; geometria alterada.
6. Congelar critérios observáveis antes da campanha: especificidade das conexões, falsos matches, trajetórias, custo, convergência grupal, resistência a ruído, topografia emergente e reprodução determinística.
7. Não declarar testes executados, resultados validados ou implementação realizada sem logs e commits.

## 8. Regra de continuidade
Primeiro elaboração independente; depois confronto bibliográfico; refinamento informado apenas mediante solicitação. Não confundir codificação com mecanismo, convergência com representação, correção de software com validação científica. Preservar autoria e decisões do responsável. **Nenhuma alteração do motor é autorizada por este documento.**
